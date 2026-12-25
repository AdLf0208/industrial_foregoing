//! The game side of the **BioReactor** (`BioReactorTile` at `ce2852db`).
//!
//! Upstream the machine is an `IndustrialWorkingTile`: a 10,000 FE buffer, a fill-only 16,000 mB
//! water tank, a drain-only 16,000 mB biofuel tank and a 3x3 input container. A completed
//! 100-tick bar spends 400 FE and turns `((slots - 1) * 40 + 93) * slots + 2` mB of water into the
//! same amount of biofuel, shrinking every filled slot by one. The input slots are filtered by
//! seven item tags; the `industrialforegoing:bioreactor` "recipe type" is a JEI display grouping
//! the tile never consults. The pure arithmetic lives in [`crate::bioreactor`]; `src/runtime.rs`
//! is untouched.

use std::sync::OnceLock;

use mod_api::{
    self, BlockEntityPart, BlockEntityTickEvent, BlockEntityTicksEvent, BlockPart, Compound, Host,
    ItemKey, ItemPart, ItemStack, ModContainer, ModEnergyBuffer, ModFluidTanks,
    OnBlockPlacedByEvent, Registrar, ServerHost, StateForPlacementEvent, Tag, UseItemOnEvent,
};

use crate::bioreactor::{
    BIOFUEL_CAPACITY_MB, BIOFUEL_FLUID, CAPACITY_FE, INPUT_SLOTS, INPUT_TAGS, MAX_PROGRESS,
    Machine, Step, WATER_CAPACITY_MB, WATER_FLUID, efficiency_percent,
};

/// `ModuleGenerator.BIOREACTOR`.
pub const BLOCK: &str = "industrialforegoing:bioreactor";
/// The bare block entity type name; the mod's namespace qualifies it.
pub const ENTITY: &str = "bioreactor";
/// The `minecraft:block_entity_data` id.
pub const ENTITY_ID: &str = "industrialforegoing:bioreactor";
/// `IndustrialBlock.RotationType.FOUR_WAY` property, carried by the jar's blockstate.
pub const SUBFACING: &str = "subfacing";
/// Saved keys: the buffer and the counting-down bar. The two tanks live under `fluids`.
const KEY_ENERGY: &str = "energy";
const KEY_PROGRESS: &str = "progress";
/// `minecraft:empty`, a tank's id when the last mB were drained.
const EMPTY: &str = "minecraft:empty";

static KIND: OnceLock<mod_api::BlockEntityTypeKey> = OnceLock::new();
static ITEM: OnceLock<ItemKey> = OnceLock::new();

/// Declare the block entity type, its 10,000 FE buffer, its two 16,000 mB tanks, its 9-slot
/// container, the four-way placement Part, the tick and the item Part. The biofuel key is
/// declared here so a tank can hold it and the readout can name it.
pub(crate) fn declare(r: &mut dyn Registrar) {
    let block = r.block_key(BLOCK);
    let item = r.item_key(BLOCK);
    let _ = ITEM.set(item);
    r.item_part(item, BioReactorItem);
    let kind = r.block_entity_type(ENTITY).blocks(&[ENTITY]).build();
    let _ = KIND.set(kind);
    r.block_entity_part(&kind, BioReactorPart)
        .expect("the bio reactor's Part attaches to the type this mod just declared");
    r.block_energy(&block, buffer());
    r.block_fluids(&block, tanks());
    r.block_container(&block, container());
    let _ = r.declare_fluid(
        BIOFUEL_FLUID
            .strip_prefix("industrialforegoing:")
            .unwrap_or(BIOFUEL_FLUID),
    );
}

/// `EnergyStorageComponent(10_000, 10, 20)`: capacity 10,000, the GUI 10/20 being pixels; the
/// buffer takes and gives up to its capacity a call on every face.
#[must_use]
pub fn buffer() -> ModEnergyBuffer {
    ModEnergyBuffer {
        capacity: CAPACITY_FE,
        max_insert: CAPACITY_FE,
        max_extract: CAPACITY_FE,
        insert_faces: [true; 6],
        extract_faces: [true; 6],
    }
}

