//! The game side of the **Animal Feeder** (`ModuleAgricultureHusbandry.ANIMAL_FEEDER`).
//!
//! Upstream's `AnimalFeederTile` is an `IndustrialAreaWorkingTile`: a bar that counts **down**
//! from 100, a **10,000 FE** buffer, an **18-slot** input, and a working area of
//! `RangeManager(BEHIND).get(0)` - the **single block behind** the machine. At zero it spends
//! 400 FE pairing two same-class adult animals there when both can fall in love and both have
//! food in the input, eating one item for each; anything else rests the bar full and spends
//! nothing.
//!
//! # What the pin cannot do, and what the port does instead
//!
//! - **No `setInLove`.** The pin's love hooks are notifications only (`entity_enter_love_mode_pre`
//!   runs before a *player-fed* animal enters love, and `entity_enter_love_mode` after). The port
//!   writes the animal's saved `InLove` timer with [`EntityRef::merge_nbt`] (the
//!   `/data merge entity` path), which the pin's mob load reads back into its love state. Eating
//!   the item and the pairing are the feeder's own; the entry hearts and the hook are not fired.
//! - **No animal-food query.** `Animal.isFood` tests the type's `*_food` item tag; the port
//!   carries those vanilla 26.3 tags as a table in [`crate::feeder::food_items`]. A pack that
//!   edits them is not seen.
//! - **No `Animal` type predicate**: the scan narrows by spawn category as the separator does,
//!   and `canFallInLove` is approximated as adult and not already in love.
//!
//! The arithmetic is [`crate::feeder`]; this module only reads the game and writes the result.

use std::sync::OnceLock;

use mod_api::{
    self, BlockEntityPart, BlockEntityRef, BlockEntityTickEvent, BlockEntityTicksEvent, BlockPart,
    Compound, EntityRef, Host, ItemKey, ItemPart, LevelHost, ModContainer, ModEnergyBuffer,
    OnBlockPlacedByEvent, Registrar, ServerHost, StateForPlacementEvent, Tag,
};

use crate::feeder::{Animal, CAPACITY_FE, Feeder, INPUT_SLOTS, MAX_PROGRESS, Stack, Step};

/// The machine (`ModuleAgricultureHusbandry.ANIMAL_FEEDER`).
pub const BLOCK: &str = "industrialforegoing:animal_feeder";
/// Its block entity type, a bare name so the mod's namespace qualifies it.
pub const ENTITY: &str = "animal_feeder";
/// The block entity type's registry id, which `minecraft:block_entity_data` tags its payload with.
pub const ENTITY_ID: &str = "industrialforegoing:animal_feeder";
/// The state property Titanium's `RotationType.FOUR_WAY` sets.
pub const SUBFACING: &str = "subfacing";
/// The saved keys: the buffer and the bar.
const KEY_ENERGY: &str = "energy";
const KEY_PROGRESS: &str = "progress";
/// `Animal.setInLove`: the love timer, 600 ticks.
const IN_LOVE: i32 = 600;

/// The block entity type and the item, resolved once in `register`: `block_drops` and the command
/// path run with a read-only host, which cannot name either.
static KIND: OnceLock<mod_api::BlockEntityTypeKey> = OnceLock::new();
static ITEM: OnceLock<ItemKey> = OnceLock::new();

// ---------------------------------------------------------------------------
// The declarations
// ---------------------------------------------------------------------------

/// Declare the machine: its block entity type, its 10,000 FE buffer, its 18 input slots and the
/// Part that ticks it.
pub(crate) fn declare(r: &mut dyn Registrar) {
    let block = r.block_key(BLOCK);
    let item = r.item_key(BLOCK);
    let _ = ITEM.set(item);
    r.item_part(item, FeederItem);
    let kind = r.block_entity_type(ENTITY).blocks(&[ENTITY]).build();
    let _ = KIND.set(kind);
    r.block_entity_part(&kind, FeederPart)
        .expect("the animal feeder's Part attaches to the type this mod just declared");
    // `new EnergyStorageComponent<>(maxStoredPower, 10, 20)`: unlimited IO up to capacity.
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
    r.block_container(&block, container());
}

