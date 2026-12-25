//! Pure rules of the **BioReactor** (`BioReactorTile` at `ce2852db`).
//!
//! Upstream's `IndustrialWorkingTile` runs a 100-tick bar that starts full and counts down; a
//! completed bar spends 400 FE and, when the water tank holds the operation's amount and the
//! biofuel tank has room for it, drains that much water, makes that much biofuel and shrinks every
//! filled input slot by one. The amount grows with the number of filled slots:
//! `((slots - 1) * 40 + 93) * slots + 2`. The input slots are filtered by seven item **tags** (the
//! mod's own `industrialforegoing:bioreactor` plus six conventional ones); the
//! `industrialforegoing:bioreactor` "recipe type" is a JEI display grouping the tile never
//! consults. This module is the rule; [`crate::bioreactornet`] is the glue that reads and writes
//! the game. `src/runtime.rs` is untouched.

use crate::runtime::Augments;

/// `BioReactorConfig.maxStoredPower`.
pub const CAPACITY_FE: i32 = 10_000;
/// `BioReactorConfig.powerPerOperation` — spent on a completed operation, not per tick.
pub const POWER_PER_OPERATION: i32 = 400;
/// `BioReactorConfig.maxProgress`: the bar's length.
pub const MAX_PROGRESS: i32 = 100;
/// `BioReactorConfig.maxWaterTankStorage` (the fill-only water tank).
pub const WATER_CAPACITY_MB: i32 = 16_000;
/// `BioReactorConfig.maxBioFuelTankStorage` (the drain-only biofuel tank).
pub const BIOFUEL_CAPACITY_MB: i32 = 16_000;
/// `SidedInventoryComponent("input", …, 9, …)` with `setRange(3, 3)`.
pub const INPUT_SLOTS: usize = 9;
/// The water tank's validator (`Fluids.WATER`).
pub const WATER_FLUID: &str = "minecraft:water";
/// `ModuleCore.BIOFUEL`, the biofuel tank's fluid.
pub const BIOFUEL_FLUID: &str = "industrialforegoing:biofuel";
/// `BioReactorTile.VALID`, in its order: the mod's own tag then six conventional ones
/// (`Tags.Items.CROPS`, `Tags.Items.DYES`, `ItemTags.SKULLS`, `Tags.Items.MUSHROOMS`,
/// `Tags.Items.SEEDS`, `ItemTags.SAPLINGS`).
pub const INPUT_TAGS: [&str; 7] = [
    "industrialforegoing:bioreactor",
    "c:crops",
    "c:dyes",
    "minecraft:skulls",
    "c:mushrooms",
    "c:seeds",
    "minecraft:saplings",
];
/// `IndustrialRecipeTypes.BIOREACTOR`: the JEI display type's id. The tile reads tags, not recipes.
pub const RECIPE_TYPE: &str = "industrialforegoing:bioreactor";

/// `work()`'s `fluidAmount` for a number of filled slots: `((slots - 1) * 40 + 93) * slots + 2`,
/// and nothing for an empty reactor.
#[must_use]
pub fn fluid_amount(efficiency: i32) -> i32 {
    if efficiency <= 0 {
        return 0;
    }
    ((efficiency - 1) * 40 + 93) * efficiency + 2
}

/// The efficiency display bar's value, `(int) ((efficiency / 9D) * 100)`.
#[must_use]
pub fn efficiency_percent(efficiency: i32) -> i32 {
    // Java's `(int)`: the division is double, the cast truncates toward zero.
    ((f64::from(efficiency) / 9.0) * 100.0) as i32
}

/// What one completed operation did (`WorkAction(1, 400)` after the tank moves).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Completion {
    /// mB drained from the water tank and forced into the biofuel tank.
    pub fluid_mb: i32,
    /// Input items consumed (one from each filled slot).
    pub consumed: usize,
    /// FE taken from the buffer.
    pub energy_spent: i32,
}

/// What one tick did.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Step {
    /// The bar counted down.
    Working,
    /// The bar completed and did nothing: no input, no power, no water or no room.
    Idle,
    /// The bar completed and one operation ran.
    Completed(Completion),
}

/// The saved state: buffer, counting-down bar, Titanium's last tick-rate and the two tanks.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Machine {
    /// FE in the buffer.
    pub energy: i32,
    /// The bar, `0..=length`; it starts at its length and counts down.
    pub progress: i32,
    /// Titanium's `progressIncrease`: last tick's rate, 1 until a speed augment sets it.
    pub increase: i32,
    /// Water in the fill-only tank, in mB.
    pub water_mb: i32,
    /// Biofuel in the drain-only tank, in mB.
    pub biofuel_mb: i32,
}

