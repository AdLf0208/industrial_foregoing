//! Pure rules of the **Sludge Refiner** (`SludgeRefinerTile` at `ce2852db`).
//!
//! Upstream's `IndustrialProcessingTile` runs one shared bar **rising** from 0 to
//! [`MAX_PROGRESS`]: every working tick costs [`POWER_PER_TICK`] FE, and the tile works
//! only while its sludge tank holds at least [`SLUDGE_MB_PER_OPERATION`]. At the bar's
//! length `onFinish` draws one item from the `industrialforegoing:sludge` item tag
//! (`IndustrialTags.Items.SLUDGE_OUTPUT`), and only when the 15-slot output can take it
//! does it drain exactly 500 mB and insert one.
//!
//! The draw is an input to these rules, not a host call: the glue draws the index from
//! the level's random stream (or the harness's pin) and names the item. The item slots
//! are this module's numbers too: the glue in [`crate::sludgenet`] only reads the game,
//! draws the pick and writes the result back. `src/runtime.rs` is untouched.

use crate::runtime::Augments;

/// `SludgeRefinerConfig.maxStoredPower`.
pub const CAPACITY_FE: i32 = 10_000;
/// `SludgeRefinerConfig.powerPerTick` — charged on **every** working tick.
pub const POWER_PER_TICK: i32 = 40;
/// `IndustrialProcessingTile.getMaxProgress()`: the shared bar's length.
pub const MAX_PROGRESS: i32 = 100;
/// `SludgeRefinerConfig.maxSludgeTankSize`.
pub const TANK_CAPACITY_MB: i32 = 8_000;
/// `SidedInventoryComponent("output", …, 5 * 3, 1)`: fifteen output-only slots.
pub const OUTPUT_SLOTS: usize = 15;
/// `SludgeRefinerTile.canIncrease()` and `onFinish()`'s `drainForced(500, …)`.
pub const SLUDGE_MB_PER_OPERATION: i32 = 500;
/// `ModuleCore.SLUDGE`: the tank's fluid.
pub const SLUDGE: &str = "industrialforegoing:sludge";

/// One item in a slot: its id and count. The components are the glue's.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Stack {
    /// The item id (`minecraft:dirt`).
    pub id: String,
    /// How many.
    pub count: i32,
}

impl Stack {
    /// `count` of `id`.
    #[must_use]
    pub fn new(id: impl Into<String>, count: i32) -> Self {
        Self {
            id: id.into(),
            count: count.max(0),
        }
    }
}

/// The item one completion drew from the tag: its id and its own max stack size, as the
/// glue read them from the game.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Pick {
    /// The drawn item id.
    pub id: String,
    /// The item's `minecraft:max_stack_size`.
    pub max_stack: i32,
}

/// What one tick did.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub enum Step {
    /// The bar could not work: it is at 0 and no FE was taken.
    #[default]
    Idle,
    /// The bar rose and [`POWER_PER_TICK`] FE was taken.
    Working,
    /// The bar reached its length and `onFinish` ran.
    Completed(Completion),
}

/// What a finished bar did.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub enum Completion {
    /// The tag draw named no item (an empty tag): nothing drained, nothing inserted.
    #[default]
    NoPick,
    /// The drawn item fits nowhere in the output: nothing drained, nothing inserted.
    NoRoom,
    /// The item was inserted into `slot` and 500 mB were drained.
    Refined {
        /// The output slot that took it.
        slot: usize,
        /// The inserted item id.
        id: String,
    },
}

/// The machine's saved state and its fifteen output slots, as one value the glue converts
/// to and from the game.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Refiner {
    /// FE in the buffer.
    pub energy: i32,
    /// The bar, `0..=length`.
    pub progress: i32,
    /// Titanium's `progressIncrease`: last tick's rate, 1 until a speed augment sets it.
    pub increase: i32,
    /// `industrialforegoing:sludge` in the fill-only tank, in mB.
    pub tank_mb: i32,
    /// The fifteen output slots.
    pub outputs: [Option<Stack>; OUTPUT_SLOTS],
}

