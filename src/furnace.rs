//! Pure rules of the **Furnace Mycelial Generator** (`MycelialGeneratorTile` +
//! `FurnaceGeneratorType` at `ce2852db`).
//!
//! Upstream the generator is Titanium's `GeneratorTile`, not a working tile: a bar counts **down**
//! from the burn's length, every tick adds `powerGeneration` FE to a 100,000 FE buffer, and the fuel
//! is taken when the bar starts (`consumeFuel` -> `FurnaceGeneratorType.getTimeAndPowerGeneration`):
//! one fuel item (keeping any crafting remainder) for that item's smelting burn ticks at 80 FE/t.
//! The slot predicate is a positive burn time. The pure state and its tick are this module's; the
//! glue in [`crate::furnacenet`] only reads the game and writes them back. `src/runtime.rs` is
//! untouched.

/// `MycelialGeneratorTile.getEnergyCapacity()`.
pub const CAPACITY_FE: i32 = 100_000;
/// `MycelialGeneratorTile.getExtractingEnergy()` — the buffer's extract limit (upstream receive is 0).
pub const EXTRACTING_FE: i32 = 100_000;
/// `Pair.of(burnTime, 80)` — FE added per generating tick.
pub const RATE: i32 = 80;
/// `Pair.of(0, 80)` — the rate a failed start leaves in `powerGeneration`.
pub const RATE_FALLBACK: i32 = 80;
/// `powerGeneration = 10` in the tile constructor, before the first burn starts.
pub const RATE_INITIAL: i32 = 10;
/// `ProgressBarComponent(30, 20, 0, 100)` — the bar's length before the first burn.
pub const BAR_MAX_INITIAL: i32 = 100;
/// `SidedInventoryComponent(name, …, 1, i)`: exactly one slot (the fuel slot).
pub const INPUT_SLOTS: usize = 1;
/// `FurnaceGeneratorType.getSlotSize()`.
pub const SLOT_SIZE: i32 = 64;

/// What starting one burn consumed and set (`getTimeAndPowerGeneration`'s pair).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Burn {
    /// Ticks this burn lasts (`Pair`'s left): the consumed item's burn time.
    pub duration: i32,
    /// FE added per tick for this burn (`powerGeneration`).
    pub rate: i32,
    /// Whether one fuel item left the slot for this burn.
    pub consumed: bool,
}

/// What one tick did.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Step {
    /// No FE was added: the bar reset to full, a start failed, or the smart gate paused it.
    Idle,
    /// The bar ran one tick and its rate was added to the buffer; `Some` when a burn started.
    Generating(Option<Burn>),
}

/// The saved state: buffer, the counting-down bar and its length, and the rate.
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
}

impl Default for Machine {
    fn default() -> Self {
        Self {
            energy: 0,
            progress: 0,
            max_progress: BAR_MAX_INITIAL,
            rate: RATE_INITIAL,
        }
    }
}

impl Machine {
    /// A machine from its save: the buffer clamps to its capacity, halves the save never wrote
    /// take the constructor's values, and a saved bar is not re-clamped to its length.
    #[must_use]
    pub fn from_saved(
        energy: i32,
        progress: Option<i32>,
        max_progress: Option<i32>,
        rate: Option<i32>,
    ) -> Self {
        Self {
            energy: energy.clamp(0, CAPACITY_FE),
            progress: progress.unwrap_or(0).max(0),
            max_progress: max_progress.unwrap_or(BAR_MAX_INITIAL).max(0),
            rate: rate.unwrap_or(RATE_INITIAL).max(0),
        }
    }

    /// `FurnaceGeneratorType`'s slot predicate: the slot's item burns for a positive time.
    /// `burn_time` is the glue's answer to "the slot item's burn time" (`None` for an empty slot
    /// or an item that is no fuel).
    #[must_use]
    pub fn can_start(burn_time: Option<i32>) -> bool {
        burn_time.is_some_and(|ticks| ticks > 0)
    }

    /// `GeneratorTile`'s smart gate: the bar runs only while the buffer has room for one more rate.
    #[must_use]
    pub fn has_room(&self) -> bool {
        CAPACITY_FE - self.energy >= self.rate
    }