impl Machine {
    /// A machine from its save: values outside the capacities clamp, and a bar the save never
    /// wrote starts full (`ProgressBarComponent(…, maxProgress, maxProgress)`).
    #[must_use]
    pub fn from_saved(energy: i32, water_mb: i32, biofuel_mb: i32, progress: Option<i32>) -> Self {
        Self {
            energy: energy.clamp(0, CAPACITY_FE),
            progress: progress.unwrap_or(MAX_PROGRESS).max(0),
            increase: 1,
            water_mb: water_mb.clamp(0, WATER_CAPACITY_MB),
            biofuel_mb: biofuel_mb.clamp(0, BIOFUEL_CAPACITY_MB),
        }
    }

    /// The bar's length with the seated efficiency augment: `floor(100 × efficiency)`, never 0.
    #[must_use]
    pub fn bar_length(augments: Augments) -> i32 {
        // Java's `(int) Math.floor(getMaxProgress() * float)`: the multiply is in f32.
        let scaled = (MAX_PROGRESS as f32 * augments.efficiency).floor() as i32;
        scaled.max(1)
    }

    /// One server tick: the bar counts down (a speed augment shows from the second tick); at zero
    /// it restarts and `work()` runs once. `inputs` is the number of filled slots.
    pub fn tick(&mut self, augments: Augments, inputs: usize) -> Step {
        // `ProgressBarComponent.tickBar`: the countdown uses last tick's `progressIncrease`,
        // which `onTickWork` sets *after* this tick.
        self.progress -= self.increase.max(1);
        self.increase = augments.speed.max(1);
        if self.progress > 0 {
            return Step::Working;
        }
        // `tickBar` resets the bar, then `onFinishWork` runs `work()` once.
        self.progress = Self::bar_length(augments);
        let efficiency = i32::try_from(inputs).unwrap_or(i32::MAX);
        if efficiency <= 0 {
            return Step::Idle;
        }
        let amount = fluid_amount(efficiency);
        if self.energy < POWER_PER_OPERATION
            || self.water_mb < amount
            || BIOFUEL_CAPACITY_MB - self.biofuel_mb < amount
        {
            return Step::Idle;
        }
        self.energy -= POWER_PER_OPERATION;
        self.water_mb -= amount;
        self.biofuel_mb += amount;
        Step::Completed(Completion {
            fluid_mb: amount,
            consumed: inputs,
            energy_spent: POWER_PER_OPERATION,
        })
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

    #[test]
    fn the_constants_are_the_artefact_own_fields() {
        assert_eq!(CAPACITY_FE, 10_000);
        assert_eq!(POWER_PER_OPERATION, 400);
        assert_eq!(MAX_PROGRESS, 100);
        assert_eq!(WATER_CAPACITY_MB, 16_000);
        assert_eq!(BIOFUEL_CAPACITY_MB, 16_000);
        assert_eq!(INPUT_SLOTS, 9);
        assert_eq!(WATER_FLUID, "minecraft:water");
        assert_eq!(BIOFUEL_FLUID, "industrialforegoing:biofuel");
        assert_eq!(RECIPE_TYPE, "industrialforegoing:bioreactor");
        assert_eq!(INPUT_TAGS.len(), 7);
        assert_eq!(INPUT_TAGS[0], "industrialforegoing:bioreactor");
    }

    #[test]
    fn a_fresh_machine_has_a_full_bar_and_empty_tanks() {
        let machine = Machine::from_saved(0, 0, 0, None);
        assert_eq!(machine.energy, 0);
        assert_eq!(machine.progress, MAX_PROGRESS);
        assert_eq!(machine.increase, 1);
        assert_eq!(machine.water_mb, 0);
        assert_eq!(machine.biofuel_mb, 0);
    }

    #[test]
    fn saved_values_clamp_to_the_buffer_the_tanks_and_the_bar() {
        let machine = Machine::from_saved(90_000, 99_999, 99_999, Some(4_000));
        assert_eq!(machine.energy, CAPACITY_FE);
        assert_eq!(machine.water_mb, WATER_CAPACITY_MB);
        assert_eq!(machine.biofuel_mb, BIOFUEL_CAPACITY_MB);
        assert_eq!(
            machine.progress, 4_000,
            "a saved bar is not re-clamped to its length"
        );
        let machine = Machine::from_saved(-5, -5, -5, None);
        assert_eq!(machine.energy, 0);
        assert_eq!(machine.water_mb, 0);
        assert_eq!(machine.biofuel_mb, 0);
        assert_eq!(machine.progress, MAX_PROGRESS);
    }

    #[test]
    fn the_bar_length_follows_efficiency() {
        assert_eq!(Machine::bar_length(Augments::NONE), MAX_PROGRESS);
        assert_eq!(Machine::bar_length(efficiency(0.8)), 80);
        assert_eq!(Machine::bar_length(efficiency(0.0)), 1);
    }

    #[test]
    fn the_fluid_amount_is_the_artefact_formula() {
        assert_eq!(fluid_amount(0), 0, "an empty reactor makes nothing");
        assert_eq!(fluid_amount(1), 95);
        assert_eq!(fluid_amount(2), 268);
        assert_eq!(fluid_amount(3), 521);
        assert_eq!(fluid_amount(5), 1267);
        assert_eq!(fluid_amount(9), 3719);
    }

    #[test]
    fn the_efficiency_display_is_a_ninth_of_the_slots() {
        assert_eq!(efficiency_percent(0), 0);
        assert_eq!(efficiency_percent(1), 11);
        assert_eq!(efficiency_percent(5), 55);
        assert_eq!(efficiency_percent(9), 100);
    }

    #[test]
    fn one_working_tick_counts_the_bar_down_and_spends_nothing() {
        let mut machine = Machine::from_saved(400, 4_000, 0, None);
        assert_eq!(machine.tick(Augments::NONE, 2), Step::Working);
        assert_eq!(machine.progress, MAX_PROGRESS - 1);
        assert_eq!(machine.energy, 400);
        assert_eq!(machine.water_mb, 4_000);
        assert_eq!(machine.biofuel_mb, 0);
    }

    #[test]
    fn a_completed_bar_with_two_inputs_spends_four_hundred_fe_and_moves_268_mb() {
        let mut machine = Machine::from_saved(400, 4_000, 0, Some(1));
        assert_eq!(
            machine.tick(Augments::NONE, 2),
            Step::Completed(Completion {
                fluid_mb: 268,
                consumed: 2,
                energy_spent: 400,
            })
        );
        assert_eq!(machine.energy, 0);
        assert_eq!(machine.water_mb, 4_000 - 268);
        assert_eq!(machine.biofuel_mb, 268);
        assert_eq!(
            machine.progress, MAX_PROGRESS,
            "the bar restarts full after the operation"
        );
    }

    #[test]
    fn a_completed_bar_with_one_input_makes_ninety_five() {
        let mut machine = Machine::from_saved(400, 95, 0, Some(1));
        assert_eq!(
            machine.tick(Augments::NONE, 1),
            Step::Completed(Completion {
                fluid_mb: 95,
                consumed: 1,
                energy_spent: 400,
            })
        );
        assert_eq!(machine.water_mb, 0);
        assert_eq!(machine.biofuel_mb, 95);
    }

    #[test]
    fn no_power_completes_the_bar_and_does_nothing() {
        let mut machine = Machine::from_saved(399, 4_000, 0, Some(1));
        assert_eq!(machine.tick(Augments::NONE, 2), Step::Idle);
        assert_eq!(machine.energy, 399);
        assert_eq!(machine.water_mb, 4_000);
        assert_eq!(machine.biofuel_mb, 0);
        assert_eq!(machine.progress, MAX_PROGRESS);
    }

    #[test]
    fn no_water_completes_the_bar_and_does_nothing() {
        let mut machine = Machine::from_saved(400, 267, 0, Some(1));
        assert_eq!(machine.tick(Augments::NONE, 2), Step::Idle);
        assert_eq!(machine.energy, 400);
        assert_eq!(machine.water_mb, 267);
        assert_eq!(machine.biofuel_mb, 0);
    }

    #[test]
    fn no_biofuel_room_completes_the_bar_and_does_nothing() {
        let mut machine = Machine::from_saved(400, 4_000, BIOFUEL_CAPACITY_MB - 267, Some(1));
        assert_eq!(machine.tick(Augments::NONE, 2), Step::Idle);
        assert_eq!(machine.energy, 400);
        assert_eq!(machine.water_mb, 4_000);
        assert_eq!(machine.biofuel_mb, BIOFUEL_CAPACITY_MB - 267);
    }

    #[test]
    fn an_empty_reactor_completes_the_bar_and_does_nothing() {
        let mut machine = Machine::from_saved(400, 4_000, 0, Some(1));
        assert_eq!(machine.tick(Augments::NONE, 0), Step::Idle);
        assert_eq!(machine.energy, 400);
        assert_eq!(machine.water_mb, 4_000);
        assert_eq!(machine.biofuel_mb, 0);
    }

    #[test]
    fn a_speed_augment_takes_effect_from_the_second_tick() {
        let mut machine = Machine::from_saved(400, 4_000, 0, None);
        assert_eq!(machine.tick(speed(4.0), 2), Step::Working);
        assert_eq!(
            machine.progress,
            MAX_PROGRESS - 1,
            "the first tick uses last tick's rate of one"
        );
        assert_eq!(machine.tick(speed(4.0), 2), Step::Working);
        assert_eq!(machine.progress, MAX_PROGRESS - 5);
    }
}
