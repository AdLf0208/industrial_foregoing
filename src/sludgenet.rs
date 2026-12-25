//! The game side of the **Sludge Refiner** (`SludgeRefinerTile` at `ce2852db`).
//!
//! Upstream's fill-only 8,000 mB sludge tank, 15-slot output container and 10,000 FE buffer are
//! this module's declarations: the shared 100-tick bar runs while the tank holds 500 mB, and a
//! completion draws one item from the `industrialforegoing:sludge` item tag
//! (`IndustrialTags.Items.SLUDGE_OUTPUT`, read through the world's merged tags), drains exactly
//! 500 mB and inserts one when the output has room. The pure arithmetic (the bar, the gate, the
//! output fit) lives in [`crate::sludge`]; `src/runtime.rs` is untouched.

use std::collections::BTreeMap;
use std::sync::{Mutex, OnceLock};

use mod_api::{
    self, BlockEntityPart, BlockEntityTickEvent, BlockEntityTicksEvent, BlockPart, Compound, Host,
    ItemKey, ItemPart, ItemStack, ModContainer, ModEnergyBuffer, ModFluidTanks,
    OnBlockPlacedByEvent, RandomSource, Registrar, ServerHost, StateForPlacementEvent, Tag,
    UseItemOnEvent,
};
use mod_api::{Direction, FLUIDS, FluidIdentity};

use crate::sludge::{
    CAPACITY_FE, Completion, MAX_PROGRESS, OUTPUT_SLOTS, Pick, Refiner, SLUDGE, Stack, Step,
    TANK_CAPACITY_MB,
};

/// `ModuleResourceProduction.SLUDGE_REFINER`.
pub const BLOCK: &str = "industrialforegoing:sludge_refiner";
/// The bare block entity type name; the mod's namespace qualifies it.
pub const ENTITY: &str = "sludge_refiner";
/// The `minecraft:block_entity_data` id.
pub const ENTITY_ID: &str = "industrialforegoing:sludge_refiner";
/// `IndustrialBlock.RotationType.FOUR_WAY` property, carried by the jar's blockstate.
pub const SUBFACING: &str = "subfacing";
/// `IndustrialTags.Items.SLUDGE_OUTPUT`: the tag the completion draws its one item from.
pub const SLUDGE_OUTPUT_TAG: &str = "industrialforegoing:sludge";
/// Saved keys: the buffer and the rising bar. The tank lives under `fluids`.
const KEY_ENERGY: &str = "energy";
const KEY_PROGRESS: &str = "progress";
/// `minecraft:empty`, a tank's id when it holds nothing.
const EMPTY: &str = "minecraft:empty";
/// The side the tank is read through (all six reach it).
const READ_FACE: Direction = Direction::Up;

static KIND: OnceLock<mod_api::BlockEntityTypeKey> = OnceLock::new();
static ITEM: OnceLock<ItemKey> = OnceLock::new();

// ---------------------------------------------------------------------------
// The harness's pinned tag draw
// ---------------------------------------------------------------------------

/// A machine by position and dimension: the key of everything this module keeps outside the save.
type Place = ([i32; 3], String);

/// The tag index `/industrialforegoing pick` pinned, one per position, spent by the next draw.
/// Without one the draw comes from the level's own random stream, as the jar's does.
static PINNED_PICK: Mutex<BTreeMap<Place, usize>> = Mutex::new(BTreeMap::new());

/// Pin this position's next tag draw to `index`.
pub(crate) fn pin_pick(dimension: &str, pos: [i32; 3], index: usize) {
    if let Ok(mut pinned) = PINNED_PICK.lock() {
        pinned.insert((pos, dimension.to_owned()), index);
    }
}

/// The pinned index for this draw, once, or `None`.
fn take_pinned(dimension: &str, pos: [i32; 3]) -> Option<usize> {
    PINNED_PICK
        .lock()
        .ok()
        .and_then(|mut pinned| pinned.remove(&(pos, dimension.to_owned())))
}