impl Default for Refiner {
    fn default() -> Self {
        Self {
            energy: 0,
            progress: 0,
            increase: 1,
            tank_mb: 0,
            outputs: [const { None }; OUTPUT_SLOTS],
        }
    }
}

impl Refiner {
    /// A machine from its save: the buffer, the tank and the bar clamp; a bar the save never
    /// wrote starts at 0 (`ProgressBarComponent(0, maxProgress)`).
    #[must_use]
    pub fn from_saved(energy: i32, progress: Option<i32>, tank_mb: i32) -> Self {
        Self {
            energy: energy.clamp(0, CAPACITY_FE),
            progress: progress.unwrap_or(0).max(0),
            increase: 1,
            tank_mb: tank_mb.clamp(0, TANK_CAPACITY_MB),
            outputs: [const { None }; OUTPUT_SLOTS],
        }
    }

    /// The bar's length with the seated efficiency augment: `floor(100 × efficiency)`, never
    /// 0 (Titanium's `onStart`).
    #[must_use]
    pub fn bar_length(augments: Augments) -> i32 {
        // Java's `(int) Math.floor(getMaxProgress() * float)`: the multiply is in f32.
        let scaled = (MAX_PROGRESS as f32 * augments.efficiency).floor() as i32;
        scaled.max(1)
    }

    /// `canIncrease()`: the tank holds at least one operation's sludge.
    #[must_use]
    pub fn can_work(&self) -> bool {
        self.tank_mb >= SLUDGE_MB_PER_OPERATION
    }

