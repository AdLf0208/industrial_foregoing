//! The game side of the **Fermentation Station** (`FermentationStationTile` at `ce2852db`).
//!
//! Upstream's fill-only 4,000 mB `raw_ore_meat` tank, drain-only 32,000 mB `fermented_ore_meat`
//! tank and 2,000 mB catalyst tank are this module's three-tank capability; its 10,000 FE buffer,
//! rising bar and four-way placement Part are declared here. The pure arithmetic lives in
//! [`crate::fermentation`]; `src/runtime.rs` is untouched.

use std::sync::OnceLock;

use mod_api::{
    self, BlockEntityPart, BlockEntityTickEvent, BlockEntityTicksEvent, BlockPart, Compound, Host,
    ItemKey, ItemPart, ModEnergyBuffer, ModFluidTanks, OnBlockPlacedByEvent, Registrar, ServerHost,
    StateForPlacementEvent, Tag, UseItemOnEvent,
};

use crate::fermentation::{
    CAPACITY_FE, CATALYST_CAPACITY_MB, CATALYST_FLUIDS, INPUT_CAPACITY_MB, INPUT_FLUID, Machine,
    OUTPUT_CAPACITY_MB, OUTPUT_FLUID, POWER_PER_TICK, Production, Seal,
};

/// `ModuleResourceProduction.FERMENTATION_STATION`.
pub const BLOCK: &str = "industrialforegoing:fermentation_station";
/// The bare block entity type name; the mod's namespace qualifies it.
pub const ENTITY: &str = "fermentation_station";
/// The `minecraft:block_entity_data` id.
pub const ENTITY_ID: &str = "industrialforegoing:fermentation_station";
/// `IndustrialBlock.RotationType.FOUR_WAY` property, carried by the jar's blockstate.
pub const SUBFACING: &str = "subfacing";
/// Saved keys: the buffer, the rising bar, the production index and the seal index.
const KEY_ENERGY: &str = "energy";
const KEY_PROGRESS: &str = "progress";
const KEY_PRODUCTION: &str = "production";
const KEY_SEAL: &str = "seal";
/// `minecraft:empty`, a tank's id when the last mB were drained.
const EMPTY: &str = "minecraft:empty";

static KIND: OnceLock<mod_api::BlockEntityTypeKey> = OnceLock::new();
static ITEM: OnceLock<ItemKey> = OnceLock::new();

/// Declare the block entity type, its 10,000 FE buffer, its three tanks, the four-way placement
/// Part and the tick. All three fluid ids are already declared keys (`raw_ore_meat` by slice 24,
/// `fermented_ore_meat` by slice 23, the two catalyst fluids by slice 5), so nothing new is declared.
pub(crate) fn declare(r: &mut dyn Registrar) {
    let block = r.block_key(BLOCK);
    let item = r.item_key(BLOCK);
    let _ = ITEM.set(item);
    r.item_part(item, FermentationItem);
    let kind = r.block_entity_type(ENTITY).blocks(&[ENTITY]).build();
    let _ = KIND.set(kind);
    r.block_entity_part(&kind, FermentationPart)
        .expect("the fermentation station's Part attaches to the type this mod just declared");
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

/// The three tanks: input 4,000 mB FILL, output 32,000 mB DRAIN, catalyst 2,000 mB FILL.
#[must_use]
pub fn tanks() -> ModFluidTanks {
    let all = vec![0usize, 1, 2];
    let mut declared = ModFluidTanks::default();
    declared.tanks = vec![INPUT_CAPACITY_MB, OUTPUT_CAPACITY_MB, CATALYST_CAPACITY_MB];
    declared.faces = std::array::from_fn(|_| all.clone());
    declared.inputs = vec![0, 2];
    declared.outputs = vec![1];
    declared
}

/// The four-way placement face from a placer's yaw, as Titanium's `RotationType.FOUR_WAY` sets
/// `subfacing`. This machine has no working cell: it acts on its own tanks.
#[must_use]
pub fn subfacing_for_yaw(yaw: f32) -> &'static str {
    crate::facing_for_yaw(yaw)
}

/// The placement rotation and the augment seat, then the block entity's tick.
pub(crate) struct FermentationPart;

#[mod_api::horizon_part]
impl BlockPart for FermentationPart {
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

