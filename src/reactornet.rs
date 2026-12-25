//! The game side of the **Mycelial Reactor** (`MycelialReactorTile` + `MycelialDataManager` at
//! `ce2852db`).
//!
//! Upstream the reactor is one controller block: every level tick a static handler asks whether
//! the network has one running instance of each generator type, and while it does the reactor's
//! five-tick bar adds 25,000,000 FE a tick to a 100,000,000 FE buffer. Generators record
//! themselves every fifth game tick. The pure rule lives in [`crate::reactor`]; this module is the
//! glue that keeps the per-level network registry, reads and writes the block entity, and serves
//! the harness. `src/runtime.rs` is untouched.

use std::collections::BTreeMap;
use std::sync::{Mutex, OnceLock};

use mod_api::{
    self, BlockEntityPart, BlockEntityTickEvent, BlockEntityTicksEvent, BlockPart, Compound, Host,
    ItemKey, ItemPart, ModEnergyBuffer, OnBlockPlacedByEvent, Registrar, ServerHost,
    StateForPlacementEvent, Tag,
};

use crate::reactor::{self, Machine, Network, SHIPPED_TYPES};

/// `ModuleGenerator.MYCELIAL_REACTOR`.
pub const BLOCK: &str = "industrialforegoing:mycelial_reactor";
/// The bare block entity type name; the mod's namespace qualifies it.
pub const ENTITY: &str = "mycelial_reactor";
/// The `minecraft:block_entity_data` id.
pub const ENTITY_ID: &str = "industrialforegoing:mycelial_reactor";
/// `IndustrialBlock.RotationType.FOUR_WAY` property, carried by the jar's blockstate.
pub const SUBFACING: &str = "subfacing";
/// Saved keys: the buffer, the bar and its length, and the latched network answer.
const KEY_ENERGY: &str = "energy";
const KEY_PROGRESS: &str = "progress";
const KEY_MAX_PROGRESS: &str = "max_progress";
const KEY_CAN_WORK: &str = "can_work";

static KIND: OnceLock<mod_api::BlockEntityTypeKey> = OnceLock::new();
static ITEM: OnceLock<ItemKey> = OnceLock::new();

/// `MycelialDataManager`'s map, one [`Network`] per level. Deviation from upstream: the map is
/// keyed by the placer UUID there, by the level here (the port tracks no owner on any machine).
static NETWORK: Mutex<BTreeMap<&'static str, Network>> = Mutex::new(BTreeMap::new());

/// Declare the block entity type, its extract-only 100,000,000 FE buffer, the four-way
/// placement Part and the tick.
pub(crate) fn declare(r: &mut dyn Registrar) {
    let block = r.block_key(BLOCK);
    let item = r.item_key(BLOCK);
    let _ = ITEM.set(item);
    r.item_part(item, ReactorItem);
    let kind = r.block_entity_type(ENTITY).blocks(&[ENTITY]).build();
    let _ = KIND.set(kind);
    r.block_entity_part(&kind, ReactorPart)
        .expect("the reactor's Part attaches to the type this mod just declared");
    r.block_energy(&block, buffer());
}

/// `BigEnergyHandler(100_000_000, 0, 100_000_000, …)`: the reactor takes no FE in and gives up
/// to its capacity out on every face.
#[must_use]
pub fn buffer() -> ModEnergyBuffer {
    ModEnergyBuffer {
        capacity: reactor::CAPACITY_FE,
        max_insert: 0,
        max_extract: reactor::EXTRACTING_FE,
        insert_faces: [false; 6],
        extract_faces: [true; 6],
    }
}

/// The four-way placement face from a placer's yaw, as Titanium's `RotationType.FOUR_WAY` sets
/// `subfacing`.
#[must_use]
pub fn subfacing_for_yaw(yaw: f32) -> &'static str {
    crate::facing_for_yaw(yaw)
}