// ---------------------------------------------------------------------------
// The declarations
// ---------------------------------------------------------------------------

/// Declare everything the game answers for the refiner: the block entity type, its 15 output
/// slots, its 10,000 FE buffer, its fill-only 8,000 mB sludge tank and the Part that ticks it.
/// `industrialforegoing:sludge` is declared here so the tank can hold it and the readout can
/// name it.
pub(crate) fn declare(r: &mut dyn Registrar) {
    let block = r.block_key(BLOCK);
    let item = r.item_key(BLOCK);
    let _ = ITEM.set(item);
    r.item_part(item, RefinerItem);
    let kind = r.block_entity_type(ENTITY).blocks(&[ENTITY]).build();
    let _ = KIND.set(kind);
    r.block_entity_part(&kind, RefinerPart)
        .expect("the sludge refiner's Part attaches to the type this mod just declared");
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
        SLUDGE
            .strip_prefix("industrialforegoing:")
            .unwrap_or(SLUDGE),
    );
}

/// `SidedFluidTankComponent("sludge", 8000, …)` with `Action.FILL`: every face may fill it, no
/// face may drain it. Its validator (sludge only) has no pin expression, recorded as a deviation.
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

/// The fifteen output slots: `SidedInventoryComponent("output", …, 5 * 3, 1)` with an input
/// filter that refuses everything, so a pipe may only take from them.
#[must_use]
pub fn container() -> ModContainer {
    let all: Vec<usize> = (0..OUTPUT_SLOTS).collect();
    let mut container = ModContainer {
        slots: OUTPUT_SLOTS,
        ..ModContainer::default()
    };
    container.faces = std::array::from_fn(|_| all.clone());
    container.outputs = all;
    container
}

/// The four-way placement face from a placer's yaw, as Titanium's `RotationType.FOUR_WAY` sets
/// `subfacing`.
#[must_use]
pub fn subfacing_for_yaw(yaw: f32) -> &'static str {
    crate::facing_for_yaw(yaw)
}

/// The placement rotation and the augment seat, then the block entity's tick.
pub(crate) struct RefinerPart;

#[mod_api::horizon_part]
impl BlockPart for RefinerPart {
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
impl BlockEntityPart for RefinerPart {
    fn block_entity_ticks(&self, _host: &dyn Host, event: &mut BlockEntityTicksEvent<'_>) {
        event.ticks = true;
    }

