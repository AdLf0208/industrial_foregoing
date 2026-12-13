//! The game side of the **Fluid Collector** (`FluidCollectorTile` at `ce2852db`).
//!
//! Upstream's `RangeManager.RangeType.BEHIND` at range 0 is the single cell opposite the machine's
//! six-way `facing`. On a finished bar, with 1,000 FE and a source fluid in that cell and room for
//! one bucket of it in the drain-only 16,000 mB output tank, the cell is cleared (a waterlogged
//! target is unwrapped, otherwise set to air), 1,000 mB are forced into the tank and the pure rule
//! spends exactly 1,000 FE and rests the bar for 100 ticks. A cell with no source fluid, a full or
//! different-fluid tank and an uncharged buffer collect nothing and spend nothing. The pure
//! arithmetic lives in [`crate::fluidcollector`]; `src/runtime.rs` is untouched.

use std::sync::OnceLock;

use mod_api::{
    self, BlockEntityPart, BlockEntityRef, BlockEntityTickEvent, BlockEntityTicksEvent, BlockPart,
    BlockState, BlockUpdateFlags, Compound, Host, InteractionResult, ItemKey, ItemPart, LevelHost,
    ModEnergyBuffer, ModFluidTanks, OnBlockPlacedByEvent, Registrar, ServerHost,
    StateForPlacementEvent, Tag, UseItemOnEvent,
};

use crate::fluidcollector::{
    Attempt, BUCKET_MB, CAPACITY_FE, FluidCollector, MAX_PROGRESS, POWER_PER_OPERATION,
    TANK_CAPACITY_MB,
};

/// `ModuleResourceProduction.FLUID_COLLECTOR`.
pub const BLOCK: &str = "industrialforegoing:fluid_collector";
/// The bare block entity type name; the mod's namespace qualifies it.
pub const ENTITY: &str = "fluid_collector";
/// The `minecraft:block_entity_data` id.
pub const ENTITY_ID: &str = "industrialforegoing:fluid_collector";
/// `IndustrialBlock.RotationType.SIX_WAY` property, carried by the jar's blockstate.
pub const FACING: &str = "facing";
/// Saved keys: the buffer and the falling bar. The tank lives under `fluids`.
const KEY_ENERGY: &str = "energy";
const KEY_PROGRESS: &str = "progress";
/// `BlockStateProperties.WATERLOGGED`, used by the artefact's first clearing branch.
const WATERLOGGED: &str = "waterlogged";
/// `Blocks.AIR.defaultBlockState()`, the artefact's other clearing branch.
const AIR: &str = "minecraft:air";
/// `level.setBlockAndUpdate`: neighbours and clients both see the write.
fn flags() -> BlockUpdateFlags {
    BlockUpdateFlags::NEIGHBORS | BlockUpdateFlags::CLIENTS
}

static KIND: OnceLock<mod_api::BlockEntityTypeKey> = OnceLock::new();
static ITEM: OnceLock<ItemKey> = OnceLock::new();

/// Declare the block entity type, its 10,000 FE buffer, its externally drain-only 16,000 mB tank,
/// the six-way placement Part, the tick and the item Part.
pub(crate) fn declare(r: &mut dyn Registrar) {
    let block = r.block_key(BLOCK);
    let item = r.item_key(BLOCK);
    let _ = ITEM.set(item);
    r.item_part(item, CollectorItem);
    let kind = r.block_entity_type(ENTITY).blocks(&[ENTITY]).build();
    let _ = KIND.set(kind);
    r.block_entity_part(&kind, CollectorPart)
        .expect("the fluid collector's Part attaches to the type this mod just declared");
    r.block_energy(
        &block,
        ModEnergyBuffer {
            capacity: CAPACITY_FE,
            max_insert: CAPACITY_FE,
            max_extract: CAPACITY_FE,
            insert_faces: [true; 6],
            extract_faces: [true; 6],
        },
    );
    r.block_fluids(&block, tanks());
}

/// `SidedFluidTankComponent("output", …, 16000, …)` with `Action.DRAIN`: every face may read and
/// drain it, no face may fill it — the machine fills the tank itself from the pointed source.
#[must_use]
pub fn tanks() -> ModFluidTanks {
    let output = vec![0usize];
    let mut tanks = ModFluidTanks::default();
    tanks.tanks = vec![TANK_CAPACITY_MB];
    tanks.faces = std::array::from_fn(|_| output.clone());
    tanks.outputs = output;
    tanks
}

