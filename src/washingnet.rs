//! The game side of the **Washing Factory** (`WashingFactoryTile` at `ce2852db`).
//!
//! Upstream's fill-only 8,000 mB `meat` tank and drain-only 8,000 mB `output` tank are this
//! module's two-tank capability; its one-slot raw-material inventory is the container. Every
//! working tick costs 60 FE on a bar rising to 100, and a finished bar drains 100 mB of meat,
//! shrinks the input and inserts 100 mB of `raw_ore_meat`. The pure arithmetic lives in
//! [`crate::washing`]; `src/runtime.rs` is untouched.

use std::sync::OnceLock;

use mod_api::{
    self, BlockEntityPart, BlockEntityTickEvent, BlockEntityTicksEvent, BlockPart, Compound, Host,
    ItemKey, ItemPart, ItemStack, ModContainer, ModEnergyBuffer, ModFluidTanks,
    OnBlockPlacedByEvent, Registrar, ServerHost, StateForPlacementEvent, Tag, UseItemOnEvent,
};

use crate::washing::{
    CAPACITY_FE, INPUT_FLUID, INPUT_SLOTS, MAX_PROGRESS, Machine, OUTPUT_CAPACITY_MB, OUTPUT_FLUID,
    PER_OPERATION_MB, POWER_PER_TICK, RAW_TAGS, Step, TANK_CAPACITY_MB,
};

/// `ModuleResourceProduction.WASHING_FACTORY`.
pub const BLOCK: &str = "industrialforegoing:washing_factory";
/// The bare block entity type name; the mod's namespace qualifies it.
pub const ENTITY: &str = "washing_factory";
/// The `minecraft:block_entity_data` id.
pub const ENTITY_ID: &str = "industrialforegoing:washing_factory";
/// `IndustrialBlock.RotationType.FOUR_WAY` property, carried by the jar's blockstate.
pub const SUBFACING: &str = "subfacing";
/// Saved keys: the buffer and the rising bar. The two tanks live under `fluids`.
const KEY_ENERGY: &str = "energy";
const KEY_PROGRESS: &str = "progress";
/// `minecraft:empty`, a tank's id when the last mB were drained.
const EMPTY: &str = "minecraft:empty";

static KIND: OnceLock<mod_api::BlockEntityTypeKey> = OnceLock::new();
static ITEM: OnceLock<ItemKey> = OnceLock::new();

/// Declare the block entity type, its 10,000 FE buffer, its two 8,000 mB tanks, its one-slot
/// container, the four-way placement Part, the tick and the item Part. The output fluid is declared
/// here (`meat` is already declared by the dissolution chain) so a tank can hold it and the
/// `/industrialforegoing fluid` harness command can seed the input.
pub(crate) fn declare(r: &mut dyn Registrar) {
    let block = r.block_key(BLOCK);
    let item = r.item_key(BLOCK);
    let _ = ITEM.set(item);
    r.item_part(item, WashingItem);
    let kind = r.block_entity_type(ENTITY).blocks(&[ENTITY]).build();
    let _ = KIND.set(kind);
    r.block_entity_part(&kind, WashingPart)
        .expect("the washing factory's Part attaches to the type this mod just declared");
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
    let _ = r.declare_fluid(
        OUTPUT_FLUID
            .strip_prefix("industrialforegoing:")
            .unwrap_or(OUTPUT_FLUID),
    );
}

/// `SidedFluidTankComponent("meat", 8000, …)` with `Action.FILL` and
/// `SidedFluidTankComponent("output", 8000, …)` with `Action.DRAIN`: the machine fills the former
/// itself from a raw material and forces its product into the latter.
#[must_use]
pub fn tanks() -> ModFluidTanks {
    let both = vec![0usize, 1];
    let mut declared = ModFluidTanks::default();
    declared.tanks = vec![TANK_CAPACITY_MB, OUTPUT_CAPACITY_MB];
    declared.faces = std::array::from_fn(|_| both.clone());
    declared.inputs = vec![0];
    declared.outputs = vec![1];
    declared
}

/// The one-slot `input` inventory: a raw-material item goes in, one is consumed per operation.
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
/// `subfacing`. This machine has no working cell: it acts on its own slot and tanks.
#[must_use]
pub fn subfacing_for_yaw(yaw: f32) -> &'static str {
    crate::facing_for_yaw(yaw)
}

/// The placement rotation and the augment seat, then the block entity's tick.
pub(crate) struct WashingPart;

#[mod_api::horizon_part]
impl BlockPart for WashingPart {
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
impl BlockEntityPart for WashingPart {
    fn block_entity_ticks(&self, _host: &dyn Host, event: &mut BlockEntityTicksEvent<'_>) {
        event.ticks = true;
    }

