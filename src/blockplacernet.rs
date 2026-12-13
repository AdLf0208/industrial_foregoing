//! The game side of the **Block Placer** (`BlockPlacerTile` at `ce2852db`).
//!
//! Upstream's `RangeManager.RangeType.BEHIND` at range 0 is the single cell opposite the machine's
//! six-way `facing`. On a finished bar, with 1,000 FE and an empty pointed cell, the first
//! `BlockItem` in its 18-slot input is placed and one is consumed, for exactly 1,000 FE and a
//! 100-tick rest. An empty input, an occupied cell or an uncharged buffer places nothing and spends
//! nothing. The pure arithmetic lives in [`crate::blockplacer`]; `src/runtime.rs` is untouched.

use std::sync::OnceLock;

use mod_api::{
    self, BlockEntityPart, BlockEntityRef, BlockEntityTickEvent, BlockEntityTicksEvent, BlockPart,
    BlockState, BlockUpdateFlags, Compound, Host, InteractionResult, ItemKey, ItemPart, LevelHost,
    ModContainer, ModEnergyBuffer, OnBlockPlacedByEvent, Registrar, ServerHost,
    StateForPlacementEvent, Tag, UseItemOnEvent,
};

use crate::blockplacer::{Attempt, BlockPlacer, CAPACITY_FE, MAX_PROGRESS, SLOTS};

/// `ModuleResourceProduction.BLOCK_PLACER`.
pub const BLOCK: &str = "industrialforegoing:block_placer";
/// The bare block entity type name; the mod's namespace qualifies it.
pub const ENTITY: &str = "block_placer";
/// The `minecraft:block_entity_data` id.
pub const ENTITY_ID: &str = "industrialforegoing:block_placer";
/// `IndustrialBlock.RotationType.SIX_WAY` property, carried by the jar's blockstate.
pub const FACING: &str = "facing";
/// Saved keys: the buffer and the falling bar. The input is the block entity's container.
const KEY_ENERGY: &str = "energy";
const KEY_PROGRESS: &str = "progress";
/// `level.isEmptyBlock(pointed)`: the cell must be air for the fake player to place into it.
const AIR: &str = "minecraft:air";
/// `level.setBlockAndUpdate`: neighbours and clients both see the write.
fn flags() -> BlockUpdateFlags {
    BlockUpdateFlags::NEIGHBORS | BlockUpdateFlags::CLIENTS
}

static KIND: OnceLock<mod_api::BlockEntityTypeKey> = OnceLock::new();
static ITEM: OnceLock<ItemKey> = OnceLock::new();