/// `SidedFluidTankComponent("water", 16000, …)` with `Action.FILL` and
/// `SidedFluidTankComponent("biofuel", 16000, …)` with `Action.DRAIN`: the machine fills the
/// former and drains the latter itself.
#[must_use]
pub fn tanks() -> ModFluidTanks {
    let both = vec![0usize, 1];
    let mut declared = ModFluidTanks::default();
    declared.tanks = vec![WATER_CAPACITY_MB, BIOFUEL_CAPACITY_MB];
    declared.faces = std::array::from_fn(|_| both.clone());
    declared.inputs = vec![0];
    declared.outputs = vec![1];
    declared
}

/// The 3x3 `input` inventory: nine slots, every face, in and out (the slot filter is the tick's
/// tag predicate, as the pin has no per-slot filter).
#[must_use]
pub fn container() -> ModContainer {
    let all: Vec<usize> = (0..INPUT_SLOTS).collect();
    let mut declared = ModContainer {
        slots: INPUT_SLOTS,
        ..ModContainer::default()
    };
    declared.faces = std::array::from_fn(|_| all.clone());
    declared.inputs = all.clone();
    declared.outputs = all;
    declared
}

/// The four-way placement face from a placer's yaw, as Titanium's `RotationType.FOUR_WAY` sets
/// `subfacing`. This machine has no working cell: it acts on its own slots, tanks and buffer.
#[must_use]
pub fn subfacing_for_yaw(yaw: f32) -> &'static str {
    crate::facing_for_yaw(yaw)
}

/// The placement rotation and the augment seat, then the block entity's tick.
pub(crate) struct BioReactorPart;

#[mod_api::horizon_part]
impl BlockPart for BioReactorPart {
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
impl BlockEntityPart for BioReactorPart {
    fn block_entity_ticks(&self, _host: &dyn Host, event: &mut BlockEntityTicksEvent<'_>) {
        event.ticks = true;
    }

