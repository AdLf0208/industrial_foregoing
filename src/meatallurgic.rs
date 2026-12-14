//! Pure rules of the **Meatallurgic Mycelial Generator** (`MycelialGeneratorTile` +
//! `MeatallurgicGeneratorType` at `ce2852db`).
//!
//! Upstream the generator is Titanium's `GeneratorTile`, not a working tile: a bar counts **down**
//! from the burn's length, every tick adds `powerGeneration` FE to a 100,000 FE buffer, and the fuel
//! is taken when the bar starts (`consumeFuel` -> `MeatallurgicGeneratorType.getTimeAndPowerGeneration`):
//! this is the dual-input tier — 250 mB of `industrialforegoing:meat` forced out of the tank **and**
//! one ingot-tagged item shrunk from the slot, for `Pair.of(20 * 20, 200)`. Both inputs are required
//! (`canStart` needs tank >= 250 and a stacked slot item); with either missing the pair is
//! `Pair.of(0, 80)` and nothing is taken. The pure state and its tick are this module's; the glue
//! in [`crate::meatallurgicnet`] only reads the game and writes them back. `src/runtime.rs` is
//! untouched.

/// `MycelialGeneratorTile.getEnergyCapacity()`.
pub const CAPACITY_FE: i32 = 100_000;
/// `MycelialGeneratorTile.getExtractingEnergy()` — the buffer's extract limit (upstream receive is 0).
pub const EXTRACTING_FE: i32 = 100_000;
/// `SidedFluidTankComponent(name, 8000, …)` for a `TANK` input in the tile constructor.
pub const TANK_CAPACITY_MB: i32 = 8_000;
/// `MeatallurgicGeneratorType`: `getFluidAmount() >= 250` and `drainForced(250, EXECUTE)`.
pub const FUEL_MB: i32 = 250;
/// `Pair.of(20 * 20, 200)` — the burn length in ticks.
pub const DURATION_TICKS: i32 = 20 * 20;
/// `Pair.of(20 * 20, 200)` — FE added per generating tick.
pub const RATE: i32 = 200;
/// `Pair.of(0, 80)` — the rate a failed start leaves in `powerGeneration`.
pub const RATE_FALLBACK: i32 = 80;
/// `powerGeneration = 10` in the tile constructor, before the first burn starts.
pub const RATE_INITIAL: i32 = 10;
/// `ProgressBarComponent(30, 20, 0, 100)` — the bar's length before the first burn.
pub const BAR_MAX_INITIAL: i32 = 100;
/// `SidedInventoryComponent(name, …, 1, i)`: exactly one slot (the ingot slot).
pub const INPUT_SLOTS: usize = 1;
/// `MeatallurgicGeneratorType.getSlotSize()`.
pub const SLOT_SIZE: i32 = 64;
/// `ModuleCore.MEAT`'s source fluid, the tank input's validator.
pub const FUEL_FLUID: &str = "industrialforegoing:meat";
/// `Tags.Items.INGOTS`, the slot input's predicate.
pub const INGOT_TAG: &str = "c:ingots";

/// What starting one burn consumed and set (`getTimeAndPowerGeneration`'s pair).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Burn {
    /// mB forced out of the meat tank when the burn started.
    pub drain_mb: i32,
    /// Whether one ingot left the slot for this burn.
    pub ingot_used: bool,
    /// Ticks this burn lasts (`Pair`'s left).
    pub duration: i32,
    /// FE added per tick for this burn (`powerGeneration`).
    pub rate: i32,
}

/// What one tick did.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Step {
    /// No FE was added: the bar reset to full, a start failed, or the smart gate paused it.
    Idle,
    /// The bar ran one tick and its rate was added to the buffer; `Some` when a burn started.
    Generating(Option<Burn>),
}

/// The saved state: buffer, the counting-down bar and its length, the rate and the meat tank.
#[derive(Debug, Clone, PartialEq)]
pub struct Machine {
    /// FE in the buffer.
    pub energy: i32,
    /// The bar, counting down from `max_progress`; 0 with a full max is a bar waiting to reset.
    pub progress: i32,
    /// The bar's current length: 100 before the first burn, the burn's ticks during one, 0 after a
    /// failed start.
    pub max_progress: i32,
    /// `powerGeneration`: FE added per generating tick.
    pub rate: i32,
    /// Meat in the fill-only tank, in mB.
    pub meat_mb: i32,
}

