//! The game side of the **Biofuel Generator** (`BiofuelGeneratorTile` at `ce2852db`).
//!
//! Upstream the tile is Titanium's `GeneratorTile` (as the mycelial generators):
//! a 1,000,000 FE buffer it fills (receive 0, extract up to 500 a tick into
//! neighbours), one 4,000 mB fuel tank the machine drains, and a bar that counts
//! down. Its `consumeFuel` takes 1 mB and returns 4, so one mB burns four ticks
//! at 160 FE/t; `canStart` needs biofuel and buffer room. The pure arithmetic
//! lives in [`crate::biofuel`]; `src/runtime.rs` is untouched.

use std::sync::OnceLock;

use mod_api::{
    self, BlockEntityPart, BlockEntityTickEvent, BlockEntityTicksEvent, BlockPart, Compound, Host,
    ItemKey, ItemPart, ModEnergyBuffer, ModFluidTanks, OnBlockPlacedByEvent, Registrar, ServerHost,
    StateForPlacementEvent, Tag,
};

use crate::biofuel::{
    BIOFUEL_FLUID, CAPACITY_FE, EXTRACTING_FE, MAX_PROGRESS, Machine, POWER_PER_TICK,
    TANK_CAPACITY_MB,
};

/// `ModuleGenerator.BIOFUEL_GENERATOR`.
pub const BLOCK: &str = "industrialforegoing:biofuel_generator";
/// The bare block entity type name; the mod's namespace qualifies it.
pub const ENTITY: &str = "biofuel_generator";
/// The `minecraft:block_entity_data` id.
pub const ENTITY_ID: &str = "industrialforegoing:biofuel_generator";
/// `IndustrialBlock.RotationType.FOUR_WAY` property, carried by the jar's blockstate.
pub const SUBFACING: &str = "subfacing";
/// Saved keys: the buffer, the counting-down bar and its length. The tank lives under `fluids`.
const KEY_ENERGY: &str = "energy";
const KEY_PROGRESS: &str = "progress";
const KEY_MAX_PROGRESS: &str = "max_progress";
/// `minecraft:empty`, a tank's id when the last mB were drained.
const EMPTY: &str = "minecraft:empty";

static KIND: OnceLock<mod_api::BlockEntityTypeKey> = OnceLock::new();
static ITEM: OnceLock<ItemKey> = OnceLock::new();

/// Declare the block entity type, its extract-only 1,000,000 FE buffer, its fill-only 4,000 mB
/// biofuel tank, the four-way placement Part and the tick. The biofuel fluid key is already
/// declared by the BioReactor.
pub(crate) fn declare(r: &mut dyn Registrar) {
    let block = r.block_key(BLOCK);
    let item = r.item_key(BLOCK);
    let _ = ITEM.set(item);
    r.item_part(item, BiofuelItem);
    let kind = r.block_entity_type(ENTITY).blocks(&[ENTITY]).build();
    let _ = KIND.set(kind);
    r.block_entity_part(&kind, BiofuelPart)
        .expect("the biofuel generator's Part attaches to the type this mod just declared");
    r.block_energy(&block, buffer());
    r.block_fluids(&block, tanks());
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

/// `SidedFluidTankComponent("biofuel", 4000, …)` with `Action.FILL`: every face may fill the tank,
/// none drains it — the machine drains it itself.
#[must_use]
pub fn tanks() -> ModFluidTanks {
    let all = vec![0usize];
    let mut declared = ModFluidTanks::default();
    declared.tanks = vec![TANK_CAPACITY_MB];
    declared.faces = std::array::from_fn(|_| all.clone());
    declared.inputs = all;
    declared
}

/// The four-way placement face from a placer's yaw, as Titanium's `RotationType.FOUR_WAY` sets
/// `subfacing`. This machine has no working cell: it acts on its own tank and buffer.
#[must_use]
pub fn subfacing_for_yaw(yaw: f32) -> &'static str {
    crate::facing_for_yaw(yaw)
}

