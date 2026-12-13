//! Pure rules of the **Washing Factory** (`WashingFactoryTile` at `ce2852db`).
//!
//! Upstream's `IndustrialProcessingTile` runs a bar **rising** from 0 to `maxProgress`; every
//! working tick costs `powerPerTick`, and the completion drains 100 mB of `meat`, shrinks one raw
//! material and fills 100 mB of `raw_ore_meat`. The two tanks and the one-slot inventory are this
//! module's numbers; the glue in [`crate::washingnet`] only reads the game and writes them back.
//! `src/runtime.rs` is untouched.

use crate::runtime::Augments;

/// `WashingFactoryConfig.maxStoredPower`.
pub const CAPACITY_FE: i32 = 10_000;
/// `WashingFactoryConfig.powerPerTick` — charged on **every** working tick.
pub const POWER_PER_TICK: i32 = 60;
/// `WashingFactoryConfig.maxProgress`: the rising bar's length.
pub const MAX_PROGRESS: i32 = 100;
/// `WashingFactoryConfig.maxTankSize` (the `meat` input tank).
pub const TANK_CAPACITY_MB: i32 = 8_000;
/// `WashingFactoryConfig.maxOutputSize` (the `raw_ore_meat` output tank).
pub const OUTPUT_CAPACITY_MB: i32 = 8_000;
/// `canIncrease()`'s `meatInput.getFluidAmount() >= 100`.
pub const MIN_INPUT_MB: i32 = 100;
/// `onFinish()`'s `drainForced(100, EXECUTE)` and the matching `fillForced(100, EXECUTE)`.
pub const PER_OPERATION_MB: i32 = 100;
/// `SidedInventoryComponent("input", …, 1, 0)`: exactly one raw-material slot.
pub const INPUT_SLOTS: usize = 1;
/// `ModuleCore.MEAT.getSourceFluid()`, the input tank's validator (already a declared key).
pub const INPUT_FLUID: &str = "industrialforegoing:meat";
/// `ModuleCore.RAW_ORE_MEAT.getSourceFluid()`; the ore tag attachment cannot be kept at this pin.
pub const OUTPUT_FLUID: &str = "industrialforegoing:raw_ore_meat";
/// The two `c:raw_materials/<ore>` tags this package declares, standing in for the artefact's
/// dynamic "has a `c:raw_materials/<ore>` tag with a matching `c:dusts/<ore>`" input filter.
pub const RAW_TAGS: [&str; 2] = ["c:raw_materials/iron", "c:raw_materials/gold"];

/// What one completion hands the glue to write (`onFinish`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Completion {
    /// mB forced out of the `meat` input tank.
    pub drain_mb: i32,
    /// mB forced into the `raw_ore_meat` output tank.
    pub insert_mb: i32,
}

/// What one tick did.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Step {
    /// `canIncrease()` failed (or the buffer was under one tick's power): bar 0, no FE.
    Idle,
    /// The bar rose and [`POWER_PER_TICK`] FE was taken.
    Working,
    /// The bar reached its length: [`onFinish`](Completion) ran once.
    Completed(Completion),
}

/// The saved state: buffer, rising bar, the two tanks and Titanium's last tick-rate.
#[derive(Debug, Clone, PartialEq)]
pub struct Machine {
    /// FE in the buffer.
    pub energy: i32,
    /// The bar, `0..=length`; 0 is a bar that has not started.
    pub progress: i32,
    /// Titanium's `progressIncrease`: last tick's rate, 1 until a speed augment sets it.
    pub increase: i32,
    /// `meat` in the fill-only input tank, in mB.
    pub input_mb: i32,
    /// `raw_ore_meat` in the drain-only output tank, in mB.
    pub output_mb: i32,
}

impl Default for Machine {
    fn default() -> Self {
        Self {
            energy: 0,
            progress: 0,
            increase: 1,
            input_mb: 0,
            output_mb: 0,
        }
    }
}

