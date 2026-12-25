//! The game side of the **Animal Baby Separator** (`ModuleAgricultureHusbandry.ANIMAL_BABY_SEPARATOR`).
//!
//! Upstream's `AnimalBabySeparatorTile` is an `IndustrialAreaWorkingTile`: a bar that counts
//! **down** from 100, a **10,000 FE** buffer, and a working area of
//! `RangeManager(BEHIND).get(0)` — the **single block behind** the machine. At zero it spends
//! 400 FE moving the first animal of the selected mode from that block to the block in front of
//! the machine (`setBlockPos.relative(getFacingDirection())`, at the block's own `y`). The two modes
//! are the saved `movingAdults` boolean: babies by default, adults after the toggle. Upstream's
//! toggle is a GUI button; with no GUI this port exposes the same saved boolean through
//! `/industrialforegoing mode` and prints it in the machine's `info` line.
//!
//! # What the pin cannot do, and what the port does instead
//!
//! - The jar filters `level.getEntitiesOfClass(Animal.class, …)`, a Java class test. The pin has no
//!   `Animal` type predicate, so the port narrows with the entity's spawn category (every animal is
//!   a creature, water creature, ambient, axolotl, underground water creature or water ambient;
//!   `Monster` and `Misc` are left out) and then reads `LivingEntity.isBaby`. A monster or a
//!   villager in the area is never a candidate, as upstream; a fish is (it is water life, not an
//!   `Animal`) where upstream would ignore it. Recorded as a deviation in `notes.md`.
//! - Upstream moves the animal with `Entity.setPos`, a raw position write. The pin's write is
//!   [`EntityRef::teleport_to`] (`/tp` semantics: a rider dismounts and the client is sent a
//!   teleport). For a standing animal the effect is the same; the difference is recorded.
//!
//! The arithmetic is [`crate::separator`]; this module only reads the game and writes the result.

use std::sync::OnceLock;

use mod_api::{
    self, BlockEntityPart, BlockEntityRef, BlockEntityTickEvent, BlockEntityTicksEvent, BlockPart,
    Compound, EntityRef, Host, ItemKey, ItemPart, LevelHost, MobCategory, ModEnergyBuffer,
    OnBlockPlacedByEvent, Registrar, ServerHost, StateForPlacementEvent, Tag,
};

use crate::separator::{Animal, CAPACITY_FE, MAX_PROGRESS, Mode, Separator, Step};

/// The machine (`ModuleAgricultureHusbandry.ANIMAL_BABY_SEPARATOR`).
pub const BLOCK: &str = "industrialforegoing:animal_baby_separator";
/// Its block entity type, a bare name so the mod's namespace qualifies it.
pub const ENTITY: &str = "animal_baby_separator";
/// The block entity type's registry id, which `minecraft:block_entity_data` tags its payload with.
pub const ENTITY_ID: &str = "industrialforegoing:animal_baby_separator";
/// The state property Titanium's `RotationType.FOUR_WAY` sets.
pub const SUBFACING: &str = "subfacing";
/// The saved keys: the buffer and the bar.
const KEY_ENERGY: &str = "energy";
const KEY_PROGRESS: &str = "progress";
/// `AnimalBabySeparatorTile`'s `@Save movingAdults`, which `saveSettings` writes as
/// `ABS_movingAdults` (upstream reads it back in `loadSettings`).
const KEY_MOVING_ADULTS: &str = "ABS_movingAdults";

/// The block entity type and the item, resolved once in `register`: `block_drops` and the command
/// path run with a read-only host, which cannot name either.
static KIND: OnceLock<mod_api::BlockEntityTypeKey> = OnceLock::new();
static ITEM: OnceLock<ItemKey> = OnceLock::new();

// ---------------------------------------------------------------------------
// The declarations
// ---------------------------------------------------------------------------

