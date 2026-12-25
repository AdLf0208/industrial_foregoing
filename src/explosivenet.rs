//! The game side of the **Explosive Mycelial Generator** (`MycelialGeneratorTile` +
//! `ExplosiveGeneratorType` at `ce2852db`).
//!
//! Upstream the tile is one of sixteen generator tiers sharing Titanium's `GeneratorTile`: a
//! 100,000 FE buffer it fills (receive 0, extract up to capacity a tick into neighbours) and one
//! fuel slot whose predicate is exact item identity — gunpowder or a TNT block. Every
//! generating tick adds the burn's rate (160 FE/t for either fuel); the fuel item
//! is shrunk from the slot when the bar starts, with no crafting-remainder branch (upstream
//! `ExplosiveGeneratorType` shrinks by one). The pure arithmetic lives in [`crate::explosive`];
//! `src/runtime.rs` is untouched.

use std::collections::BTreeMap;
use std::sync::{Mutex, OnceLock};

use mod_api::{
    self, BlockEntityPart, BlockEntityTickEvent, BlockEntityTicksEvent, BlockPart, Compound,
    ExplosionCalculator, ExplosionInteraction, ExplosionSettings, Host, ItemKey, ItemPart,
    ItemStack, ModContainer, ModEnergyBuffer, OnBlockPlacedByEvent, RandomSource, Registrar,
    ServerHost, StateForPlacementEvent, Tag,
};

use crate::explosive::{CAPACITY_FE, EXTRACTING_FE, INPUT_SLOTS, Machine, Step};

/// `ModuleGenerator.MYCELIAL_GENERATORS` entry for the explosive type: `"mycelial_" + "explosive"`.
pub const BLOCK: &str = "industrialforegoing:mycelial_explosive";
/// The bare block entity type name; the mod's namespace qualifies it.
pub const ENTITY: &str = "mycelial_explosive";
/// The `minecraft:block_entity_data` id.
pub const ENTITY_ID: &str = "industrialforegoing:mycelial_explosive";
/// `IndustrialBlock.RotationType.FOUR_WAY` property, carried by the jar's blockstate.
pub const SUBFACING: &str = "subfacing";
/// Saved keys: the buffer, the counting-down bar and its length, and `powerGeneration`.
const KEY_ENERGY: &str = "energy";
const KEY_PROGRESS: &str = "progress";
const KEY_MAX_PROGRESS: &str = "max_progress";
const KEY_RATE: &str = "rate";

static KIND: OnceLock<mod_api::BlockEntityTypeKey> = OnceLock::new();
static ITEM: OnceLock<ItemKey> = OnceLock::new();

/// The explosion rolls `/industrialforegoing roll` pinned, one per position, spent by the next
/// due roll. Keyed by dimension and position like the fluid extractor's pinned rolls.
static PINNED_ROLLS: Mutex<BTreeMap<([i32; 3], &'static str), bool>> = Mutex::new(BTreeMap::new());

/// Declare the block entity type, its extract-only 100,000 FE buffer, its one-slot container,
/// the four-way placement Part and the tick. SLOT-only tier: no tank is declared.
pub(crate) fn declare(r: &mut dyn Registrar) {
    let block = r.block_key(BLOCK);
    let item = r.item_key(BLOCK);
    let _ = ITEM.set(item);
    r.item_part(item, ExplosiveItem);
    let kind = r.block_entity_type(ENTITY).blocks(&[ENTITY]).build();
    let _ = KIND.set(kind);
    r.block_entity_part(&kind, ExplosivePart)
        .expect("the explosive generator's Part attaches to the type this mod just declared");
    r.block_energy(&block, buffer());
    r.block_container(&block, container());
}

/// `BigEnergyHandler(capacity, 0, extracting, …)`: the generator takes no FE in, gives up to
/// [`EXTRACTING_FE`] a call out on every face.
#[must_use]
pub fn buffer() -> ModEnergyBuffer {
    ModEnergyBuffer {
        capacity: CAPACITY_FE,
        max_insert: 0,
        max_extract: EXTRACTING_FE,
        insert_faces: [false; 6],
        extract_faces: [true; 6],
    }
}

/// The one-slot fuel inventory (`SidedInventoryComponent(name, …, 1, i)`, stack limit 64).
#[must_use]
pub fn container() -> ModContainer {
    let slot = vec![0usize];
    let mut declared = ModContainer {
        slots: INPUT_SLOTS,
        ..ModContainer::default()
    };
    declared.faces = std::array::from_fn(|_| slot.clone());
    declared.inputs = slot.clone();
    declared.outputs = slot;
    declared
}

/// The four-way placement face from a placer's yaw, as Titanium's `RotationType.FOUR_WAY` sets
/// `subfacing`. This machine has no working cell: it acts on its own slot and buffer.
#[must_use]
pub fn subfacing_for_yaw(yaw: f32) -> &'static str {
    crate::facing_for_yaw(yaw)
}

