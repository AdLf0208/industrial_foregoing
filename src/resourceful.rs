//! Pure rules of the **Resourceful Furnace** (`ResourcefulFurnaceTile` at `ce2852db`).
//!
//! Upstream's `IndustrialProcessingTile` runs one shared bar **rising** from 0 to
//! [`MAX_PROGRESS`]: every working tick costs [`POWER_PER_TICK`] FE, and at the bar's length
//! `onFinish` runs over the three input slots. Each slot's matched recipe is the first
//! `minecraft:smelting` recipe whose ingredient tests its stack; a completion clears a processed
//! slot whole, inserts its result into the three output slots and forces `(int)(experience * 20)`
//! mB of `industrialforegoing:essence` into the tank.
//!
//! The item slots are this module's numbers too: the glue in [`crate::resourcefulnet`] only reads
//! the game, builds the recipe products and writes the result back. `src/runtime.rs` is untouched.

use crate::runtime::Augments;

/// `ResourcefulFurnaceConfig.maxStoredPower`.
pub const CAPACITY_FE: i32 = 10_000;
/// `ResourcefulFurnaceConfig.powerPerTick` — charged on **every** working tick. Its comment
/// says 400 FE; the field is 40, and the field is what the game uses.
pub const POWER_PER_TICK: i32 = 40;
/// `IndustrialProcessingTile.getMaxProgress()`: the shared bar's length.
pub const MAX_PROGRESS: i32 = 100;
/// `ResourcefulFurnaceConfig.maxEssenceTankSize` (its comment says 8,000; the field is 16,000).
pub const TANK_CAPACITY_MB: i32 = 16_000;
/// `SidedInventoryComponent("input", …, 3, 0)`.
pub const INPUT_SLOTS: usize = 3;
/// `SidedInventoryComponent("output", …, 3, 1)`.
pub const OUTPUT_SLOTS: usize = 3;
/// Every slot the container declares, inputs then outputs.
pub const SLOTS: usize = INPUT_SLOTS + OUTPUT_SLOTS;
/// `ModuleCore.ESSENCE`, the tank's fluid.
pub const ESSENCE: &str = "industrialforegoing:essence";
/// `onFinish`'s `experience * 20`: the mB each point of experience is worth.
pub const MB_PER_XP: f32 = 20.0;

/// One item in a slot: its id and count. The components are the glue's.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Stack {
    /// The item id (`minecraft:iron_ingot`).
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

/// One input slot's matched smelting recipe, as the glue found it in the level's table: the
/// product, its experience and the product's own max stack size.
#[derive(Debug, Clone, PartialEq)]
pub struct Smelt {
    /// The result item id.
    pub result: String,
    /// `SmeltingRecipe.getExperience()`.
    pub experience: f32,
    /// The result's `minecraft:max_stack_size`.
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
pub struct Completion {
    /// For each input slot, whether it was processed (cleared and its product inserted).
    pub processed: [bool; INPUT_SLOTS],
    /// mB the essence tank gained, after its capacity clamp.
    pub essence_mb: i32,
}

/// The machine's saved state and its six slots, as one value the glue converts to and from the
/// game.
#[derive(Debug, Clone, PartialEq)]
pub struct Furnace {
    /// FE in the buffer.
    pub energy: i32,
    /// The bar, `0..=length`.
    pub progress: i32,
    /// Titanium's `progressIncrease`: last tick's rate, 1 until a speed augment sets it.
    pub increase: i32,
    /// `industrialforegoing:essence` in the drain-only tank, in mB.
    pub essence_mb: i32,
    /// The three input slots.
    pub inputs: [Option<Stack>; INPUT_SLOTS],
    /// The three output slots.
    pub outputs: [Option<Stack>; OUTPUT_SLOTS],
}

impl Default for Furnace {
    fn default() -> Self {
        Self {
            energy: 0,
            progress: 0,
            increase: 1,
            essence_mb: 0,
            inputs: [const { None }; INPUT_SLOTS],
            outputs: [const { None }; OUTPUT_SLOTS],
        }
    }
}

impl Furnace {
    /// A machine from its save: the buffer, the tank and the bar clamp; a bar the save never
    /// wrote starts at 0 (`ProgressBarComponent(0, maxProgress)`).
    #[must_use]
    pub fn from_saved(energy: i32, progress: Option<i32>, essence_mb: i32) -> Self {
        Self {
            energy: energy.clamp(0, CAPACITY_FE),
            progress: progress.unwrap_or(0).max(0),
            increase: 1,
            essence_mb: essence_mb.clamp(0, TANK_CAPACITY_MB),
            inputs: [const { None }; INPUT_SLOTS],
            outputs: [const { None }; OUTPUT_SLOTS],
        }
    }

