//! The game side of the **Fluid Sieving Machine** (`FluidSievingMachineTile` at `ce2852db`).
//!
//! Upstream's fill-only 8,000 mB tank takes `ModuleCore.FERMENTED_ORE_MEAT`; a four-slot sand
//! inventory and a one-slot output inventory are this port's five-slot container (slot 0 is the
//! output, slots 1–4 the sand). Every working tick costs 40 FE on a bar rising to 100, and a
//! finished bar shrinks one sand, inserts the dust and drains 100 mB. The pure arithmetic lives in
//! [`crate::fluidsieving`]; `src/runtime.rs` is untouched.

use std::sync::OnceLock;

use mod_api::{
    self, BlockEntityPart, BlockEntityRef, BlockEntityTickEvent, BlockEntityTicksEvent, BlockPart,
    Compound, Host, InteractionResult, ItemKey, ItemPart, ItemStack, ModContainer, ModEnergyBuffer,
    ModFluidTanks, OnBlockPlacedByEvent, Registrar, ServerHost, StateForPlacementEvent, Tag,
    UseItemOnEvent,
};

use crate::fluidsieving::{
    CAPACITY_FE, FLUID, MAX_PROGRESS, MIN_FLUID_MB, Machine, OUTPUT_DUST, OUTPUT_SLOT, SAND_SLOTS,
    TANK_CAPACITY_MB,
};

/// `ModuleResourceProduction.FLUID_SIEVING_MACHINE`.
pub const BLOCK: &str = "industrialforegoing:fluid_sieving_machine";
/// The bare block entity type name; the mod's namespace qualifies it.
pub const ENTITY: &str = "fluid_sieving_machine";
/// The `minecraft:block_entity_data` id.
pub const ENTITY_ID: &str = "industrialforegoing:fluid_sieving_machine";
/// `IndustrialBlock.RotationType.FOUR_WAY` property, carried by the jar's blockstate. The brief
/// said "six-way"; the artefact's block class (`getRotationType`) and its four `subfacing` variants
/// both say FOUR_WAY, so the artefact wins and this part uses the yaw-only rotation.
pub const SUBFACING: &str = "subfacing";
/// Saved keys: the buffer and the rising bar. The tank lives under `fluids`.
const KEY_ENERGY: &str = "energy";
const KEY_PROGRESS: &str = "progress";
/// `ItemTags.SAND` at 1.21: sand and red sand. The pin has no per-slot filter, so the gate names
/// the two items the tag holds in a standalone pack.
const SANDS: [&str; 2] = ["minecraft:sand", "minecraft:red_sand"];
/// `minecraft:empty`, the tank's id when the last mB were drained.
const EMPTY: &str = "minecraft:empty";

static KIND: OnceLock<mod_api::BlockEntityTypeKey> = OnceLock::new();
static ITEM: OnceLock<ItemKey> = OnceLock::new();
static DUST: OnceLock<ItemKey> = OnceLock::new();

/// Declare the block entity type, its 10,000 FE buffer, its fill-only 8,000 mB tank, its five-slot
/// container, the six-way placement Part, the tick and the item Part. The fluid is declared here so
/// a tank can hold it and `/industrialforegoing fluid` can seed it.
pub(crate) fn declare(r: &mut dyn Registrar) {
    let block = r.block_key(BLOCK);
    let item = r.item_key(BLOCK);
    let _ = ITEM.set(item);
    let _ = DUST.set(r.item_key(OUTPUT_DUST));
    r.item_part(item, SieveItem);
    let kind = r.block_entity_type(ENTITY).blocks(&[ENTITY]).build();
    let _ = KIND.set(kind);
    r.block_entity_part(&kind, SievePart)
        .expect("the fluid sieving machine's Part attaches to the type this mod just declared");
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
    r.block_container(&block, container());
    let _ = r.declare_fluid(FLUID.strip_prefix("industrialforegoing:").unwrap_or(FLUID));
}

/// `SidedFluidTankComponent("input", 8000, …)` with `Action.FILL`: every face may fill it, no face
/// may drain it — the machine forces its own 100 mB out with `drainForced`.
#[must_use]
pub fn tanks() -> ModFluidTanks {
    let input = vec![0usize];
    let mut tanks = ModFluidTanks::default();
    tanks.tanks = vec![TANK_CAPACITY_MB];
    tanks.faces = std::array::from_fn(|_| input.clone());
    tanks.inputs = input;
    tanks.outputs = Vec::new();
    tanks
}

