//! The game side of the **Potion Mycelial Generator** (`MycelialGeneratorTile` +
//! `PotionGeneratorType` at `ce2852db`).
//!
//! Upstream the tile is one of sixteen generator tiers sharing Titanium's `GeneratorTile`: a
//! 100,000 FE buffer it fills (receive 0, extract up to capacity a tick into neighbours) and one
//! fuel slot whose predicate is the potion item classes. Every generating tick adds the burn's
//! computed rate (`(int) (pow(1 + amplifiers, powValue) * 10)` FE/t for that potion's effects);
//! at burn start a one-stack leaves a glass bottle in the slot and a deeper stack shrinks by
//! one (upstream `PotionGeneratorType`'s count branch). The glue resolves the stack's
//! *effective* `minecraft:potion_contents` — its own patch value unless the patch removes it,
//! else the item's default empty contents — and asks the pure `calculate` for the pair. The
//! pure arithmetic lives in [`crate::potion`]; `src/runtime.rs` is untouched.

use std::sync::OnceLock;

use mod_api::{
    self, BlockEntityPart, BlockEntityTickEvent, BlockEntityTicksEvent, BlockPart, Compound, Host,
    ItemKey, ItemPart, ItemStack, ModContainer, ModEnergyBuffer, OnBlockPlacedByEvent, Registrar,
    ServerHost, StateForPlacementEvent, Tag,
};

use crate::potion::{CAPACITY_FE, EXTRACTING_FE, INPUT_SLOTS, Machine, Remainder, Step};

/// `ModuleGenerator.MYCELIAL_GENERATORS` entry for the potion type: `"mycelial_" + "potion"`.
pub const BLOCK: &str = "industrialforegoing:mycelial_potion";
/// The bare block entity type name; the mod's namespace qualifies it.
pub const ENTITY: &str = "mycelial_potion";
/// The `minecraft:block_entity_data` id.
pub const ENTITY_ID: &str = "industrialforegoing:mycelial_potion";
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
    r.item_part(item, PotionItem);
    let kind = r.block_entity_type(ENTITY).blocks(&[ENTITY]).build();
    let _ = KIND.set(kind);
    r.block_entity_part(&kind, PotionPart)
        .expect("the potion generator's Part attaches to the type this mod just declared");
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

/// The one-slot fuel inventory (`SidedInventoryComponent(name, …, 1, i)`, stack limit 1).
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
pub(crate) struct PotionPart;

#[mod_api::horizon_part]
impl BlockPart for PotionPart {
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
impl BlockEntityPart for PotionPart {
    fn block_entity_ticks(&self, _host: &dyn Host, event: &mut BlockEntityTicksEvent<'_>) {
        event.ticks = true;
    }

    /// One server tick: read the buffer, bar and slot, run the pure burn, take the potion
    /// when a burn started (a glass bottle for a one-stack, a shrink above), and write back.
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
        let slot_count = entity.items[0].as_ref().map_or(0, ItemStack::count);
        if machine.progress != 0 && machine.has_room() {
            crate::reactornet::note_running(host, event.pos, "potion");
        }
        if let Step::Generating(Some(burn)) = machine.tick(fuel, slot_count)
            && burn.consumed
            && let Some(stack) = entity.items[0].take()
        {
            // `PotionGeneratorType.getTimeAndPowerGeneration`: a one-stack is
            // replaced by a fresh glass bottle; a deeper stack shrinks by one.
            entity.items[0] = match burn.remainder {
                Remainder::GlassBottle => glass_bottle(host),
                Remainder::ShrinkOne => stack.shrink(1),
            };
        }
        write_int(&mut entity.nbt, KEY_ENERGY, machine.energy);
        write_int(&mut entity.nbt, KEY_PROGRESS, machine.progress);
        write_int(&mut entity.nbt, KEY_MAX_PROGRESS, machine.max_progress);
        write_int(&mut entity.nbt, KEY_RATE, machine.rate);
    }
}

/// A fresh glass bottle stack, the remainder a one-potion burn leaves
/// (`new ItemStack(Items.GLASS_BOTTLE)`).
fn glass_bottle(host: &dyn Host) -> Option<ItemStack> {
    let key = host.item_key(&mod_api::Identifier::parse(crate::potion::GLASS_BOTTLE_ID).ok()?)?;
    Some(ItemStack::of(key))
}

