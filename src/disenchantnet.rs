//! The game side of the **Disenchantment Mycelial Generator** (`MycelialGeneratorTile` +
//! `DisenchantmentGeneratorType` at `ce2852db`).
//!
//! Upstream the tile is one of sixteen generator tiers sharing Titanium's `GeneratorTile`: a
//! 100,000 FE buffer it fills (receive 0, extract up to capacity a tick into neighbours) and two
//! one-slot inputs — an enchanted fuel slot (or an enchanted book) whose whole stack is emptied
//! at burn start, and an always-empty output slot that receives the disenchanted plain item (a
//! book, for a book). Every generating tick adds the burn's computed rate
//! (`(int) (160 * level)` FE/t for that stack's enchantments); the pure arithmetic lives in
//! [`crate::disenchant`]; `src/runtime.rs` is untouched.

use std::sync::OnceLock;

use mod_api::{
    self, BlockEntityPart, BlockEntityTickEvent, BlockEntityTicksEvent, BlockPart, Compound, Host,
    ItemKey, ItemPart, ItemStack, ModContainer, ModEnergyBuffer, OnBlockPlacedByEvent, Registrar,
    ServerHost, StateForPlacementEvent, Tag,
};

use crate::disenchant::{
    CAPACITY_FE, EXTRACTING_FE, FUEL_SLOT, INPUT_SLOTS, Machine, OUTPUT_SLOT, Step,
};

/// `ModuleGenerator.MYCELIAL_GENERATORS` entry for the disenchantment type: `"mycelial_" + "disenchantment"`.
pub const BLOCK: &str = "industrialforegoing:mycelial_disenchantment";
/// The bare block entity type name; the mod's namespace qualifies it.
pub const ENTITY: &str = "mycelial_disenchantment";
/// The `minecraft:block_entity_data` id.
pub const ENTITY_ID: &str = "industrialforegoing:mycelial_disenchantment";
/// `IndustrialBlock.RotationType.FOUR_WAY` property, carried by the jar's blockstate.
pub const SUBFACING: &str = "subfacing";
/// Saved keys: the buffer, the counting-down bar and its length, and `powerGeneration`.
const KEY_ENERGY: &str = "energy";
const KEY_PROGRESS: &str = "progress";
const KEY_MAX_PROGRESS: &str = "max_progress";
const KEY_RATE: &str = "rate";

static KIND: OnceLock<mod_api::BlockEntityTypeKey> = OnceLock::new();
static ITEM: OnceLock<ItemKey> = OnceLock::new();