/// `MycelialGeneratorTile.serverTick`'s registration: every fifth game tick a generator whose
/// bar can increase and is burning (or able to start) refreshes its entry for its type.
pub(crate) fn note_running(host: &mut dyn ServerHost, pos: [i32; 3], kind: &'static str) {
    let dimension = host.dimension();
    let Some(level) = host.level(dimension) else {
        return;
    };
    let Some(now) = level.game_time(&*host) else {
        return;
    };
    if now % reactor::REGISTRATION_PERIOD != 0 {
        return;
    }
    if let Ok(mut network) = NETWORK.lock() {
        network.entry(dimension).or_default().note(kind, pos, now);
    }
}

/// The level's live answer: how many shipped types run now, and whether all of them do. With
/// `execute` a complete network is consumed (`last_tracked`), as the upstream scan does.
fn network_answer(dimension: &'static str, now: i64, execute: bool) -> (usize, bool) {
    let Ok(mut network) = NETWORK.lock() else {
        return (0, false);
    };
    let entries = network.entry(dimension).or_default();
    let count = entries.available(now, false).len();
    let formed = count == SHIPPED_TYPES.len();
    if formed && execute {
        let _ = entries.available(now, true);
    }
    (count, formed)
}

/// The placement rotation, then the block entity's tick.
pub(crate) struct ReactorPart;

#[mod_api::horizon_part]
impl BlockPart for ReactorPart {
    fn state_for_placement(
        &self,
        level: &dyn mod_api::LevelHost,
        event: &mut StateForPlacementEvent<'_>,
    ) -> Option<Option<mod_api::BlockState>> {
        let faced = level.state_with_property(
            event.state,
            SUBFACING,
            crate::placement_facing(event.context)?,
        )?;
        Some(Some(faced))
    }
}

#[mod_api::horizon_part]
impl BlockEntityPart for ReactorPart {
    fn block_entity_ticks(&self, _host: &dyn Host, event: &mut BlockEntityTicksEvent<'_>) {
        event.ticks = true;
    }

    /// One server tick: the network scan (it latches for the next tick, as upstream's
    /// `LevelTickEvent.Post` scan does), the bar, and the write-back.
    fn block_entity_tick(&self, host: &mut dyn ServerHost, event: &mut BlockEntityTickEvent<'_>) {
        // Titanium's `GeneratorTile.serverTick` push: the six neighbours are served after
        // this level's tick, when the reactor is back in the world (see `queue_energy_push`).
        crate::queue_energy_push(host.dimension(), event.pos, reactor::EXTRACTING_FE);
        let entity = &mut *event.entity;
        let mut machine = Machine::from_saved(
            read_int(&entity.nbt, KEY_ENERGY),
            read_opt_int(&entity.nbt, KEY_PROGRESS),
            read_opt_int(&entity.nbt, KEY_MAX_PROGRESS),
            read_flag(&entity.nbt, KEY_CAN_WORK),
        );
        let dimension = host.dimension();
        let now = host
            .level(dimension)
            .and_then(|level| level.game_time(&*host))
            .unwrap_or(0);
        let (_, formed_now) = network_answer(dimension, now, true);
        let _step = machine.tick(formed_now);
        write_int(&mut entity.nbt, KEY_ENERGY, machine.energy);
        write_int(&mut entity.nbt, KEY_PROGRESS, machine.progress);
        write_int(&mut entity.nbt, KEY_MAX_PROGRESS, machine.max_progress);
        write_flag(&mut entity.nbt, KEY_CAN_WORK, machine.can_work);
    }
}

/// The reactor's item: a broken one carries its buffer and bar back, and placing it clamps them.
pub(crate) struct ReactorItem;