/// The slot item's fuel row: the predicate is the potion item classes, so the
/// glue resolves the stack's item against the three potion ids (the
/// fireworknet precedent, slice 35), reads the stack's *effective* potion
/// contents, and asks the pure `calculate` for that row.
fn fuel_of(host: &dyn Host, stack: Option<&ItemStack>) -> Option<crate::potion::Fuel> {
    let stack = stack?;
    let kind = kind_of(host, stack)?;
    crate::potion::fuel_for(Some(kind), effective_potion(host, stack).as_ref())
}

/// The stack's potion item class (`instanceof PotionItem` and its throwable
/// subclasses), by resolving each vanilla potion id through the registry.
fn kind_of(host: &dyn Host, stack: &ItemStack) -> Option<crate::potion::PotionKind> {
    for (id, kind) in [
        (
            crate::potion::DRINK_POTION_ID,
            crate::potion::PotionKind::Drink,
        ),
        (
            crate::potion::SPLASH_POTION_ID,
            crate::potion::PotionKind::Splash,
        ),
        (
            crate::potion::LINGERING_POTION_ID,
            crate::potion::PotionKind::Lingering,
        ),
    ] {
        let key = host.item_key(&mod_api::Identifier::parse(id).ok()?)?;
        if stack.item() == key {
            return Some(kind);
        }
    }
    None
}

/// The stack's effective `minecraft:potion_contents`: its own patch value
/// when it has one, nothing when the patch removes the component, else the
/// item's declared default (the empty contents `{}`, the culinary precedent).
/// A plain bottle therefore carries empty contents as the prototype, exactly
/// as vanilla's `get(POTION_CONTENTS)` sees it.
fn effective_potion(host: &dyn Host, stack: &ItemStack) -> Option<crate::potion::PotionData> {
    let patch = stack.components().map(|components| components.as_nbt());
    if let Some(patch) = patch {
        let removed = format!("!{}", crate::potion::POTION_CONTENTS_COMPONENT);
        if patch.contains_key(&removed.as_str().into()) {
            return None;
        }
        if let Some(tag) = patch.get(&crate::potion::POTION_CONTENTS_COMPONENT.into()) {
            return potion_data(tag);
        }
    }
    let default =
        host.item_default_component(stack.item(), crate::potion::POTION_CONTENTS_COMPONENT)?;
    potion_data(&default)
}

/// A potion contents tag as [`crate::potion::PotionData`]: the brewed potion
/// id and each custom effect's duration and amplifier (`calculate` sums those
/// two fields over `getAllEffects`; absent fields read 0, as the pin's own
/// effect decode defaults a malformed instance).
fn potion_data(tag: &Tag) -> Option<crate::potion::PotionData> {
    let Tag::Compound(component) = tag else {
        return None;
    };
    let potion = match component.get(&"potion".into()) {
        Some(Tag::String(id)) => Some(id.to_string_lossy()),
        _ => None,
    };
    let custom_effects = match component.get(&"custom_effects".into()) {
        Some(Tag::List(list)) => list.iter().filter_map(effect_data).collect(),
        _ => Vec::new(),
    };
    Some(crate::potion::PotionData {
        potion,
        custom_effects,
    })
}

/// One custom-effect compound as the pure table reads it; a non-compound
/// entry is left out.
fn effect_data(tag: &Tag) -> Option<crate::potion::EffectData> {
    let Tag::Compound(component) = tag else {
        return None;
    };
    Some(crate::potion::EffectData {
        duration: int(component.get(&"duration".into())).unwrap_or(0),
        amplifier: int(component.get(&"amplifier".into())).unwrap_or(0),
    })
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
pub(crate) struct PotionItem;

#[mod_api::horizon_part]
impl ItemPart for PotionItem {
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
            write_int(&mut patch, KEY_MAX_PROGRESS, crate::potion::BAR_MAX_INITIAL);
        }
        if let Some(rate) = read_opt_int(&saved, KEY_RATE)
            && rate < 0
        {
            write_int(&mut patch, KEY_RATE, crate::potion::RATE_INITIAL);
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
        || read_opt_int(saved, KEY_RATE).is_some_and(|rate| rate != crate::potion::RATE_INITIAL)
        || read_opt_int(saved, KEY_MAX_PROGRESS)
            .is_some_and(|max| max != crate::potion::BAR_MAX_INITIAL)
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
        return format!("{pos:?} is not a potion generator.");
    };
    let Some(data) = entity.data(&*host) else {
        return format!("{pos:?} is not a mod block entity.");
    };
    let energy = read_int(&data, KEY_ENERGY);
    let progress = read_opt_int(&data, KEY_PROGRESS).unwrap_or(0);
    let max_progress =
        read_opt_int(&data, KEY_MAX_PROGRESS).unwrap_or(crate::potion::BAR_MAX_INITIAL);
    let rate = read_opt_int(&data, KEY_RATE).unwrap_or(crate::potion::RATE_INITIAL);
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
    let brewed = if saved_brewed(&data) {
        crate::potion::BREWED_BLOCKED
    } else {
        "none"
    };
    format!(
        "Potion Generator at {pos:?}: {energy}/{CAPACITY_FE} FE, progress {progress}/{max_progress}, rate {rate} FE/t, facing {facing}, input {input_item}, brewed {brewed}, t={time}"
    )
}