/// Declare the machine: its block entity type, its 10,000 FE buffer and the Part that ticks it.
pub(crate) fn declare(r: &mut dyn Registrar) {
    let block = r.block_key(BLOCK);
    let item = r.item_key(BLOCK);
    let _ = ITEM.set(item);
    r.item_part(item, SeparatorItem);
    let kind = r.block_entity_type(ENTITY).blocks(&[ENTITY]).build();
    let _ = KIND.set(kind);
    r.block_entity_part(&kind, SeparatorPart)
        .expect("the separator's Part attaches to the type this mod just declared");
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
}

// ---------------------------------------------------------------------------
// The Part
// ---------------------------------------------------------------------------

/// The separator: its placement rotation, the augment seat and its tick.
pub(crate) struct SeparatorPart;

#[mod_api::horizon_part]
impl BlockPart for SeparatorPart {
    /// `RotationType.FOUR_WAY`: a placed separator faces its placer, and its working area is the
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

    /// `IndustrialWorkingTile.canAcceptAugment`: both a speed and an efficiency addon seat, in the
    /// same two saved slots the other machines use.
    fn use_item_on(
        &self,
        host: &mut dyn ServerHost,
        event: &mut mod_api::UseItemOnEvent<'_>,
    ) -> Option<mod_api::InteractionResult> {
        crate::seat_from_click(host, event)
    }
}

#[mod_api::horizon_part]
impl BlockEntityPart for SeparatorPart {
    fn block_entity_ticks(&self, _host: &dyn Host, event: &mut BlockEntityTicksEvent<'_>) {
        event.ticks = true;
    }

    /// One server tick: fall the bar and, at zero, run one attempt over the block behind.
    fn block_entity_tick(&self, host: &mut dyn ServerHost, event: &mut BlockEntityTickEvent<'_>) {
        let pos = event.pos;
        let entity = &mut *event.entity;
        let mut separator = Separator::from_saved(
            read_int(&entity.nbt, KEY_ENERGY),
            read_progress(&entity.nbt),
            read_flag(&entity.nbt, KEY_MOVING_ADULTS),
        );
        let augments = crate::read_augments(&entity.nbt);
        let found = animals_in(host, pos);
        match separator.tick(augments, &found.animals) {
            Step::Move { at } => {
                if let Some(animal) = found.entities.get(at).copied()
                    && let Some(destination) = front(host, pos)
                {
                    let [x, y, z] = destination;
                    let destination = [f64::from(x) + 0.5, f64::from(y), f64::from(z) + 0.5];
                    let _ = animal.teleport_to(host, destination, None);
                }
            }
            Step::Working | Step::Idle => {}
        }
        write_int(&mut entity.nbt, KEY_ENERGY, separator.energy);
        write_int(&mut entity.nbt, KEY_PROGRESS, separator.progress);
    }
}

// ---------------------------------------------------------------------------
// The working area and the animals in it
// ---------------------------------------------------------------------------

/// What stands in the working area this attempt: the filter's animals, and the entities behind
/// them (the move's animal is the one at the rule's index).
struct Found {
    animals: Vec<Animal>,
    entities: Vec<EntityRef>,
}

