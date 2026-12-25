//! Pure rules of the **Pitiful Generator** (`PitifulGeneratorTile` at `ce2852db`).
//!
//! Upstream the generator is Titanium's `GeneratorTile`, not a working tile: a bar counts **down**
//! from the fuel item's smelting burn time, every tick adds 30 FE to a 100,000 FE buffer, and one
//! fuel item (keeping any crafting remainder) is taken when the bar starts. It is the one
//! generator here that is **not smart** (`isSmart()` is false): the bar runs and the fuel burns
//! even at a full buffer, where the capacity clamp wastes the FE. Its 1,000 FE extract limit
//! serves the neighbours. The pure state and its tick are this module's; the glue only reads the
//! game and writes them back. `src/runtime.rs` is untouched.

/// `PitifulGeneratorConfig.maxStoredPower` (its comment says 10,000; the field is 100,000).
pub const CAPACITY_FE: i32 = 100_000;
/// `PitifulGeneratorConfig.extractionRate` — the buffer's extract limit (upstream receive is 0).
pub const EXTRACTING_FE: i32 = 1_000;
/// `PitifulGeneratorConfig.powerPerTick` (its comment says 400; the field is 30).
pub const RATE: i32 = 30;
/// `ProgressBarComponent(30, 20, 0, 100)`.
pub const BAR_MAX_INITIAL: i32 = 100;
/// `SidedInventoryComponent("fuel_input", …, 1, 0)`: exactly one slot (the fuel slot).
pub const INPUT_SLOTS: usize = 1;
/// The slot's stack limit (the component's default 64).
pub const SLOT_SIZE: i32 = 64;

/// What starting one burn consumed and set (`consumeFuel`'s return).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Burn {
    /// Ticks this burn lasts: the item's smelting burn time.
    pub duration: i32,
    /// Whether one fuel item left the slot for this burn.
    pub consumed: bool,
}

/// What one tick did.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Step {
    /// No FE was added: the bar reset, or a start failed.
    Idle,
    /// The bar ran one tick and [`RATE`] was added to the buffer; `Some` when a burn started.
    Generating(Option<Burn>),
}

/// The saved state: the buffer and the counting-down bar with its length.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Machine {
    /// FE in the buffer.
    pub energy: i32,
    /// The bar, counting down from `max_progress`; 0 with a zero max is a failed start.
    pub progress: i32,
    /// The bar's current length: 100 before the first burn, the burn's ticks during one.
    pub max_progress: i32,
}

impl Default for Machine {
    fn default() -> Self {
        Self {
            energy: 0,
            progress: 0,
            max_progress: BAR_MAX_INITIAL,
        }
    }
}

impl Machine {
    /// A machine from its save: the buffer clamps to its capacity, the halves the save never
    /// wrote take the constructor's values, and a saved bar is not re-clamped to its length.
    #[must_use]
    pub fn from_saved(energy: i32, progress: Option<i32>, max_progress: Option<i32>) -> Self {
        Self {
            energy: energy.clamp(0, CAPACITY_FE),
            progress: progress.unwrap_or(0).max(0),
            max_progress: max_progress.unwrap_or(BAR_MAX_INITIAL).max(0),
        }
    }

    /// The slot predicate `getBurnTime(RecipeType.SMELTING) != 0`: the item burns for a positive
    /// time. `burn_time` is the glue's answer to "the slot item's burn time" (`None` for an
    /// empty slot).
    #[must_use]
    pub fn can_start(burn_time: Option<i32>) -> bool {
        burn_time.is_some_and(|ticks| ticks > 0)
    }

    /// One server tick. `burn_time` is the slot item's burn time right now.
    ///
    /// `PitifulGeneratorTile.isSmart()` is false, so `GeneratorTile`'s `canIncrease` predicate is
    /// always true: there is no buffer-room gate, and the bar burns through a full buffer.
    pub fn tick(&mut self, burn_time: Option<i32>) -> Step {
        // Titanium's `MultiProgressBarHandler.update` over a decreasing bar: `canIncrease` is
        // always true here (`isSmart()` is false), so the start, the tick and the reset below
        // run unconditionally; `canReset` is `canStart && progress == 0`.
        let mut started = None;
        if self.progress == self.max_progress {
            started = Some(self.consume_fuel(burn_time));
        }
        if self.progress > 0 {
            self.progress -= 1;
            self.energy = (self.energy + RATE).min(CAPACITY_FE);
            if self.progress == 0 && Self::can_start(burn_time) {
                // `tickBar`'s reset: a finished bar returns to full ready for the next start.
                self.progress = self.max_progress;
            }
            return Step::Generating(started);
        }
        if Self::can_start(burn_time) {
            // `tickBar`'s reset on an untouched bar: full, but nothing consumed yet.
            self.progress = self.max_progress;
        }
        Step::Idle
    }