    /// The bar's length with the seated efficiency augment: `floor(100 × efficiency)`, never 0
    /// (Titanium's `onStart`).
    #[must_use]
    pub fn bar_length(augments: Augments) -> i32 {
        // Java's `(int) Math.floor(getMaxProgress() * float)`: the multiply is in f32.
        let scaled = (MAX_PROGRESS as f32 * augments.efficiency).floor() as i32;
        scaled.max(1)
    }

    /// `onFinish`'s `(int) (experience * 20)`: a Java float multiply truncated toward zero.
    #[must_use]
    pub fn essence_for(experience: f32) -> i32 {
        // Java's `(int) (experience * 20)`: the multiply is in f32 and the cast truncates.
        (experience * MB_PER_XP) as i32
    }

    /// `ItemHandlerHelper.insertItem(output, product, simulate).isEmpty()`: whether one of the
    /// product fits in the output slots, in slot order.
    fn fits(&self, smelt: &Smelt) -> bool {
        self.outputs.iter().any(|slot| match slot {
            None => true,
            Some(stack) => stack.id == smelt.result && stack.count < smelt.max_stack,
        })
    }

    /// `ItemHandlerHelper.insertItem(output, product, false)`: the first slot that takes it.
    fn insert(&mut self, smelt: &Smelt) {
        for slot in &mut self.outputs {
            match slot {
                None => {
                    *slot = Some(Stack::new(smelt.result.clone(), 1));
                    return;
                }
                Some(stack) if stack.id == smelt.result && stack.count < smelt.max_stack => {
                    stack.count += 1;
                    return;
                }
                Some(_) => {}
            }
        }
    }

    /// The tile's own `canIncrease()`: some input slot's recipe has a product the output slots
    /// can take in full.
    #[must_use]
    pub fn can_increase(&self, recipes: &[Option<Smelt>; INPUT_SLOTS]) -> bool {
        recipes
            .iter()
            .any(|recipe| recipe.as_ref().is_some_and(|smelt| self.fits(smelt)))
    }

