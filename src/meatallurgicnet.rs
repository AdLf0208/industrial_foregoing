//! The game side of the **Meatallurgic Mycelial Generator** (`MycelialGeneratorTile` +
//! `MeatallurgicGeneratorType` at `ce2852db`).
//!
//! Upstream the tile is one of sixteen generator tiers sharing Titanium's `GeneratorTile`: a
//! 100,000 FE buffer it fills (receive 0, extract up to capacity a tick into neighbours), one
//! 8,000 mB fill-only tank and one ingot slot. This is the dual-input tier: a burn needs 250 mB
//! of `industrialforegoing:meat` **and** one `c:ingots`-tagged item, and takes both when the bar
//! starts (`drainForced(250)` + `shrink(1)`, no crafting remainder). Every generating tick adds
//! the burn's 200 FE. The pure arithmetic lives in [`crate::meatallurgic`]; `src/runtime.rs` is
//! untouched.

use std::sync::OnceLock;

use mod_api::{
    self, BlockEntityPart, BlockEntityTickEvent, BlockEntityTicksEvent, BlockPart, Compound, Host,
    ItemKey, ItemPart, ItemStack, ModContainer, ModEnergyBuffer, ModFluidTanks,
    OnBlockPlacedByEvent, Registrar, ServerHost, StateForPlacementEvent, Tag,
};

use crate::meatallurgic::{
    CAPACITY_FE, EXTRACTING_FE, FUEL_FLUID, INGOT_TAG, INPUT_SLOTS, Machine, Step, TANK_CAPACITY_MB,
};

/// `ModuleGenerator.MYCELIAL_GENERATORS` entry for the meatallurgic type: `"mycelial_" + "meatallurgic"`.
pub const BLOCK: &str = "industrialforegoing:mycelial_meatallurgic";
/// The bare block entity type name; the mod's namespace qualifies it.
pub const ENTITY: &str = "mycelial_meatallurgic";
/// The `minecraft:block_entity_data` id.
pub const ENTITY_ID: &str = "industrialforegoing:mycelial_meatallurgic";
/// `IndustrialBlock.RotationType.FOUR_WAY` property, carried by the jar's blockstate.
pub const SUBFACING: &str = "subfacing";
/// Saved keys: the buffer, the counting-down bar and its length, and `powerGeneration`.
const KEY_ENERGY: &str = "energy";
const KEY_PROGRESS: &str = "progress";
const KEY_MAX_PROGRESS: &str = "max_progress";
const KEY_RATE: &str = "rate";
/// `minecraft:empty`, the tank's id when the last mB were drained.
const EMPTY: &str = "minecraft:empty";

static KIND: OnceLock<mod_api::BlockEntityTypeKey> = OnceLock::new();
static ITEM: OnceLock<ItemKey> = OnceLock::new();

/// Declare the block entity type, its extract-only 100,000 FE buffer, its one fill-only tank, its
/// one-slot container, the four-way placement Part and the tick. The fuel fluid
/// (`industrialforegoing:meat`) is already a declared key (the dissolution chain declares it),
/// so nothing new is declared.
pub(crate) fn declare(r: &mut dyn Registrar) {
    let block = r.block_key(BLOCK);
    let item = r.item_key(BLOCK);
    let _ = ITEM.set(item);
    r.item_part(item, MeatallurgicItem);
    let kind = r.block_entity_type(ENTITY).blocks(&[ENTITY]).build();
    let _ = KIND.set(kind);
    r.block_entity_part(&kind, MeatallurgicPart)
        .expect("the meatallurgic generator's Part attaches to the type this mod just declared");
    r.block_energy(&block, buffer());
    r.block_fluids(&block, tanks());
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

/// `SidedFluidTankComponent(name, 8000, …)` with `Action.FILL`: every face may fill the meat tank,
/// none may drain it — the machine drains it itself.
#[must_use]
pub fn tanks() -> ModFluidTanks {
    let only = vec![0usize];
    let mut declared = ModFluidTanks::default();
    declared.tanks = vec![TANK_CAPACITY_MB];
    declared.faces = std::array::from_fn(|_| only.clone());
    declared.inputs = vec![0];
    declared
}

/// The one-slot ingot inventory (`SidedInventoryComponent(name, …, 1, i)`, stack limit 64).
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
/// `subfacing`. This machine has no working cell: it acts on its own tank, slot and buffer.
#[must_use]
pub fn subfacing_for_yaw(yaw: f32) -> &'static str {
    crate::facing_for_yaw(yaw)
}