    /// `consumeFuel`: take the fuel item, set the bar to its smelting burn time.
    fn consume_fuel(&mut self, burn_time: Option<i32>) -> Burn {
        if Self::can_start(burn_time) {
            let duration = burn_time.unwrap_or(0);
            self.max_progress = duration;
            self.progress = duration;
            Burn {
                duration,
                consumed: true,
            }
        } else {
            // The empty slot's `getBurnTime` is 0: the bar collapses and nothing is consumed.
            self.max_progress = 0;
            self.progress = 0;
            Burn {
                duration: 0,
                consumed: false,
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// One coal's smelting burn time, the pin's own fuel table (phase DY read the same 1600).
    const COAL_TICKS: i32 = 1_600;

    #[test]
    fn the_constants_are_the_artefact_own_fields() {
        assert_eq!(CAPACITY_FE, 100_000);
        assert_eq!(EXTRACTING_FE, 1_000);
        assert_eq!(RATE, 30);
        assert_eq!(BAR_MAX_INITIAL, 100);
        assert_eq!(INPUT_SLOTS, 1);
        assert_eq!(SLOT_SIZE, 64);
    }

    #[test]
    fn a_fresh_machine_has_an_unstarted_bar() {
        let machine = Machine::default();
        assert_eq!(machine.energy, 0);
        assert_eq!(machine.progress, 0);
        assert_eq!(machine.max_progress, BAR_MAX_INITIAL);
    }

    #[test]
    fn saved_values_clamp_to_the_buffer() {
        let machine = Machine::from_saved(900_000, Some(4_000), Some(COAL_TICKS));
        assert_eq!(machine.energy, CAPACITY_FE);
        assert_eq!(
            machine.progress, 4_000,
            "a saved bar is not re-clamped to its length"
        );
        assert_eq!(machine.max_progress, COAL_TICKS);
        let machine = Machine::from_saved(-5, None, None);
        assert_eq!(machine.energy, 0);
        assert_eq!(machine.progress, 0);
        assert_eq!(machine.max_progress, BAR_MAX_INITIAL);
    }

    #[test]
    fn can_start_needs_a_positive_burn_time() {
        assert!(!Machine::can_start(None));
        assert!(!Machine::can_start(Some(0)));
        assert!(Machine::can_start(Some(COAL_TICKS)));
        assert!(Machine::can_start(Some(1)));
    }

    #[test]
    fn an_idle_bar_with_fuel_only_resets_to_full_without_consuming() {
        // MultiProgressBarHandler: progress 0 of max 100 with fuel present sets progress = max;
        // the fuel is consumed on the *next* tick's onStart.
        let mut machine = Machine::from_saved(0, Some(0), Some(BAR_MAX_INITIAL));
        assert_eq!(machine.tick(Some(COAL_TICKS)), Step::Idle);
        assert_eq!(machine.progress, BAR_MAX_INITIAL);
        assert_eq!(machine.energy, 0);
    }

    #[test]
    fn a_primed_full_bar_consumes_one_coal_and_generates_thirty() {
        let mut machine = Machine::from_saved(0, Some(BAR_MAX_INITIAL), Some(BAR_MAX_INITIAL));
        assert_eq!(
            machine.tick(Some(COAL_TICKS)),
            Step::Generating(Some(Burn {
                duration: COAL_TICKS,
                consumed: true,
            }))
        );
        assert_eq!(machine.energy, RATE);
        assert_eq!(machine.progress, COAL_TICKS - 1);
        assert_eq!(machine.max_progress, COAL_TICKS);
    }

    #[test]
    fn the_rate_keeps_adding_for_the_rest_of_the_burn() {
        let mut machine = Machine::from_saved(0, Some(BAR_MAX_INITIAL), Some(BAR_MAX_INITIAL));
        assert!(matches!(
            machine.tick(Some(COAL_TICKS)),
            Step::Generating(Some(Burn { consumed: true, .. }))
        ));
        assert_eq!(machine.tick(None), Step::Generating(None));
        assert_eq!(machine.energy, 2 * RATE);
        assert_eq!(machine.progress, COAL_TICKS - 2);
    }

    #[test]
    fn a_full_buffer_still_burns_and_wastes_the_rate() {
        // isSmart() is false: canIncrease is always true, so the bar runs and the coal is
        // consumed even at capacity; the energy clamp is the only limit.
        let mut machine =
            Machine::from_saved(CAPACITY_FE, Some(BAR_MAX_INITIAL), Some(BAR_MAX_INITIAL));
        assert_eq!(
            machine.tick(Some(COAL_TICKS)),
            Step::Generating(Some(Burn {
                duration: COAL_TICKS,
                consumed: true,
            })),
            "the not-smart generator burns at a full buffer"
        );
        assert_eq!(machine.energy, CAPACITY_FE, "the clamped buffer stays full");
        assert_eq!(machine.progress, COAL_TICKS - 1);
    }

    #[test]
    fn a_finished_burn_resets_the_bar_when_fuel_remains() {
        let mut machine = Machine::from_saved(0, Some(2), Some(2));
        assert!(matches!(
            machine.tick(Some(COAL_TICKS)),
            Step::Generating(Some(Burn { consumed: true, .. }))
        ));
        assert_eq!(
            (machine.progress, machine.max_progress),
            (COAL_TICKS - 1, COAL_TICKS)
        );
        // Run the burn out with a second fuel item in the slot.
        let mut machine = Machine::from_saved(0, Some(1), Some(COAL_TICKS));
        assert_eq!(machine.tick(Some(COAL_TICKS)), Step::Generating(None));
        assert_eq!(
            machine.progress, COAL_TICKS,
            "a finished bar resets to full"
        );
        assert_eq!(machine.energy, RATE);
    }

    #[test]
    fn an_empty_slot_collapses_the_bar_and_consumes_nothing() {
        // A primed bar with the fuel pulled out: consumeFuel's empty stack answers 0, so the bar
        // becomes 0/0 and no FE is made.
        let mut machine = Machine::from_saved(5_000, Some(BAR_MAX_INITIAL), Some(BAR_MAX_INITIAL));
        assert_eq!(machine.tick(None), Step::Idle);
        assert_eq!(machine.max_progress, 0);
        assert_eq!(machine.progress, 0);
        assert_eq!(machine.energy, 5_000);
    }
}
