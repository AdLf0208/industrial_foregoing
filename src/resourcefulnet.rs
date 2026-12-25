//! The game side of the **Resourceful Furnace** (`ResourcefulFurnaceTile` at `ce2852db`).
//!
//! Upstream's three one-item input slots, three output slots, drain-only 16,000 mB essence tank
//! and 10,000 FE buffer are this module's declarations: the shared 100-tick bar runs the level's
//! own `minecraft:smelting` recipes, read once per recipe-table identity from
//! [`Host::recipes_of_type`](mod_api::Host::recipes_of_type), so a data pack's furnace recipes
//! count too. The pure arithmetic (the bar, the per-slot products, the sequential output fit and
//! the essence) lives in [`crate::resourceful`]; `src/runtime.rs` is untouched.

use std::sync::{Arc, Mutex, OnceLock};

use mod_api::{
    self, BlockEntityPart, BlockEntityTickEvent, BlockEntityTicksEvent, BlockPart, Compound, Host,
    ItemKey, ItemPart, ItemStack, ModContainer, ModEnergyBuffer, ModFluidTanks,
    OnBlockPlacedByEvent, Registrar, ServerHost, StateForPlacementEvent, Tag, UseItemOnEvent,
};
use mod_api::{Direction, FLUIDS, FluidIdentity, HostTransaction};

use crate::resourceful::{
    CAPACITY_FE, ESSENCE, Furnace, INPUT_SLOTS, MAX_PROGRESS, SLOTS, Smelt, Stack, Step,
    TANK_CAPACITY_MB,
};

/// `ModuleResourceProduction.RESOURCEFUL_FURNACE`.
pub const BLOCK: &str = "industrialforegoing:resourceful_furnace";
/// The bare block entity type name; the mod's namespace qualifies it.
pub const ENTITY: &str = "resourceful_furnace";
/// The `minecraft:block_entity_data` id.
pub const ENTITY_ID: &str = "industrialforegoing:resourceful_furnace";
/// `IndustrialBlock.RotationType.FOUR_WAY` property, carried by the jar's blockstate.
pub const SUBFACING: &str = "subfacing";
/// `RecipeUtil.getCookingRecipes(level)`: `RecipeType.SMELTING`.
const RECIPE_TYPE: &str = "minecraft:smelting";
/// Saved keys: the buffer and the rising bar. The tank lives under `fluids`.
const KEY_ENERGY: &str = "energy";
const KEY_PROGRESS: &str = "progress";
/// `minecraft:empty`, a tank's id when it holds nothing.
const EMPTY: &str = "minecraft:empty";
/// The side the tanks are read through (all six reach them).
const READ_FACE: Direction = Direction::Up;

static KIND: OnceLock<mod_api::BlockEntityTypeKey> = OnceLock::new();
static ITEM: OnceLock<ItemKey> = OnceLock::new();

/// The level's smelting recipes, decoded once per table identity.
#[derive(Debug)]
pub(crate) struct Table {
    /// `(id, the file's own allocation)`: a `/reload` that changed the table rebuilds the decode.
    fingerprint: Vec<(String, usize)>,
    /// One rule per usable smelting recipe, in file order.
    rules: Vec<Rule>,
}

/// One `minecraft:smelting` recipe: its ingredient, its product and the numbers the machine reads.
#[derive(Debug)]
struct Rule {
    ingredient: mod_api::Ingredient,
    result: ItemStack,
    experience: f32,
    max_stack: i32,
}

/// The recipe table, as last decoded.
static TABLE: Mutex<Option<Arc<Table>>> = Mutex::new(None);

// ---------------------------------------------------------------------------
// The declarations
// ---------------------------------------------------------------------------

/// Declare everything the game answers for the furnace: the block entity type, its six slots,
/// its 10,000 FE buffer, its 16,000 mB drain-only essence tank and the Part that ticks it.
/// `industrialforegoing:essence` is already a declared fluid key (the dissolution chamber's
/// list), so nothing new is declared here.
pub(crate) fn declare(r: &mut dyn Registrar) {
    let block = r.block_key(BLOCK);
    let item = r.item_key(BLOCK);
    let _ = ITEM.set(item);
    r.item_part(item, FurnaceItem);
    let kind = r.block_entity_type(ENTITY).blocks(&[ENTITY]).build();
    let _ = KIND.set(kind);
    r.block_entity_part(&kind, FurnacePart)
        .expect("the resourceful furnace's Part attaches to the type this mod just declared");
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
}

/// `SidedFluidTankComponent("essence", 16000, …, Action.DRAIN)`: the machine fills it itself and
/// every face may drain it, no face may fill it.
#[must_use]
pub fn tanks() -> ModFluidTanks {
    let all = vec![0usize];
    let mut declared = ModFluidTanks::default();
    declared.tanks = vec![TANK_CAPACITY_MB];
    declared.faces = std::array::from_fn(|_| all.clone());
    declared.outputs = vec![0];
    declared
}

