//! The Fluid Sieving Machine's rules, pure and unit-tested (`FluidSievingMachineTile`,
//! `FluidSievingMachineConfig` and `OreTitaniumFluidType` at `Buuz135/Industrial-Foregoing`
//! `ce2852db`, read for behaviour; `src/runtime.rs` stays untouched).
//!
//! Upstream's tile is an `IndustrialProcessingTile`, not a working tile: the bar **rises** from 0
//! to `FluidSievingMachineConfig.maxProgress` **100**, taking `powerPerTick` **40** FE on every
//! tick it can work. Its tanks and inventories are `SidedFluidTankComponent("input", 8000, …)`
//! (`Action.FILL`, validator `ModuleCore.FERMENTED_ORE_MEAT`), a four-slot `sand` inventory filtered
//! by `ItemTags.SAND` and a one-slot `output` inventory. `canIncrease()` needs at least **100** mB
//! of fluid, a non-empty sand inventory and room for the output; at 100 ticks `onFinish()` shrinks
//! one sand, inserts `OreTitaniumFluidType.getOutputDust(fluid)` and `drainForced(100, EXECUTE)`.
//! A bar that cannot work resets to 0 and takes nothing (Titanium's `MultiProgressBarHandler`).
//!
//! The four config comments (`100`, `40FE`, `10000 FE`, `8000mB`) all match their fields here —
//! unlike the stale comments of slices 16–22, no correction is needed.
//!
//! **The dust.** `getOutputDust` reads the fluid stack's `ORE_FLUID_TAG` (`c:raw_materials/iron`
//! → `c:dusts/iron`) and returns that tag's preferred item. The pin's tank shape is one
//! `{Fluid, Amount}` and carries no per-stack component, so the port fixes the material to the
//! only dust tag this package declares — `c:dusts/redstone` = [`OUTPUT_DUST`] — and records the
//! difference. It is the artefact's rule applied to the package's declared data, not a name guess.

use crate::runtime::Augments;

/// `FluidSievingMachineConfig.maxProgress`.
pub const MAX_PROGRESS: i32 = 100;
/// `FluidSievingMachineConfig.powerPerTick`: FE taken on every working tick.
pub const POWER_PER_TICK: i32 = 40;
/// `FluidSievingMachineConfig.maxStoredPower`.
pub const CAPACITY_FE: i32 = 10_000;
/// `FluidSievingMachineConfig.maxTankSize`.
pub const TANK_CAPACITY_MB: i32 = 8_000;
/// `canIncrease()`'s `input.getFluidAmount() >= 100`.
pub const MIN_FLUID_MB: i32 = 100;
/// `onFinish()`'s `drainForced(100, EXECUTE)`.
pub const DRAIN_MB: i32 = 100;
/// `SidedInventoryComponent("sand", …, 4, 1)`: four sand slots.
pub const SAND_SLOTS: usize = 4;
/// The one-slot `output` inventory is the container's slot 0 in this port.
pub const OUTPUT_SLOT: usize = 0;
/// The preferred item of this package's `c:dusts/redstone` tag, via `getOutputDust`.
pub const OUTPUT_DUST: &str = "minecraft:redstone";
/// `ModuleCore.FERMENTED_ORE_MEAT.getSourceFluid()`: the input tank's validator.
pub const FLUID: &str = "industrialforegoing:fermented_ore_meat";

/// What one operation hands the glue to write (`onFinish`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Completion {
    /// The mB forced out of the input tank.
    pub drain_mb: i32,
    /// `OreTitaniumFluidType.getOutputDust` for this package's declared dust tag.
    pub dust: &'static str,
    /// One dust per completed operation.
    pub count: u32,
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

/// The saved state: buffer, rising bar, tank and Titanium's last tick-rate.
#[derive(Debug, Clone, PartialEq)]
pub struct Machine {
    /// FE in the buffer.
    pub energy: i32,
    /// The bar, `0..=length`; 0 is a bar that has not started.
    pub progress: i32,
    /// Titanium's `progressIncrease`: last tick's rate, 1 until a speed augment sets it.
    pub increase: i32,
    /// `fermented_ore_meat` in the fill-only input tank, in mB.
    pub mb: i32,
}

impl Default for Machine {
    fn default() -> Self {
        Self {
            energy: 0,
            progress: 0,
            increase: 1,
            mb: 0,
        }
    }
}

impl Machine {
    /// A machine from its save: values outside the capacities clamp, and a bar the save never
    /// wrote starts at 0 (Titanium's `ProgressBarComponent(0, maxProgress)`).
    #[must_use]
    pub fn from_saved(energy: i32, mb: i32, progress: Option<i32>) -> Self {
        Self {
            energy: energy.clamp(0, CAPACITY_FE),
            progress: progress.unwrap_or(0).max(0),
            increase: 1,
            mb: mb.clamp(0, TANK_CAPACITY_MB),
        }
    }

    /// The bar's length with the seated efficiency augment: `floor(100 × efficiency)`, never 0.
    #[must_use]
    pub fn bar_length(augments: Augments) -> i32 {
        // Java's `(int) Math.floor(getMaxProgress() * float)`: the multiply is in f32.
        let scaled = (MAX_PROGRESS as f32 * augments.efficiency).floor() as i32;
        scaled.max(1)
    }