    /// One server tick: read the tanks, buffer, bar and input slots, run the pure bar, shrink the
    /// filled slots when an operation runs, and write the state back.
    fn block_entity_tick(&self, host: &mut dyn ServerHost, event: &mut BlockEntityTickEvent<'_>) {
        // Titanium's `GeneratorTile.serverTick` push: the six neighbours are served after
        // this level's tick, when the machine is back in the world (see `queue_energy_push`).
        crate::queue_energy_push(host.dimension(), event.pos, CAPACITY_FE);
        let entity = &mut *event.entity;
        if entity.items.len() < INPUT_SLOTS {
            entity.items.resize(INPUT_SLOTS, None);
        }
        let [water_mb, biofuel_mb] = read_tanks(&entity.nbt);
        let mut machine = Machine::from_saved(
            read_int(&entity.nbt, KEY_ENERGY),
            water_mb,
            biofuel_mb,
            read_progress(&entity.nbt),
        );
        // The slot filter: a slot counts (and is consumed) only when its item is in one of the
        // seven tags. The pin has no per-slot filter, so an unlisted item is ignored, as the
        // upstream insert filter never lets one in.
        let mut valid = [false; INPUT_SLOTS];
        {
            let host: &dyn Host = host;
            for (index, slot) in entity.items[..INPUT_SLOTS].iter().enumerate() {
                valid[index] = slot.as_ref().is_some_and(|stack| is_input(host, stack));
            }
        }
        let filled = valid.iter().filter(|counts| **counts).count();
        if let Step::Completed(_) = machine.tick(crate::read_augments(&entity.nbt), filled) {
            for (index, slot) in entity.items[..INPUT_SLOTS].iter_mut().enumerate() {
                if valid[index]
                    && let Some(stack) = slot.as_ref()
                {
                    *slot = stack.clone().shrink(1);
                }
            }
        }
        write_int(&mut entity.nbt, KEY_ENERGY, machine.energy);
        write_int(&mut entity.nbt, KEY_PROGRESS, machine.progress);
        write_tanks(&mut entity.nbt, [machine.water_mb, machine.biofuel_mb]);
    }
}

/// The artefact's input predicate: the item is in any of `BioReactorTile.VALID`'s tags, read
/// through the world's merged item tags as the washing factory's filter is.
fn is_input(host: &dyn Host, stack: &ItemStack) -> bool {
    let item = stack.item();
    INPUT_TAGS.iter().any(|name| {
        let Ok(id) = mod_api::Identifier::parse(name) else {
            return false;
        };
        let Some(key) = host.tags().key(&id) else {
            return false;
        };
        host.tags().is_in_tag(item, key).unwrap_or(false)
    })
}

/// The machine's item: a broken one carries its buffer, tanks and bar back.
pub(crate) struct BioReactorItem;

#[mod_api::horizon_part]
impl ItemPart for BioReactorItem {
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
        let [water, biofuel] = read_tanks(&saved);
        if !(0..=WATER_CAPACITY_MB).contains(&water)
            || !(0..=BIOFUEL_CAPACITY_MB).contains(&biofuel)
        {
            write_tanks(
                &mut patch,
                [
                    water.clamp(0, WATER_CAPACITY_MB),
                    biofuel.clamp(0, BIOFUEL_CAPACITY_MB),
                ],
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

/// A bar the save never wrote starts full (`ProgressBarComponent(…, maxProgress, maxProgress)`).
fn read_progress(nbt: &Compound) -> Option<i32> {
    match nbt.get(&KEY_PROGRESS.into()) {
        Some(Tag::Int(value)) => Some(*value),
        _ => None,
    }
}

/// The two tanks of the entity's `fluids` list, resolved by their declared ids (the pin's shape:
/// one `{Fluid, Amount}` per tank). An undeclared id — including `minecraft:empty` — reads 0.
#[must_use]
pub fn read_tanks(nbt: &Compound) -> [i32; 2] {
    let mut out = [0; 2];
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
        let index = if fluid.to_string_lossy() == WATER_FLUID {
            0
        } else if fluid.to_string_lossy() == BIOFUEL_FLUID {
            1
        } else {
            continue;
        };
        if let Some(Tag::Int(amount)) = tank.get(&"Amount".into()) {
            out[index] = *amount;
        }
    }
    out
}

/// Write both tanks back in the pin's `{Fluid, Amount}` shape, keeping each fluid while any mB
/// remain.
pub fn write_tanks(nbt: &mut Compound, amounts: [i32; 2]) {
    let entries = amounts
        .iter()
        .enumerate()
        .map(|(index, mb)| {
            let mut entry = Compound::new();
            let fluid = if index == 0 {
                WATER_FLUID
            } else {
                BIOFUEL_FLUID
            };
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

/// FE, fluid, a part-way bar or a seated augment give the broken machine something to carry.
pub(crate) fn has_contents(saved: &Compound) -> bool {
    let [water, biofuel] = read_tanks(saved);
    read_int(saved, KEY_ENERGY) > 0
        || water > 0
        || biofuel > 0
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

/// `/industrialforegoing water|biofuel <pos> <amount>`: seed one of the two tanks through the
/// same `/data merge block` path the other machines use, keeping the other tank.
pub(crate) fn set_tank(host: &mut dyn ServerHost, pos: [i32; 3], which: &str, amount: i32) {
    let Some(entity) = crate::our_entity(host, pos, BLOCK) else {
        crate::say(host, &format!("{pos:?} is not a bio reactor."));
        return;
    };
    let [water, biofuel] = read_tanks(&entity.data(host).unwrap_or_default());
    let mut next = [water, biofuel];
    let (index, capacity, fluid) = if which == "water" {
        (0, WATER_CAPACITY_MB, WATER_FLUID)
    } else {
        (1, BIOFUEL_CAPACITY_MB, BIOFUEL_FLUID)
    };
    next[index] = amount.clamp(0, capacity);
    let mut patch = Compound::new();
    write_tanks(&mut patch, next);
    let changed = entity.merge_data(host, patch).unwrap_or(false);
    crate::say(
        host,
        &if changed {
            format!(
                "Bio Reactor at {pos:?}: {fluid} {}/{capacity} mB.",
                next[index]
            )
        } else {
            format!("{pos:?} is not a bio reactor.")
        },
    );
}

/// `/industrialforegoing info` for this machine: buffer, both tanks, bar, efficiency, facing,
/// augments and the saved slots.
pub(crate) fn readout(host: &mut dyn ServerHost, pos: [i32; 3]) -> String {
    let Some(entity) = crate::our_entity(host, pos, BLOCK) else {
        return format!("{pos:?} is not a bio reactor.");
    };
    let Some(data) = entity.data(&*host) else {
        return format!("{pos:?} is not a mod block entity.");
    };
    let energy = read_int(&data, KEY_ENERGY);
    let [water, biofuel] = read_tanks(&data);
    let progress = read_progress(&data).unwrap_or(MAX_PROGRESS);
    let augments = crate::read_augments(&data);
    let slots: Vec<String> = (0..INPUT_SLOTS as i32)
        .map(|slot| crate::fluidsievingnet::saved_slot(&data, slot))
        .filter(|slot| slot != "empty")
        .collect();
    let filled = slots.len();
    let slots = if slots.is_empty() {
        "none".to_owned()
    } else {
        slots.join(",")
    };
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
        "Bio Reactor at {pos:?}: {energy}/{CAPACITY_FE} FE, {WATER_FLUID} {water}/{WATER_CAPACITY_MB} mB, {BIOFUEL_FLUID} {biofuel}/{BIOFUEL_CAPACITY_MB} mB, progress {progress}/{bar}, efficiency {filled}/{INPUT_SLOTS} ({percent}%), facing {facing}, augments speed {speed} efficiency {efficiency:.2}, slots {slots}, t={time}",
        bar = Machine::bar_length(augments),
        percent = efficiency_percent(i32::try_from(filled).unwrap_or(i32::MAX)),
        speed = augments.speed,
        efficiency = augments.efficiency,
        slots = slots,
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
    fn the_buffer_takes_and_gives_its_capacity() {
        let declared = buffer();
        assert_eq!(declared.capacity, CAPACITY_FE);
        assert_eq!(declared.max_insert, CAPACITY_FE);
        assert_eq!(declared.max_extract, CAPACITY_FE);
        assert_eq!(declared.insert_faces, [true; 6]);
        assert_eq!(declared.extract_faces, [true; 6]);
    }

    #[test]
    fn the_water_tank_fills_and_the_biofuel_tank_drains() {
        let declared = tanks();
        assert_eq!(declared.tanks, vec![WATER_CAPACITY_MB, BIOFUEL_CAPACITY_MB]);
        assert_eq!(declared.inputs, vec![0]);
        assert_eq!(declared.outputs, vec![1]);
        for face in declared.faces {
            assert_eq!(face, vec![0, 1]);
        }
    }

    #[test]
    fn the_nine_input_slots_reach_every_face() {
        let declared = container();
        assert_eq!(declared.slots, INPUT_SLOTS);
        assert_eq!(declared.inputs.len(), INPUT_SLOTS);
        for face in declared.faces {
            assert_eq!(face.len(), INPUT_SLOTS);
        }
    }

    #[test]
    fn the_two_tanks_round_trip_through_the_saved_compound() {
        let mut nbt = Compound::new();
        assert_eq!(read_tanks(&nbt), [0, 0]);
        write_tanks(&mut nbt, [16_000, 100]);
        assert_eq!(read_tanks(&nbt), [16_000, 100]);
        write_tanks(&mut nbt, [0, 0]);
        assert_eq!(read_tanks(&nbt), [0, 0]);
    }

    #[test]
    fn an_undeclared_fluid_does_not_count_as_either_tank() {
        let mut entry = Compound::new();
        entry.insert("Fluid".into(), Tag::String("minecraft:lava".into()));
        entry.insert("Amount".into(), Tag::Int(500));
        let mut nbt = Compound::new();
        nbt.insert("fluids".into(), Tag::List(vec![Tag::Compound(entry)]));
        assert_eq!(read_tanks(&nbt), [0, 0]);
    }

    #[test]
    fn a_broken_machine_with_fluid_or_power_carries_something() {
        let mut saved = Compound::new();
        assert!(!has_contents(&saved));
        write_tanks(&mut saved, [100, 0]);
        assert!(has_contents(&saved));
        let payload = carried_patch(&saved);
        let Some(Tag::Compound(data)) = payload.get(&"minecraft:block_entity_data".into()) else {
            panic!("the carried payload has no block_entity_data");
        };
        assert_eq!(data.get(&"id".into()), Some(&Tag::String(ENTITY_ID.into())));
    }

    #[test]
    fn a_full_default_bar_is_not_something_to_carry() {
        let mut saved = Compound::new();
        write_int(&mut saved, KEY_PROGRESS, MAX_PROGRESS);
        assert!(!has_contents(&saved));
        write_int(&mut saved, KEY_PROGRESS, MAX_PROGRESS - 1);
        assert!(has_contents(&saved));
    }
}