#[mod_api::horizon_part]
impl ItemPart for ReactorItem {
    fn on_block_placed_by(&self, host: &mut dyn ServerHost, event: &mut OnBlockPlacedByEvent<'_>) {
        let Some(player) = event.placer else {
            return;
        };
        let Some(level) = player.level(&*host) else {
            return;
        };
        let Some(entity) = host.block_entity(level, event.pos) else {
            return;
        };
        let Some(saved) = entity.data(&*host) else {
            return;
        };
        if crate::current_block(host, event.pos).as_deref() != Some(BLOCK) {
            return;
        }
        let mut patch = Compound::new();
        let energy = read_int(&saved, KEY_ENERGY);
        if !(0..=reactor::CAPACITY_FE).contains(&energy) {
            write_int(
                &mut patch,
                KEY_ENERGY,
                energy.clamp(0, reactor::CAPACITY_FE),
            );
        }
        if let Some(progress) = read_opt_int(&saved, KEY_PROGRESS)
            && progress < 0
        {
            write_int(&mut patch, KEY_PROGRESS, 0);
        }
        if let Some(max_progress) = read_opt_int(&saved, KEY_MAX_PROGRESS)
            && max_progress < 0
        {
            write_int(&mut patch, KEY_MAX_PROGRESS, reactor::BAR_MAX_INITIAL);
        }
        if !patch.is_empty() {
            let _ = entity.merge_data(host, patch);
        }
    }
}

// ---------------------------------------------------------------------------
// The saved compound and the harness
// ---------------------------------------------------------------------------

fn read_int(nbt: &Compound, key: &str) -> i32 {
    match nbt.get(&key.into()) {
        Some(Tag::Int(value)) => *value,
        Some(Tag::Byte(value)) => i32::from(*value),
        Some(Tag::Short(value)) => i32::from(*value),
        _ => 0,
    }
}

fn write_int(nbt: &mut Compound, key: &str, value: i32) {
    nbt.insert(key.into(), Tag::Int(value));
}

/// An int the save may never have written.
fn read_opt_int(nbt: &Compound, key: &str) -> Option<i32> {
    match nbt.get(&key.into()) {
        Some(Tag::Int(value)) => Some(*value),
        Some(Tag::Byte(value)) => Some(i32::from(*value)),
        Some(Tag::Short(value)) => Some(i32::from(*value)),
        _ => None,
    }
}

fn read_flag(nbt: &Compound, key: &str) -> bool {
    match nbt.get(&key.into()) {
        Some(Tag::Byte(value)) => *value != 0,
        _ => false,
    }
}

fn write_flag(nbt: &mut Compound, key: &str, value: bool) {
    nbt.insert(key.into(), Tag::Byte(if value { 1 } else { 0 }));
}

/// FE or a part-way bar give the broken reactor something to carry.
pub(crate) fn has_contents(saved: &Compound) -> bool {
    read_int(saved, KEY_ENERGY) > 0
        || read_opt_int(saved, KEY_PROGRESS).is_some_and(|progress| progress != 0)
        || read_opt_int(saved, KEY_MAX_PROGRESS).is_some_and(|max| max != reactor::BAR_MAX_INITIAL)
}

/// The `minecraft:block_entity_data` payload a broken reactor's item carries.
#[must_use]
pub(crate) fn carried_patch(saved: &Compound) -> Compound {
    let mut payload = saved.clone();
    payload.insert("id".into(), Tag::String(ENTITY_ID.into()));
    let mut patch = Compound::new();
    patch.insert("minecraft:block_entity_data".into(), Tag::Compound(payload));
    patch
}

/// The item `block_drops` may write to.
pub(crate) fn item() -> Option<ItemKey> {
    ITEM.get().copied()
}

/// `/industrialforegoing energy|progress` on this machine: one int of its saved compound.
pub(crate) fn set_int(host: &mut dyn ServerHost, pos: [i32; 3], key: &str, value: i32) -> bool {
    let Some(entity) = crate::our_entity(host, pos, BLOCK) else {
        return false;
    };
    let mut patch = Compound::new();
    write_int(&mut patch, key, value);
    entity.merge_data(host, patch).unwrap_or(false)
}