impl Default for Machine {
    fn default() -> Self {
        Self {
            energy: 0,
            progress: 0,
            max_progress: BAR_MAX_INITIAL,
            rate: RATE_INITIAL,
            meat_mb: 0,
        }
    }
}

impl Machine {
    /// A machine from its save: buffer and tank clamp to their capacities, halves the save never
    /// wrote take the constructor's values, and a saved bar is not re-clamped to its length.
    #[must_use]
    pub fn from_saved(
        energy: i32,
        meat_mb: i32,
        progress: Option<i32>,
        max_progress: Option<i32>,
        rate: Option<i32>,
    ) -> Self {
        Self {
            energy: energy.clamp(0, CAPACITY_FE),
            progress: progress.unwrap_or(0).max(0),
            max_progress: max_progress.unwrap_or(BAR_MAX_INITIAL).max(0),
            rate: rate.unwrap_or(RATE_INITIAL).max(0),
            meat_mb: meat_mb.clamp(0, TANK_CAPACITY_MB),
        }
    }

    /// `MeatallurgicGeneratorType.canStart`: at least [`FUEL_MB`] of meat **and** an ingot
    /// in the slot (`has_ingot` is the glue's `c:ingots` tag answer, enforced here at burn
    /// start — see the module docs).
    #[must_use]
    pub fn can_start(meat_mb: i32, has_ingot: bool) -> bool {
        meat_mb >= FUEL_MB && has_ingot
    }

    /// `GeneratorTile`'s smart gate: the bar runs only while the buffer has room for one more rate.
    #[must_use]
    pub fn has_room(&self) -> bool {
        CAPACITY_FE - self.energy >= self.rate
    }

    /// One server tick. `has_ingot` is the glue's answer to "the slot holds an ingot".
    pub fn tick(&mut self, has_ingot: bool) -> Step {
        // Titanium's `MultiProgressBarHandler.update` over a decreasing bar, with `GeneratorTile`'s
        // smart `canIncrease` and Titanium's `canReset` (`canStart && progress == 0`).
        if !self.has_room() {
            if self.progress == 0 && Self::can_start(self.meat_mb, has_ingot) {
                self.progress = self.max_progress;
            }
            return Step::Idle;
        }
        let mut started = None;
        if self.progress == self.max_progress {
            started = Some(self.consume_fuel(has_ingot));
        }
        if self.progress > 0 {
            self.progress -= 1;
            self.energy = (self.energy + self.rate).min(CAPACITY_FE);
            if self.progress == 0 && Self::can_start(self.meat_mb, has_ingot) {
                // `tickBar`'s reset: a finished bar returns to full ready for the next start.
                self.progress = self.max_progress;
            }
            return Step::Generating(started);
        }
        if Self::can_start(self.meat_mb, has_ingot) {
            // `tickBar`'s reset on an untouched bar: full, but nothing consumed yet.
            self.progress = self.max_progress;
        }
        Step::Idle
    }