    fn use_item_on(
        &self,
        host: &mut dyn ServerHost,
        event: &mut UseItemOnEvent<'_>,
    ) -> Option<mod_api::InteractionResult> {
        crate::seat_from_click(host, event)
    }
}

#[mod_api::horizon_part]
impl BlockEntityPart for FermentationPart {
    fn block_entity_ticks(&self, _host: &dyn Host, event: &mut BlockEntityTicksEvent<'_>) {
        event.ticks = true;
    }

    /// One server tick: decide upstream's `canIncrease()` from the three tanks, the buffer and the
    /// mode, run the pure rising bar, and apply `onFinish` when it completes.
    fn block_entity_tick(&self, _host: &mut dyn ServerHost, event: &mut BlockEntityTickEvent<'_>) {
        let entity = &mut *event.entity;
        let [input_mb, output_mb, catalyst_mb] = read_tanks(&entity.nbt);
        let production = Production::from_index(read_int(&entity.nbt, KEY_PRODUCTION));
        let seal = Seal::from_index(read_int(&entity.nbt, KEY_SEAL));
        let mut machine = Machine::from_saved(
            read_int(&entity.nbt, KEY_ENERGY),
            input_mb,
            output_mb,
            catalyst_mb,
            read_progress(&entity.nbt),
            production.index(),
            seal.index(),
        );
        // Upstream's validator checks the catalyst tank holds exactly the production type's fluid;
        // the pin cannot filter a tank by fluid, so the glue checks the id the tank reports.
        let catalyst_ok = match production.needed_fluid() {
            None => true,
            Some(wanted) => catalyst_fluid(&entity.nbt).as_deref() == Some(wanted),
        };
        let can_work = Machine::can_increase(input_mb, output_mb, catalyst_mb, production, seal)
            && catalyst_ok
            && machine.energy >= POWER_PER_TICK;
        let catalyst_id =
            catalyst_fluid(&entity.nbt).unwrap_or_else(|| CATALYST_FLUIDS[0].to_owned());
        let _ = machine.tick(crate::read_augments(&entity.nbt), can_work);
        write_int(&mut entity.nbt, KEY_ENERGY, machine.energy);
        write_int(&mut entity.nbt, KEY_PROGRESS, machine.progress);
        write_int(&mut entity.nbt, KEY_PRODUCTION, machine.production.index());
        write_int(&mut entity.nbt, KEY_SEAL, machine.seal.index());
        write_tanks(
            &mut entity.nbt,
            [machine.input_mb, machine.output_mb, machine.catalyst_mb],
            &catalyst_id,
        );
    }
}

/// The machine's item: a broken one carries its buffer, tanks, bar and mode back.
pub(crate) struct FermentationItem;

