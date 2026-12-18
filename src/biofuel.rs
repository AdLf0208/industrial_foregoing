//! Pure rules of the **Biofuel Generator** (`BiofuelGeneratorTile` at `ce2852db`).
//!
//! Upstream the generator is Titanium's `GeneratorTile` (like the mycelial
//! generators): a bar counts **down** from the burn's length, every tick adds
//! `getEnergyProducedEveryTick()` FE to a buffer, and the fuel is taken when the
//! bar starts (`consumeFuel`). This machine burns the biofuel fluid the BioReactor
//! makes: `consumeFuel` drains **1 mB** from its fill-only tank and returns **4**,
//! so one mB is a four-tick burn; every burning tick adds 160 FE, 640 FE a mB.
//! `canStart` needs biofuel and buffer room, and Titanium's smart gate pauses the
//! burn when the buffer cannot take another tick's rate. The buffer is 1,000,000 FE
//! and gives up to 500 FE a tick to neighbours; the tank is 4,000 mB. The glue in
//! [`crate::biofuelnet`] reads the game and writes the state back.
//! `src/runtime.rs` is untouched.

/// `ModuleCore.BIOFUEL`, the tank's fluid (already declared by the BioReactor).
pub const BIOFUEL_FLUID: &str = "industrialforegoing:biofuel";
/// `BiofuelGeneratorConfig.maxBiofuelTankSize` (its comment says 8,000; the field is 4,000).
pub const TANK_CAPACITY_MB: i32 = 4_000;
/// `BiofuelGeneratorConfig.maxStoredPower` (its comment says 10,000 FE; the field is 1,000,000).
pub const CAPACITY_FE: i32 = 1_000_000;
/// `BiofuelGeneratorConfig.extractionRate`: the buffer's extract limit a tick.
pub const EXTRACTING_FE: i32 = 500;
/// `BiofuelGeneratorConfig.powerPerTick` (its comment says 400 FE; the field is 160).
pub const POWER_PER_TICK: i32 = 160;
/// `BiofuelGeneratorConfig.maxProgress`: the constructor bar's length.
pub const MAX_PROGRESS: i32 = 100;
/// `consumeFuel` drains this much biofuel a burn.
pub const FUEL_MB_PER_BURN: i32 = 1;
/// `consumeFuel`'s return value: the burn's length in ticks.
pub const BURN_TICKS: i32 = 4;

/// What one server tick did.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Step {
    /// No FE was added: the tank is empty, the smart gate paused, or the bar reset.
    Idle,
    /// The bar ran one tick; its 160 FE were added to the buffer.
    Generating,
}

/// The saved state: the buffer, the tank, and the counting-down bar with its length.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Machine {
    /// FE in the buffer.
    pub energy: i32,
    /// Biofuel in the tank, in mB.
    pub biofuel_mb: i32,
    /// The bar, counting down from `max_progress`; 0 with a full max is a bar waiting to reset.
    pub progress: i32,
    /// The bar's current length: 100 before the first burn, 4 during one, 0 after a dry start.
    pub max_progress: i32,
}

impl Default for Machine {
    fn default() -> Self {
        Self {
            energy: 0,
            biofuel_mb: 0,
            progress: 0,
            max_progress: MAX_PROGRESS,
        }
    }
}

impl Machine {
    /// A machine from its save: the buffer and tank clamp to their capacities, the bar and its
    /// length are never negative, and a save that never wrote them takes the constructor's.
    #[must_use]
    pub fn from_saved(
        energy: i32,
        biofuel_mb: i32,
        progress: Option<i32>,
        max_progress: Option<i32>,
    ) -> Self {
        Self {
            energy: energy.clamp(0, CAPACITY_FE),
            biofuel_mb: biofuel_mb.clamp(0, TANK_CAPACITY_MB),
            progress: progress.unwrap_or(0).max(0),
            max_progress: max_progress.unwrap_or(MAX_PROGRESS).max(0),
        }
    }

    /// Titanium's smart gate: the bar runs only while the buffer has room for one more rate.
    #[must_use]
    pub fn has_room(&self) -> bool {
        CAPACITY_FE - self.energy >= POWER_PER_TICK
    }

    /// `canStart`: biofuel in the tank and room in the buffer.
    #[must_use]
    pub fn can_start(&self) -> bool {
        self.biofuel_mb > 0 && self.energy < CAPACITY_FE
    }