/// The placement rotation, then the block entity's tick. Generators are not
/// `IndustrialMachineTile`s, so no augment seats on this Part.
pub(crate) struct MeatallurgicPart;

#[mod_api::horizon_part]
impl BlockPart for MeatallurgicPart {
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
impl BlockEntityPart for MeatallurgicPart {
    fn block_entity_ticks(&self, _host: &dyn Host, event: &mut BlockEntityTicksEvent<'_>) {
        event.ticks = true;
    }

    /// One server tick: read the tank, buffer, bar and slot, run the pure burn, shrink the slot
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
            read_tank(&entity.nbt),
            read_opt_int(&entity.nbt, KEY_PROGRESS),
            read_opt_int(&entity.nbt, KEY_MAX_PROGRESS),
            read_opt_int(&entity.nbt, KEY_RATE),
        );
        let has_ingot = entity.items[0]
            .as_ref()
            .is_some_and(|stack| is_ingot(host, stack));
        if machine.progress != 0 && machine.has_room() {
            crate::reactornet::note_running(host, event.pos, "meatallurgic");
        }
        if let Step::Generating(Some(burn)) = machine.tick(has_ingot)
            && burn.ingot_used
            && let Some(stack) = entity.items[0].take()
        {
            // `MeatallurgicGeneratorType.getTimeAndPowerGeneration` shrinks by one;
            // upstream takes no crafting remainder here.
            entity.items[0] = stack.shrink(1);
        }
        write_int(&mut entity.nbt, KEY_ENERGY, machine.energy);
        write_int(&mut entity.nbt, KEY_PROGRESS, machine.progress);
        write_int(&mut entity.nbt, KEY_MAX_PROGRESS, machine.max_progress);
        write_int(&mut entity.nbt, KEY_RATE, machine.rate);
        write_tank(&mut entity.nbt, machine.meat_mb);
    }
}

/// The machine's item: a broken one carries its buffer, tank, bar and rate back.
pub(crate) struct MeatallurgicItem;

