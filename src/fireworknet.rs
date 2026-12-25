//! The game side of the **Rocket (Firework) Mycelial Generator** (`MycelialGeneratorTile` +
//! `FireworkGeneratorType` at `ce2852db`).
//!
//! Upstream the tile is one of sixteen generator tiers sharing Titanium's `GeneratorTile`: a
//! 100,000 FE buffer it fills (receive 0, extract up to capacity a tick into neighbours) and one
//! fuel slot whose predicate is component presence — the rocket item **and** a present
//! `minecraft:fireworks` component. Every generating tick adds the burn's computed rate
//! (60 FE/t for a plain rocket); the fuel item is shrunk from the slot when the bar starts, with
//! no crafting-remainder branch (upstream `FireworkGeneratorType` shrinks by one). The glue
//! resolves the rocket's *effective* component — its own patch value unless the patch removes
//! it, else the item's default `Fireworks(1, [])` — and asks the pure `calculate` for the pair.
//! The pure arithmetic lives in [`crate::firework`]; `src/runtime.rs` is untouched.

use std::sync::OnceLock;

use mod_api::{
    self, ActiveEffect, BlockEntityPart, BlockEntityTickEvent, BlockEntityTicksEvent, BlockPart,
    Compound, Host, ItemKey, ItemPart, ItemStack, ModContainer, ModEnergyBuffer,
    OnBlockPlacedByEvent, Registrar, ServerHost, StateForPlacementEvent, Tag,
};

use crate::firework::{CAPACITY_FE, EXTRACTING_FE, INPUT_SLOTS, Machine, Step};

/// `ModuleGenerator.MYCELIAL_GENERATORS` entry for the rocket type: `"mycelial_" + "rocket"`.
pub const BLOCK: &str = "industrialforegoing:mycelial_rocket";
/// The bare block entity type name; the mod's namespace qualifies it.
pub const ENTITY: &str = "mycelial_rocket";
/// The `minecraft:block_entity_data` id.
pub const ENTITY_ID: &str = "industrialforegoing:mycelial_rocket";
/// `IndustrialBlock.RotationType.FOUR_WAY` property, carried by the jar's blockstate.
pub const SUBFACING: &str = "subfacing";
/// Saved keys: the buffer, the counting-down bar and its length, and `powerGeneration`.
const KEY_ENERGY: &str = "energy";
const KEY_PROGRESS: &str = "progress";
const KEY_MAX_PROGRESS: &str = "max_progress";
const KEY_RATE: &str = "rate";

static KIND: OnceLock<mod_api::BlockEntityTypeKey> = OnceLock::new();
static ITEM: OnceLock<ItemKey> = OnceLock::new();