    /// One server tick: read the machine, draw the tag item, run the pure shared bar, and insert
    /// the drawn item when it completed.
    fn block_entity_tick(&self, host: &mut dyn ServerHost, event: &mut BlockEntityTickEvent<'_>) {
        let pos = event.pos;
        let dimension = host.dimension().to_owned();
        let entity = &mut *event.entity;
        // A container the save left short comes back short: pad the view so the fifteen output
        // slots are always the declared ones.
        if entity.items.len() < OUTPUT_SLOTS {
            entity.items.resize(OUTPUT_SLOTS, None);
        }
        let mut machine = Refiner::from_saved(
            read_int(&entity.nbt, KEY_ENERGY),
            read_progress(&entity.nbt),
            read_tank(&entity.nbt),
        );
        machine.outputs = stacks(host, &entity.items[..OUTPUT_SLOTS]);
        // `getRandomElementOf(tag, level.random)` is `onFinish`'s draw: the closure spends it
        // once, only at the completion, and even when the item fits nowhere.
        let augments = crate::read_augments(&entity.nbt);
        let draw = || pick_item(host, &dimension, pos).map(|(_, pick)| pick);
        let step = machine.tick(augments, draw);
        if let Step::Completed(Completion::Refined { slot, id }) = step {
            let key = mod_api::Identifier::parse(id.as_str())
                .ok()
                .and_then(|id| host.item_key(&id));
            if let Some(key) = key
                && let Some(product) = ItemStack::new(key, 1)
            {
                match &mut entity.items[slot] {
                    Some(stack) => {
                        let _ = stack.grow(product.count());
                    }
                    empty => *empty = Some(product),
                }
            }
        }
        write_int(&mut entity.nbt, KEY_ENERGY, machine.energy);
        write_int(&mut entity.nbt, KEY_PROGRESS, machine.progress);
        write_tank(&mut entity.nbt, machine.tank_mb);
    }
}

/// The item this completion drew: its key (for the real stack) and the pure rules' pick.
fn pick_item(host: &mut dyn ServerHost, dimension: &str, pos: [i32; 3]) -> Option<(ItemKey, Pick)> {
    let id = mod_api::Identifier::parse(SLUDGE_OUTPUT_TAG).ok()?;
    let key = host.tags().key(&id)?;
    let items = host.tags().items(key)?;
    if items.is_empty() {
        return None;
    }
    let index = draw_index(host, dimension, pos, items.len());
    let item = items[index % items.len()];
    let max_stack = host
        .max_stack_size(item)
        .and_then(|max| i32::try_from(max).ok())
        .unwrap_or(64);
    Some((
        item,
        Pick {
            id: item.id(&*host),
            max_stack,
        },
    ))
}

/// This draw's index into the tag: the pin, else `level.random.nextInt(size)`.
fn draw_index(host: &mut dyn ServerHost, dimension: &str, pos: [i32; 3], size: usize) -> usize {
    if let Some(index) = take_pinned(dimension, pos) {
        return index;
    }
    let Ok(bound) = i32::try_from(size) else {
        return 0;
    };
    let Some(level) = host.level(host.dimension()) else {
        return 0;
    };
    // `Level.random.nextInt(bound)`: a bound of at least 1, so the draw is `0..bound`.
    let draw = level.with_random(host, |random| random.next_int_bound(bound));
    draw.and_then(Result::ok).unwrap_or(0).max(0) as usize
}

/// The slots as the pure rules' stacks: the item id and the count.
fn stacks<const N: usize>(
    host: &mut dyn ServerHost,
    items: &[Option<ItemStack>],
) -> [Option<Stack>; N] {
    std::array::from_fn(|index| {
        items.get(index).and_then(Option::as_ref).map(|stack| {
            Stack::new(
                stack.item().id(&*host),
                i32::try_from(stack.count()).unwrap_or(i32::MAX),
            )
        })
    })
}

// ---------------------------------------------------------------------------
// The item
// ---------------------------------------------------------------------------

/// The machine's item: a broken one carries its buffer, bar, tank and augments back.
pub(crate) struct RefinerItem;

#[mod_api::horizon_part]
impl ItemPart for RefinerItem {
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
        let sludge = read_tank(&saved);
        if !(0..=TANK_CAPACITY_MB).contains(&sludge) {
            write_tank(&mut patch, sludge.clamp(0, TANK_CAPACITY_MB));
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

/// The sludge tank in the pin's shape (one `{Fluid, Amount}` per tank): the amount of the entry
/// that names this machine's fluid.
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
        if fluid.to_string_lossy() != SLUDGE {
            continue;
        }
        if let Some(Tag::Int(amount)) = tank.get(&"Amount".into()) {
            return *amount;
        }
    }
    0
}

/// Write the one tank back in the pin's shape.
pub fn write_tank(nbt: &mut Compound, mb: i32) {
    let mb = mb.clamp(0, TANK_CAPACITY_MB);
    let mut entry = Compound::new();
    entry.insert(
        "Fluid".into(),
        Tag::String(if mb > 0 { SLUDGE } else { EMPTY }.into()),
    );
    entry.insert("Amount".into(), Tag::Int(mb));
    nbt.insert("fluids".into(), Tag::List(vec![Tag::Compound(entry)]));
}

/// FE, sludge, a part-way bar or a seated augment give the broken machine something to carry.
pub(crate) fn has_contents(saved: &Compound) -> bool {
    read_int(saved, KEY_ENERGY) > 0
        || read_tank(saved) > 0
        || read_progress(saved).is_some_and(|progress| progress != 0)
        || crate::has_seated_augment(saved)
}

/// The `minecraft:block_entity_data` payload a broken machine's item carries: a **fresh
/// allowlist** of the machine's own keys, never the snapshot. The engine spills the container's
/// slots beside the block, so a payload holding `Items` would duplicate every stack.
#[must_use]
pub(crate) fn carried_patch(saved: &Compound) -> Compound {
    let mut payload = Compound::new();
    payload.insert("id".into(), Tag::String(ENTITY_ID.into()));
    payload.insert(KEY_ENERGY.into(), Tag::Int(read_int(saved, KEY_ENERGY)));
    payload.insert(
        KEY_PROGRESS.into(),
        Tag::Int(read_progress(saved).unwrap_or(0)),
    );
    let mut tank = Compound::new();
    let mb = read_tank(saved);
    tank.insert(
        "Fluid".into(),
        Tag::String(if mb > 0 { SLUDGE } else { EMPTY }.into()),
    );
    tank.insert("Amount".into(), Tag::Int(mb));
    payload.insert("fluids".into(), Tag::List(vec![Tag::Compound(tank)]));
    if let Some(augments) = crate::carried_augment_slots(saved) {
        payload.insert("augments".into(), augments);
    }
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

/// `/industrialforegoing sludge <pos> <amount>`: seed the tank through the same
/// `/data merge block` path every machine's harness uses (a mod fluid has no capability insert).
pub(crate) fn set_fluid(host: &mut dyn ServerHost, pos: [i32; 3], amount: i32) {
    let Some(entity) = crate::our_entity(host, pos, BLOCK) else {
        crate::say(host, &format!("{pos:?} is not a sludge refiner."));
        return;
    };
    let amount = amount.clamp(0, TANK_CAPACITY_MB);
    let mut patch = Compound::new();
    write_tank(&mut patch, amount);
    let changed = entity.merge_data(host, patch).unwrap_or(false);
    crate::say(
        host,
        &if changed {
            format!("Sludge Refiner at {pos:?}: {SLUDGE} {amount}/{TANK_CAPACITY_MB} mB.")
        } else {
            format!("{pos:?} is not a sludge refiner.")
        },
    );
}

/// `/industrialforegoing info` for this machine: the buffer, the saved tank and the declared
/// capability, the bar, the fifteen output slots, the facing and the game time.
pub(crate) fn readout(host: &mut dyn ServerHost, pos: [i32; 3]) -> String {
    let Some(entity) = crate::our_entity(host, pos, BLOCK) else {
        return format!("{pos:?} is not a sludge refiner.");
    };
    let Some(data) = entity.data(&*host) else {
        return format!("{pos:?} is not a mod block entity.");
    };
    let energy = read_int(&data, KEY_ENERGY);
    let sludge = read_tank(&data);
    let progress = read_progress(&data).unwrap_or(0);
    let augments = crate::read_augments(&data);
    let (cap_fluid, cap_mb) = capability_tank(host, pos);
    let outputs = slot_list(host, entity, 0..OUTPUT_SLOTS);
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
        "Sludge Refiner at {pos:?}: {energy}/{CAPACITY_FE} FE, sludge {sludge}/{TANK_CAPACITY_MB} mB, capability {cap_fluid} {cap_mb} mB, progress {progress}/{}, facing {facing}, outputs {outputs}, augments speed {} efficiency {:.2}, t={time}",
        Refiner::bar_length(augments),
        augments.speed,
        augments.efficiency,
    )
}

/// The tank as the declared capability reports it: its fluid id and amount.
fn capability_tank(host: &mut dyn ServerHost, pos: [i32; 3]) -> (String, i32) {
    let Some(level) = host.level(host.dimension()) else {
        return ("empty".to_owned(), 0);
    };
    let Some(tanks) = level.capability(host, &FLUIDS, pos, Some(READ_FACE)) else {
        return ("empty".to_owned(), 0);
    };
    let Some(resource) = tanks.resource(host, 0) else {
        return ("empty".to_owned(), 0);
    };
    let name = match resource.fluid() {
        FluidIdentity::Resolved(fluid) => fluid.id(host),
        FluidIdentity::Unresolved(fluid) => fluid.id(host),
        _ => "empty".to_owned(),
    };
    let amount = i32::try_from(tanks.amount(host, 0)).unwrap_or(i32::MAX);
    (name, amount)
}

/// The slots in `range` as `id xN` or `empty`, comma separated.
fn slot_list(
    host: &mut dyn ServerHost,
    entity: mod_api::BlockEntityRef,
    range: std::ops::Range<usize>,
) -> String {
    let mut parts = Vec::new();
    for slot in range {
        let index = u32::try_from(slot).unwrap_or(u32::MAX);
        let part = match entity.item_slot(&*host, index) {
            Ok(Some(stack)) => format!("{} x{}", stack.item().id(&*host), stack.count()),
            _ => "empty".to_owned(),
        };
        parts.push(part);
    }
    parts.join(",")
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
    fn the_sludge_tank_is_fill_only() {
        let declared = tanks();
        assert_eq!(declared.tanks, vec![TANK_CAPACITY_MB]);
        assert_eq!(declared.inputs, vec![0]);
        assert_eq!(declared.outputs, Vec::<usize>::new());
        for face in declared.faces {
            assert_eq!(face, vec![0]);
        }
    }

    #[test]
    fn the_fifteen_slots_are_all_outputs() {
        let declared = container();
        assert_eq!(declared.slots, OUTPUT_SLOTS);
        assert_eq!(declared.inputs, Vec::<usize>::new());
        assert_eq!(declared.outputs, (0..OUTPUT_SLOTS).collect::<Vec<_>>());
        for face in declared.faces {
            assert_eq!(face, (0..OUTPUT_SLOTS).collect::<Vec<_>>());
        }
    }

    #[test]
    fn the_tank_round_trips_through_the_saved_compound() {
        let mut nbt = Compound::new();
        assert_eq!(read_tank(&nbt), 0);
        write_tank(&mut nbt, 500);
        assert_eq!(read_tank(&nbt), 500);
        write_tank(&mut nbt, TANK_CAPACITY_MB + 1);
        assert_eq!(read_tank(&nbt), TANK_CAPACITY_MB);
        write_tank(&mut nbt, 0);
        assert_eq!(read_tank(&nbt), 0);
    }

    #[test]
    fn an_undeclared_fluid_does_not_count_as_sludge() {
        let mut entry = Compound::new();
        entry.insert("Fluid".into(), Tag::String("minecraft:water".into()));
        entry.insert("Amount".into(), Tag::Int(500));
        let mut nbt = Compound::new();
        nbt.insert("fluids".into(), Tag::List(vec![Tag::Compound(entry)]));
        assert_eq!(read_tank(&nbt), 0);
    }

    #[test]
    fn a_broken_machine_with_power_or_sludge_carries_something() {
        let mut saved = Compound::new();
        assert!(!has_contents(&saved));
        write_tank(&mut saved, crate::sludge::SLUDGE_MB_PER_OPERATION);
        assert!(has_contents(&saved));
        let payload = carried_patch(&saved);
        let data = payload.get(&"minecraft:block_entity_data".into());
        let Some(Tag::Compound(data)) = data else {
            panic!("the carried payload has no block_entity_data");
        };
        assert_eq!(data.get(&"id".into()), Some(&Tag::String(ENTITY_ID.into())));
        assert!(
            data.get(&"Items".into()).is_none(),
            "the payload never carries the container's slots"
        );
    }
}