    /// One server tick: decide upstream's `canIncrease()` from the raw-material slot, the two
    /// tanks and the buffer, run the pure rising bar, and apply `onFinish` when it completes.
    fn block_entity_tick(&self, host: &mut dyn ServerHost, event: &mut BlockEntityTickEvent<'_>) {
        let entity = &mut *event.entity;
        if entity.items.len() < INPUT_SLOTS {
            entity.items.resize(INPUT_SLOTS, None);
        }
        let [input_mb, output_mb] = read_tanks(&entity.nbt);
        let mut machine = Machine::from_saved(
            read_int(&entity.nbt, KEY_ENERGY),
            input_mb,
            output_mb,
            read_progress(&entity.nbt),
        );
        let has_input = entity.items[0]
            .as_ref()
            .is_some_and(|stack| is_raw_material(host, stack));
        let can_work = has_input
            && Machine::can_increase(input_mb, output_mb)
            && machine.energy >= POWER_PER_TICK;
        if let Step::Completed(done) = machine.tick(crate::read_augments(&entity.nbt), can_work) {
            if let Some(stack) = entity.items[0].as_ref() {
                entity.items[0] = stack.clone().shrink(1);
            }
            debug_assert_eq!(done.drain_mb, PER_OPERATION_MB);
            debug_assert_eq!(done.insert_mb, PER_OPERATION_MB);
        }
        write_int(&mut entity.nbt, KEY_ENERGY, machine.energy);
        write_int(&mut entity.nbt, KEY_PROGRESS, machine.progress);
        write_tanks(&mut entity.nbt, [machine.input_mb, machine.output_mb]);
    }
}

/// The artefact's raw-material input filter, as the two `c:raw_materials/<ore>` tags this package
/// declares. The pin has no per-slot filter; the gate reads the world's merged item tags.
fn is_raw_material(host: &dyn Host, stack: &ItemStack) -> bool {
    let item = stack.item();
    RAW_TAGS.iter().any(|name| {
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
pub(crate) struct WashingItem;

#[mod_api::horizon_part]
impl ItemPart for WashingItem {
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
        let [input, output] = read_tanks(&saved);
        if !(0..=TANK_CAPACITY_MB).contains(&input) || !(0..=OUTPUT_CAPACITY_MB).contains(&output) {
            write_tanks(
                &mut patch,
                [
                    input.clamp(0, TANK_CAPACITY_MB),
                    output.clamp(0, OUTPUT_CAPACITY_MB),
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

/// A bar the save never wrote starts at 0 (`ProgressBarComponent(0, maxProgress)`).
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
        let index = if fluid.to_string_lossy() == INPUT_FLUID {
            0
        } else if fluid.to_string_lossy() == OUTPUT_FLUID {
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
                INPUT_FLUID
            } else {
                OUTPUT_FLUID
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

/// FE, fluid or a part-way bar give the broken machine something to carry.
pub(crate) fn has_contents(saved: &Compound) -> bool {
    let [input, output] = read_tanks(saved);
    read_int(saved, KEY_ENERGY) > 0
        || input > 0
        || output > 0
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

/// `/industrialforegoing fluid <pos> <fluid> <amount>`: seed this machine's input tank through the
/// same `/data merge block` path the sieving machine uses (a mod fluid has no capability insert).
pub(crate) fn set_fluid(host: &mut dyn ServerHost, pos: [i32; 3], fluid: &str, amount: i32) {
    let Some(entity) = crate::our_entity(host, pos, BLOCK) else {
        crate::say(host, &format!("{pos:?} is not a washing factory."));
        return;
    };
    if fluid != INPUT_FLUID {
        crate::say(
            host,
            "a washing factory's input tank only accepts industrialforegoing:meat.",
        );
        return;
    }
    let [_, output] = read_tanks(&entity.data(host).unwrap_or_default());
    let mut patch = Compound::new();
    write_tanks(&mut patch, [amount.clamp(0, TANK_CAPACITY_MB), output]);
    let changed = entity.merge_data(host, patch).unwrap_or(false);
    crate::say(
        host,
        &if changed {
            format!(
                "Washing Factory at {pos:?}: {fluid} {}/{} mB.",
                amount.clamp(0, TANK_CAPACITY_MB),
                TANK_CAPACITY_MB
            )
        } else {
            format!("{pos:?} is not a washing factory.")
        },
    );
}

/// `/industrialforegoing info` for this machine: buffer, both tanks, bar, facing, input, time.
pub(crate) fn readout(host: &mut dyn ServerHost, pos: [i32; 3]) -> String {
    let Some(entity) = crate::our_entity(host, pos, BLOCK) else {
        return format!("{pos:?} is not a washing factory.");
    };
    let Some(data) = entity.data(&*host) else {
        return format!("{pos:?} is not a mod block entity.");
    };
    let energy = read_int(&data, KEY_ENERGY);
    let [input, output] = read_tanks(&data);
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
    let input_item = crate::fluidsievingnet::saved_slot(&data, 0);
    format!(
        "Washing Factory at {pos:?}: {energy}/{CAPACITY_FE} FE, {INPUT_FLUID} {input}/{TANK_CAPACITY_MB} mB, {OUTPUT_FLUID} {output}/{OUTPUT_CAPACITY_MB} mB, progress {progress}/{}, facing {facing}, input {input_item}, augments speed {} efficiency {:.2}, t={time}",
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
    fn the_input_tank_fills_and_the_output_tank_drains() {
        let declared = tanks();
        assert_eq!(declared.tanks, vec![TANK_CAPACITY_MB, OUTPUT_CAPACITY_MB]);
        assert_eq!(declared.inputs, vec![0]);
        assert_eq!(declared.outputs, vec![1]);
        for face in declared.faces {
            assert_eq!(face, vec![0, 1]);
        }
    }

    #[test]
    fn the_one_input_slot_reaches_every_face() {
        let declared = container();
        assert_eq!(declared.slots, INPUT_SLOTS);
        assert_eq!(declared.inputs, vec![0]);
        for face in declared.faces {
            assert_eq!(face, vec![0]);
        }
    }

    #[test]
    fn the_two_tanks_round_trip_through_the_saved_compound() {
        let mut nbt = Compound::new();
        assert_eq!(read_tanks(&nbt), [0, 0]);
        write_tanks(&mut nbt, [8_000, 100]);
        assert_eq!(read_tanks(&nbt), [8_000, 100]);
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
}