/// `/industrialforegoing reactor info` for this machine: buffer, bar, rate, the live network
/// count and whether it is formed.
pub(crate) fn readout(host: &mut dyn ServerHost, pos: [i32; 3]) -> String {
    let Some(entity) = crate::our_entity(host, pos, BLOCK) else {
        return format!("{pos:?} is not a mycelial reactor.");
    };
    let Some(data) = entity.data(&*host) else {
        return format!("{pos:?} is not a mod block entity.");
    };
    let energy = read_int(&data, KEY_ENERGY);
    let progress = read_opt_int(&data, KEY_PROGRESS).unwrap_or(0);
    let max_progress = read_opt_int(&data, KEY_MAX_PROGRESS).unwrap_or(reactor::BAR_MAX_INITIAL);
    let level = entity.level(&*host);
    let facing = level
        .as_ref()
        .and_then(|level| level.block_property(host, pos, SUBFACING))
        .unwrap_or_else(|| "unknown".to_owned());
    let time = level
        .as_ref()
        .and_then(|level| level.game_time(host))
        .unwrap_or(0);
    let dimension = host.dimension();
    let (count, _) = network_answer(dimension, time, false);
    let (running, noted, newest) = NETWORK
        .lock()
        .map(|network| {
            network.get(dimension).map_or((0, 0, -1), |entries| {
                (
                    entries.running(time),
                    entries.noted(),
                    entries.newest().unwrap_or(-1),
                )
            })
        })
        .unwrap_or((0, 0, -1));
    let worked = read_flag(&data, KEY_CAN_WORK);
    format!(
        "Mycelial Reactor at {pos:?}: {energy}/{capacity} FE, progress {progress}/{max_progress}, rate {rate} FE/t, running {running}/{types}, available {count}/{types}, noted {noted}, newest {newest}, worked {worked}, facing {facing}, t={time}",
        capacity = reactor::CAPACITY_FE,
        rate = reactor::ENERGY_PER_TICK,
        types = SHIPPED_TYPES.len(),
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_four_way_facing_turns_toward_the_placer() {
        assert_eq!(subfacing_for_yaw(0.0), "north");
        assert_eq!(subfacing_for_yaw(90.0), "east");
        assert_eq!(subfacing_for_yaw(180.0), "south");
        assert_eq!(subfacing_for_yaw(-90.0), "west");
    }

    #[test]
    fn the_buffer_only_extracts() {
        let declared = buffer();
        assert_eq!(declared.capacity, reactor::CAPACITY_FE);
        assert_eq!(declared.max_insert, 0);
        assert_eq!(declared.max_extract, reactor::EXTRACTING_FE);
        assert_eq!(declared.insert_faces, [false; 6]);
        assert_eq!(declared.extract_faces, [true; 6]);
    }

    #[test]
    fn a_broken_reactor_with_power_carries_something() {
        let mut saved = Compound::new();
        assert!(!has_contents(&saved));
        write_int(&mut saved, KEY_ENERGY, 100);
        assert!(has_contents(&saved));
        let payload = carried_patch(&saved);
        let Some(Tag::Compound(data)) = payload.get(&"minecraft:block_entity_data".into()) else {
            panic!("the carried payload has no block_entity_data");
        };
        assert_eq!(data.get(&"id".into()), Some(&Tag::String(ENTITY_ID.into())));
    }

    #[test]
    fn the_flag_round_trips_as_a_byte() {
        let mut saved = Compound::new();
        assert!(!read_flag(&saved, KEY_CAN_WORK));
        write_flag(&mut saved, KEY_CAN_WORK, true);
        assert_eq!(saved.get(&KEY_CAN_WORK.into()), Some(&Tag::Byte(1)));
        assert!(read_flag(&saved, KEY_CAN_WORK));
        write_flag(&mut saved, KEY_CAN_WORK, false);
        assert!(!read_flag(&saved, KEY_CAN_WORK));
    }
}