/// The eighteen slots: the input every face may fill, and no output (`setOutputFilter` is false
/// for every slot, so nothing may be pulled out).
#[must_use]
pub fn container() -> ModContainer {
    let all: Vec<usize> = (0..INPUT_SLOTS).collect();
    let mut declared = ModContainer {
        slots: INPUT_SLOTS,
        ..ModContainer::default()
    };
    declared.faces = std::array::from_fn(|_| all.clone());
    declared.inputs = (0..INPUT_SLOTS).collect();
    declared.outputs = Vec::new();
    declared
}

// ---------------------------------------------------------------------------
// The Part
// ---------------------------------------------------------------------------

/// The feeder: its placement rotation, the augment seat and its tick.
pub(crate) struct FeederPart;

#[mod_api::horizon_part]
impl BlockPart for FeederPart {
    /// `RotationType.FOUR_WAY`: a placed feeder faces its placer, and its working area is the
    /// block behind it.
    fn state_for_placement(
        &self,
        level: &dyn LevelHost,
        event: &mut StateForPlacementEvent<'_>,
    ) -> Option<Option<mod_api::BlockState>> {
        let faced = level.state_with_property(
            event.state,
            SUBFACING,
            crate::placement_facing(event.context)?,
        )?;
        Some(Some(faced))
    }

    /// `IndustrialWorkingTile.canAcceptAugment`: both a speed and an efficiency addon seat.
    fn use_item_on(
        &self,
        host: &mut dyn ServerHost,
        event: &mut mod_api::UseItemOnEvent<'_>,
    ) -> Option<mod_api::InteractionResult> {
        crate::seat_from_click(host, event)
    }
}

#[mod_api::horizon_part]
impl BlockEntityPart for FeederPart {
    fn block_entity_ticks(&self, _host: &dyn Host, event: &mut BlockEntityTicksEvent<'_>) {
        event.ticks = true;
    }

    /// One server tick: fall the bar and, at zero, run one attempt over the block behind.
    fn block_entity_tick(&self, host: &mut dyn ServerHost, event: &mut BlockEntityTickEvent<'_>) {
        let pos = event.pos;
        let entity = &mut *event.entity;
        if entity.items.len() < INPUT_SLOTS {
            entity.items.resize(INPUT_SLOTS, None);
        }
        let mut feeder = Feeder::from_saved(
            read_int(&entity.nbt, KEY_ENERGY),
            read_progress(&entity.nbt),
        );
        let augments = crate::read_augments(&entity.nbt);
        let found = animals_in(host, pos);
        let mut slots: Vec<Option<Stack>> = entity
            .items
            .iter()
            .map(|stack| {
                stack
                    .as_ref()
                    .map(|stack| Stack::new(stack.item().id(&*host), count(stack)))
            })
            .collect();
        match feeder.tick(augments, &found.animals, &mut slots) {
            Step::Pair {
                first,
                second,
                first_slot,
                second_slot,
            } => {
                let mut patch = Compound::new();
                patch.insert("InLove".into(), Tag::Int(IN_LOVE));
                for at in [first, second] {
                    if let Some(animal) = found.entities.get(at).copied() {
                        let _ = animal.merge_nbt(host, patch.clone());
                    }
                }
                shrink(&mut entity.items, first_slot);
                shrink(&mut entity.items, second_slot);
            }
            Step::Working | Step::Idle => {}
        }
        write_int(&mut entity.nbt, KEY_ENERGY, feeder.energy);
        write_int(&mut entity.nbt, KEY_PROGRESS, feeder.progress);
    }
}

/// Take one item out of `slot`, the input's `stack.shrink(1)`.
fn shrink(items: &mut [Option<mod_api::ItemStack>], slot: usize) {
    let taken = items.get_mut(slot).and_then(Option::take);
    if let Some(stack) = taken {
        items[slot] = stack.shrink(1);
    }
}