/// Declare the block entity type, its extract-only 100,000 FE buffer, its one-slot container,
/// the four-way placement Part and the tick. SLOT-only tier: no tank is declared.
pub(crate) fn declare(r: &mut dyn Registrar) {
    let block = r.block_key(BLOCK);
    let item = r.item_key(BLOCK);
    let _ = ITEM.set(item);
    r.item_part(item, FireworkItem);
    let kind = r.block_entity_type(ENTITY).blocks(&[ENTITY]).build();
    let _ = KIND.set(kind);
    r.block_entity_part(&kind, FireworkPart)
        .expect("the rocket generator's Part attaches to the type this mod just declared");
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
pub(crate) struct FireworkPart;

#[mod_api::horizon_part]
impl BlockPart for FireworkPart {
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
impl BlockEntityPart for FireworkPart {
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
        // `FireworkGeneratorType.onTick` (deviation 132, slice 47): due judged
        // on the pre-tick bar — burning or able to start, smart gate passing —
        // every fifth game tick. The effect itself runs after the write-back.
        let aura_due = {
            let level = host.level(host.dimension());
            let time = level.as_ref().and_then(|level| level.game_time(&*host));
            time.is_some_and(|t| machine.aura_due(fuel, t))
        };
        if machine.progress != 0 && machine.has_room() {
            crate::reactornet::note_running(host, event.pos, "rocket");
        }
        if let Step::Generating(Some(burn)) = machine.tick(fuel)
            && burn.consumed
            && let Some(stack) = entity.items[0].take()
        {
            // `FireworkGeneratorType.getTimeAndPowerGeneration` shrinks by one;
            // upstream takes no crafting remainder here.
            entity.items[0] = stack.shrink(1);
        }
        write_int(&mut entity.nbt, KEY_ENERGY, machine.energy);
        write_int(&mut entity.nbt, KEY_PROGRESS, machine.progress);
        write_int(&mut entity.nbt, KEY_MAX_PROGRESS, machine.max_progress);
        write_int(&mut entity.nbt, KEY_RATE, machine.rate);
        if aura_due {
            levitation_aura(host, event.pos);
        }
    }
}

/// `FireworkGeneratorType.onTick`: levitation (10 ticks, amplifier 2) to every
/// living entity in the ±3 box. Vanilla's three-argument `MobEffectInstance`
/// flags are ambient false, visible and shown.
fn levitation_aura(host: &mut dyn ServerHost, pos: [i32; 3]) {
    let Some(level) = host.level(host.dimension()) else {
        return;
    };
    let (min, max) = crate::firework::aura_box(pos);
    let Some(entities) = level.entities_in(&*host, min, max) else {
        return;
    };
    let Some(key) = host.effect_key(crate::firework::LEVITATION_ID) else {
        return;
    };
    let effect = ActiveEffect::new(
        key,
        crate::firework::AURA_DURATION,
        crate::firework::AURA_AMPLIFIER,
        false,
        true,
        true,
    );
    for entity in entities {
        let Some(living) = host.living(entity) else {
            continue;
        };
        if !living.alive(&*host).unwrap_or(false) {
            continue;
        }
        let _ = living.add_effect(host, &effect);
    }
}

/// The slot item's fuel row: the predicate is component presence, so the glue resolves the
/// rocket key through the registry (the port's `item_key` precedent), reads the stack's
/// *effective* fireworks component, and asks the pure `calculate` for that row.
fn fuel_of(host: &dyn Host, stack: Option<&ItemStack>) -> Option<crate::firework::Fuel> {
    let stack = stack?;
    let key = host.item_key(&mod_api::Identifier::parse(crate::firework::ROCKET_ID).ok()?)?;
    if stack.item() != key {
        return None;
    }
    crate::firework::fuel_for(effective_fireworks(host, stack).as_ref())
}

/// The stack's effective `minecraft:fireworks` component: its own patch value
/// when it has one, nothing when the patch removes the component, else the
/// rocket item's declared default (`Fireworks(1, [])`, the augment precedent's
/// `item_default_component` read). A plain rocket therefore carries the
/// component as the prototype, exactly as vanilla's `has(FIREWORKS)` sees it.
fn effective_fireworks(
    host: &dyn Host,
    stack: &ItemStack,
) -> Option<crate::firework::FireworksData> {
    let patch = stack.components().map(|components| components.as_nbt());
    if let Some(patch) = patch {
        let removed = format!("!{}", crate::firework::FIREWORKS_COMPONENT);
        if patch.contains_key(&removed.as_str().into()) {
            return None;
        }
        if let Some(tag) = patch.get(&crate::firework::FIREWORKS_COMPONENT.into()) {
            return fireworks_data(tag);
        }
    }
    let default =
        host.item_default_component(stack.item(), crate::firework::FIREWORKS_COMPONENT)?;
    fireworks_data(&default)
}

/// A fireworks component tag as [`crate::firework::FireworksData`]: the flight
/// duration (absent reads 0, as the vanilla codec's default) and each explosion
/// compound's shape, colour counts and trail/twinkle flags.
fn fireworks_data(tag: &Tag) -> Option<crate::firework::FireworksData> {
    let Tag::Compound(component) = tag else {
        return None;
    };
    let flight = int(component.get(&"flight_duration".into())).unwrap_or(0);
    let explosions = match component.get(&"explosions".into()) {
        Some(Tag::List(list)) => list.iter().filter_map(explosion_data).collect(),
        _ => Vec::new(),
    };
    Some(crate::firework::FireworksData { flight, explosions })
}

/// One explosion compound as the pure table reads it; a non-compound entry is
/// left out, as the pin's own explosion decode leaves a malformed entry's
/// fields at their defaults.
fn explosion_data(tag: &Tag) -> Option<crate::firework::Explosion> {
    let Tag::Compound(component) = tag else {
        return None;
    };
    let shape = component
        .get(&"shape".into())
        .and_then(|tag| match tag {
            Tag::String(name) => Some(crate::firework::Shape::from_name(&name.to_string_lossy())),
            _ => None,
        })
        .unwrap_or(crate::firework::Shape::Default);
    Some(crate::firework::Explosion {
        shape,
        colors: count(component.get(&"colors".into())),
        fade_colors: count(component.get(&"fade_colors".into())),
        trail: flag(component.get(&"has_trail".into())),
        twinkle: flag(component.get(&"has_twinkle".into())),
    })
}

/// How many entries a colour list carries (`colors`/`fade_colors`): a list
/// tag's length, or an array tag's, as the component codec accepts either.
fn count(tag: Option<&Tag>) -> u32 {
    match tag {
        Some(Tag::List(list)) => list.len() as u32,
        Some(Tag::IntArray(values)) => values.len() as u32,
        Some(Tag::ByteArray(values)) => values.len() as u32,
        Some(Tag::LongArray(values)) => values.len() as u32,
        _ => 0,
    }
}

/// A boolean component field (`has_trail`/`has_twinkle`): any nonzero numeric
/// tag, as the pin's component bool decode accepts.
fn flag(tag: Option<&Tag>) -> bool {
    int(tag).is_some_and(|value| value != 0)
}

/// A numeric tag as `i32` (byte, short, int or long), else `None`.
fn int(tag: Option<&Tag>) -> Option<i32> {
    match tag {
        Some(Tag::Byte(value)) => Some(i32::from(*value)),
        Some(Tag::Short(value)) => Some(i32::from(*value)),
        Some(Tag::Int(value)) => Some(*value),
        Some(Tag::Long(value)) => i32::try_from(*value).ok(),
        _ => None,
    }
}

/// The machine's item: a broken one carries its buffer, bar and rate back.
pub(crate) struct FireworkItem;

#[mod_api::horizon_part]
impl ItemPart for FireworkItem {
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
                crate::firework::BAR_MAX_INITIAL,
            );
        }
        if let Some(rate) = read_opt_int(&saved, KEY_RATE)
            && rate < 0
        {
            write_int(&mut patch, KEY_RATE, crate::firework::RATE_INITIAL);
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
        || read_opt_int(saved, KEY_RATE).is_some_and(|rate| rate != crate::firework::RATE_INITIAL)
        || read_opt_int(saved, KEY_MAX_PROGRESS)
            .is_some_and(|max| max != crate::firework::BAR_MAX_INITIAL)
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
        return format!("{pos:?} is not a rocket generator.");
    };
    let Some(data) = entity.data(&*host) else {
        return format!("{pos:?} is not a mod block entity.");
    };
    let energy = read_int(&data, KEY_ENERGY);
    let progress = read_opt_int(&data, KEY_PROGRESS).unwrap_or(0);
    let max_progress =
        read_opt_int(&data, KEY_MAX_PROGRESS).unwrap_or(crate::firework::BAR_MAX_INITIAL);
    let rate = read_opt_int(&data, KEY_RATE).unwrap_or(crate::firework::RATE_INITIAL);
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
        "Rocket Generator at {pos:?}: {energy}/{CAPACITY_FE} FE, progress {progress}/{max_progress}, rate {rate} FE/t, facing {facing}, input {input_item}, t={time}"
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
}