    /// One server tick: Titanium's `ProgressBarComponent` and, at its length, `onFinish`.
    pub fn tick(&mut self, augments: Augments, draw: impl FnOnce() -> Option<Pick>) -> Step {
        // `ProgressBarComponent`'s predicate: shouldWork() (the default IGNORE redstone action
        // is always true) && the buffer holds this tick's power && the tile's canIncrease().
        if self.energy < POWER_PER_TICK || !self.can_work() {
            // `MultiProgressBarHandler.update`: a bar that cannot work resets, taking nothing.
            self.progress = 0;
            return Step::Idle;
        }
        let length = Self::bar_length(augments);
        // `tickBar`: the rise (and the FE) only while the bar is below its length;
        // `onTickWork` sets the next rate, so a speed augment shows from the second tick.
        if self.progress < length {
            self.progress += self.increase.max(1);
            self.energy -= POWER_PER_TICK;
            self.increase = augments.speed.max(1);
        }
        if self.progress < length {
            return Step::Working;
        }
        // `tickBar` resets the bar, then `onFinishWork` runs `onFinish`: one draw from the tag,
        // and only an item the 15-slot output can take is inserted and pays the 500 mB.
        self.progress = 0;
        let Some(pick) = draw() else {
            return Step::Completed(Completion::NoPick);
        };
        let slot = self.outputs.iter().position(|slot| match slot {
            None => true,
            Some(stack) => stack.id == pick.id && stack.count < pick.max_stack,
        });
        let Some(slot) = slot else {
            return Step::Completed(Completion::NoRoom);
        };
        match &mut self.outputs[slot] {
            Some(stack) => stack.count += 1,
            empty => *empty = Some(Stack::new(pick.id.clone(), 1)),
        }
        self.tank_mb = (self.tank_mb - SLUDGE_MB_PER_OPERATION).max(0);
        Step::Completed(Completion::Refined { slot, id: pick.id })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::runtime::{Augment, AugmentType};

    fn speed(value: f32) -> Augments {
        Augments::from_slots([
            Some(Augment {
                kind: AugmentType::Speed,
                value,
            }),
            None,
        ])
    }

    fn efficiency(value: f32) -> Augments {
        Augments::from_slots([
            Some(Augment {
                kind: AugmentType::Efficiency,
                value,
            }),
            None,
        ])
    }

    fn dirt() -> Pick {
        Pick {
            id: "minecraft:dirt".to_owned(),
            max_stack: 64,
        }
    }

    /// The completion of a bar that refined `slot`.
    fn refined(slot: usize) -> Step {
        Step::Completed(Completion::Refined {
            slot,
            id: "minecraft:dirt".to_owned(),
        })
    }

    #[test]
    fn the_constants_are_the_artefact_own_fields() {
        assert_eq!(CAPACITY_FE, 10_000);
        assert_eq!(POWER_PER_TICK, 40);
        assert_eq!(MAX_PROGRESS, 100);
        assert_eq!(TANK_CAPACITY_MB, 8_000);
        assert_eq!(OUTPUT_SLOTS, 15);
        assert_eq!(SLUDGE_MB_PER_OPERATION, 500);
        assert_eq!(SLUDGE, "industrialforegoing:sludge");
    }

    #[test]
    fn a_fresh_machine_has_an_unstarted_bar_and_empty_slots() {
        let machine = Refiner::default();
        assert_eq!(machine.energy, 0);
        assert_eq!(machine.progress, 0);
        assert_eq!(machine.increase, 1);
        assert_eq!(machine.tank_mb, 0);
        assert_eq!(machine.outputs, [const { None }; OUTPUT_SLOTS]);
    }

    #[test]
    fn saved_values_clamp_to_the_buffer_bar_and_tank() {
        let machine = Refiner::from_saved(90_000, Some(4_000), 99_999);
        assert_eq!(machine.energy, CAPACITY_FE);
        assert_eq!(machine.tank_mb, TANK_CAPACITY_MB);
        // A saved bar is not re-clamped to its length.
        assert_eq!(machine.progress, 4_000);
        let machine = Refiner::from_saved(-5, None, -5);
        assert_eq!(machine.energy, 0);
        assert_eq!(machine.progress, 0);
        assert_eq!(machine.tank_mb, 0);
    }

    #[test]
    fn the_bar_length_follows_efficiency() {
        assert_eq!(Refiner::bar_length(Augments::NONE), 100);
        assert_eq!(Refiner::bar_length(efficiency(0.8)), 80);
        assert_eq!(Refiner::bar_length(efficiency(0.0)), 1);
    }

    #[test]
    fn four_hundred_ninety_nine_mb_cannot_work() {
        let mut machine = Refiner::from_saved(10_000, Some(60), 499);
        assert!(!machine.can_work());
        let step = machine.tick(Augments::NONE, || Some(dirt()));
        assert_eq!(step, Step::Idle);
        assert_eq!(machine.progress, 0);
        assert_eq!(machine.energy, 10_000);
    }

    #[test]
    fn five_hundred_mb_runs_one_tick_for_forty_fe() {
        let mut machine = Refiner::from_saved(10_000, Some(0), 500);
        assert!(machine.can_work());
        let step = machine.tick(Augments::NONE, || Some(dirt()));
        assert_eq!(step, Step::Working);
        assert_eq!(machine.progress, 1);
        assert_eq!(machine.energy, 9_960);
        // Nothing is drained before the bar finishes.
        assert_eq!(machine.tank_mb, 500);
    }

    #[test]
    fn a_completion_drains_five_hundred_mb_and_inserts_the_pick() {
        let mut machine = Refiner::from_saved(10_000, Some(99), 1_500);
        let step = machine.tick(Augments::NONE, || Some(dirt()));
        assert_eq!(step, refined(0));
        assert_eq!(machine.tank_mb, 1_000);
        assert_eq!(machine.outputs[0], Some(Stack::new("minecraft:dirt", 1)));
        assert_eq!(machine.progress, 0);
        // The FE of the completing tick was spent.
        assert_eq!(machine.energy, 9_960);
    }

    #[test]
    fn a_pick_with_no_room_drains_nothing() {
        let mut machine = Refiner::from_saved(10_000, Some(99), 500);
        machine.outputs = std::array::from_fn(|_| Some(Stack::new("minecraft:dirt", 64)));
        let step = machine.tick(Augments::NONE, || Some(dirt()));
        assert_eq!(step, Step::Completed(Completion::NoRoom));
        assert_eq!(machine.tank_mb, 500);
    }

    #[test]
    fn an_empty_pick_drains_nothing() {
        let mut machine = Refiner::from_saved(10_000, Some(99), 500);
        let step = machine.tick(Augments::NONE, || None);
        assert_eq!(step, Step::Completed(Completion::NoPick));
        assert_eq!(machine.tank_mb, 500);
        assert_eq!(machine.outputs, [const { None }; OUTPUT_SLOTS]);
    }

    #[test]
    fn a_working_tick_does_not_draw() {
        // The draw is `onFinish`'s: it happens once, at the completion, never on a working tick.
        let mut machine = Refiner::from_saved(10_000, Some(0), 500);
        let draws = std::cell::Cell::new(0);
        let step = machine.tick(Augments::NONE, || {
            draws.set(draws.get() + 1);
            Some(dirt())
        });
        assert_eq!(step, Step::Working);
        assert_eq!(draws.get(), 0);
        machine.progress = MAX_PROGRESS - 1;
        let step = machine.tick(Augments::NONE, || {
            draws.set(draws.get() + 1);
            Some(dirt())
        });
        assert!(matches!(
            step,
            Step::Completed(Completion::Refined { slot: 0, .. })
        ));
        assert_eq!(draws.get(), 1);
    }

    #[test]
    fn the_product_merges_into_a_matching_partial_stack() {
        let mut machine = Refiner::from_saved(10_000, Some(99), 500);
        machine.outputs[0] = Some(Stack::new("minecraft:dirt", 63));
        let step = machine.tick(Augments::NONE, || Some(dirt()));
        assert_eq!(step, refined(0));
        assert_eq!(machine.outputs[0], Some(Stack::new("minecraft:dirt", 64)));
        assert_eq!(machine.outputs[1], None);
    }

    #[test]
    fn the_first_output_slot_with_room_takes_the_item() {
        let mut machine = Refiner::from_saved(10_000, Some(99), 500);
        machine.outputs[0] = Some(Stack::new("minecraft:dirt", 64));
        machine.outputs[1] = Some(Stack::new("minecraft:clay", 1));
        let step = machine.tick(Augments::NONE, || Some(dirt()));
        assert_eq!(step, refined(2));
        assert_eq!(machine.outputs[1], Some(Stack::new("minecraft:clay", 1)));
        assert_eq!(machine.outputs[2], Some(Stack::new("minecraft:dirt", 1)));
    }

    #[test]
    fn a_speed_augment_takes_effect_from_the_second_tick() {
        let mut machine = Refiner::from_saved(10_000, Some(0), 500);
        assert_eq!(machine.tick(speed(4.0), || Some(dirt())), Step::Working);
        // The first tick uses last tick's rate of one.
        assert_eq!(machine.progress, 1);
        assert_eq!(machine.tick(speed(4.0), || Some(dirt())), Step::Working);
        assert_eq!(machine.progress, 5);
        assert_eq!(machine.energy, 9_920);
    }

    #[test]
    fn a_bar_seeded_at_its_length_completes_without_spending() {
        // Titanium's `tickBar` only rises (and charges) while `progress < maxProgress`;
        // a bar already at its length goes straight to the completion.
        let mut machine = Refiner::from_saved(10_000, Some(MAX_PROGRESS), 500);
        let step = machine.tick(Augments::NONE, || Some(dirt()));
        assert_eq!(step, refined(0));
        assert_eq!(machine.energy, 10_000);
    }

    #[test]
    fn a_saved_tank_above_capacity_clamps_but_still_refines() {
        let mut machine = Refiner::from_saved(10_000, Some(99), 99_999);
        assert_eq!(machine.tank_mb, TANK_CAPACITY_MB);
        let step = machine.tick(Augments::NONE, || Some(dirt()));
        assert_eq!(step, refined(0));
        assert_eq!(machine.tank_mb, TANK_CAPACITY_MB - SLUDGE_MB_PER_OPERATION);
    }
}