/// A stack's count as the rules' `i32`.
fn count(stack: &mod_api::ItemStack) -> i32 {
    i32::try_from(stack.count()).unwrap_or(i32::MAX)
}

// ---------------------------------------------------------------------------
// The working area and the animals in it
// ---------------------------------------------------------------------------

/// What stands in the working area this attempt: the scanned animals, and the entities behind
/// them (the pair's animals are the ones at the rule's indices).
struct Found {
    animals: Vec<Animal>,
    entities: Vec<EntityRef>,
}

/// Every animal in the block behind the machine, in the level's order.
fn animals_in(host: &mut dyn ServerHost, pos: [i32; 3]) -> Found {
    let mut found = Found {
        animals: Vec::new(),
        entities: Vec::new(),
    };
    let Some((min, max)) = working_area_of(host, pos) else {
        return found;
    };
    let Some(entities) = ({
        let Some(level) = host.level(host.dimension()) else {
            return found;
        };
        level.entities_in(&*host, min, max)
    }) else {
        return found;
    };
    for entity in entities {
        let Some(living) = host.living(entity) else {
            continue;
        };
        if !living.alive(&*host).unwrap_or(false) {
            continue;
        }
        // The jar's `Animal.class` filter, narrowed as far as the pin allows (the separator's).
        if matches!(
            entity.classification(&*host),
            None | Some(mod_api::MobCategory::Monster) | Some(mod_api::MobCategory::Misc)
        ) {
            continue;
        }
        let Some(baby) = living.baby(&*host) else {
            continue;
        };
        let Some(kind) = entity.kind(&*host) else {
            continue;
        };
        let kind = kind.id(&*host);
        let in_love = entity
            .nbt(&mut *host)
            .map_or(0, |nbt| read_int(&nbt, "InLove"));
        let adult = !baby;
        found.animals.push(Animal {
            food: crate::feeder::food_items(&kind)
                .iter()
                .map(|item| (*item).to_owned())
                .collect(),
            kind,
            adult,
            can_love: adult && in_love <= 0,
        });
        found.entities.push(entity);
    }
    found
}

/// `RangeManager(BEHIND).get(0)`: the single block behind the machine, `(min, max)` for
/// `entities_in`.
#[must_use]
pub fn working_area(pos: [i32; 3], facing: &str) -> Option<([f64; 3], [f64; 3])> {
    let [dx, dy, dz] = behind(facing)?;
    let [x, y, z] = [pos[0] + dx, pos[1] + dy, pos[2] + dz];
    Some((
        [f64::from(x), f64::from(y), f64::from(z)],
        [f64::from(x) + 1.0, f64::from(y) + 1.0, f64::from(z) + 1.0],
    ))
}

/// The working area of a placed machine, read from its own `subfacing`.
fn working_area_of(host: &mut dyn ServerHost, pos: [i32; 3]) -> Option<([f64; 3], [f64; 3])> {
    let level = host.level(host.dimension())?;
    let facing = level.block_property(&*host, pos, SUBFACING)?;
    working_area(pos, &facing)
}

/// The offset of the block behind a machine facing `facing` (`Direction.getOpposite`).
fn behind(facing: &str) -> Option<[i32; 3]> {
    match facing {
        "north" => Some([0, 0, 1]),
        "south" => Some([0, 0, -1]),
        "east" => Some([-1, 0, 0]),
        "west" => Some([1, 0, 0]),
        _ => None,
    }
}

// ---------------------------------------------------------------------------
// The machine's item
// ---------------------------------------------------------------------------

/// The feeder's item: a broken machine's drop carries its buffer, bar and augments, and placing
/// it clamps the numbers back to the capacities (slice 2's route).
pub(crate) struct FeederItem;

#[mod_api::horizon_part]
impl ItemPart for FeederItem {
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
        if let Some(patch) = clamp_patch(&saved) {
            let _ = entity.merge_data(host, patch);
        }
    }
}