    /// One server tick. `burn_time` is the slot item's burn time right now.
    pub fn tick(&mut self, burn_time: Option<i32>) -> Step {
        // Titanium's `MultiProgressBarHandler.update` over a decreasing bar, with `GeneratorTile`'s
        // smart `canIncrease` and Titanium's `canReset` (`canStart && progress == 0`).
        if !self.has_room() {
            if self.progress == 0 && Self::can_start(burn_time) {
                self.progress = self.max_progress;
            }
            return Step::Idle;
        }
        let mut started = None;
        if self.progress == self.max_progress {
            started = Some(self.consume_fuel(burn_time));
        }
        if self.progress > 0 {
            self.progress -= 1;
            self.energy = (self.energy + self.rate).min(CAPACITY_FE);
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

    /// `consumeFuel` for the furnace type: take the fuel item, set the bar to its burn time.
    fn consume_fuel(&mut self, burn_time: Option<i32>) -> Burn {
        if Self::can_start(burn_time) {
            let duration = burn_time.unwrap_or(0);
            self.rate = RATE;
            self.max_progress = duration;
            self.progress = duration;
            Burn {
                duration,
                rate: RATE,
                consumed: true,
            }
        } else {
            // `Pair.of(0, 80)`: the bar collapses to zero length and the rate falls back.
            self.rate = RATE_FALLBACK;
            self.max_progress = 0;
            self.progress = 0;
            Burn {
                duration: 0,
                rate: RATE_FALLBACK,
                consumed: false,
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// `minecraft:coal`'s burn time in ticks (the pin's vanilla fuel table).
    const COAL_BURN: i32 = 1600;

    #[test]
    fn the_constants_are_the_artefact_own_fields() {
        assert_eq!(CAPACITY_FE, 100_000);
        assert_eq!(EXTRACTING_FE, 100_000);
        assert_eq!(RATE, 80);
        assert_eq!(RATE_FALLBACK, 80);
        assert_eq!(RATE_INITIAL, 10);
        assert_eq!(BAR_MAX_INITIAL, 100);
        assert_eq!(INPUT_SLOTS, 1);
        assert_eq!(SLOT_SIZE, 64);
    }

    #[test]
    fn a_fresh_machine_has_an_unstarted_bar_and_no_fuel() {
        let machine = Machine::default();
        assert_eq!(machine.energy, 0);
        assert_eq!(machine.progress, 0);
        assert_eq!(machine.max_progress, BAR_MAX_INITIAL);
        assert_eq!(machine.rate, RATE_INITIAL);
    }

    #[test]
    fn saved_values_clamp_to_the_buffer_and_bar() {
        let machine = Machine::from_saved(900_000, Some(4_000), Some(1600), Some(80));
        assert_eq!(machine.energy, CAPACITY_FE);
        assert_eq!(
            machine.progress, 4_000,
            "a saved bar is not re-clamped to its length"
        );
        assert_eq!(machine.max_progress, 1600);
        assert_eq!(machine.rate, 80);
        let machine = Machine::from_saved(-5, None, None, None);
        assert_eq!(machine.energy, 0);
        assert_eq!(machine.progress, 0);
        assert_eq!(machine.max_progress, BAR_MAX_INITIAL);
        assert_eq!(machine.rate, RATE_INITIAL);
        let machine = Machine::from_saved(0, Some(0), Some(0), Some(80));
        assert_eq!(
            machine.max_progress, 0,
            "a failed start saved a zero-length bar"
        );
        assert_eq!(machine.rate, RATE_FALLBACK);
    }

    #[test]
    fn can_start_needs_a_positive_burn_time() {
        assert!(!Machine::can_start(None));
        assert!(!Machine::can_start(Some(0)));
        assert!(!Machine::can_start(Some(-1)));
        assert!(Machine::can_start(Some(1)));
        assert!(Machine::can_start(Some(COAL_BURN)));
    }

    #[test]
    fn an_idle_bar_with_fuel_only_resets_to_full_without_consuming() {
        // MultiProgressBarHandler: progress 0 of max 100 with fuel present sets progress = max;
        // the fuel is consumed on the *next* tick's onStart.
        let mut machine = Machine::from_saved(0, Some(0), Some(100), Some(10));
        assert_eq!(machine.tick(Some(COAL_BURN)), Step::Idle);
        assert_eq!(machine.progress, 100);
        assert_eq!(machine.energy, 0);
        assert_eq!(machine.rate, RATE_INITIAL);
    }

    #[test]
    fn a_primed_full_bar_consumes_one_coal_and_generates_at_eighty() {
        let mut machine = Machine::from_saved(0, Some(100), Some(100), Some(10));
        assert_eq!(
            machine.tick(Some(COAL_BURN)),
            Step::Generating(Some(Burn {
                duration: COAL_BURN,
                rate: RATE,
                consumed: true,
            }))
        );
        assert_eq!(machine.energy, RATE);
        assert_eq!(machine.progress, COAL_BURN - 1);
        assert_eq!(machine.max_progress, COAL_BURN);
        assert_eq!(machine.rate, RATE);
    }

    #[test]
    fn the_rate_stays_for_the_rest_of_the_burn() {
        let mut machine = Machine::from_saved(0, Some(100), Some(100), Some(10));
        assert!(matches!(
            machine.tick(Some(COAL_BURN)),
            Step::Generating(Some(Burn { consumed: true, .. }))
        ));
        assert_eq!(machine.tick(None), Step::Generating(None));
        assert_eq!(machine.energy, 2 * RATE);
        assert_eq!(machine.progress, COAL_BURN - 2);
    }

    #[test]
    fn a_full_coal_burn_runs_1600_generating_ticks() {
        let mut machine = Machine::from_saved(0, Some(100), Some(100), Some(10));
        // The buffer caps at 100,000 FE (a coal burn makes 128,000 FE), so drain it as a
        // consumer would between ticks.
        for _ in 0..COAL_BURN {
            assert!(matches!(machine.tick(Some(COAL_BURN)), Step::Generating(_)));
            machine.energy = machine.energy.saturating_sub(RATE);
        }
        assert_eq!(
            machine.progress, COAL_BURN,
            "fuel remains, so the finished bar resets to full for the next start"
        );
    }

    #[test]
    fn a_failed_start_with_no_fuel_sets_the_fallback_and_consumes_nothing() {
        // consumeFuel's Pair.of(0, 80): maxProgress and progress go to 0, rate to 80, no FE.
        let mut machine = Machine::from_saved(5_000, Some(100), Some(100), Some(10));
        assert_eq!(machine.tick(None), Step::Idle);
        assert_eq!(machine.rate, RATE_FALLBACK);
        assert_eq!(machine.max_progress, 0);
        assert_eq!(machine.progress, 0);
        assert_eq!(machine.energy, 5_000);
    }

    #[test]
    fn a_non_fuel_item_never_starts_a_burn() {
        // The slot predicate (burn time > 0) is enforced at burn start: a stone that reached
        // the slot by another path is left in it, untouched.
        let mut machine = Machine::from_saved(5_000, Some(100), Some(100), Some(10));
        assert_eq!(machine.tick(Some(0)), Step::Idle);
        assert_eq!(machine.energy, 5_000);
        assert_eq!(machine.rate, RATE_FALLBACK);
        assert_eq!(machine.max_progress, 0);
    }

    #[test]
    fn a_full_buffer_pauses_mid_burn_without_generating() {
        let mut machine =
            Machine::from_saved(CAPACITY_FE - 10, Some(250), Some(COAL_BURN), Some(RATE));
        assert!(!machine.has_room());
        assert_eq!(machine.tick(Some(COAL_BURN)), Step::Idle);
        assert_eq!(machine.energy, CAPACITY_FE - 10);
        assert_eq!(machine.progress, 250, "the bar freezes where it paused");
    }

    #[test]
    fn a_full_buffer_at_burn_start_consumes_no_fuel() {
        let mut machine = Machine::from_saved(CAPACITY_FE, Some(100), Some(100), Some(RATE));
        assert_eq!(machine.tick(Some(COAL_BURN)), Step::Idle);
        assert_eq!(machine.progress, 100);
    }

    #[test]
    fn exactly_one_rate_of_room_still_generates() {
        let mut machine =
            Machine::from_saved(CAPACITY_FE - RATE, Some(1), Some(COAL_BURN), Some(RATE));
        assert!(machine.has_room());
        assert_eq!(machine.tick(Some(COAL_BURN)), Step::Generating(None));
        assert_eq!(machine.energy, CAPACITY_FE);
    }
}