/// The offset of the cell behind a six-way face (`Direction.getOpposite`).
#[must_use]
pub fn behind(facing: &str) -> Option<[i32; 3]> {
    match facing {
        "north" => Some([0, 0, 1]),
        "south" => Some([0, 0, -1]),
        "east" => Some([-1, 0, 0]),
        "west" => Some([1, 0, 0]),
        "up" => Some([0, -1, 0]),
        "down" => Some([0, 1, 0]),
        _ => None,
    }
}

/// `RangeType.BEHIND` at range 0: the one cell opposite the machine's `facing`.
#[must_use]
pub fn area(pos: [i32; 3], facing: &str) -> Option<[i32; 3]> {
    let [dx, dy, dz] = behind(facing)?;
    Some([pos[0] + dx, pos[1] + dy, pos[2] + dz])
}

/// The placement rotation and the augment seat, then the block entity's tick.
pub(crate) struct CollectorPart;

#[mod_api::horizon_part]
impl BlockPart for CollectorPart {
    fn state_for_placement(
        &self,
        level: &dyn LevelHost,
        event: &mut StateForPlacementEvent<'_>,
    ) -> Option<Option<BlockState>> {
        let faced = level.state_with_property(
            event.state,
            FACING,
            crate::facing_for_placement(event.context.yaw, event.context.pitch),
        )?;
        Some(Some(faced))
    }

    fn use_item_on(
        &self,
        host: &mut dyn ServerHost,
        event: &mut UseItemOnEvent<'_>,
    ) -> Option<InteractionResult> {
        crate::seat_from_click(host, event)
    }
}

#[mod_api::horizon_part]
impl BlockEntityPart for CollectorPart {
    fn block_entity_ticks(&self, _host: &dyn Host, event: &mut BlockEntityTicksEvent<'_>) {
        event.ticks = true;
    }

    /// One server tick: fall the bar; at zero, with power, a source at the pointed cell and room
    /// in the tank, clear the cell and let the pure rule spend the FE and fill the tank.
    fn block_entity_tick(&self, host: &mut dyn ServerHost, event: &mut BlockEntityTickEvent<'_>) {
        let pos = event.pos;
        let entity = &mut *event.entity;
        let mut collector = FluidCollector::from_saved(
            read_int(&entity.nbt, KEY_ENERGY),
            read_tank(&entity.nbt),
            read_progress(&entity.nbt),
        );
        let augments = crate::read_augments(&entity.nbt);
        let source = source_at(host, pos);
        let held = tank_fluid(&entity.nbt);
        let room = collector.collected_mb + BUCKET_MB <= TANK_CAPACITY_MB
            && (held == "empty" || Some(held.as_str()) == source.as_deref());
        let attempt = if collector.progress > augments.speed.max(1) {
            Attempt::NoFluid
        } else if collector.energy < POWER_PER_OPERATION {
            Attempt::NoEnergy
        } else if source.is_none() {
            Attempt::NoFluid
        } else if !room {
            Attempt::Full
        } else {
            Attempt::Collected
        };
        let step = collector.tick(augments, attempt);
        write_int(&mut entity.nbt, KEY_ENERGY, collector.energy);
        write_int(&mut entity.nbt, KEY_PROGRESS, collector.progress);
        if matches!(step, crate::fluidcollector::Step::Collected { .. })
            && let Some(fluid) = source
        {
            clear_cell(host, pos);
            write_tank(&mut entity.nbt, &fluid, collector.collected_mb);
        }
    }
}

/// `level.getFluidState(pointed)`: the fluid id only when the state is a **source** and not empty.
/// The collector never collects flowing fluid (the artefact's `isSource()` gate).
fn source_at(host: &mut dyn ServerHost, pos: [i32; 3]) -> Option<String> {
    let level = host.level(host.dimension())?;
    let facing = level.block_property(&*host, pos, FACING)?;
    let target = area(pos, &facing)?;
    if !level.is_loaded(&*host, target) {
        return None;
    }
    let state = level.fluid_state(&*host, target)?;
    if state.is_empty() || !state.is_source() {
        return None;
    }
    Some(state.fluid.id(&*host))
}