    /// `consumeFuel` for the meatallurgic type: drain the fuel, shrink the ingot, set the bar.
    fn consume_fuel(&mut self, has_ingot: bool) -> Burn {
        if Self::can_start(self.meat_mb, has_ingot) {
            self.meat_mb -= FUEL_MB;
            self.rate = RATE;
            self.max_progress = DURATION_TICKS;
            self.progress = DURATION_TICKS;
            Burn {
                drain_mb: FUEL_MB,
                ingot_used: true,
                duration: DURATION_TICKS,
                rate: RATE,
            }
        } else {
            // `Pair.of(0, 80)`: the bar collapses to zero length and the rate falls back.
            self.rate = RATE_FALLBACK;
            self.max_progress = 0;
            self.progress = 0;
            Burn {
                drain_mb: 0,
                ingot_used: false,
                duration: 0,
                rate: RATE_FALLBACK,
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_constants_are_the_artefact_own_fields() {
        assert_eq!(CAPACITY_FE, 100_000);
        assert_eq!(EXTRACTING_FE, 100_000);
        assert_eq!(TANK_CAPACITY_MB, 8_000);
        assert_eq!(FUEL_MB, 250);
        assert_eq!(DURATION_TICKS, 400);
        assert_eq!(DURATION_TICKS, 20 * 20);
        assert_eq!(RATE, 200);
        assert_eq!(RATE_FALLBACK, 80);
        assert_eq!(RATE_INITIAL, 10);
        assert_eq!(BAR_MAX_INITIAL, 100);
        assert_eq!(INPUT_SLOTS, 1);
        assert_eq!(SLOT_SIZE, 64);
        assert_eq!(FUEL_FLUID, "industrialforegoing:meat");
        assert_eq!(INGOT_TAG, "c:ingots");
    }

    #[test]
    fn a_fresh_machine_has_an_unstarted_bar_and_no_fuel() {
        let machine = Machine::default();
        assert_eq!(machine.energy, 0);
        assert_eq!(machine.progress, 0);
        assert_eq!(machine.max_progress, BAR_MAX_INITIAL);
        assert_eq!(machine.rate, RATE_INITIAL);
        assert_eq!(machine.meat_mb, 0);
    }

    #[test]
    fn saved_values_clamp_to_the_buffer_tank_and_bar() {
        let machine = Machine::from_saved(900_000, 99_999, Some(4_000), Some(400), Some(200));
        assert_eq!(machine.energy, CAPACITY_FE);
        assert_eq!(machine.meat_mb, TANK_CAPACITY_MB);
        assert_eq!(
            machine.progress, 4_000,
            "a saved bar is not re-clamped to its length"
        );
        assert_eq!(machine.max_progress, 400);
        assert_eq!(machine.rate, 200);
        let machine = Machine::from_saved(-5, -5, None, None, None);
        assert_eq!(machine.energy, 0);
        assert_eq!(machine.meat_mb, 0);
        assert_eq!(machine.progress, 0);
        assert_eq!(machine.max_progress, BAR_MAX_INITIAL);
        assert_eq!(machine.rate, RATE_INITIAL);
        let machine = Machine::from_saved(0, 0, Some(0), Some(0), Some(80));
        assert_eq!(
            machine.max_progress, 0,
            "a failed start saved a zero-length bar"
        );
        assert_eq!(machine.rate, RATE_FALLBACK);
    }

    #[test]
    fn can_start_needs_two_hundred_fifty_mb_of_meat_and_an_ingot() {
        assert!(!Machine::can_start(0, true));
        assert!(!Machine::can_start(249, true));
        assert!(!Machine::can_start(250, false));
        assert!(!Machine::can_start(TANK_CAPACITY_MB, false));
        assert!(Machine::can_start(250, true));
        assert!(Machine::can_start(TANK_CAPACITY_MB, true));
    }

    #[test]
    fn an_idle_bar_with_both_fuels_only_resets_to_full_without_consuming() {
        // MultiProgressBarHandler: progress 0 of max 100 with fuel present sets progress = max;
        // the fuel is consumed on the *next* tick's onStart.
        let mut machine = Machine::from_saved(0, 1_000, Some(0), Some(100), Some(10));
        assert_eq!(machine.tick(true), Step::Idle);
        assert_eq!(machine.progress, 100);
        assert_eq!(machine.meat_mb, 1_000);
        assert_eq!(machine.energy, 0);
        assert_eq!(machine.rate, RATE_INITIAL);
    }

    #[test]
    fn a_primed_full_bar_drains_the_meat_shrinks_the_ingot_and_generates_at_two_hundred() {
        let mut machine = Machine::from_saved(0, 1_000, Some(100), Some(100), Some(10));
        assert_eq!(
            machine.tick(true),
            Step::Generating(Some(Burn {
                drain_mb: FUEL_MB,
                ingot_used: true,
                duration: DURATION_TICKS,
                rate: RATE,
            }))
        );
        assert_eq!(machine.meat_mb, 750);
        assert_eq!(machine.energy, RATE);
        assert_eq!(machine.progress, DURATION_TICKS - 1);
        assert_eq!(machine.progress, 399);
        assert_eq!(machine.max_progress, DURATION_TICKS);
        assert_eq!(machine.max_progress, 400);
        assert_eq!(machine.rate, RATE);
    }

    #[test]
    fn the_rate_stays_for_the_rest_of_the_burn() {
        let mut machine = Machine::from_saved(0, 1_000, Some(100), Some(100), Some(10));
        assert!(matches!(
            machine.tick(true),
            Step::Generating(Some(Burn {
                ingot_used: true,
                ..
            }))
        ));
        assert_eq!(machine.tick(false), Step::Generating(None));
        assert_eq!(machine.energy, 2 * RATE);
        assert_eq!(machine.progress, DURATION_TICKS - 2);
    }

    #[test]
    fn a_full_burn_runs_400_generating_ticks_for_eighty_thousand_fe() {
        let mut machine = Machine::from_saved(0, 1_000, Some(100), Some(100), Some(10));
        for _ in 0..DURATION_TICKS {
            assert!(matches!(machine.tick(true), Step::Generating(_)));
        }
        assert_eq!(machine.energy, DURATION_TICKS * RATE);
        assert_eq!(machine.energy, 80_000);
        assert_eq!(machine.meat_mb, 750);
        assert_eq!(
            machine.progress, DURATION_TICKS,
            "fuel remains, so the finished bar resets to full for the next start"
        );
    }

    #[test]
    fn a_failed_start_without_an_ingot_sets_the_fallback_and_takes_nothing() {
        // Pair.of(0, 80) with meat in the tank: the guard refuses, so no mB is drained
        // (upstream would drain for a bypassed item — the enforced-predicate deviation).
        let mut machine = Machine::from_saved(5_000, 1_000, Some(100), Some(100), Some(10));
        assert_eq!(machine.tick(false), Step::Idle);
        assert_eq!(machine.rate, RATE_FALLBACK);
        assert_eq!(machine.max_progress, 0);
        assert_eq!(machine.progress, 0);
        assert_eq!(machine.meat_mb, 1_000);
        assert_eq!(machine.energy, 5_000);
    }

    #[test]
    fn a_failed_start_without_meat_sets_the_fallback_and_takes_no_ingot() {
        let mut machine = Machine::from_saved(5_000, 249, Some(100), Some(100), Some(10));
        assert_eq!(machine.tick(true), Step::Idle);
        assert_eq!(machine.rate, RATE_FALLBACK);
        assert_eq!(machine.max_progress, 0);
        assert_eq!(machine.energy, 5_000);
    }

    #[test]
    fn a_full_buffer_pauses_mid_burn_without_draining_or_generating() {
        let mut machine = Machine::from_saved(
            CAPACITY_FE - 10,
            1_000,
            Some(250),
            Some(DURATION_TICKS),
            Some(RATE),
        );
        assert!(!machine.has_room());
        assert_eq!(machine.tick(true), Step::Idle);
        assert_eq!(machine.energy, CAPACITY_FE - 10);
        assert_eq!(machine.progress, 250, "the bar freezes where it paused");
        assert_eq!(machine.meat_mb, 1_000);
    }

    #[test]
    fn a_full_buffer_at_burn_start_consumes_no_fuel() {
        let mut machine = Machine::from_saved(CAPACITY_FE, 1_000, Some(100), Some(100), Some(RATE));
        assert_eq!(machine.tick(true), Step::Idle);
        assert_eq!(
            machine.meat_mb, 1_000,
            "onStart never ran, so nothing was drained"
        );
        assert_eq!(machine.progress, 100);
    }

    #[test]
    fn exactly_one_rate_of_room_still_generates() {
        let mut machine = Machine::from_saved(
            CAPACITY_FE - RATE,
            0,
            Some(1),
            Some(DURATION_TICKS),
            Some(RATE),
        );
        assert!(machine.has_room());
        assert_eq!(machine.tick(false), Step::Generating(None));
        assert_eq!(machine.energy, CAPACITY_FE);
    }
}