    /// One server tick.
    pub fn tick(&mut self) -> Step {
        // Titanium's `MultiProgressBarHandler.update` over a decreasing bar, with `GeneratorTile`'s
        // smart `canIncrease` and Titanium's `canReset` (`canStart && progress == 0`).
        if !self.has_room() {
            if self.progress == 0 && self.can_start() {
                self.progress = self.max_progress;
            }
            return Step::Idle;
        }
        if self.progress == self.max_progress {
            let _ = self.consume_fuel();
        }
        if self.progress > 0 {
            self.progress -= 1;
            self.energy = (self.energy + POWER_PER_TICK).min(CAPACITY_FE);
            if self.progress == 0 && self.can_start() {
                // `tickBar`'s reset: a finished bar returns to full ready for the next start.
                self.progress = self.max_progress;
            }
            return Step::Generating;
        }
        if self.can_start() {
            // `tickBar`'s reset on an untouched bar: full, but nothing consumed yet.
            self.progress = self.max_progress;
        }
        Step::Idle
    }

    /// `consumeFuel`: take one mB and set the bar to the burn's length, or collapse it when dry.
    fn consume_fuel(&mut self) -> bool {
        if self.biofuel_mb > 0 {
            self.biofuel_mb -= FUEL_MB_PER_BURN;
            self.max_progress = BURN_TICKS;
            self.progress = BURN_TICKS;
            true
        } else {
            self.max_progress = 0;
            self.progress = 0;
            false
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_constants_are_the_artefact_own_fields() {
        assert_eq!(BIOFUEL_FLUID, "industrialforegoing:biofuel");
        assert_eq!(TANK_CAPACITY_MB, 4_000);
        assert_eq!(CAPACITY_FE, 1_000_000);
        assert_eq!(EXTRACTING_FE, 500);
        assert_eq!(POWER_PER_TICK, 160);
        assert_eq!(MAX_PROGRESS, 100);
        assert_eq!(FUEL_MB_PER_BURN, 1);
        assert_eq!(BURN_TICKS, 4);
    }

    #[test]
    fn a_fresh_machine_has_an_empty_tank_and_an_unstarted_bar() {
        let machine = Machine::default();
        assert_eq!(machine.energy, 0);
        assert_eq!(machine.biofuel_mb, 0);
        assert_eq!(machine.progress, 0);
        assert_eq!(machine.max_progress, MAX_PROGRESS);
    }

    #[test]
    fn saved_values_clamp_to_the_buffer_tank_and_bar() {
        let machine = Machine::from_saved(2_000_000, 9_000, Some(7), Some(4));
        assert_eq!(machine.energy, CAPACITY_FE);
        assert_eq!(machine.biofuel_mb, TANK_CAPACITY_MB);
        assert_eq!(machine.progress, 7);
        assert_eq!(machine.max_progress, 4);
        let machine = Machine::from_saved(-5, -5, Some(-2), Some(-1));
        assert_eq!(machine.energy, 0);
        assert_eq!(machine.biofuel_mb, 0);
        assert_eq!(machine.progress, 0);
        assert_eq!(machine.max_progress, 0);
        let machine = Machine::from_saved(0, 0, None, None);
        assert_eq!(machine.progress, 0);
        assert_eq!(machine.max_progress, MAX_PROGRESS);
    }

    #[test]
    fn can_start_needs_fuel_and_room() {
        assert!(Machine::from_saved(0, 1, None, None).can_start());
        assert!(!Machine::from_saved(0, 0, None, None).can_start());
        assert!(Machine::from_saved(CAPACITY_FE - 160, 1, None, None).can_start());
        assert!(!Machine::from_saved(CAPACITY_FE, 1, None, None).can_start());
    }

    #[test]
    fn an_empty_tank_never_starts_a_burn() {
        // The control: ten ticks on a dry machine change nothing at all.
        let mut machine = Machine::default();
        for _ in 0..10 {
            assert_eq!(machine.tick(), Step::Idle);
        }
        assert_eq!(machine.energy, 0);
        assert_eq!(machine.biofuel_mb, 0);
        assert_eq!(machine.progress, 0);
        assert_eq!(machine.max_progress, MAX_PROGRESS);
    }

    #[test]
    fn an_untouched_bar_with_fuel_resets_to_full_without_consuming() {
        let mut machine = Machine::from_saved(0, 2, Some(0), Some(MAX_PROGRESS));
        assert_eq!(machine.tick(), Step::Idle);
        assert_eq!(machine.progress, MAX_PROGRESS);
        assert_eq!(machine.energy, 0);
        assert_eq!(machine.biofuel_mb, 2);
    }

    #[test]
    fn a_primed_bar_consumes_one_mb_and_burns_four_ticks() {
        let mut machine = Machine::from_saved(0, 1, Some(MAX_PROGRESS), Some(MAX_PROGRESS));
        assert_eq!(machine.tick(), Step::Generating);
        assert_eq!(machine.biofuel_mb, 0);
        assert_eq!(machine.max_progress, BURN_TICKS);
        assert_eq!(machine.progress, BURN_TICKS - 1);
        assert_eq!(machine.energy, POWER_PER_TICK);
    }

    #[test]
    fn one_mb_makes_exactly_640_fe() {
        let mut machine = Machine::from_saved(0, 1, Some(MAX_PROGRESS), Some(MAX_PROGRESS));
        for _ in 0..BURN_TICKS {
            assert_eq!(machine.tick(), Step::Generating);
        }
        assert_eq!(machine.energy, BURN_TICKS * POWER_PER_TICK);
        assert_eq!(machine.energy, 640);
        assert_eq!(machine.progress, 0);
        // The dry machine makes nothing more.
        assert_eq!(machine.tick(), Step::Idle);
        assert_eq!(machine.energy, 640);
    }

    #[test]
    fn the_tank_falls_one_mb_per_burn() {
        let mut machine = Machine::from_saved(0, 3, Some(MAX_PROGRESS), Some(MAX_PROGRESS));
        assert_eq!(machine.tick(), Step::Generating);
        assert_eq!(machine.biofuel_mb, 2);
        for _ in 0..(BURN_TICKS - 1) {
            let _ = machine.tick();
        }
        // The finished bar resets to full and the next tick takes the second mB.
        assert_eq!(machine.progress, BURN_TICKS);
        assert_eq!(machine.tick(), Step::Generating);
        assert_eq!(machine.biofuel_mb, 1);
    }

    #[test]
    fn a_full_buffer_pauses_the_burn_without_generating() {
        let mut machine = Machine::from_saved(CAPACITY_FE, 1, Some(2), Some(BURN_TICKS));
        assert!(!machine.has_room());
        assert_eq!(machine.tick(), Step::Idle);
        assert_eq!(machine.energy, CAPACITY_FE);
        assert_eq!(machine.progress, 2, "the bar freezes where it paused");
        assert_eq!(machine.biofuel_mb, 1);
    }

    #[test]
    fn a_full_buffer_at_burn_start_consumes_no_fuel() {
        let mut machine =
            Machine::from_saved(CAPACITY_FE, 1, Some(MAX_PROGRESS), Some(MAX_PROGRESS));
        assert_eq!(machine.tick(), Step::Idle);
        assert_eq!(machine.progress, MAX_PROGRESS);
        assert_eq!(machine.biofuel_mb, 1);
        assert_eq!(machine.energy, CAPACITY_FE);
    }

    #[test]
    fn the_bar_resets_for_the_next_burn_when_fuel_remains() {
        let mut machine = Machine::from_saved(0, 2, Some(1), Some(BURN_TICKS));
        assert_eq!(machine.tick(), Step::Generating);
        assert_eq!(machine.progress, BURN_TICKS);
        assert_eq!(machine.energy, POWER_PER_TICK);
    }

    #[test]
    fn a_dry_start_collapses_the_bar_and_consumes_nothing() {
        let mut machine = Machine::from_saved(500, 0, Some(MAX_PROGRESS), Some(MAX_PROGRESS));
        assert_eq!(machine.tick(), Step::Idle);
        assert_eq!(machine.max_progress, 0);
        assert_eq!(machine.progress, 0);
        assert_eq!(machine.energy, 500);
    }

    #[test]
    fn exactly_one_rate_of_room_still_generates() {
        let mut machine =
            Machine::from_saved(CAPACITY_FE - POWER_PER_TICK, 1, Some(1), Some(BURN_TICKS));
        assert!(machine.has_room());
        assert_eq!(machine.tick(), Step::Generating);
        assert_eq!(machine.energy, CAPACITY_FE);
    }

    #[test]
    fn less_than_one_rate_of_room_pauses_without_consuming() {
        // The smart gate: 1 FE of room is not a rate, so the bar neither runs nor takes fuel.
        let mut machine =
            Machine::from_saved(CAPACITY_FE - 1, 1, Some(MAX_PROGRESS), Some(MAX_PROGRESS));
        assert!(!machine.has_room());
        assert_eq!(machine.tick(), Step::Idle);
        assert_eq!(machine.energy, CAPACITY_FE - 1);
        assert_eq!(machine.biofuel_mb, 1);
        assert_eq!(machine.progress, MAX_PROGRESS);
    }
}