// ---------------------------------------------------------------------------
// The saved compound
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

/// The bar from the save: a key the save never wrote is a **full** bar, not an empty one.
fn read_progress(nbt: &Compound) -> Option<i32> {
    match nbt.get(&KEY_PROGRESS.into()) {
        Some(Tag::Int(value)) => Some(*value),
        _ => None,
    }
}

/// Whether the feeder holds anything worth carrying on its item.
pub(crate) fn has_contents(saved: &Compound) -> bool {
    let progress = read_progress(saved).unwrap_or(MAX_PROGRESS);
    read_int(saved, KEY_ENERGY) > 0 || progress != MAX_PROGRESS || crate::has_seated_augment(saved)
}

/// The `minecraft:block_entity_data` payload a broken feeder's item carries: an **allowlist** of
/// the machine's own keys, never the snapshot (the engine spills the container's slots beside the
/// block, so a payload holding `Items` would duplicate every stack).
#[must_use]
pub(crate) fn carried_patch(saved: &Compound) -> Compound {
    let mut payload = Compound::new();
    payload.insert("id".into(), Tag::String(ENTITY_ID.into()));
    payload.insert(KEY_ENERGY.into(), Tag::Int(read_int(saved, KEY_ENERGY)));
    payload.insert(
        KEY_PROGRESS.into(),
        Tag::Int(read_progress(saved).unwrap_or(MAX_PROGRESS)),
    );
    if let Some(augments) = crate::carried_augment_slots(saved) {
        payload.insert("augments".into(), augments);
    }
    let mut patch = Compound::new();
    patch.insert("minecraft:block_entity_data".into(), Tag::Compound(payload));
    patch
}

/// The corrections a placed feeder needs when its item carried values outside the capacities.
#[must_use]
pub(crate) fn clamp_patch(saved: &Compound) -> Option<Compound> {
    let mut patch = Compound::new();
    let mut changed = false;
    let energy = read_int(saved, KEY_ENERGY);
    if !(0..=CAPACITY_FE).contains(&energy) {
        write_int(&mut patch, KEY_ENERGY, energy.clamp(0, CAPACITY_FE));
        changed = true;
    }
    let progress = read_int(saved, KEY_PROGRESS);
    if !(0..=MAX_PROGRESS).contains(&progress) {
        write_int(&mut patch, KEY_PROGRESS, progress.clamp(0, MAX_PROGRESS));
        changed = true;
    }
    changed.then_some(patch)
}

// ---------------------------------------------------------------------------
// The commands
// ---------------------------------------------------------------------------

/// `/industrialforegoing energy`/`progress` on the feeder.
pub(crate) fn set_int(host: &mut dyn ServerHost, pos: [i32; 3], key: &str, value: i32) -> bool {
    let Some(entity) = crate::our_entity(host, pos, BLOCK) else {
        return false;
    };
    let mut patch = Compound::new();
    write_int(&mut patch, key, value);
    entity.merge_data(host, patch).unwrap_or(false)
}

/// `/industrialforegoing info` for the feeder: the buffer, the animals behind it, the input, the
/// bar, the augments, the facing and the game time.
pub(crate) fn readout(host: &mut dyn ServerHost, pos: [i32; 3]) -> String {
    let Some(entity) = crate::our_entity(host, pos, BLOCK) else {
        return format!("{pos:?} is not an animal feeder.");
    };
    let Some(data) = entity.data(&*host) else {
        return format!("{pos:?} is not a mod block entity.");
    };
    let progress = read_int(&data, KEY_PROGRESS);
    let augments = crate::read_augments(&data);
    let found = animals_in(host, pos);
    let animals = found.animals.len();
    let ready = found.animals.iter().filter(|animal| animal.ready()).count();
    let input: i32 = (0..INPUT_SLOTS)
        .filter_map(|slot| {
            let index = u32::try_from(slot).ok()?;
            entity.item_slot(&*host, index).ok().flatten()
        })
        .map(|stack| count(&stack))
        .sum();
    let facing = entity
        .level(&*host)
        .and_then(|level| level.block_property(host, pos, SUBFACING))
        .unwrap_or_else(|| "unknown".to_owned());
    let time = entity
        .level(&*host)
        .and_then(|level| level.game_time(host))
        .unwrap_or(0);
    format!(
        "Animal Feeder at {pos:?}: {}/{} FE, animals {animals} ({ready} ready), input {input}, progress {progress}/{}, facing {facing}, augments speed {} efficiency {:.2}, t={time}",
        read_int(&data, KEY_ENERGY),
        CAPACITY_FE,
        Feeder::bar_length(augments),
        augments.speed,
        augments.efficiency,
    )
}