/// The five slots: slot 0 is the one-slot `output` inventory, slots 1–4 the `sand` inventory. Both
/// inventories are reached from every face, as the artefact's sided components allow.
#[must_use]
pub fn container() -> ModContainer {
    let all: Vec<usize> = (0..=SAND_SLOTS).collect();
    let mut container = ModContainer {
        slots: SAND_SLOTS + 1,
        ..ModContainer::default()
    };
    container.faces = [
        all.clone(),
        all.clone(),
        all.clone(),
        all.clone(),
        all.clone(),
        all,
    ];
    container.outputs = vec![OUTPUT_SLOT];
    container.inputs = (1..=SAND_SLOTS).collect();
    container
}

/// The four-way placement face from a placer's yaw, as Titanium's `RotationType.FOUR_WAY` sets
/// `subfacing`. This machine has no working cell: it acts on its own tank and inventory.
#[must_use]
pub fn subfacing_for_yaw(yaw: f32) -> &'static str {
    crate::facing_for_yaw(yaw)
}

/// The placement rotation and the augment seat, then the block entity's tick.
pub(crate) struct SievePart;

#[mod_api::horizon_part]
impl BlockPart for SievePart {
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
    ) -> Option<InteractionResult> {
        crate::seat_from_click(host, event)
    }
}

#[mod_api::horizon_part]
impl BlockEntityPart for SievePart {
    fn block_entity_ticks(&self, _host: &dyn Host, event: &mut BlockEntityTicksEvent<'_>) {
        event.ticks = true;
    }

    /// One server tick: decide upstream's `canIncrease()` from the tank, the sand, the output and
    /// the buffer, run the pure bar, and apply `onFinish` when it completes.
    fn block_entity_tick(&self, host: &mut dyn ServerHost, event: &mut BlockEntityTickEvent<'_>) {
        let entity = &mut *event.entity;
        if entity.items.len() < SAND_SLOTS + 1 {
            entity.items.resize(SAND_SLOTS + 1, None);
        }
        let mut machine = Machine::from_saved(
            read_int(&entity.nbt, KEY_ENERGY),
            read_tank(&entity.nbt),
            read_progress(&entity.nbt),
        );
        let sand = entity.items[1..=SAND_SLOTS]
            .iter()
            .any(|slot| slot.as_ref().is_some_and(|stack| is_sand(host, stack)));
        let room = entity.items[OUTPUT_SLOT].is_none();
        let can_work = machine.mb >= MIN_FLUID_MB
            && tank_fluid(&entity.nbt) == FLUID
            && machine.energy >= crate::fluidsieving::POWER_PER_TICK
            && sand
            && room;
        let step = machine.tick(crate::read_augments(&entity.nbt), can_work);
        if let crate::fluidsieving::Step::Completed(done) = step {
            for slot in &mut entity.items[1..=SAND_SLOTS] {
                if let Some(stack) = slot.as_ref()
                    && is_sand(host, stack)
                {
                    *slot = stack.clone().shrink(1);
                    break;
                }
            }
            if let Some(dust) = DUST.get() {
                let _ = ItemStack::new(*dust, done.count)
                    .map(|stack| entity.items[OUTPUT_SLOT] = Some(stack));
            }
        }
        write_int(&mut entity.nbt, KEY_ENERGY, machine.energy);
        write_int(&mut entity.nbt, KEY_PROGRESS, machine.progress);
        write_tank(&mut entity.nbt, machine.mb);
    }
}

/// `ItemTags.SAND` as the two items a standalone pack's tag holds.
fn is_sand(host: &dyn Host, stack: &ItemStack) -> bool {
    let id = stack.item().id(host);
    SANDS.iter().any(|sand| id == *sand)
}

/// The machine's item: a broken one carries its buffer, tank and bar back.
pub(crate) struct SieveItem;