/// Whether slot 0's saved stack carries a brewed potion
/// (`components["minecraft:potion_contents"].potion`): the deferred part
/// `blocked(potion_effects_readback)` reports in the readout. Plain and
/// custom-effects-only stacks, and an empty slot, are not brewed.
fn saved_brewed(data: &Compound) -> bool {
    let Some(Tag::List(entries)) = data.get(&"Items".into()) else {
        return false;
    };
    for entry in entries {
        let Tag::Compound(item) = entry else {
            continue;
        };
        if !matches!(item.get(&"Slot".into()), Some(Tag::Byte(slot)) if *slot == 0) {
            continue;
        }
        let Some(Tag::Compound(components)) = item.get(&"components".into()) else {
            return false;
        };
        let Some(Tag::Compound(contents)) =
            components.get(&crate::potion::POTION_CONTENTS_COMPONENT.into())
        else {
            return false;
        };
        return matches!(contents.get(&"potion".into()), Some(Tag::String(_)));
    }
    false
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

    #[test]
    fn a_potion_contents_tag_reads_its_potion_and_custom_effects() {
        // A strong_strength stack's contents as the pin's component codec
        // reports it: the brewed potion id plus one custom effect.
        let mut effect = Compound::new();
        effect.insert("duration".into(), Tag::Int(600));
        effect.insert("amplifier".into(), Tag::Byte(2));
        let mut component = Compound::new();
        component.insert(
            "potion".into(),
            Tag::String("minecraft:strong_strength".into()),
        );
        component.insert(
            "custom_effects".into(),
            Tag::List(vec![Tag::Compound(effect)]),
        );
        assert_eq!(
            potion_data(&Tag::Compound(component)),
            Some(crate::potion::PotionData {
                potion: Some("minecraft:strong_strength".to_owned()),
                custom_effects: vec![crate::potion::EffectData {
                    duration: 600,
                    amplifier: 2,
                }],
            })
        );
        // A non-compound tag is no contents, and an empty compound (the
        // default bottle's `{}`) reads as no brewed potion, no custom effects.
        assert_eq!(potion_data(&Tag::Int(8)), None);
        assert_eq!(
            potion_data(&Tag::Compound(Compound::new())),
            Some(crate::potion::PotionData {
                potion: None,
                custom_effects: Vec::new(),
            })
        );
    }

    #[test]
    fn a_saved_brewed_stack_is_the_deferred_one() {
        // Slot 0 carrying components.potion_contents.potion is brewed;
        // the same stack without the potion key (custom effects only), a
        // plain stack and no Items at all are not.
        fn saved(contents: Option<Compound>) -> Compound {
            let mut item = Compound::new();
            item.insert("Slot".into(), Tag::Byte(0));
            item.insert("id".into(), Tag::String("minecraft:potion".into()));
            if let Some(contents) = contents {
                let mut components = Compound::new();
                components.insert(
                    crate::potion::POTION_CONTENTS_COMPONENT.into(),
                    Tag::Compound(contents),
                );
                item.insert("components".into(), Tag::Compound(components));
            }
            let mut data = Compound::new();
            data.insert("Items".into(), Tag::List(vec![Tag::Compound(item)]));
            data
        }
        let mut brewed = Compound::new();
        brewed.insert("potion".into(), Tag::String("example:brew".into()));
        assert!(saved_brewed(&saved(Some(brewed))));
        assert!(!saved_brewed(&saved(Some(Compound::new()))));
        assert!(!saved_brewed(&saved(None)));
        assert!(!saved_brewed(&Compound::new()));
    }
}