/// Declare the block entity type, its extract-only 100,000 FE buffer, its two-slot container
/// (fuel in, disenchanted out), the four-way placement Part and the tick. No tank.
pub(crate) fn declare(r: &mut dyn Registrar) {
    let block = r.block_key(BLOCK);
    let item = r.item_key(BLOCK);
    let _ = ITEM.set(item);
    r.item_part(item, DisenchantItem);
    let kind = r.block_entity_type(ENTITY).blocks(&[ENTITY]).build();
    let _ = KIND.set(kind);
    r.block_entity_part(&kind, DisenchantPart)
        .expect("the disenchantment generator's Part attaches to the type this mod just declared");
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

/// The two one-slot inventories (`SidedInventoryComponent` per `Input.SLOT`):
/// slot 0 is the enchanted fuel input, slot 1 the disenchanted output — every
/// face reaches both, only slot 0 takes items in and only slot 1 gives out.
#[must_use]
pub fn container() -> ModContainer {
    let both = vec![FUEL_SLOT, OUTPUT_SLOT];
    let mut declared = ModContainer {
        slots: INPUT_SLOTS,
        ..ModContainer::default()
    };
    declared.faces = std::array::from_fn(|_| both.clone());
    declared.inputs = vec![FUEL_SLOT];
    declared.outputs = vec![OUTPUT_SLOT];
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
pub(crate) struct DisenchantPart;

#[mod_api::horizon_part]
impl BlockPart for DisenchantPart {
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
impl BlockEntityPart for DisenchantPart {
    fn block_entity_ticks(&self, _host: &dyn Host, event: &mut BlockEntityTicksEvent<'_>) {
        event.ticks = true;
    }

    /// One server tick: read the buffer, bar and both slots, run the pure burn, and when a
    /// burn started empty slot 0 whole and put the disenchanted plain item in slot 1.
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
        let (fuel, output_book, output_empty) = fuel_state(host, &entity.items);
        if machine.progress != 0 && machine.has_room() {
            crate::reactornet::note_running(host, event.pos, "disenchantment");
        }
        if let Step::Generating(Some(burn)) = machine.tick(fuel, output_book, output_empty)
            && burn.consumed
        {
            // `DisenchantmentGeneratorType.getTimeAndPowerGeneration`: slot 0
            // is emptied whole and slot 1 receives the disenchanted item — a
            // plain book for an enchanted book, else a fresh plain stack of
            // the fuel item.
            let taken = entity.items[FUEL_SLOT].take();
            entity.items[OUTPUT_SLOT] = plain_output(host, taken.as_ref(), burn.output_book);
        }
        write_int(&mut entity.nbt, KEY_ENERGY, machine.energy);
        write_int(&mut entity.nbt, KEY_PROGRESS, machine.progress);
        write_int(&mut entity.nbt, KEY_MAX_PROGRESS, machine.max_progress);
        write_int(&mut entity.nbt, KEY_RATE, machine.rate);
    }
}

/// The fresh plain stack slot 1 receives at burn start: a book for a burnt
/// enchanted book, else a fresh stack of the fuel item (no components).
fn plain_output(
    host: &dyn Host,
    taken: Option<&ItemStack>,
    output_book: bool,
) -> Option<ItemStack> {
    let key = if output_book {
        host.item_key(&mod_api::Identifier::parse(crate::disenchant::BOOK_ID).ok()?)?
    } else {
        taken?.item()
    };
    Some(ItemStack::of(key))
}

/// The slot state the pure tick reads: slot 0's fuel row, whether that stack
/// is an enchanted book, and whether slot 1 is empty (the dual AND-guard).
fn fuel_state(
    host: &dyn Host,
    items: &[Option<ItemStack>],
) -> (Option<crate::disenchant::Fuel>, bool, bool) {
    let output_empty = items.get(OUTPUT_SLOT).is_none_or(Option::is_none);
    let Some(stack) = items.get(FUEL_SLOT).and_then(Option::as_ref) else {
        return (None, false, output_empty);
    };
    let is_book = is_enchanted_book(host, stack);
    let entries = effective_entries(host, stack, is_book);
    (
        crate::disenchant::fuel_for(is_book, &entries),
        is_book,
        output_empty,
    )
}

/// Whether the stack's item is the enchanted book (`instanceof
/// EnchantedBookItem` as its one vanilla id).
fn is_enchanted_book(host: &dyn Host, stack: &ItemStack) -> bool {
    let Ok(id) = mod_api::Identifier::parse(crate::disenchant::ENCHANTED_BOOK_ID) else {
        return false;
    };
    host.item_key(&id).is_some_and(|key| stack.item() == key)
}

/// The stack's effective enchantment entries on the component `calculate`
/// reads: `stored_enchantments` for an enchanted book, `enchantments`
/// otherwise — its own patch value when it has one, nothing when the patch
/// removes the component, else the item's declared default (`{}`).
fn effective_entries(
    host: &dyn Host,
    stack: &ItemStack,
    is_book: bool,
) -> Vec<crate::disenchant::EnchantmentData> {
    let component = if is_book {
        crate::disenchant::STORED_ENCHANTMENTS_COMPONENT
    } else {
        crate::disenchant::ENCHANTMENTS_COMPONENT
    };
    let patch = stack.components().map(|components| components.as_nbt());
    let raw = if let Some(patch) = patch {
        let removed = format!("!{component}");
        if patch.contains_key(&removed.as_str().into()) {
            return Vec::new();
        }
        match patch.get(&component.into()) {
            Some(tag) => enchantment_entries(tag),
            None => host
                .item_default_component(stack.item(), component)
                .map_or_else(Vec::new, |default| enchantment_entries(&default)),
        }
    } else {
        host.item_default_component(stack.item(), component)
            .map_or_else(Vec::new, |default| enchantment_entries(&default))
    };
    raw.into_iter()
        .map(|entry| crate::disenchant::EnchantmentData {
            definition: definition_of(host, &entry.id),
            ..entry
        })
        .collect()
}

/// One entry's definition row, read at runtime from its own data file in
/// the selected server-data stack (`<ns>:enchantment/<path>.json` — the
/// winning bytes `ResourceManager.getResource` answers for server data,
/// datapacks over the game's files). A bare id reads as `minecraft:`. Any
/// unreadable or unparseable file leaves the entry without a definition,
/// so it contributes to neither sum — never a faked row.
fn definition_of(
    host: &dyn Host,
    enchantment_id: &str,
) -> Option<crate::disenchant::EnchantmentDef> {
    let (namespace, path) = match enchantment_id.split_once(':') {
        Some((namespace, path)) => (namespace, path),
        None => ("minecraft", enchantment_id),
    };
    let resource_id = format!("{namespace}:enchantment/{path}.json");
    let identifier = mod_api::Identifier::parse(&resource_id).ok()?;
    let bytes = host.resource(mod_api::PackType::ServerData, &identifier)?;
    definition_from_json(&bytes)
}

/// An enchantment data file's bytes as its definition row: the `weight`
/// and `max_level` fields, both required integers. Anything else — not
/// JSON, a missing field, a non-integer — is no definition.
fn definition_from_json(bytes: &[u8]) -> Option<crate::disenchant::EnchantmentDef> {
    let value: mod_api::serde_json::Value = mod_api::serde_json::from_slice(bytes).ok()?;
    Some(crate::disenchant::EnchantmentDef {
        weight: i32::try_from(value.get("weight")?.as_i64()?).ok()?,
        max_level: i32::try_from(value.get("max_level")?.as_i64()?).ok()?,
    })
}

/// An enchantments component tag as entries: the flat id -> level map the
/// pin's codec stores (a `levels` wrapper compound is read the same way);
/// a non-compound tag reads as no entries.
fn enchantment_entries(tag: &Tag) -> Vec<crate::disenchant::EnchantmentData> {
    let Tag::Compound(component) = tag else {
        return Vec::new();
    };
    let map = match component.get(&"levels".into()) {
        Some(Tag::Compound(levels)) => levels,
        _ => component,
    };
    map.iter()
        .filter_map(|(id, value)| {
            int(Some(value)).map(|level| crate::disenchant::EnchantmentData {
                id: id.to_string_lossy(),
                level,
                definition: None,
            })
        })
        .collect()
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
pub(crate) struct DisenchantItem;

#[mod_api::horizon_part]
impl ItemPart for DisenchantItem {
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
                crate::disenchant::BAR_MAX_INITIAL,
            );
        }
        if let Some(rate) = read_opt_int(&saved, KEY_RATE)
            && rate < 0
        {
            write_int(&mut patch, KEY_RATE, crate::disenchant::RATE_INITIAL);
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
        || read_opt_int(saved, KEY_RATE).is_some_and(|rate| rate != crate::disenchant::RATE_INITIAL)
        || read_opt_int(saved, KEY_MAX_PROGRESS)
            .is_some_and(|max| max != crate::disenchant::BAR_MAX_INITIAL)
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
        return format!("{pos:?} is not a disenchantment generator.");
    };
    let Some(data) = entity.data(&*host) else {
        return format!("{pos:?} is not a mod block entity.");
    };
    let energy = read_int(&data, KEY_ENERGY);
    let progress = read_opt_int(&data, KEY_PROGRESS).unwrap_or(0);
    let max_progress =
        read_opt_int(&data, KEY_MAX_PROGRESS).unwrap_or(crate::disenchant::BAR_MAX_INITIAL);
    let rate = read_opt_int(&data, KEY_RATE).unwrap_or(crate::disenchant::RATE_INITIAL);
    let level = entity.level(&*host);
    let facing = level
        .as_ref()
        .and_then(|level| level.block_property(host, pos, SUBFACING))
        .unwrap_or_else(|| "unknown".to_owned());
    let time = level
        .as_ref()
        .and_then(|level| level.game_time(host))
        .unwrap_or(0);
    let input_item = crate::fluidsievingnet::saved_slot(&data, crate::disenchant::FUEL_SLOT as i32);
    let output_item =
        crate::fluidsievingnet::saved_slot(&data, crate::disenchant::OUTPUT_SLOT as i32);
    format!(
        "Disenchantment Generator at {pos:?}: {energy}/{CAPACITY_FE} FE, progress {progress}/{max_progress}, rate {rate} FE/t, facing {facing}, input {input_item}, output {output_item}, t={time}"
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
    fn the_fuel_slot_takes_in_and_the_output_slot_gives_out() {
        let declared = container();
        assert_eq!(declared.slots, INPUT_SLOTS);
        assert_eq!(declared.inputs, vec![crate::disenchant::FUEL_SLOT]);
        assert_eq!(declared.outputs, vec![crate::disenchant::OUTPUT_SLOT]);
        for face in declared.faces {
            assert_eq!(
                face,
                vec![crate::disenchant::FUEL_SLOT, crate::disenchant::OUTPUT_SLOT]
            );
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
    fn an_enchantments_tag_reads_its_id_level_map() {
        // The pin's component shape: a flat id -> level compound (a `levels`
        // wrapper reads the same way); a non-compound tag reads as no entries.
        let mut component = Compound::new();
        component.insert("minecraft:sharpness".into(), Tag::Int(5));
        component.insert("minecraft:unbreaking".into(), Tag::Byte(3));
        assert_eq!(
            enchantment_entries(&Tag::Compound(component)),
            vec![
                crate::disenchant::EnchantmentData {
                    id: "minecraft:sharpness".to_owned(),
                    level: 5,
                    definition: None,
                },
                crate::disenchant::EnchantmentData {
                    id: "minecraft:unbreaking".to_owned(),
                    level: 3,
                    definition: None,
                },
            ]
        );
        let mut levels = Compound::new();
        levels.insert("minecraft:mending".into(), Tag::Int(1));
        let mut wrapped = Compound::new();
        wrapped.insert("levels".into(), Tag::Compound(levels));
        assert_eq!(
            enchantment_entries(&Tag::Compound(wrapped)),
            vec![crate::disenchant::EnchantmentData {
                id: "minecraft:mending".to_owned(),
                level: 1,
                definition: None,
            }]
        );
        assert!(enchantment_entries(&Tag::Int(8)).is_empty());
        assert!(enchantment_entries(&Tag::Compound(Compound::new())).is_empty());
    }

    #[test]
    fn a_definition_file_reads_its_weight_and_max_level() {
        // Synthetic data-file bytes (invented numbers, not a vanilla row):
        // both fields are required integers at the top level.
        assert_eq!(
            definition_from_json(
                br#"{"description":{"translate":"example.synthetic"},"weight":6,"max_level":4}"#
            ),
            Some(crate::disenchant::EnchantmentDef {
                weight: 6,
                max_level: 4,
            })
        );
        assert_eq!(definition_from_json(br#"{"weight":6}"#), None);
        assert_eq!(definition_from_json(br#"{"max_level":4}"#), None);
        assert_eq!(
            definition_from_json(br#"{"weight":"6","max_level":4}"#),
            None
        );
        assert_eq!(definition_from_json(b"not json"), None);
        assert_eq!(definition_from_json(b""), None);
    }
}