/// The placement rotation, then the block entity's tick.
pub(crate) struct BiofuelPart;

#[mod_api::horizon_part]
impl BlockPart for BiofuelPart {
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
impl BlockEntityPart for BiofuelPart {
    fn block_entity_ticks(&self, _host: &dyn Host, event: &mut BlockEntityTicksEvent<'_>) {
        event.ticks = true;
    }

    /// One server tick: read the tank, buffer and bar, run the pure burn, and write the state back.
    fn block_entity_tick(&self, host: &mut dyn ServerHost, event: &mut BlockEntityTickEvent<'_>) {
        // Titanium's `GeneratorTile.serverTick` push: the six neighbours are served after
        // this level's tick, when the generator is back in the world (see `queue_energy_push`).
        crate::queue_energy_push(host.dimension(), event.pos, EXTRACTING_FE);
        let entity = &mut *event.entity;
        let mut machine = Machine::from_saved(
            read_int(&entity.nbt, KEY_ENERGY),
            read_tank(&entity.nbt),
            read_opt_int(&entity.nbt, KEY_PROGRESS),
            read_opt_int(&entity.nbt, KEY_MAX_PROGRESS),
        );
        let _ = machine.tick();
        write_int(&mut entity.nbt, KEY_ENERGY, machine.energy);
        write_int(&mut entity.nbt, KEY_PROGRESS, machine.progress);
        write_int(&mut entity.nbt, KEY_MAX_PROGRESS, machine.max_progress);
        write_tank(&mut entity.nbt, machine.biofuel_mb);
    }
}

/// The machine's item: a broken one carries its buffer, tank and bar back.
pub(crate) struct BiofuelItem;

#[mod_api::horizon_part]
impl ItemPart for BiofuelItem {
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
            write_int(&mut patch, KEY_MAX_PROGRESS, MAX_PROGRESS);
        }
        let biofuel = read_tank(&saved);
        if !(0..=TANK_CAPACITY_MB).contains(&biofuel) {
            write_tank(&mut patch, biofuel.clamp(0, TANK_CAPACITY_MB));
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

/// The tank of the entity's `fluids` list, resolved by its declared id (the pin's shape: one
/// `{Fluid, Amount}` per tank). An undeclared id — including `minecraft:empty` — reads 0.
#[must_use]
pub fn read_tank(nbt: &Compound) -> i32 {
    let Some(Tag::List(entries)) = nbt.get(&"fluids".into()) else {
        return 0;
    };
    for entry in entries {
        let Tag::Compound(tank) = entry else {
            continue;
        };
        let Some(Tag::String(fluid)) = tank.get(&"Fluid".into()) else {
            continue;
        };
        if fluid.to_string_lossy() != BIOFUEL_FLUID {
            continue;
        }
        if let Some(Tag::Int(amount)) = tank.get(&"Amount".into()) {
            return *amount;
        }
    }
    0
}

/// Write the tank back in the pin's `{Fluid, Amount}` shape.
pub fn write_tank(nbt: &mut Compound, mb: i32) {
    let mut entry = Compound::new();
    entry.insert(
        "Fluid".into(),
        Tag::String(if mb > 0 { BIOFUEL_FLUID } else { EMPTY }.into()),
    );
    entry.insert("Amount".into(), Tag::Int(mb));
    nbt.insert("fluids".into(), Tag::List(vec![Tag::Compound(entry)]));
}

/// FE, biofuel, a part-way bar or a non-default bar length give the broken machine something
/// to carry.
pub(crate) fn has_contents(saved: &Compound) -> bool {
    read_int(saved, KEY_ENERGY) > 0
        || read_tank(saved) > 0
        || read_opt_int(saved, KEY_PROGRESS).is_some_and(|progress| progress != 0)
        || read_opt_int(saved, KEY_MAX_PROGRESS).is_some_and(|max| max != MAX_PROGRESS)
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

/// `/industrialforegoing biofuel <pos> <amount>`: seed the tank through the same
/// `/data merge block` path the other machines use.
pub(crate) fn set_tank(host: &mut dyn ServerHost, pos: [i32; 3], amount: i32) {
    let Some(entity) = crate::our_entity(host, pos, BLOCK) else {
        crate::say(host, &format!("{pos:?} is not a biofuel generator."));
        return;
    };
    let amount = amount.clamp(0, TANK_CAPACITY_MB);
    let mut patch = Compound::new();
    write_tank(&mut patch, amount);
    let changed = entity.merge_data(host, patch).unwrap_or(false);
    crate::say(
        host,
        &if changed {
            format!("Biofuel Generator at {pos:?}: {BIOFUEL_FLUID} {amount}/{TANK_CAPACITY_MB} mB.")
        } else {
            format!("{pos:?} is not a biofuel generator.")
        },
    );
}

/// `/industrialforegoing info` for this machine: buffer, tank, bar, rate, facing and time.
pub(crate) fn readout(host: &mut dyn ServerHost, pos: [i32; 3]) -> String {
    let Some(entity) = crate::our_entity(host, pos, BLOCK) else {
        return format!("{pos:?} is not a biofuel generator.");
    };
    let Some(data) = entity.data(&*host) else {
        return format!("{pos:?} is not a mod block entity.");
    };
    let energy = read_int(&data, KEY_ENERGY);
    let biofuel_mb = read_tank(&data);
    let progress = read_opt_int(&data, KEY_PROGRESS).unwrap_or(0);
    let max_progress = read_opt_int(&data, KEY_MAX_PROGRESS).unwrap_or(MAX_PROGRESS);
    let level = entity.level(&*host);
    let facing = level
        .as_ref()
        .and_then(|level| level.block_property(host, pos, SUBFACING))
        .unwrap_or_else(|| "unknown".to_owned());
    let time = level
        .as_ref()
        .and_then(|level| level.game_time(host))
        .unwrap_or(0);
    format!(
        "Biofuel Generator at {pos:?}: {energy}/{CAPACITY_FE} FE, {BIOFUEL_FLUID} {biofuel_mb}/{TANK_CAPACITY_MB} mB, progress {progress}/{max_progress}, rate {POWER_PER_TICK} FE/t, facing {facing}, t={time}"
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
    fn the_biofuel_tank_fills_and_never_drains() {
        let declared = tanks();
        assert_eq!(declared.tanks, vec![TANK_CAPACITY_MB]);
        assert_eq!(declared.inputs, vec![0]);
        assert!(declared.outputs.is_empty());
        for face in declared.faces {
            assert_eq!(face, vec![0]);
        }
    }

    #[test]
    fn the_biofuel_tank_round_trips_through_the_saved_compound() {
        let mut nbt = Compound::new();
        assert_eq!(read_tank(&nbt), 0);
        write_tank(&mut nbt, 750);
        assert_eq!(read_tank(&nbt), 750);
        write_tank(&mut nbt, 0);
        assert_eq!(read_tank(&nbt), 0);
    }

    #[test]
    fn an_undeclared_fluid_does_not_count_as_the_biofuel_tank() {
        let mut entry = Compound::new();
        entry.insert("Fluid".into(), Tag::String("minecraft:lava".into()));
        entry.insert("Amount".into(), Tag::Int(500));
        let mut nbt = Compound::new();
        nbt.insert("fluids".into(), Tag::List(vec![Tag::Compound(entry)]));
        assert_eq!(read_tank(&nbt), 0);
    }

    #[test]
    fn a_broken_machine_with_fuel_or_power_carries_something() {
        let mut saved = Compound::new();
        assert!(!has_contents(&saved));
        write_tank(&mut saved, 100);
        assert!(has_contents(&saved));
        let payload = carried_patch(&saved);
        let Some(Tag::Compound(data)) = payload.get(&"minecraft:block_entity_data".into()) else {
            panic!("the carried payload has no block_entity_data");
        };
        assert_eq!(data.get(&"id".into()), Some(&Tag::String(ENTITY_ID.into())));
    }
}