/// The placement rotation, then the block entity's tick. Generators are not
/// `IndustrialMachineTile`s, so no augment seats on this Part.
pub(crate) struct ExplosivePart;

#[mod_api::horizon_part]
impl BlockPart for ExplosivePart {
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
impl BlockEntityPart for ExplosivePart {
    fn block_entity_ticks(&self, _host: &dyn Host, event: &mut BlockEntityTicksEvent<'_>) {
        event.ticks = true;
    }

    /// One server tick: read the buffer, bar and slot, run the pure burn, shrink the slot
    /// when a burn started, and write the state back.
    fn block_entity_tick(&self, host: &mut dyn ServerHost, event: &mut BlockEntityTickEvent<'_>) {
        // Titanium's `GeneratorTile.serverTick` push: the six neighbours are served after
        // this level's tick, when the generator is back in the world (see `queue_energy_push`).
        crate::queue_energy_push(host.dimension(), event.pos, EXTRACTING_FE);
        let entity = &mut *event.entity;
        if entity.items.len() < INPUT_SLOTS {
            entity.items.resize(INPUT_SLOTS, None);
        }
        let mut machine = Machine::from_saved(
            read_int(&entity.nbt, KEY_ENERGY),
            read_opt_int(&entity.nbt, KEY_PROGRESS),
            read_opt_int(&entity.nbt, KEY_MAX_PROGRESS),
            read_opt_int(&entity.nbt, KEY_RATE),
        );
        let fuel = fuel_of(host, entity.items[0].as_ref());
        // `ExplosiveGeneratorType.onTick` (deviation 115, slice 48): due judged
        // on the pre-tick bar — burning or able to start, smart gate passing —
        // every fifth game tick. The blast itself runs after the write-back.
        let explosion_due = {
            let level = host.level(host.dimension());
            let time = level.as_ref().and_then(|level| level.game_time(&*host));
            time.is_some_and(|t| machine.explosion_due(fuel, t))
        };
        if machine.progress != 0 && machine.has_room() {
            crate::reactornet::note_running(host, event.pos, "explosive");
        }
        if let Step::Generating(Some(burn)) = machine.tick(fuel)
            && burn.consumed
            && let Some(stack) = entity.items[0].take()
        {
            // `ExplosiveGeneratorType.getTimeAndPowerGeneration` shrinks by one; neither fuel
            // item has a crafting remainder, and upstream takes none here.
            entity.items[0] = stack.shrink(1);
        }
        write_int(&mut entity.nbt, KEY_ENERGY, machine.energy);
        write_int(&mut entity.nbt, KEY_PROGRESS, machine.progress);
        write_int(&mut entity.nbt, KEY_MAX_PROGRESS, machine.max_progress);
        write_int(&mut entity.nbt, KEY_RATE, machine.rate);
        if explosion_due {
            let dimension = host.dimension();
            if next_roll(host, dimension, event.pos) {
                explode(host, event.pos);
            }
        }
    }
}

/// `ExplosiveGeneratorType.onTick`'s 50 % roll: the one `/industrialforegoing roll` pinned,
/// else `level.random.nextBoolean()` from the level's own stream (`with_random` keeps it in the
/// level after the draw). A level the handle cannot reach draws no explosion (`false`).
fn next_roll(host: &mut dyn ServerHost, dimension: &'static str, pos: [i32; 3]) -> bool {
    if let Some(explode) = take_pinned(dimension, pos) {
        return explode;
    }
    let Some(level) = host.level(dimension) else {
        return false;
    };
    level
        .with_random(host, |random| random.next_boolean())
        .unwrap_or(false)
}

/// Pin this position's next due explosion roll: true explodes, false spares.
pub(crate) fn pin_roll(dimension: &'static str, pos: [i32; 3], explode: bool) {
    if let Ok(mut pinned) = PINNED_ROLLS.lock() {
        pinned.insert((pos, dimension), explode);
    }
}

/// The pinned roll for this position, once, or None.
fn take_pinned(dimension: &'static str, pos: [i32; 3]) -> Option<bool> {
    PINNED_ROLLS
        .lock()
        .ok()
        .and_then(|mut pinned| pinned.remove(&(pos, dimension)))
}

/// `ExplosiveGeneratorType.onTick`'s blast: radius 3 at the block's own coordinates, no fire,
/// blocks spared (`shouldBlockExplode` false) and entities damaged, the generic damage type
/// upstream's `damageSources().generic()` names.
fn explode(host: &mut dyn ServerHost, pos: [i32; 3]) {
    let Some(level) = host.level(host.dimension()) else {
        return;
    };
    let _ = level.explode(
        host,
        None,
        crate::explosive::explosion_center(pos),
        crate::explosive::EXPLOSION_RADIUS,
        false,
        ExplosionInteraction::None,
        explosion_settings(),
    );
}

/// The blast's calculator and damage type as data: upstream's anonymous
/// `ExplosionDamageCalculator` answers `shouldBlockExplode` false (so no block breaks) while the
/// default damage path still hurts entities, and its source is `damageSources().generic()`.
#[must_use]
pub fn explosion_settings() -> ExplosionSettings {
    ExplosionSettings {
        damage_type: Some("minecraft:generic".into()),
        calculator: Some(ExplosionCalculator {
            explodes_blocks: false,
            damages_entities: true,
            ..ExplosionCalculator::default()
        }),
        ..ExplosionSettings::default()
    }
}

/// The slot item's fuel row: the predicate is exact item identity, so the glue resolves the
/// two fuel keys through the registry (the port's `item_key` precedent) and asks the pure
/// table for that row.
fn fuel_of(host: &dyn Host, stack: Option<&ItemStack>) -> Option<crate::explosive::Fuel> {
    let stack = stack?;
    for id in [crate::explosive::GUNPOWDER_ID, crate::explosive::TNT_ID] {
        let key = host.item_key(&mod_api::Identifier::parse(id).ok()?)?;
        if stack.item() == key {
            return crate::explosive::fuel_for(id);
        }
    }
    None
}

/// The machine's item: a broken one carries its buffer, bar and rate back.
pub(crate) struct ExplosiveItem;

#[mod_api::horizon_part]
impl ItemPart for ExplosiveItem {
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
        if !(0..=CAPACITY_FE).contains(&energy) {
            write_int(&mut patch, KEY_ENERGY, energy.clamp(0, CAPACITY_FE));
        }
        if let Some(progress) = read_opt_int(&saved, KEY_PROGRESS)
            && progress < 0
        {
            write_int(&mut patch, KEY_PROGRESS, 0);
        }
        if let Some(max_progress) = read_opt_int(&saved, KEY_MAX_PROGRESS)
            && max_progress < 0
        {
            write_int(
                &mut patch,
                KEY_MAX_PROGRESS,
                crate::explosive::BAR_MAX_INITIAL,
            );
        }
        if let Some(rate) = read_opt_int(&saved, KEY_RATE)
            && rate < 0
        {
            write_int(&mut patch, KEY_RATE, crate::explosive::RATE_INITIAL);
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

/// FE, a part-way bar or a non-default rate give the broken machine something to carry.
pub(crate) fn has_contents(saved: &Compound) -> bool {
    read_int(saved, KEY_ENERGY) > 0
        || read_opt_int(saved, KEY_PROGRESS).is_some_and(|progress| progress != 0)
        || read_opt_int(saved, KEY_RATE).is_some_and(|rate| rate != crate::explosive::RATE_INITIAL)
        || read_opt_int(saved, KEY_MAX_PROGRESS)
            .is_some_and(|max| max != crate::explosive::BAR_MAX_INITIAL)
}

/// The `minecraft:block_entity_data` payload a broken machine's item carries.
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

/// `/industrialforegoing info` for this machine: buffer, bar, rate, facing, slot, time.
pub(crate) fn readout(host: &mut dyn ServerHost, pos: [i32; 3]) -> String {
    let Some(entity) = crate::our_entity(host, pos, BLOCK) else {
        return format!("{pos:?} is not an explosive generator.");
    };
    let Some(data) = entity.data(&*host) else {
        return format!("{pos:?} is not a mod block entity.");
    };
    let energy = read_int(&data, KEY_ENERGY);
    let progress = read_opt_int(&data, KEY_PROGRESS).unwrap_or(0);
    let max_progress =
        read_opt_int(&data, KEY_MAX_PROGRESS).unwrap_or(crate::explosive::BAR_MAX_INITIAL);
    let rate = read_opt_int(&data, KEY_RATE).unwrap_or(crate::explosive::RATE_INITIAL);
    let level = entity.level(&*host);
    let facing = level
        .as_ref()
        .and_then(|level| level.block_property(host, pos, SUBFACING))
        .unwrap_or_else(|| "unknown".to_owned());
    let time = level
        .as_ref()
        .and_then(|level| level.game_time(host))
        .unwrap_or(0);
    let input_item = crate::fluidsievingnet::saved_slot(&data, 0);
    format!(
        "Explosive Generator at {pos:?}: {energy}/{CAPACITY_FE} FE, progress {progress}/{max_progress}, rate {rate} FE/t, facing {facing}, input {input_item}, t={time}"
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
        assert_eq!(declared.capacity, CAPACITY_FE);
        assert_eq!(declared.max_insert, 0, "BigEnergyHandler receives none");
        assert_eq!(declared.max_extract, EXTRACTING_FE);
        assert_eq!(declared.insert_faces, [false; 6]);
        assert_eq!(declared.extract_faces, [true; 6]);
    }

    #[test]
    fn the_one_fuel_slot_reaches_every_face() {
        let declared = container();
        assert_eq!(declared.slots, INPUT_SLOTS);
        assert_eq!(declared.inputs, vec![0]);
        for face in declared.faces {
            assert_eq!(face, vec![0]);
        }
    }

    #[test]
    fn a_broken_machine_with_power_carries_something() {
        let _ = Step::Idle;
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
    fn the_pinned_roll_is_spent_once_and_keyed_by_dimension() {
        pin_roll("minecraft:the_end", [701, 101, 0], true);
        assert_eq!(take_pinned("minecraft:the_end", [701, 101, 0]), Some(true));
        assert_eq!(take_pinned("minecraft:the_end", [701, 101, 0]), None);
        pin_roll("minecraft:the_end", [702, 101, 0], false);
        assert_eq!(
            take_pinned("minecraft:overworld", [702, 101, 0]),
            None,
            "the same position in another dimension is another pin"
        );
        assert_eq!(take_pinned("minecraft:the_end", [702, 101, 0]), Some(false));
    }

    #[test]
    fn the_blast_spares_blocks_and_hurts_entities_with_generic_damage() {
        let settings = explosion_settings();
        let calculator = settings.calculator.expect("the blast names its calculator");
        assert!(!calculator.explodes_blocks, "shouldBlockExplode is false");
        assert!(calculator.damages_entities);
        assert_eq!(settings.damage_type.as_deref(), Some("minecraft:generic"));
        assert_eq!(
            crate::explosive::EXPLOSION_RADIUS,
            3.0,
            "world.explode(…, 3, …)"
        );
    }
}