/// Declare the block entity type, its 10,000 FE buffer, its 18-slot input container and its Parts.
/// There is no tank: unlike its sibling fluid placer, this machine carries blocks, not fluid.
pub(crate) fn declare(r: &mut dyn Registrar) {
    let block = r.block_key(BLOCK);
    let item = r.item_key(BLOCK);
    let _ = ITEM.set(item);
    r.item_part(item, PlacerItem);
    let kind = r.block_entity_type(ENTITY).blocks(&[ENTITY]).build();
    let _ = KIND.set(kind);
    r.block_entity_part(&kind, PlacerPart)
        .expect("the block placer's Part attaches to the type this mod just declared");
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

/// `SidedInventoryComponent("input", 54, 22, 3 * 6, 0)`: eighteen input-only slots. The pin has no
/// per-slot item predicate, so the tick enforces the `BlockItem` shape (gap 95).
#[must_use]
pub fn container() -> ModContainer {
    let every: Vec<usize> = (0..SLOTS).collect();
    let mut container = ModContainer {
        slots: SLOTS,
        ..ModContainer::default()
    };
    container.faces = [
        every.clone(),
        every.clone(),
        every.clone(),
        every.clone(),
        every.clone(),
        every,
    ];
    container.inputs = (0..SLOTS).collect();
    container
}

/// The offset of the cell behind a six-way face (`Direction.getOpposite`).
#[must_use]
pub fn behind(facing: &str) -> Option<[i32; 3]> {
    match facing {
        "north" => Some([0, 0, 1]),
        "south" => Some([0, 0, -1]),
        "east" => Some([-1, 0, 0]),
        "west" => Some([1, 0, 0]),
        "up" => Some([0, -1, 0]),
        "down" => Some([0, 1, 0]),
        _ => None,
    }
}

/// `RangeType.BEHIND` at range 0: the one cell opposite the machine's `facing`.
#[must_use]
pub fn area(pos: [i32; 3], facing: &str) -> Option<[i32; 3]> {
    let [dx, dy, dz] = behind(facing)?;
    Some([pos[0] + dx, pos[1] + dy, pos[2] + dz])
}

/// The placement rotation and the augment seat, then the block entity's tick.
pub(crate) struct PlacerPart;

#[mod_api::horizon_part]
impl BlockPart for PlacerPart {
    fn state_for_placement(
        &self,
        level: &dyn LevelHost,
        event: &mut StateForPlacementEvent<'_>,
    ) -> Option<Option<BlockState>> {
        let faced = level.state_with_property(
            event.state,
            FACING,
            crate::facing_for_placement(event.context.yaw, event.context.pitch),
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
impl BlockEntityPart for PlacerPart {
    fn block_entity_ticks(&self, _host: &dyn Host, event: &mut BlockEntityTicksEvent<'_>) {
        event.ticks = true;
    }

    /// One server tick: fall the bar; at zero, with power and an empty pointed cell, place the first
    /// block item in the input and let the pure rule spend the FE.
    fn block_entity_tick(&self, host: &mut dyn ServerHost, event: &mut BlockEntityTickEvent<'_>) {
        let pos = event.pos;
        let entity = &mut *event.entity;
        if entity.items.len() < SLOTS {
            entity.items.resize(SLOTS, None);
        }
        let mut placer = BlockPlacer::from_saved(
            read_int(&entity.nbt, KEY_ENERGY),
            read_progress(&entity.nbt),
        );
        let augments = crate::read_augments(&entity.nbt);
        let attempt = if placer.progress > augments.speed.max(1) {
            Attempt::Blocked
        } else if placer.energy < crate::blockplacer::POWER_PER_OPERATION {
            Attempt::NoEnergy
        } else {
            match place(host, &mut entity.items, pos) {
                true => Attempt::Placed,
                false => Attempt::Blocked,
            }
        };
        let _step = placer.tick(augments, attempt);
        write_int(&mut entity.nbt, KEY_ENERGY, placer.energy);
        write_int(&mut entity.nbt, KEY_PROGRESS, placer.progress);
    }
}

/// Try the first block item in the eighteen slots: the pointed cell must be loaded and empty, and
/// the item's block's default state is written there (the pin's stand-in for the fake player's
/// `placeBlock`). On success one item is consumed. Returns whether a block was placed.
fn place(
    host: &mut dyn ServerHost,
    items: &mut [Option<mod_api::ItemStack>],
    pos: [i32; 3],
) -> bool {
    let Some(level) = host.level(host.dimension()) else {
        return false;
    };
    let Some(facing) = level.block_property(&*host, pos, FACING) else {
        return false;
    };
    let Some(target) = area(pos, &facing) else {
        return false;
    };
    if !level.is_loaded(&*host, target) {
        return false;
    }
    // `level.isEmptyBlock(pointed)`: the fake player only places into an empty cell.
    let Some(block) = level.block(&*host, target) else {
        return false;
    };
    if block.id(&*host) != AIR {
        return false;
    }
    let mut chosen = None;
    for (index, stack) in items.iter().enumerate() {
        let Some(stack) = stack else {
            continue;
        };
        // `instanceof BlockItem`: the pin names a block item's block through this read.
        let Some(block) = host.item_block(stack.item()) else {
            continue;
        };
        chosen = Some((index, block));
        break;
    }
    let Some((index, block)) = chosen else {
        return false;
    };
    let Some(state) = host.block_state_default(block) else {
        return false;
    };
    let _ = level.set_block(host, target, state, flags());
    if let Some(stack) = items.get_mut(index).and_then(Option::take) {
        items[index] = stack.shrink(1);
    }
    true
}

/// The machine's item: a broken one carries its buffer and bar back.
pub(crate) struct PlacerItem;

#[mod_api::horizon_part]
impl ItemPart for PlacerItem {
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

/// A bar the save never wrote starts full (`ProgressBarComponent(100, 100)`).
fn read_progress(nbt: &Compound) -> Option<i32> {
    match nbt.get(&KEY_PROGRESS.into()) {
        Some(Tag::Int(value)) => Some(*value),
        _ => None,
    }
}

/// FE, an unfinished bar or an item in the input give the broken machine something to carry.
pub(crate) fn has_contents(saved: &Compound) -> bool {
    read_int(saved, KEY_ENERGY) > 0
        || read_progress(saved).is_some_and(|progress| progress != MAX_PROGRESS)
        || saved
            .get(&"Items".into())
            .is_some_and(|items| matches!(items, Tag::List(entries) if !entries.is_empty()))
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

/// `/industrialforegoing info` for this machine: the buffer, bar, pointed cell, facing, saved input
/// and game time — all read from the game, not from `runtime.rs`.
pub(crate) fn readout(host: &mut dyn ServerHost, pos: [i32; 3]) -> String {
    let Some(entity) = crate::our_entity(host, pos, BLOCK) else {
        return format!("{pos:?} is not a block placer.");
    };
    let Some(data) = entity.data(&*host) else {
        return format!("{pos:?} is not a mod block entity.");
    };
    let energy = read_int(&data, KEY_ENERGY);
    let progress = read_progress(&data).unwrap_or(MAX_PROGRESS);
    let augments = crate::read_augments(&data);
    let level = entity.level(&*host);
    let facing = level
        .as_ref()
        .and_then(|level| level.block_property(host, pos, FACING))
        .unwrap_or_else(|| "unknown".to_owned());
    let time = level
        .as_ref()
        .and_then(|level| level.game_time(host))
        .unwrap_or(0);
    let pointed = level
        .as_ref()
        .and_then(|_| area(pos, &facing))
        .map_or_else(|| "none".to_owned(), |p| format!("{p:?}"));
    let mut input = Vec::new();
    for slot in 0..SLOTS as u32 {
        if let Ok(Some(stack)) = entity.item_slot(&*host, slot) {
            input.push(format!("{}x {}", stack.count(), stack.item().id(&*host)));
        }
    }
    let input = if input.is_empty() {
        "empty".to_owned()
    } else {
        input.join(", ")
    };
    format!(
        "Block Placer at {pos:?}: {energy}/{CAPACITY_FE} FE, progress {progress}/{}, pointing {pointed}, facing {facing}, input {input}, augments speed {} efficiency {:.2}, t={time}",
        BlockPlacer::bar_length(augments),
        augments.speed,
        augments.efficiency,
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_six_way_facing_points_opposite_itself() {
        assert_eq!(behind("north"), Some([0, 0, 1]));
        assert_eq!(behind("south"), Some([0, 0, -1]));
        assert_eq!(behind("east"), Some([-1, 0, 0]));
        assert_eq!(behind("west"), Some([1, 0, 0]));
        assert_eq!(behind("up"), Some([0, -1, 0]));
        assert_eq!(behind("down"), Some([0, 1, 0]));
        assert_eq!(behind("other"), None);
    }

    #[test]
    fn the_working_area_is_the_single_cell_behind_the_machine() {
        assert_eq!(area([10, 20, 30], "west"), Some([11, 20, 30]));
        assert_eq!(area([10, 20, 30], "up"), Some([10, 19, 30]));
    }

    #[test]
    fn the_container_declares_eighteen_input_slots() {
        let container = container();
        assert_eq!(container.slots, 18);
        assert_eq!(container.inputs, (0..18).collect::<Vec<_>>());
        assert_eq!(container.faces.len(), 6);
        assert!(container.outputs.is_empty());
    }

    #[test]
    fn a_saved_machine_clamps_its_numbers_and_a_fresh_bar_is_full() {
        let mut nbt = Compound::new();
        assert_eq!(read_int(&nbt, KEY_ENERGY), 0);
        assert_eq!(read_progress(&nbt), None);
        write_int(&mut nbt, KEY_ENERGY, 9_000);
        write_int(&mut nbt, KEY_PROGRESS, 12);
        assert_eq!(read_int(&nbt, KEY_ENERGY), 9_000);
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
        assert_eq!(read_progress(payload), Some(8));
    }
}