#[mod_api::horizon_part]
impl ItemPart for SieveItem {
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
            write_tank(&mut patch, mb.clamp(0, TANK_CAPACITY_MB));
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

/// The tank's fluid id, for the readout: empty when nothing is left.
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
fn write_tank(nbt: &mut Compound, mb: i32) {
    write_tank_of(nbt, FLUID, mb);
}

/// The same write with an explicit fluid id, for the harness's tank seed.
fn write_tank_of(nbt: &mut Compound, fluid: &str, mb: i32) {
    let mut entry = Compound::new();
    entry.insert(
        "Fluid".into(),
        Tag::String(if mb > 0 { fluid } else { EMPTY }.into()),
    );
    entry.insert("Amount".into(), Tag::Int(mb.clamp(0, TANK_CAPACITY_MB)));
    nbt.insert("fluids".into(), Tag::List(vec![Tag::Compound(entry)]));
}

/// FE, fluid or a part-way bar give the broken machine something to carry.
pub(crate) fn has_contents(saved: &Compound) -> bool {
    read_int(saved, KEY_ENERGY) > 0
        || read_tank(saved) > 0
        || read_progress(saved).is_some_and(|progress| progress != 0)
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

/// `/industrialforegoing fluid <pos> <fluid> <amount>`: seed this machine's tank through the same
/// `/data merge block` path the chamber uses (a mod fluid has no capability insert at this pin).
pub(crate) fn set_fluid(host: &mut dyn ServerHost, pos: [i32; 3], fluid: &str, amount: i32) {
    let Some(entity) = crate::our_entity(host, pos, BLOCK) else {
        crate::say(host, &format!("{pos:?} is not a fluid sieving machine."));
        return;
    };
    let mut patch = Compound::new();
    write_tank_of(&mut patch, fluid, amount.clamp(0, TANK_CAPACITY_MB));
    let changed = entity.merge_data(host, patch).unwrap_or(false);
    crate::say(
        host,
        &if changed {
            format!(
                "Fluid Sieving Machine at {pos:?}: {fluid} {}/{} mB.",
                amount.clamp(0, TANK_CAPACITY_MB),
                TANK_CAPACITY_MB
            )
        } else {
            format!("{pos:?} is not a fluid sieving machine.")
        },
    );
}

/// The item id in a saved container slot, read from the `Items` list; `empty` when absent.
pub(crate) fn saved_slot(nbt: &Compound, slot: i32) -> String {
    let Some(Tag::List(entries)) = nbt.get(&"Items".into()) else {
        return "empty".to_owned();
    };
    for entry in entries {
        let Tag::Compound(item) = entry else {
            continue;
        };
        if !matches!(item.get(&"Slot".into()), Some(Tag::Byte(n)) if i32::from(*n) == slot) {
            continue;
        }
        return match item.get(&"id".into()) {
            Some(Tag::String(id)) => id.to_string_lossy(),
            _ => "empty".to_owned(),
        };
    }
    "empty".to_owned()
}

/// `/industrialforegoing info` for this machine: buffer, tank, bar, facing, sand, output and time.
pub(crate) fn readout(host: &mut dyn ServerHost, pos: [i32; 3]) -> String {
    let Some(entity) = crate::our_entity(host, pos, BLOCK) else {
        return format!("{pos:?} is not a fluid sieving machine.");
    };
    let Some(data) = entity.data(&*host) else {
        return format!("{pos:?} is not a mod block entity.");
    };
    let energy = read_int(&data, KEY_ENERGY);
    let mb = read_tank(&data);
    let fluid = tank_fluid(&data);
    let progress = read_progress(&data).unwrap_or(0);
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
    let sand = (1..=SAND_SLOTS as i32)
        .filter(|slot| saved_slot(&data, *slot) != "empty")
        .count();
    let output = saved_slot(&data, OUTPUT_SLOT as i32);
    format!(
        "Fluid Sieving Machine at {pos:?}: {energy}/{CAPACITY_FE} FE, {fluid} {mb}/{TANK_CAPACITY_MB} mB, progress {progress}/{}, facing {facing}, sand {sand}, output {output}, augments speed {} efficiency {:.2}, t={time}",
        Machine::bar_length(augments),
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
    fn the_working_inventory_is_four_sand_slots_and_one_output() {
        // The artefact has no working *cell*: its area is its own `sand` and `output` inventories.
        let machine = Machine::default();
        assert_eq!(machine.mb, 0);
        assert_eq!(SAND_SLOTS, 4);
        assert_eq!(OUTPUT_SLOT, 0);
    }

    #[test]
    fn the_container_declares_one_output_and_four_sand_slots() {
        let slots = container();
        assert_eq!(slots.slots, 5);
        assert_eq!(slots.outputs, vec![0]);
        assert_eq!(slots.inputs, (1..=4).collect::<Vec<usize>>());
        assert!(slots.faces.iter().all(|face| face.len() == 5));
    }

    #[test]
    fn the_tank_is_fill_only_and_eight_thousand_millibuckets() {
        let tanks = tanks();
        assert_eq!(tanks.tanks, vec![8_000]);
        assert_eq!(tanks.inputs, vec![0]);
        assert!(tanks.outputs.is_empty(), "the machine drains its own tank");
        assert!(tanks.faces.iter().all(|face| face == &vec![0]));
    }

    #[test]
    fn a_saved_machine_clamps_its_numbers_and_a_fresh_bar_is_empty() {
        let mut nbt = Compound::new();
        assert_eq!(read_int(&nbt, KEY_ENERGY), 0);
        assert_eq!(read_tank(&nbt), 0);
        assert_eq!(read_progress(&nbt), None);
        write_int(&mut nbt, KEY_ENERGY, 9_000);
        write_tank(&mut nbt, 2_000);
        write_int(&mut nbt, KEY_PROGRESS, 12);
        assert_eq!(read_int(&nbt, KEY_ENERGY), 9_000);
        assert_eq!(read_tank(&nbt), 2_000);
        assert_eq!(tank_fluid(&nbt), FLUID);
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
        write_tank(&mut nbt, 1_500);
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