/// Every living animal in the block behind the machine, in the level's order.
fn animals_in(host: &mut dyn ServerHost, pos: [i32; 3]) -> Found {
    let mut found = Found {
        animals: Vec::new(),
        entities: Vec::new(),
    };
    let Some((min, max)) = working_area_of(host, pos) else {
        return found;
    };
    let Some(level) = host.level(host.dimension()) else {
        return found;
    };
    let Some(entities) = level.entities_in(&*host, min, max) else {
        return found;
    };
    for entity in entities {
        let Some(living) = host.living(entity) else {
            continue;
        };
        if !living.alive(&*host).unwrap_or(false) {
            continue;
        }
        // The jar's `Animal.class` filter, narrowed as far as the pin allows: a spawn category
        // (`Monster`/`Misc` never hold an `Animal`) and then the baby flag.
        if matches!(
            entity.classification(&*host),
            None | Some(MobCategory::Monster) | Some(MobCategory::Misc)
        ) {
            continue;
        }
        let Some(baby) = living.baby(&*host) else {
            continue;
        };
        found.animals.push(Animal { baby });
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

/// The cell the machine moves an animal into: `blockPos.relative(getFacingDirection())`.
fn front(host: &mut dyn ServerHost, pos: [i32; 3]) -> Option<[i32; 3]> {
    let level = host.level(host.dimension())?;
    let facing = level.block_property(&*host, pos, SUBFACING)?;
    let [dx, dy, dz] = towards(&facing)?;
    Some([pos[0] + dx, pos[1] + dy, pos[2] + dz])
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

/// The offset of the block a machine facing `facing` points at (`Direction.getNormal`).
fn towards(facing: &str) -> Option<[i32; 3]> {
    match facing {
        "north" => Some([0, 0, -1]),
        "south" => Some([0, 0, 1]),
        "east" => Some([1, 0, 0]),
        "west" => Some([-1, 0, 0]),
        _ => None,
    }
}

// ---------------------------------------------------------------------------
// The machine's item
// ---------------------------------------------------------------------------

/// The separator's item: a broken machine's drop carries its buffer, bar, mode and augments, and
/// placing it clamps the numbers back to the capacities (slice 2's route).
pub(crate) struct SeparatorItem;

#[mod_api::horizon_part]
impl ItemPart for SeparatorItem {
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

/// A saved boolean: 1.21's `putBoolean` writes a byte, older data an int.
fn read_flag(nbt: &Compound, key: &str) -> bool {
    read_int(nbt, key) != 0
}

/// The bar from the save: a key the save never wrote is a **full** bar, not an empty one.
fn read_progress(nbt: &Compound) -> Option<i32> {
    match nbt.get(&KEY_PROGRESS.into()) {
        Some(Tag::Int(value)) => Some(*value),
        _ => None,
    }
}

/// Whether the separator holds anything worth carrying on its item.
pub(crate) fn has_contents(saved: &Compound) -> bool {
    let progress = read_progress(saved).unwrap_or(MAX_PROGRESS);
    read_int(saved, KEY_ENERGY) > 0
        || progress != MAX_PROGRESS
        || read_flag(saved, KEY_MOVING_ADULTS)
        || crate::has_seated_augment(saved)
}

/// The `minecraft:block_entity_data` payload a broken separator's item carries.
#[must_use]
pub(crate) fn carried_patch(saved: &Compound) -> Compound {
    let mut payload = saved.clone();
    payload.insert("id".into(), Tag::String(ENTITY_ID.into()));
    let mut patch = Compound::new();
    patch.insert("minecraft:block_entity_data".into(), Tag::Compound(payload));
    patch
}

/// The corrections a placed separator needs when its item carried values outside the capacities.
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

/// `/industrialforegoing energy`/`progress` on the separator.
pub(crate) fn set_int(host: &mut dyn ServerHost, pos: [i32; 3], key: &str, value: i32) -> bool {
    let Some(entity) = crate::our_entity(host, pos, BLOCK) else {
        return false;
    };
    let mut patch = Compound::new();
    write_int(&mut patch, key, value);
    entity.merge_data(host, patch).unwrap_or(false)
}

/// `/industrialforegoing mode`: the saved `movingAdults` toggle (0 babies, 1 adults).
pub(crate) fn set_mode(host: &mut dyn ServerHost, pos: [i32; 3], moving_adults: bool) -> bool {
    let Some(entity) = crate::our_entity(host, pos, BLOCK) else {
        return false;
    };
    let mut patch = Compound::new();
    patch.insert(
        KEY_MOVING_ADULTS.into(),
        Tag::Byte(if moving_adults { 1 } else { 0 }),
    );
    entity.merge_data(host, patch).unwrap_or(false)
}

/// `/industrialforegoing info` for the separator: the buffer, the animals behind it by mode, the
/// bar, the augments, the facing and the game time.
pub(crate) fn readout(host: &mut dyn ServerHost, pos: [i32; 3]) -> String {
    let Some(entity) = crate::our_entity(host, pos, BLOCK) else {
        return format!("{pos:?} is not an animal baby separator.");
    };
    let Some(data) = entity.data(&*host) else {
        return format!("{pos:?} is not a mod block entity.");
    };
    let progress = read_int(&data, KEY_PROGRESS);
    let mode = Mode::from_saved(read_flag(&data, KEY_MOVING_ADULTS));
    let augments = crate::read_augments(&data);
    let found = animals_in(host, pos);
    let animals = found.animals.len();
    let babies = found.animals.iter().filter(|animal| animal.baby).count();
    let facing = entity
        .level(&*host)
        .and_then(|level| level.block_property(host, pos, SUBFACING))
        .unwrap_or_else(|| "unknown".to_owned());
    let time = entity
        .level(&*host)
        .and_then(|level| level.game_time(host))
        .unwrap_or(0);
    format!(
        "Animal Baby Separator at {pos:?}: {}/{} FE, animals {animals} (babies {babies}, adults {}), moving {}, progress {progress}/{}, facing {facing}, augments speed {} efficiency {:.2}, t={time}",
        read_int(&data, KEY_ENERGY),
        CAPACITY_FE,
        animals - babies,
        mode.label(),
        Separator::bar_length(augments),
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
    fn the_front_is_the_cell_the_facing_points_at() {
        assert_eq!(towards("west"), Some([-1, 0, 0]));
        assert_eq!(towards("north"), Some([0, 0, -1]));
        assert_eq!(behind("west"), Some([1, 0, 0]));
        assert_eq!(behind("north"), Some([0, 0, 1]));
        assert_eq!(towards("up"), None);
    }

    #[test]
    fn the_mode_round_trips_through_the_saved_byte() {
        let mut nbt = Compound::new();
        assert!(!read_flag(&nbt, KEY_MOVING_ADULTS));
        nbt.insert(KEY_MOVING_ADULTS.into(), Tag::Byte(1));
        assert!(read_flag(&nbt, KEY_MOVING_ADULTS));
        assert_eq!(Mode::from_saved(true), Mode::Adults);
        nbt.insert(KEY_MOVING_ADULTS.into(), Tag::Int(0));
        assert!(!read_flag(&nbt, KEY_MOVING_ADULTS));
    }

    #[test]
    fn a_broken_separator_carries_its_buffer_bar_mode_and_augments() {
        let mut nbt = Compound::new();
        write_int(&mut nbt, KEY_ENERGY, 9_600);
        write_int(&mut nbt, KEY_PROGRESS, 25);
        nbt.insert(KEY_MOVING_ADULTS.into(), Tag::Byte(1));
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
        assert!(read_flag(payload, KEY_MOVING_ADULTS));
    }

    #[test]
    fn a_placed_separator_clamps_what_its_item_carried() {
        let mut over = Compound::new();
        write_int(&mut over, KEY_ENERGY, 90_000);
        write_int(&mut over, KEY_PROGRESS, 4_000);
        let patch = clamp_patch(&over).expect("out-of-range values are corrected");
        assert_eq!(read_int(&patch, KEY_ENERGY), CAPACITY_FE);
        assert_eq!(read_int(&patch, KEY_PROGRESS), MAX_PROGRESS);
        assert!(
            clamp_patch(&Compound::new()).is_none(),
            "a fresh separator is left alone"
        );
    }

    #[test]
    fn an_idle_separator_with_nothing_saved_has_nothing_to_carry() {
        let mut nbt = Compound::new();
        write_int(&mut nbt, KEY_PROGRESS, MAX_PROGRESS);
        assert!(!has_contents(&nbt));
    }
}