/// The block entity type the declaration made, for the augment seat.
pub(crate) fn kind_of(entity: BlockEntityRef, host: &dyn Host) -> bool {
    entity
        .kind(host)
        .is_some_and(|kind| KIND.get() == Some(&kind))
}

/// The item `block_drops` may write to.
pub(crate) fn item() -> Option<ItemKey> {
    ITEM.get().copied()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_working_area_is_the_single_block_behind_the_machine() {
        let (min, max) = working_area([200, 101, 0], "west").expect("a four-way facing");
        assert_eq!(min, [201.0, 101.0, 0.0], "west faces its placer");
        assert_eq!(max, [202.0, 102.0, 1.0], "one block, never upward");
        assert_eq!(
            working_area([200, 101, 0], "up"),
            None,
            "no subfacing, no area"
        );
    }

    #[test]
    fn the_eighteen_slots_are_inputs_and_nothing_is_an_output() {
        let declared = container();
        assert_eq!(declared.slots, INPUT_SLOTS);
        assert_eq!(declared.inputs, (0..INPUT_SLOTS).collect::<Vec<_>>());
        assert!(declared.outputs.is_empty(), "setOutputFilter is false");
    }

    #[test]
    fn a_broken_feeder_carries_its_buffer_bar_and_augments_but_no_items() {
        let mut nbt = Compound::new();
        write_int(&mut nbt, KEY_ENERGY, 9_600);
        write_int(&mut nbt, KEY_PROGRESS, 50);
        nbt.insert(
            "Items".into(),
            Tag::List(vec![Tag::Compound(Compound::new())]),
        );
        assert!(has_contents(&nbt));
        let patch = carried_patch(&nbt);
        let Some(Tag::Compound(payload)) = patch.get(&"minecraft:block_entity_data".into()) else {
            panic!("no block entity data in the patch");
        };
        assert_eq!(
            payload.get(&"id".into()),
            Some(&Tag::String(ENTITY_ID.into()))
        );
        assert_eq!(read_int(payload, KEY_ENERGY), 9_600);
        assert_eq!(read_progress(payload), Some(50));
        assert!(
            !payload.contains_key(&"Items".into()),
            "the engine spills the slots; a payload would duplicate them"
        );
    }

    #[test]
    fn a_placed_feeder_clamps_what_its_item_carried() {
        let mut over = Compound::new();
        write_int(&mut over, KEY_ENERGY, 90_000);
        write_int(&mut over, KEY_PROGRESS, 4_000);
        let patch = clamp_patch(&over).expect("out-of-range values are corrected");
        assert_eq!(read_int(&patch, KEY_ENERGY), CAPACITY_FE);
        assert_eq!(read_int(&patch, KEY_PROGRESS), MAX_PROGRESS);
        assert!(
            clamp_patch(&Compound::new()).is_none(),
            "a fresh feeder is left alone"
        );
    }

    #[test]
    fn an_idle_feeder_with_nothing_saved_has_nothing_to_carry() {
        let mut nbt = Compound::new();
        write_int(&mut nbt, KEY_PROGRESS, MAX_PROGRESS);
        assert!(!has_contents(&nbt));
    }
}