    /// One server tick: Titanium's `ProgressBarComponent`, then `onFinish` over the three slots.
    pub fn tick(&mut self, augments: Augments, recipes: &[Option<Smelt>; INPUT_SLOTS]) -> Step {
        // `ProgressBarComponent`'s predicate: shouldWork() (the default IGNORE redstone action
        // is always true) && the buffer holds this tick's power && the tile's canIncrease().
        if self.energy < POWER_PER_TICK || !self.can_increase(recipes) {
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
        // `tickBar` resets the bar, then `onFinishWork` runs `onFinish` over every slot.
        self.progress = 0;
        let mut done = Completion::default();
        for (index, recipe) in recipes.iter().enumerate() {
            let Some(smelt) = recipe else {
                continue;
            };
            if !self.fits(smelt) {
                continue;
            }
            self.inputs[index] = None;
            self.insert(smelt);
            let gained = Self::essence_for(smelt.experience);
            let room = (TANK_CAPACITY_MB - self.essence_mb).max(0);
            let added = gained.min(room);
            self.essence_mb += added;
            done.processed[index] = true;
            done.essence_mb += added;
        }
        Step::Completed(done)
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

    fn smelt(result: &str, experience: f32) -> Smelt {
        Smelt {
            result: result.to_owned(),
            experience,
            max_stack: 64,
        }
    }

    fn iron() -> Option<Smelt> {
        Some(smelt("minecraft:iron_ingot", 0.7))
    }

    #[test]
    fn the_constants_are_the_artefact_own_fields() {
        assert_eq!(CAPACITY_FE, 10_000);
        assert_eq!(POWER_PER_TICK, 40);
        assert_eq!(MAX_PROGRESS, 100);
        assert_eq!(TANK_CAPACITY_MB, 16_000);
        assert_eq!(INPUT_SLOTS, 3);
        assert_eq!(OUTPUT_SLOTS, 3);
        assert_eq!(SLOTS, 6);
        assert_eq!(ESSENCE, "industrialforegoing:essence");
        assert_eq!(MB_PER_XP, 20.0);
    }

    #[test]
    fn a_fresh_machine_has_an_unstarted_bar_and_empty_slots() {
        let machine = Furnace::default();
        assert_eq!(machine.energy, 0);
        assert_eq!(machine.progress, 0);
        assert_eq!(machine.increase, 1);
        assert_eq!(machine.essence_mb, 0);
        assert_eq!(machine.inputs, [const { None }; INPUT_SLOTS]);
        assert_eq!(machine.outputs, [const { None }; OUTPUT_SLOTS]);
    }

    #[test]
    fn saved_values_clamp_to_the_buffer_bar_and_tank() {
        let machine = Furnace::from_saved(90_000, Some(4_000), 99_999);
        assert_eq!(machine.energy, CAPACITY_FE);
        assert_eq!(machine.essence_mb, TANK_CAPACITY_MB);
        // A saved bar is not re-clamped to its length.
        assert_eq!(machine.progress, 4_000);
        let machine = Furnace::from_saved(-5, None, -5);
        assert_eq!(machine.energy, 0);
        assert_eq!(machine.progress, 0);
        assert_eq!(machine.essence_mb, 0);
    }

    #[test]
    fn the_bar_length_follows_efficiency() {
        assert_eq!(Furnace::bar_length(Augments::NONE), 100);
        assert_eq!(Furnace::bar_length(efficiency(0.8)), 80);
        assert_eq!(Furnace::bar_length(efficiency(0.0)), 1);
    }

    #[test]
    fn the_essence_is_the_experience_times_twenty_truncated() {
        assert_eq!(Furnace::essence_for(0.7), 14);
        assert_eq!(Furnace::essence_for(0.3), 6);
        assert_eq!(Furnace::essence_for(0.1), 2);
        assert_eq!(Furnace::essence_for(0.15), 3);
        assert_eq!(Furnace::essence_for(0.0), 0);
    }

    #[test]
    fn an_idle_bar_resets_and_takes_no_fe() {
        let mut machine = Furnace::from_saved(10_000, Some(60), 0);
        let step = machine.tick(Augments::NONE, &[None, None, None]);
        assert_eq!(step, Step::Idle);
        assert_eq!(machine.progress, 0);
        assert_eq!(machine.energy, 10_000);
    }

    #[test]
    fn one_working_tick_rises_the_bar_and_spends_forty_fe() {
        let mut machine = Furnace::from_saved(10_000, Some(0), 0);
        machine.inputs[0] = Some(Stack::new("minecraft:iron_ore", 1));
        let step = machine.tick(Augments::NONE, &[iron(), None, None]);
        assert_eq!(step, Step::Working);
        assert_eq!(machine.progress, 1);
        assert_eq!(machine.energy, 9_960);
        // Nothing is consumed before the bar finishes.
        assert_eq!(machine.inputs[0], Some(Stack::new("minecraft:iron_ore", 1)));
    }

    #[test]
    fn a_completion_smelts_every_matching_slot_at_once() {
        let mut machine = Furnace::from_saved(10_000, Some(99), 0);
        machine.inputs = [
            Some(Stack::new("minecraft:iron_ore", 1)),
            Some(Stack::new("minecraft:gold_ore", 1)),
            Some(Stack::new("minecraft:iron_ore", 1)),
        ];
        let gold = Some(smelt("minecraft:gold_ingot", 1.0));
        let step = machine.tick(Augments::NONE, &[iron(), gold, iron()]);
        let Step::Completed(done) = step else {
            panic!("the bar at 99 must complete on one tick, got {step:?}");
        };
        assert_eq!(done.processed, [true, true, true]);
        // One tick costs 40 FE whatever the slots.
        assert_eq!(machine.energy, 9_960);
        assert_eq!(machine.inputs, [const { None }; INPUT_SLOTS]);
        // Slot order: the third slot's iron merges into the first output.
        assert_eq!(
            machine.outputs[0],
            Some(Stack::new("minecraft:iron_ingot", 2))
        );
        assert_eq!(
            machine.outputs[1],
            Some(Stack::new("minecraft:gold_ingot", 1))
        );
        assert_eq!(machine.outputs[2], None);
        assert_eq!(done.essence_mb, 14 + 20 + 14);
        assert_eq!(machine.essence_mb, 48);
        assert_eq!(machine.progress, 0);
    }

    #[test]
    fn a_product_whose_output_does_not_fit_keeps_its_input() {
        let mut machine = Furnace::from_saved(10_000, Some(99), 0);
        machine.inputs = [
            Some(Stack::new("minecraft:iron_ore", 1)),
            Some(Stack::new("minecraft:gold_ore", 1)),
            None,
        ];
        // No room for iron anywhere; the gold slot still has one room.
        machine.outputs = [
            Some(Stack::new("minecraft:iron_ingot", 64)),
            Some(Stack::new("minecraft:gold_ingot", 63)),
            Some(Stack::new("minecraft:dirt", 64)),
        ];
        let gold = Some(smelt("minecraft:gold_ingot", 1.0));
        let step = machine.tick(Augments::NONE, &[iron(), gold, None]);
        let Step::Completed(done) = step else {
            panic!("one product fits, so the bar works, got {step:?}");
        };
        assert_eq!(done.processed, [false, true, false]);
        // A slot whose product does not fit keeps its input.
        assert_eq!(machine.inputs[0], Some(Stack::new("minecraft:iron_ore", 1)));
        assert_eq!(machine.essence_mb, 20);
    }

    #[test]
    fn two_products_compete_for_the_last_output_slot() {
        let mut machine = Furnace::from_saved(10_000, Some(99), 0);
        machine.inputs[0] = Some(Stack::new("minecraft:iron_ore", 1));
        machine.inputs[1] = Some(Stack::new("minecraft:iron_ore", 1));
        machine.outputs = [
            Some(Stack::new("minecraft:iron_ingot", 63)),
            Some(Stack::new("minecraft:dirt", 64)),
            Some(Stack::new("minecraft:dirt", 64)),
        ];
        let step = machine.tick(Augments::NONE, &[iron(), iron(), None]);
        let Step::Completed(done) = step else {
            panic!("the first product fits, so the bar works, got {step:?}");
        };
        // The first slot fills the last room; the second no longer fits.
        assert_eq!(done.processed, [true, false, false]);
        assert_eq!(
            machine.outputs[0],
            Some(Stack::new("minecraft:iron_ingot", 64))
        );
        assert_eq!(machine.inputs[1], Some(Stack::new("minecraft:iron_ore", 1)));
        assert_eq!(machine.essence_mb, 14);
    }

    #[test]
    fn an_empty_input_slot_is_not_processed() {
        let mut machine = Furnace::from_saved(10_000, Some(99), 0);
        machine.inputs[1] = Some(Stack::new("minecraft:iron_ore", 1));
        let step = machine.tick(Augments::NONE, &[None, iron(), None]);
        let Step::Completed(done) = step else {
            panic!("slot 1 has a product, so the bar works, got {step:?}");
        };
        assert_eq!(done.processed, [false, true, false]);
    }

    #[test]
    fn a_speed_augment_takes_effect_from_the_second_tick() {
        let mut machine = Furnace::from_saved(10_000, Some(0), 0);
        machine.inputs[0] = Some(Stack::new("minecraft:iron_ore", 1));
        let table = [iron(), None, None];
        assert_eq!(machine.tick(speed(4.0), &table), Step::Working);
        // The first tick uses last tick's rate of one.
        assert_eq!(machine.progress, 1);
        assert_eq!(machine.tick(speed(4.0), &table), Step::Working);
        assert_eq!(machine.progress, 5);
        assert_eq!(machine.energy, 9_920);
    }

    #[test]
    fn the_essence_clamps_at_the_tank_capacity_but_the_smelt_consumes() {
        let mut machine = Furnace::from_saved(10_000, Some(99), TANK_CAPACITY_MB - 5);
        machine.inputs[0] = Some(Stack::new("minecraft:iron_ore", 1));
        let step = machine.tick(Augments::NONE, &[iron(), None, None]);
        let Step::Completed(done) = step else {
            panic!("the product fits, got {step:?}");
        };
        // fillForced clamps what the tank cannot hold.
        assert_eq!(done.essence_mb, 5);
        assert_eq!(machine.essence_mb, TANK_CAPACITY_MB);
        // A full tank does not stop the smelt.
        assert_eq!(machine.inputs[0], None);
    }

    #[test]
    fn a_stack_of_two_is_consumed_whole_for_one_product() {
        let mut machine = Furnace::from_saved(10_000, Some(99), 0);
        machine.inputs[0] = Some(Stack::new("minecraft:iron_ore", 2));
        let step = machine.tick(Augments::NONE, &[iron(), None, None]);
        let Step::Completed(_) = step else {
            panic!("the product fits, got {step:?}");
        };
        // setStackInSlot(i, EMPTY) clears the whole stack.
        assert_eq!(machine.inputs[0], None);
        assert_eq!(
            machine.outputs[0],
            Some(Stack::new("minecraft:iron_ingot", 1))
        );
    }

    #[test]
    fn a_bar_seeded_at_its_length_completes_without_spending() {
        // Titanium's `tickBar` only rises (and charges) while `progress < maxProgress`;
        // a bar already at its length goes straight to the completion.
        let mut machine = Furnace::from_saved(10_000, Some(MAX_PROGRESS), 0);
        machine.inputs[0] = Some(Stack::new("minecraft:iron_ore", 1));
        let step = machine.tick(Augments::NONE, &[iron(), None, None]);
        let Step::Completed(_) = step else {
            panic!("a full bar completes, got {step:?}");
        };
        // No rise, no FE.
        assert_eq!(machine.energy, 10_000);
    }
}