impl Machine {
    /// A machine from its save: values outside the capacities clamp, and a bar the save never
    /// wrote starts at 0 (`ProgressBarComponent(0, maxProgress)`).
    #[must_use]
    pub fn from_saved(energy: i32, input_mb: i32, output_mb: i32, progress: Option<i32>) -> Self {
        Self {
            energy: energy.clamp(0, CAPACITY_FE),
            progress: progress.unwrap_or(0).max(0),
            increase: 1,
            input_mb: input_mb.clamp(0, TANK_CAPACITY_MB),
            output_mb: output_mb.clamp(0, OUTPUT_CAPACITY_MB),
        }
    }

    /// The bar's length with the seated efficiency augment: `floor(100 × efficiency)`, never 0.
    #[must_use]
    pub fn bar_length(augments: Augments) -> i32 {
        // Java's `(int) Math.floor(getMaxProgress() * float)`: the multiply is in f32.
        let scaled = (MAX_PROGRESS as f32 * augments.efficiency).floor() as i32;
        scaled.max(1)
    }

    /// Upstream's `canIncrease()`: a raw-material input, at least 100 mB of `meat` and room for
    /// the whole 100 mB of output (Titanium's `fillForced(SIMULATE) == 100`). The power gate is
    /// separate and lives in [`Self::tick`], as it does in `IndustrialProcessingTile`.
    #[must_use]
    pub fn can_increase(input_mb: i32, output_mb: i32) -> bool {
        input_mb >= MIN_INPUT_MB && output_mb <= OUTPUT_CAPACITY_MB - PER_OPERATION_MB
    }