/// `level.setBlockAndUpdate(pointed, …)`: unwrap a waterlogged target, otherwise set air. Returns
/// whether the game accepted the write; the pure rule spends FE only when it did.
fn clear_cell(host: &mut dyn ServerHost, pos: [i32; 3]) -> bool {
    let Some(level) = host.level(host.dimension()) else {
        return false;
    };
    let Some(facing) = level.block_property(&*host, pos, FACING) else {
        return false;
    };
    let Some(target) = area(pos, &facing) else {
        return false;
    };
    if level.block_property(&*host, target, WATERLOGGED).is_some() {
        return host.set_block_property(target, WATERLOGGED, "false");
    }
    let Some(air) = host.block_state_id(AIR) else {
        return false;
    };
    level.set_block(host, target, air, flags()).unwrap_or(false)
}

/// The machine's item: a broken one carries its buffer, tank and bar back.
pub(crate) struct CollectorItem;

#[mod_api::horizon_part]
impl ItemPart for CollectorItem {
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
        if let Some(progress) = read_progress(&saved)
            && !(0..=MAX_PROGRESS).contains(&progress)
        {
            write_int(&mut patch, KEY_PROGRESS, progress.clamp(0, MAX_PROGRESS));
        }
        let mb = read_tank(&saved);
        if !(0..=TANK_CAPACITY_MB).contains(&mb) {
            write_tank(
                &mut patch,
                &tank_fluid(&saved),
                mb.clamp(0, TANK_CAPACITY_MB),
            );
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

/// A bar the save never wrote starts full (`ProgressBarComponent(100, 100)`).
fn read_progress(nbt: &Compound) -> Option<i32> {
    match nbt.get(&KEY_PROGRESS.into()) {
        Some(Tag::Int(value)) => Some(*value),
        _ => None,
    }
}

/// One tank of the entity's `fluids` list (the pin's shape: one `{Fluid, Amount}` per tank).
fn read_tank(nbt: &Compound) -> i32 {
    let Some(Tag::List(entries)) = nbt.get(&"fluids".into()) else {
        return 0;
    };
    let Some(Tag::Compound(entry)) = entries.first() else {
        return 0;
    };
    match entry.get(&"Amount".into()) {
        Some(Tag::Int(amount)) => *amount,
        _ => 0,
    }
}

/// The tank's fluid id, for the writer and the readout.
fn tank_fluid(nbt: &Compound) -> String {
    let Some(Tag::List(entries)) = nbt.get(&"fluids".into()) else {
        return "empty".to_owned();
    };
    let Some(Tag::Compound(entry)) = entries.first() else {
        return "empty".to_owned();
    };
    match entry.get(&"Fluid".into()) {
        Some(Tag::String(fluid)) => fluid.to_string_lossy(),
        _ => "empty".to_owned(),
    }
}

/// Write the tank back in the same shape, keeping its fluid while any mB remain.
fn write_tank(nbt: &mut Compound, fluid: &str, mb: i32) {
    let mut entry = Compound::new();
    entry.insert(
        "Fluid".into(),
        Tag::String(if mb > 0 { fluid } else { "minecraft:empty" }.into()),
    );
    entry.insert("Amount".into(), Tag::Int(mb.clamp(0, TANK_CAPACITY_MB)));
    nbt.insert("fluids".into(), Tag::List(vec![Tag::Compound(entry)]));
}

/// FE, fluid or a part-way bar give the broken machine something to carry.
pub(crate) fn has_contents(saved: &Compound) -> bool {
    read_int(saved, KEY_ENERGY) > 0
        || read_tank(saved) > 0
        || read_progress(saved).is_some_and(|progress| progress != MAX_PROGRESS)
        || crate::has_seated_augment(saved)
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

/// Which of this module's block entity types this is, for the augment seat.
pub(crate) fn kind_of(entity: BlockEntityRef, host: &dyn Host) -> bool {
    entity
        .kind(host)
        .is_some_and(|kind| KIND.get() == Some(&kind))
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

/// `/industrialforegoing info` for this machine: the buffer, tank, bar, pointed cell, facing and
/// game time — all read from the game, not from `runtime.rs`.
pub(crate) fn readout(host: &mut dyn ServerHost, pos: [i32; 3]) -> String {
    let Some(entity) = crate::our_entity(host, pos, BLOCK) else {
        return format!("{pos:?} is not a fluid collector.");
    };
    let Some(data) = entity.data(&*host) else {
        return format!("{pos:?} is not a mod block entity.");
    };
    let energy = read_int(&data, KEY_ENERGY);
    let mb = read_tank(&data);
    let fluid = tank_fluid(&data);
    let progress = read_progress(&data).unwrap_or(MAX_PROGRESS);
    let augments = crate::read_augments(&data);
    let level = entity.level(&*host);
    let facing = level
        .as_ref()
        .and_then(|level| level.block_property(host, pos, FACING))
        .unwrap_or_else(|| "unknown".to_owned());
    let time = level
        .as_ref()
        .and_then(|level| level.game_time(host))
        .unwrap_or(0);
    let pointed = level
        .as_ref()
        .and_then(|_| area(pos, &facing))
        .map_or_else(|| "none".to_owned(), |p| format!("{p:?}"));
    format!(
        "Fluid Collector at {pos:?}: {energy}/{CAPACITY_FE} FE, {fluid} {mb}/{TANK_CAPACITY_MB} mB, progress {progress}/{}, pointing {pointed}, facing {facing}, augments speed {} efficiency {:.2}, t={time}",
        FluidCollector::bar_length(augments),
        augments.speed,
        augments.efficiency,
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_six_way_facing_points_opposite_itself() {
        assert_eq!(behind("north"), Some([0, 0, 1]));
        assert_eq!(behind("south"), Some([0, 0, -1]));
        assert_eq!(behind("east"), Some([-1, 0, 0]));
        assert_eq!(behind("west"), Some([1, 0, 0]));
        assert_eq!(behind("up"), Some([0, -1, 0]));
        assert_eq!(behind("down"), Some([0, 1, 0]));
        assert_eq!(behind("other"), None);
    }

    #[test]
    fn the_working_area_is_the_single_cell_behind_the_machine() {
        assert_eq!(area([10, 20, 30], "west"), Some([11, 20, 30]));
        assert_eq!(area([10, 20, 30], "up"), Some([10, 19, 30]));
    }

    #[test]
    fn the_tank_is_drain_only_and_sixteen_thousand_millibuckets() {
        let tanks = tanks();
        assert_eq!(tanks.tanks, vec![16_000]);
        assert_eq!(tanks.outputs, vec![0]);
        assert!(tanks.inputs.is_empty(), "the machine fills its own tank");
        assert!(tanks.faces.iter().all(|face| face == &vec![0]));
    }

    #[test]
    fn a_saved_machine_clamps_its_numbers_and_a_fresh_bar_is_full() {
        let mut nbt = Compound::new();
        assert_eq!(read_int(&nbt, KEY_ENERGY), 0);
        assert_eq!(read_tank(&nbt), 0);
        assert_eq!(read_progress(&nbt), None);
        write_int(&mut nbt, KEY_ENERGY, 9_000);
        write_tank(&mut nbt, "minecraft:water", 2_000);
        write_int(&mut nbt, KEY_PROGRESS, 12);
        assert_eq!(read_int(&nbt, KEY_ENERGY), 9_000);
        assert_eq!(read_tank(&nbt), 2_000);
        assert_eq!(tank_fluid(&nbt), "minecraft:water");
        assert_eq!(read_progress(&nbt), Some(12));
        assert!(has_contents(&nbt));
    }

    #[test]
    fn an_empty_machine_has_nothing_to_carry() {
        assert!(!has_contents(&Compound::new()));
    }

    #[test]
    fn a_broken_machine_carries_its_numbers_but_nothing_else() {
        let mut nbt = Compound::new();
        write_int(&mut nbt, KEY_ENERGY, 4_000);
        write_tank(&mut nbt, "minecraft:water", 1_500);
        write_int(&mut nbt, KEY_PROGRESS, 8);
        let patch = carried_patch(&nbt);
        let Some(Tag::Compound(payload)) = patch.get(&"minecraft:block_entity_data".into()) else {
            panic!("no block entity data in the patch");
        };
        assert_eq!(
            payload.get(&"id".into()),
            Some(&Tag::String(ENTITY_ID.into()))
        );
        assert_eq!(read_int(payload, KEY_ENERGY), 4_000);
        assert_eq!(read_tank(payload), 1_500);
    }
}