/// The six slots: the three input slots (0–2) a pipe may fill, then the three output slots
/// (3–5) it may only take from. Every face reaches all six, as upstream's sided components do.
#[must_use]
pub fn container() -> ModContainer {
    let all: Vec<usize> = (0..SLOTS).collect();
    let mut declared = ModContainer {
        slots: SLOTS,
        ..ModContainer::default()
    };
    declared.faces = std::array::from_fn(|_| all.clone());
    declared.inputs = (0..INPUT_SLOTS).collect();
    declared.outputs = (INPUT_SLOTS..SLOTS).collect();
    declared
}

/// The four-way placement face from a placer's yaw, as Titanium's `RotationType.FOUR_WAY` sets
/// `subfacing`.
#[must_use]
pub fn subfacing_for_yaw(yaw: f32) -> &'static str {
    crate::facing_for_yaw(yaw)
}

/// The placement rotation and the augment seat, then the block entity's tick.
pub(crate) struct FurnacePart;

#[mod_api::horizon_part]
impl BlockPart for FurnacePart {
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
impl BlockEntityPart for FurnacePart {
    fn block_entity_ticks(&self, _host: &dyn Host, event: &mut BlockEntityTicksEvent<'_>) {
        event.ticks = true;
    }

    /// One server tick: match each input slot against the level's smelting recipes, run the pure
    /// shared bar, and apply `onFinish` when it completes.
    fn block_entity_tick(&self, host: &mut dyn ServerHost, event: &mut BlockEntityTickEvent<'_>) {
        let entity = &mut *event.entity;
        if entity.items.len() < SLOTS {
            entity.items.resize(SLOTS, None);
        }
        let table = recipes(host);
        let matched = match_slots(host, &table, &entity.items);
        let products: [Option<Smelt>; INPUT_SLOTS] = std::array::from_fn(|index| {
            matched[index].map(|rule| {
                let rule = &table.rules[rule];
                Smelt {
                    result: rule.result.item().id(&*host),
                    experience: rule.experience,
                    max_stack: rule.max_stack,
                }
            })
        });
        let mut machine = Furnace::from_saved(
            read_int(&entity.nbt, KEY_ENERGY),
            read_progress(&entity.nbt),
            read_tank(&entity.nbt),
        );
        machine.inputs = stacks(host, &entity.items[..INPUT_SLOTS]);
        machine.outputs = stacks(host, &entity.items[INPUT_SLOTS..SLOTS]);
        if let Step::Completed(done) = machine.tick(crate::read_augments(&entity.nbt), &products) {
            for (slot, processed) in done.processed.iter().enumerate() {
                if !processed {
                    continue;
                }
                entity.items[slot] = None;
                let Some(rule) = matched[slot] else {
                    continue;
                };
                let rule = &table.rules[rule];
                let max = u32::try_from(rule.max_stack).unwrap_or(64);
                let _ = insert_product(
                    &mut entity.items[INPUT_SLOTS..SLOTS],
                    rule.result.clone(),
                    max,
                );
            }
        }
        write_int(&mut entity.nbt, KEY_ENERGY, machine.energy);
        write_int(&mut entity.nbt, KEY_PROGRESS, machine.progress);
        write_tank(&mut entity.nbt, machine.essence_mb);
    }
}

/// `ItemHandlerHelper.insertItem(output, product, false)`: the first output slot, in order,
/// that takes the product (an empty slot, or a stackable one below the item's maximum). What
/// fits nowhere comes back, so the caller never loses it.
fn insert_product(
    outputs: &mut [Option<ItemStack>],
    product: ItemStack,
    max: u32,
) -> Option<ItemStack> {
    for slot in outputs {
        match slot {
            None => {
                *slot = Some(product);
                return None;
            }
            Some(stack)
                if stack.is_stackable_with(&product) && stack.count() + product.count() <= max =>
            {
                if stack.grow(product.count()).is_ok() {
                    return None;
                }
            }
            Some(_) => {}
        }
    }
    Some(product)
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
// The recipe table
// ---------------------------------------------------------------------------

/// The smelting recipes in force, decoded once per table identity: the index this machine reads.
fn recipes(host: &mut dyn ServerHost) -> Arc<Table> {
    let listed = host.recipes_of_type(RECIPE_TYPE);
    let fingerprint: Vec<(String, usize)> = listed
        .iter()
        .map(|recipe| (recipe.id.clone(), Arc::as_ptr(&recipe.json) as usize))
        .collect();
    if let Ok(cached) = TABLE.lock()
        && let Some(table) = cached.as_ref()
        && table.fingerprint == fingerprint
    {
        return Arc::clone(table);
    }
    let table = Arc::new(decode(&*host, &listed, fingerprint));
    if let Ok(mut cached) = TABLE.lock() {
        *cached = Some(Arc::clone(&table));
    }
    table
}

/// Keep every smelting recipe with an ingredient and a product; a file without one is skipped.
fn decode(host: &dyn Host, listed: &[mod_api::Recipe], fingerprint: Vec<(String, usize)>) -> Table {
    let mut rules = Vec::new();
    for recipe in listed {
        let Some(ingredient) = recipe.ingredients.first() else {
            continue;
        };
        let Some(result) = recipe.results.first() else {
            continue;
        };
        let max_stack = host
            .max_stack_size(result.item())
            .and_then(|max| i32::try_from(max).ok())
            .unwrap_or(64);
        rules.push(Rule {
            ingredient: ingredient.clone(),
            result: result.clone(),
            experience: recipe.experience.unwrap_or(0.0),
            max_stack,
        });
    }
    Table { fingerprint, rules }
}

/// The first rule of the table that matches each input slot, as `checkForRecipe` finds it.
fn match_slots(
    host: &mut dyn ServerHost,
    table: &Table,
    items: &[Option<ItemStack>],
) -> [Option<usize>; INPUT_SLOTS] {
    std::array::from_fn(|slot| {
        let stack = items.get(slot).and_then(Option::as_ref)?;
        matching(host, &table.rules, stack)
    })
}

/// The first rule whose ingredient tests `stack`. A plain ingredient (an item, a list or an
/// expanded tag) matches its item set in mod memory; one with a custom predicate, a NeoForge
/// shape or a component rule asks the game.
fn matching(host: &mut dyn ServerHost, rules: &[Rule], stack: &ItemStack) -> Option<usize> {
    let id = stack.item().id(&*host);
    for (index, rule) in rules.iter().enumerate() {
        let simple = rule.ingredient.custom.is_none()
            && rule.ingredient.children.is_none()
            && rule.ingredient.rule.is_none();
        let matched = if simple {
            rule.ingredient.items.contains(&id)
        } else {
            rule.ingredient.test(&*host, stack)
        };
        if matched {
            return Some(index);
        }
    }
    None
}

// ---------------------------------------------------------------------------
// The item
// ---------------------------------------------------------------------------

/// The machine's item: a broken one carries its buffer, bar, tank and augments back.
pub(crate) struct FurnaceItem;

#[mod_api::horizon_part]
impl ItemPart for FurnaceItem {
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
        let essence = read_tank(&saved);
        if !(0..=TANK_CAPACITY_MB).contains(&essence) {
            write_tank(&mut patch, essence.clamp(0, TANK_CAPACITY_MB));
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

/// The essence tank in the pin's shape (one `{Fluid, Amount}` per tank): the amount of the entry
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
        if fluid.to_string_lossy() != ESSENCE {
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
        Tag::String(if mb > 0 { ESSENCE } else { EMPTY }.into()),
    );
    entry.insert("Amount".into(), Tag::Int(mb));
    nbt.insert("fluids".into(), Tag::List(vec![Tag::Compound(entry)]));
}

/// FE, essence, a part-way bar or a seated augment give the broken machine something to carry.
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
        Tag::String(if mb > 0 { ESSENCE } else { EMPTY }.into()),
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

/// `/industrialforegoing fluid <pos> essence <amount>`: seed the tank through the same
/// `/data merge block` path every machine's harness uses (a mod fluid has no capability insert).
pub(crate) fn set_fluid(host: &mut dyn ServerHost, pos: [i32; 3], fluid: &str, amount: i32) {
    let Some(entity) = crate::our_entity(host, pos, BLOCK) else {
        crate::say(host, &format!("{pos:?} is not a resourceful furnace."));
        return;
    };
    if fluid != ESSENCE {
        crate::say(
            host,
            "a resourceful furnace's tank only holds industrialforegoing:essence.",
        );
        return;
    }
    let mut patch = Compound::new();
    write_tank(&mut patch, amount.clamp(0, TANK_CAPACITY_MB));
    let changed = entity.merge_data(host, patch).unwrap_or(false);
    crate::say(
        host,
        &if changed {
            format!(
                "Resourceful Furnace at {pos:?}: {fluid} {}/{} mB.",
                amount.clamp(0, TANK_CAPACITY_MB),
                TANK_CAPACITY_MB
            )
        } else {
            format!("{pos:?} is not a resourceful furnace.")
        },
    );
}

/// `/industrialforegoing drain`: take the essence out through the declared capability, which is
/// what makes the tank a handler rather than a private counter.
pub(crate) fn drain(host: &mut dyn ServerHost, pos: [i32; 3], amount: i32) {
    let want = u32::try_from(amount.max(0)).unwrap_or(u32::MAX);
    let answer = host
        .transaction::<String, ()>(|host, tx| {
            let Some(level) = host.level(host.dimension()) else {
                return Ok(format!(
                    "Resourceful Furnace at {pos:?}: no drainable fluid."
                ));
            };
            let Some(tanks) = level.capability(host, &FLUIDS, pos, Some(READ_FACE)) else {
                return Ok(format!(
                    "Resourceful Furnace at {pos:?}: no drainable fluid."
                ));
            };
            let Some(resource) = tanks.resource(host, 0) else {
                return Ok(format!(
                    "Resourceful Furnace at {pos:?}: no drainable fluid."
                ));
            };
            let taken = tanks.extract(host, tx, 0, &resource, want);
            if taken == 0 {
                return Ok(format!(
                    "Resourceful Furnace at {pos:?}: no drainable fluid."
                ));
            }
            let name = match resource.fluid() {
                FluidIdentity::Resolved(fluid) => fluid.id(host),
                FluidIdentity::Unresolved(fluid) => fluid.id(host),
                _ => "an unknown fluid".to_owned(),
            };
            Ok(format!(
                "Resourceful Furnace at {pos:?}: drained {taken} mB of {name}."
            ))
        })
        .unwrap_or_else(|()| format!("{pos:?} is not a resourceful furnace."));
    crate::say(host, &answer);
}

/// `/industrialforegoing info` for this machine: the buffer, the saved tank and the declared
/// capability, the bar, the six slots, the facing and the game time.
pub(crate) fn readout(host: &mut dyn ServerHost, pos: [i32; 3]) -> String {
    let Some(entity) = crate::our_entity(host, pos, BLOCK) else {
        return format!("{pos:?} is not a resourceful furnace.");
    };
    let Some(data) = entity.data(&*host) else {
        return format!("{pos:?} is not a mod block entity.");
    };
    let energy = read_int(&data, KEY_ENERGY);
    let essence = read_tank(&data);
    let progress = read_progress(&data).unwrap_or(0);
    let augments = crate::read_augments(&data);
    let (cap_fluid, cap_mb) = capability_tank(host, pos);
    let inputs = slot_list(host, entity, 0..INPUT_SLOTS);
    let outputs = slot_list(host, entity, INPUT_SLOTS..SLOTS);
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
        "Resourceful Furnace at {pos:?}: {energy}/{CAPACITY_FE} FE, essence {essence}/{TANK_CAPACITY_MB} mB, capability {cap_fluid} {cap_mb} mB, progress {progress}/{}, facing {facing}, inputs {inputs}, outputs {outputs}, augments speed {} efficiency {:.2}, t={time}",
        Furnace::bar_length(augments),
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
    fn the_essence_tank_is_drain_only() {
        let declared = tanks();
        assert_eq!(declared.tanks, vec![TANK_CAPACITY_MB]);
        assert_eq!(declared.inputs, Vec::<usize>::new());
        assert_eq!(declared.outputs, vec![0]);
        for face in declared.faces {
            assert_eq!(face, vec![0]);
        }
    }

    #[test]
    fn the_six_slots_are_three_inputs_and_three_outputs() {
        let declared = container();
        assert_eq!(declared.slots, SLOTS);
        assert_eq!(declared.inputs, vec![0, 1, 2]);
        assert_eq!(declared.outputs, vec![3, 4, 5]);
        for face in declared.faces {
            assert_eq!(face, (0..SLOTS).collect::<Vec<_>>());
        }
    }

    #[test]
    fn the_tank_round_trips_through_the_saved_compound() {
        let mut nbt = Compound::new();
        assert_eq!(read_tank(&nbt), 0);
        write_tank(&mut nbt, 14);
        assert_eq!(read_tank(&nbt), 14);
        write_tank(&mut nbt, TANK_CAPACITY_MB + 1);
        assert_eq!(read_tank(&nbt), TANK_CAPACITY_MB);
        write_tank(&mut nbt, 0);
        assert_eq!(read_tank(&nbt), 0);
    }

    #[test]
    fn an_undeclared_fluid_does_not_count_as_essence() {
        let mut entry = Compound::new();
        entry.insert("Fluid".into(), Tag::String("minecraft:water".into()));
        entry.insert("Amount".into(), Tag::Int(500));
        let mut nbt = Compound::new();
        nbt.insert("fluids".into(), Tag::List(vec![Tag::Compound(entry)]));
        assert_eq!(read_tank(&nbt), 0);
    }

    #[test]
    fn a_broken_machine_with_power_or_essence_carries_something() {
        let mut saved = Compound::new();
        assert!(!has_contents(&saved));
        write_tank(&mut saved, 14);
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