    /// One server tick. `can_work` is the glue's answer to `canIncrease()` **and** the one-tick
    /// power gate. A bar that cannot work resets and spends nothing.
    pub fn tick(&mut self, augments: Augments, can_work: bool) -> Step {
        // Titanium's `MultiProgressBarHandler.update`: a bar that cannot work resets and takes
        // no FE, leaving both tanks untouched.
        if !can_work {
            self.progress = 0;
            return Step::Idle;
        }
        let length = Self::bar_length(augments);
        // `ProgressBarComponent.tickBar`: the rise uses last tick's `progressIncrease`, which
        // `onTickWork` sets *after* this tick — so a speed augment shows from the second tick.
        self.progress += self.increase.max(1);
        self.energy -= POWER_PER_TICK;
        self.increase = augments.speed.max(1);
        if self.progress < length {
            return Step::Working;
        }
        // `tickBar` resets the bar, then `onFinishWork` runs `onFinish` once: `drainForced` and
        // `fillForced` both clamp, so the 100 mB move inside the pure state here.
        self.progress = 0;
        self.input_mb = (self.input_mb - PER_OPERATION_MB).max(0);
        self.output_mb = (self.output_mb + PER_OPERATION_MB).min(OUTPUT_CAPACITY_MB);
        Step::Completed(Completion {
            drain_mb: PER_OPERATION_MB,
            insert_mb: PER_OPERATION_MB,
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
        assert_eq!(MAX_PROGRESS, 100);
        assert_eq!(POWER_PER_TICK, 60);
        assert_eq!(CAPACITY_FE, 10_000);
        assert_eq!(TANK_CAPACITY_MB, 8_000);
        assert_eq!(OUTPUT_CAPACITY_MB, 8_000);
        assert_eq!(MIN_INPUT_MB, 100);
        assert_eq!(PER_OPERATION_MB, 100);
        assert_eq!(INPUT_SLOTS, 1);
        assert_eq!(INPUT_FLUID, "industrialforegoing:meat");
        assert_eq!(OUTPUT_FLUID, "industrialforegoing:raw_ore_meat");
        assert_eq!(RAW_TAGS, ["c:raw_materials/iron", "c:raw_materials/gold"]);
    }

    #[test]
    fn a_fresh_machine_has_an_unstarted_bar_and_empty_tanks() {
        let machine = Machine::default();
        assert_eq!(machine.progress, 0);
        assert_eq!(machine.energy, 0);
        assert_eq!(machine.input_mb, 0);
        assert_eq!(machine.output_mb, 0);
        assert_eq!(machine.increase, 1);
    }

    #[test]
    fn saved_values_clamp_to_the_buffer_tanks_and_bar() {
        let machine = Machine::from_saved(90_000, 99_999, 99_999, Some(4_000));
        assert_eq!(machine.energy, 10_000);
        assert_eq!(machine.input_mb, 8_000);
        assert_eq!(machine.output_mb, 8_000);
        assert_eq!(
            machine.progress, 4_000,
            "a saved bar is not re-clamped to its length"
        );
        let machine = Machine::from_saved(-5, -5, -5, None);
        assert_eq!(machine.energy, 0);
        assert_eq!(machine.input_mb, 0);
        assert_eq!(machine.output_mb, 0);
        assert_eq!(machine.progress, 0);
    }

    #[test]
    fn the_bar_length_follows_efficiency() {
        assert_eq!(Machine::bar_length(Augments::NONE), 100);
        assert_eq!(Machine::bar_length(efficiency(0.8)), 80);
        assert_eq!(Machine::bar_length(efficiency(0.0)), 1);
    }

    #[test]
    fn can_increase_needs_input_fluid_and_a_whole_hundred_mb_of_output_room() {
        assert!(Machine::can_increase(100, 0));
        assert!(Machine::can_increase(8_000, 7_900));
        assert!(!Machine::can_increase(99, 0));
        assert!(!Machine::can_increase(100, 7_901));
        assert!(!Machine::can_increase(100, 8_000));
    }

    #[test]
    fn an_idle_bar_resets_to_zero_and_takes_no_fe_or_fluid() {
        let mut machine = Machine::from_saved(10_000, 4_000, 2_000, Some(60));
        assert_eq!(machine.tick(Augments::NONE, false), Step::Idle);
        assert_eq!(machine.progress, 0);
        assert_eq!(machine.energy, 10_000);
        assert_eq!(machine.input_mb, 4_000);
        assert_eq!(machine.output_mb, 2_000);
    }

    #[test]
    fn one_working_tick_rises_the_bar_and_spends_sixty_fe() {
        let mut machine = Machine::from_saved(10_000, 4_000, 0, Some(0));
        assert_eq!(machine.tick(Augments::NONE, true), Step::Working);
        assert_eq!(machine.progress, 1);
        assert_eq!(machine.energy, 9_940);
        assert_eq!(machine.input_mb, 4_000);
        assert_eq!(machine.output_mb, 0);
    }

    #[test]
    fn a_full_hundred_tick_run_washes_once_for_six_thousand_fe() {
        let mut machine = Machine::from_saved(10_000, 8_000, 0, Some(99));
        assert_eq!(
            machine.tick(Augments::NONE, true),
            Step::Completed(Completion {
                drain_mb: 100,
                insert_mb: 100
            })
        );
        assert_eq!(machine.energy, 9_940);
        assert_eq!(machine.input_mb, 7_900);
        assert_eq!(machine.output_mb, 100);
        assert_eq!(machine.progress, 0, "the bar restarts after onFinish");
    }

    #[test]
    fn a_speed_augment_takes_effect_from_the_second_tick() {
        let mut machine = Machine::from_saved(10_000, 4_000, 0, Some(0));
        assert_eq!(machine.tick(speed(4.0), true), Step::Working);
        assert_eq!(
            machine.progress, 1,
            "the first tick uses last tick's rate of one"
        );
        assert_eq!(machine.tick(speed(4.0), true), Step::Working);
        assert_eq!(machine.progress, 5);
        assert_eq!(machine.energy, 9_880);
    }

    #[test]
    fn a_completion_never_overfills_the_output_tank() {
        let mut machine = Machine::from_saved(10_000, 100, 7_950, Some(99));
        assert!(!Machine::can_increase(100, 7_950));
        assert_eq!(machine.tick(Augments::NONE, false), Step::Idle);
        assert_eq!(machine.output_mb, 7_950);
        assert_eq!(machine.energy, 10_000);
    }
}