#[mod_api::horizon_part]
impl ItemPart for FermentationItem {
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
            && progress != 0
        {
            write_int(&mut patch, KEY_PROGRESS, progress.max(0));
        }
        if !(0..=3).contains(&read_int(&saved, KEY_PRODUCTION)) {
            write_int(&mut patch, KEY_PRODUCTION, 0);
        }
        if !(0..=2).contains(&read_int(&saved, KEY_SEAL)) {
            write_int(&mut patch, KEY_SEAL, 0);
        }
        let [input, output, catalyst] = read_tanks(&saved);
        let catalyst_id = catalyst_fluid(&saved).unwrap_or_else(|| CATALYST_FLUIDS[0].to_owned());
        if !(0..=INPUT_CAPACITY_MB).contains(&input)
            || !(0..=OUTPUT_CAPACITY_MB).contains(&output)
            || !(0..=CATALYST_CAPACITY_MB).contains(&catalyst)
        {
            write_tanks(
                &mut patch,
                [
                    input.clamp(0, INPUT_CAPACITY_MB),
                    output.clamp(0, OUTPUT_CAPACITY_MB),
                    catalyst.clamp(0, CATALYST_CAPACITY_MB),
                ],
                &catalyst_id,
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

/// A bar the save never wrote starts at 0 (`ProgressBarComponent(0, maxProgress)`).
fn read_progress(nbt: &Compound) -> Option<i32> {
    match nbt.get(&KEY_PROGRESS.into()) {
        Some(Tag::Int(value)) => Some(*value),
        _ => None,
    }
}

/// The three tanks of the entity's `fluids` list, resolved by their declared ids (the pin's shape:
/// one `{Fluid, Amount}` per tank). An undeclared id — including `minecraft:empty` — reads 0.
#[must_use]
pub fn read_tanks(nbt: &Compound) -> [i32; 3] {
    let mut out = [0; 3];
    let Some(Tag::List(entries)) = nbt.get(&"fluids".into()) else {
        return out;
    };
    for entry in entries {
        let Tag::Compound(tank) = entry else {
            continue;
        };
        let Some(Tag::String(fluid)) = tank.get(&"Fluid".into()) else {
            continue;
        };
        let name = fluid.to_string_lossy();
        let index = if name.as_str() == INPUT_FLUID {
            0
        } else if name.as_str() == OUTPUT_FLUID {
            1
        } else if CATALYST_FLUIDS.contains(&name.as_str()) {
            2
        } else {
            continue;
        };
        if let Some(Tag::Int(amount)) = tank.get(&"Amount".into()) {
            out[index] = *amount;
        }
    }
    out
}

/// The fluid id in the catalyst tank, when one is held.
#[must_use]
pub fn catalyst_fluid(nbt: &Compound) -> Option<String> {
    let Some(Tag::List(entries)) = nbt.get(&"fluids".into()) else {
        return None;
    };
    for entry in entries {
        let Tag::Compound(tank) = entry else {
            continue;
        };
        let Some(Tag::String(fluid)) = tank.get(&"Fluid".into()) else {
            continue;
        };
        let name = fluid.to_string_lossy();
        if !CATALYST_FLUIDS.contains(&name.as_str()) {
            continue;
        }
        let amount = match tank.get(&"Amount".into()) {
            Some(Tag::Int(value)) => *value,
            _ => 0,
        };
        if amount > 0 {
            return Some(name);
        }
    }
    None
}

/// Write the three tanks back in the pin's `{Fluid, Amount}` shape, keeping the catalyst's id.
pub fn write_tanks(nbt: &mut Compound, amounts: [i32; 3], catalyst: &str) {
    let entries = amounts
        .iter()
        .enumerate()
        .map(|(index, mb)| {
            let fluid = match index {
                0 => INPUT_FLUID,
                1 => OUTPUT_FLUID,
                _ => catalyst,
            };
            let mut entry = Compound::new();
            entry.insert(
                "Fluid".into(),
                Tag::String(if *mb > 0 { fluid } else { EMPTY }.into()),
            );
            entry.insert("Amount".into(), Tag::Int(*mb));
            Tag::Compound(entry)
        })
        .collect();
    nbt.insert("fluids".into(), Tag::List(entries));
}

/// FE, fluid or a part-way bar give the broken machine something to carry.
pub(crate) fn has_contents(saved: &Compound) -> bool {
    let [input, output, catalyst] = read_tanks(saved);
    read_int(saved, KEY_ENERGY) > 0
        || input > 0
        || output > 0
        || catalyst > 0
        || read_progress(saved).is_some_and(|progress| progress != 0)
        || read_int(saved, KEY_PRODUCTION) != 0
        || read_int(saved, KEY_SEAL) != 0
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

/// `/industrialforegoing fluid <pos> <fluid> <amount>`: seed the input or catalyst tank through the
/// same `/data merge block` path the other machines use (a mod fluid has no capability insert).
pub(crate) fn set_fluid(host: &mut dyn ServerHost, pos: [i32; 3], fluid: &str, amount: i32) {
    let Some(entity) = crate::our_entity(host, pos, BLOCK) else {
        crate::say(host, &format!("{pos:?} is not a fermentation station."));
        return;
    };
    let (index, cap) = if fluid == INPUT_FLUID {
        (0, INPUT_CAPACITY_MB)
    } else if CATALYST_FLUIDS.contains(&fluid) {
        (2, CATALYST_CAPACITY_MB)
    } else {
        crate::say(
            host,
            "a fermentation station only accepts industrialforegoing:raw_ore_meat, :pink_slime or :ether_gas.",
        );
        return;
    };
    let saved = entity.data(host).unwrap_or_default();
    let mut amounts = read_tanks(&saved);
    amounts[index] = amount.clamp(0, cap);
    let catalyst = catalyst_fluid(&saved).unwrap_or_else(|| CATALYST_FLUIDS[0].to_owned());
    let mut patch = Compound::new();
    write_tanks(
        &mut patch,
        amounts,
        if index == 2 { fluid } else { &catalyst },
    );
    let changed = entity.merge_data(host, patch).unwrap_or(false);
    crate::say(
        host,
        &if changed {
            format!(
                "Fermentation Station at {pos:?}: {fluid} {}/{} mB.",
                amounts[index], cap
            )
        } else {
            format!("{pos:?} is not a fermentation station.")
        },
    );
}

/// `/industrialforegoing info` for this machine: buffer, three tanks, bar, facing, mode, time.
pub(crate) fn readout(host: &mut dyn ServerHost, pos: [i32; 3]) -> String {
    let Some(entity) = crate::our_entity(host, pos, BLOCK) else {
        return format!("{pos:?} is not a fermentation station.");
    };
    let Some(data) = entity.data(&*host) else {
        return format!("{pos:?} is not a mod block entity.");
    };
    let energy = read_int(&data, KEY_ENERGY);
    let [input, output, catalyst] = read_tanks(&data);
    let catalyst_id = catalyst_fluid(&data).unwrap_or_else(|| "none".to_owned());
    let progress = read_progress(&data).unwrap_or(0);
    let production = Production::from_index(read_int(&data, KEY_PRODUCTION));
    let seal = Seal::from_index(read_int(&data, KEY_SEAL));
    let augments = crate::read_augments(&data);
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
        "Fermentation Station at {pos:?}: {energy}/{CAPACITY_FE} FE, {INPUT_FLUID} {input}/{INPUT_CAPACITY_MB} mB, {OUTPUT_FLUID} {output}/{OUTPUT_CAPACITY_MB} mB, catalyst {catalyst_id} {catalyst}/{CATALYST_CAPACITY_MB} mB, progress {progress}/{}, production {} x{} ({}t), seal {}, facing {facing}, augments speed {} efficiency {:.2}, t={time}",
        Machine::bar_length(augments, production),
        production.index(),
        production.amount(),
        production.ticks(),
        seal.index(),
        augments.speed,
        augments.efficiency,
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
    fn the_three_tanks_have_the_artefact_capacities_and_faces() {
        let declared = tanks();
        assert_eq!(
            declared.tanks,
            vec![INPUT_CAPACITY_MB, OUTPUT_CAPACITY_MB, CATALYST_CAPACITY_MB]
        );
        assert_eq!(declared.inputs, vec![0, 2]);
        assert_eq!(declared.outputs, vec![1]);
        for face in declared.faces {
            assert_eq!(face, vec![0, 1, 2]);
        }
    }

    #[test]
    fn the_three_tanks_round_trip_through_the_saved_compound() {
        let mut nbt = Compound::new();
        assert_eq!(read_tanks(&nbt), [0, 0, 0]);
        assert_eq!(catalyst_fluid(&nbt), None);
        write_tanks(&mut nbt, [4_000, 8_000, 80], CATALYST_FLUIDS[0]);
        assert_eq!(read_tanks(&nbt), [4_000, 8_000, 80]);
        assert_eq!(catalyst_fluid(&nbt), Some(CATALYST_FLUIDS[0].to_owned()));
        write_tanks(&mut nbt, [0, 0, 0], CATALYST_FLUIDS[1]);
        assert_eq!(read_tanks(&nbt), [0, 0, 0]);
    }

    #[test]
    fn an_undeclared_fluid_does_not_count_as_any_tank() {
        let mut entry = Compound::new();
        entry.insert("Fluid".into(), Tag::String("minecraft:lava".into()));
        entry.insert("Amount".into(), Tag::Int(500));
        let mut nbt = Compound::new();
        nbt.insert("fluids".into(), Tag::List(vec![Tag::Compound(entry)]));
        assert_eq!(read_tanks(&nbt), [0, 0, 0]);
        assert_eq!(catalyst_fluid(&nbt), None);
    }

    #[test]
    fn a_broken_machine_with_fluid_or_power_carries_something() {
        let mut saved = Compound::new();
        assert!(!has_contents(&saved));
        write_tanks(&mut saved, [100, 0, 0], CATALYST_FLUIDS[0]);
        assert!(has_contents(&saved));
        let payload = carried_patch(&saved);
        let Some(Tag::Compound(data)) = payload.get(&"minecraft:block_entity_data".into()) else {
            panic!("the carried payload has no block_entity_data");
        };
        assert_eq!(data.get(&"id".into()), Some(&Tag::String(ENTITY_ID.into())));
    }
}