    /// One server tick. `can_work` is the glue's answer to upstream's `canIncrease()` plus the
    /// one-tick power gate: at least 100 mB, a sand slot occupied, output room and 40 FE.
    pub fn tick(&mut self, augments: Augments, can_work: bool) -> Step {
        // Titanium's `MultiProgressBarHandler.update`: a bar that cannot work resets and takes no FE.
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
        // `tickBar` resets the bar, then `onFinishWork` runs the operation once: `drainForced`
        // clamps the tank, so the 100 mB leave the pure state here.
        self.progress = 0;
        self.mb = (self.mb - DRAIN_MB).max(0);
        Step::Completed(Completion {
            drain_mb: DRAIN_MB,
            dust: OUTPUT_DUST,
            count: 1,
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
        assert_eq!(POWER_PER_TICK, 40);
        assert_eq!(CAPACITY_FE, 10_000);
        assert_eq!(TANK_CAPACITY_MB, 8_000);
        assert_eq!(MIN_FLUID_MB, 100);
        assert_eq!(DRAIN_MB, 100);
        assert_eq!(SAND_SLOTS, 4);
        assert_eq!(OUTPUT_SLOT, 0);
        assert_eq!(OUTPUT_DUST, "minecraft:redstone");
        assert_eq!(FLUID, "industrialforegoing:fermented_ore_meat");
    }

    #[test]
    fn a_fresh_machine_has_an_unstarted_bar_and_no_power_or_fluid() {
        let machine = Machine::default();
        assert_eq!(machine.progress, 0);
        assert_eq!(machine.energy, 0);
        assert_eq!(machine.mb, 0);
        assert_eq!(machine.increase, 1);
    }

    #[test]
    fn saved_values_clamp_to_the_buffer_tank_and_bar() {
        let machine = Machine::from_saved(90_000, 99_999, Some(4_000));
        assert_eq!(machine.energy, 10_000);
        assert_eq!(machine.mb, 8_000);
        assert_eq!(
            machine.progress, 4_000,
            "a saved bar is not re-clamped to its length"
        );
        let machine = Machine::from_saved(-5, -5, None);
        assert_eq!(machine.energy, 0);
        assert_eq!(machine.mb, 0);
        assert_eq!(machine.progress, 0);
    }

    #[test]
    fn the_bar_length_follows_efficiency() {
        assert_eq!(Machine::bar_length(Augments::NONE), 100);
        assert_eq!(Machine::bar_length(efficiency(0.8)), 80);
        assert_eq!(Machine::bar_length(efficiency(0.0)), 1);
    }

    #[test]
    fn an_idle_bar_resets_to_zero_and_takes_no_fe() {
        let mut machine = Machine::from_saved(10_000, 4_000, Some(60));
        assert_eq!(machine.tick(Augments::NONE, false), Step::Idle);
        assert_eq!(machine.progress, 0);
        assert_eq!(machine.energy, 10_000);
        assert_eq!(machine.mb, 4_000);
    }

    #[test]
    fn one_working_tick_rises_the_bar_and_spends_forty_fe() {
        let mut machine = Machine::from_saved(10_000, 4_000, Some(0));
        assert_eq!(machine.tick(Augments::NONE, true), Step::Working);
        assert_eq!(machine.progress, 1);
        assert_eq!(machine.energy, 9_960);
        assert_eq!(machine.mb, 4_000);
    }

    #[test]
    fn a_full_hundred_tick_run_completes_once_and_costs_four_thousand_fe() {
        let mut machine = Machine::from_saved(10_000, 8_000, Some(99));
        assert_eq!(
            machine.tick(Augments::NONE, true),
            Step::Completed(Completion {
                drain_mb: 100,
                dust: OUTPUT_DUST,
                count: 1
            })
        );
        assert_eq!(machine.energy, 9_960);
        assert_eq!(machine.mb, 7_900);
        assert_eq!(machine.progress, 0, "the bar restarts after onFinish");
    }

    #[test]
    fn a_speed_augment_takes_effect_from_the_second_tick() {
        let mut machine = Machine::from_saved(10_000, 4_000, Some(0));
        assert_eq!(machine.tick(speed(4.0), true), Step::Working);
        assert_eq!(
            machine.progress, 1,
            "the first tick uses last tick's rate of one"
        );
        assert_eq!(machine.tick(speed(4.0), true), Step::Working);
        assert_eq!(machine.progress, 5);
        assert_eq!(machine.energy, 9_920);
    }

    #[test]
    fn an_efficiency_augment_shortens_the_run_to_eighty_ticks() {
        let mut machine = Machine::from_saved(10_000, 8_000, Some(79));
        assert_eq!(
            machine.tick(efficiency(0.8), true),
            Step::Completed(Completion {
                drain_mb: 100,
                dust: OUTPUT_DUST,
                count: 1
            })
        );
        assert_eq!(machine.progress, 0);
        assert_eq!(machine.energy, 9_960);
    }

    #[test]
    fn an_uncharged_buffer_cannot_work_even_with_sand_and_fluid() {
        let mut machine = Machine::from_saved(39, 4_000, Some(60));
        assert_eq!(machine.tick(Augments::NONE, false), Step::Idle);
        assert_eq!(machine.energy, 39);
        assert_eq!(machine.progress, 0);
    }
}