#[mod_api::horizon_part]
impl ItemPart for MeatallurgicItem {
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
            && (progress < 0 || !(0..=crate::meatallurgic::DURATION_TICKS).contains(&progress))
        {
            write_int(
                &mut patch,
                KEY_PROGRESS,
                progress.clamp(0, crate::meatallurgic::DURATION_TICKS),
            );
        }
        if let Some(max_progress) = read_opt_int(&saved, KEY_MAX_PROGRESS)
            && max_progress < 0
        {
            write_int(
                &mut patch,
                KEY_MAX_PROGRESS,
                crate::meatallurgic::BAR_MAX_INITIAL,
            );
        }
        if let Some(rate) = read_opt_int(&saved, KEY_RATE)
            && rate < 0
        {
            write_int(&mut patch, KEY_RATE, crate::meatallurgic::RATE_INITIAL);
        }
        let meat = read_tank(&saved);
        if !(0..=TANK_CAPACITY_MB).contains(&meat) {
            write_tank(&mut patch, meat.clamp(0, TANK_CAPACITY_MB));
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
        if fluid.to_string_lossy() != FUEL_FLUID {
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
        Tag::String(if mb > 0 { FUEL_FLUID } else { EMPTY }.into()),
    );
    entry.insert("Amount".into(), Tag::Int(mb));
    nbt.insert("fluids".into(), Tag::List(vec![Tag::Compound(entry)]));
}

/// The artefact's slot predicate (`Tags.Items.INGOTS`), read through the world's merged item
/// tags as the magma generator's redstone filter is.
fn is_ingot(host: &dyn Host, stack: &ItemStack) -> bool {
    let item = stack.item();
    let Ok(id) = mod_api::Identifier::parse(INGOT_TAG) else {
        return false;
    };
    let Some(key) = host.tags().key(&id) else {
        return false;
    };
    host.tags().is_in_tag(item, key).unwrap_or(false)
}

/// FE, meat, a part-way bar or a non-default rate give the broken machine something to carry.
pub(crate) fn has_contents(saved: &Compound) -> bool {
    read_int(saved, KEY_ENERGY) > 0
        || read_tank(saved) > 0
        || read_opt_int(saved, KEY_PROGRESS).is_some_and(|progress| progress != 0)
        || read_opt_int(saved, KEY_RATE)
            .is_some_and(|rate| rate != crate::meatallurgic::RATE_INITIAL)
        || read_opt_int(saved, KEY_MAX_PROGRESS)
            .is_some_and(|max| max != crate::meatallurgic::BAR_MAX_INITIAL)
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

/// `/industrialforegoing fluid <pos> <fluid> <amount>`: seed the meat tank through the same
/// `/data merge block` path the other machines use.
pub(crate) fn set_fluid(host: &mut dyn ServerHost, pos: [i32; 3], fluid: &str, amount: i32) {
    let Some(entity) = crate::our_entity(host, pos, BLOCK) else {
        crate::say(host, &format!("{pos:?} is not a meatallurgic generator."));
        return;
    };
    if fluid != FUEL_FLUID {
        crate::say(
            host,
            "a meatallurgic generator's tank only accepts industrialforegoing:meat.",
        );
        return;
    }
    let amount = amount.clamp(0, TANK_CAPACITY_MB);
    let mut patch = Compound::new();
    write_tank(&mut patch, amount);
    let changed = entity.merge_data(host, patch).unwrap_or(false);
    crate::say(
        host,
        &if changed {
            format!("Meatallurgic Generator at {pos:?}: {fluid} {amount}/{TANK_CAPACITY_MB} mB.")
        } else {
            format!("{pos:?} is not a meatallurgic generator.")
        },
    );
}

/// `/industrialforegoing info` for this machine: buffer, tank, bar, rate, facing, slot, time.
pub(crate) fn readout(host: &mut dyn ServerHost, pos: [i32; 3]) -> String {
    let Some(entity) = crate::our_entity(host, pos, BLOCK) else {
        return format!("{pos:?} is not a meatallurgic generator.");
    };
    let Some(data) = entity.data(&*host) else {
        return format!("{pos:?} is not a mod block entity.");
    };
    let energy = read_int(&data, KEY_ENERGY);
    let meat_mb = read_tank(&data);
    let progress = read_opt_int(&data, KEY_PROGRESS).unwrap_or(0);
    let max_progress =
        read_opt_int(&data, KEY_MAX_PROGRESS).unwrap_or(crate::meatallurgic::BAR_MAX_INITIAL);
    let rate = read_opt_int(&data, KEY_RATE).unwrap_or(crate::meatallurgic::RATE_INITIAL);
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
        "Meatallurgic Generator at {pos:?}: {energy}/{CAPACITY_FE} FE, {FUEL_FLUID} {meat_mb}/{TANK_CAPACITY_MB} mB, progress {progress}/{max_progress}, rate {rate} FE/t, facing {facing}, input {input_item}, t={time}"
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
    fn the_meat_tank_fills_and_never_drains() {
        let declared = tanks();
        assert_eq!(declared.tanks, vec![TANK_CAPACITY_MB]);
        assert_eq!(declared.inputs, vec![0]);
        assert!(declared.outputs.is_empty());
        for face in declared.faces {
            assert_eq!(face, vec![0]);
        }
    }

    #[test]
    fn the_one_ingot_slot_reaches_every_face() {
        let declared = container();
        assert_eq!(declared.slots, INPUT_SLOTS);
        assert_eq!(declared.inputs, vec![0]);
        for face in declared.faces {
            assert_eq!(face, vec![0]);
        }
    }

    #[test]
    fn the_meat_tank_round_trips_through_the_saved_compound() {
        let mut nbt = Compound::new();
        assert_eq!(read_tank(&nbt), 0);
        write_tank(&mut nbt, 750);
        assert_eq!(read_tank(&nbt), 750);
        write_tank(&mut nbt, 0);
        assert_eq!(read_tank(&nbt), 0);
    }

    #[test]
    fn an_undeclared_fluid_does_not_count_as_the_meat_tank() {
        let mut entry = Compound::new();
        entry.insert("Fluid".into(), Tag::String("minecraft:lava".into()));
        entry.insert("Amount".into(), Tag::Int(500));
        let mut nbt = Compound::new();
        nbt.insert("fluids".into(), Tag::List(vec![Tag::Compound(entry)]));
        assert_eq!(read_tank(&nbt), 0);
    }

    #[test]
    fn a_broken_machine_with_fuel_or_power_carries_something() {
        let _ = Step::Idle;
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
