//! Pure rules of the **Ender Mycelial Generator** (`MycelialGeneratorTile` +
//! `EnderGeneratorType` at `ce2852db`).
//!
//! Upstream the generator is Titanium's `GeneratorTile`, not a working tile: a bar counts **down**
//! from the burn's length, every tick adds `powerGeneration` FE to a 100,000 FE buffer, and the fuel
//! is taken when the bar starts (`consumeFuel` -> `EnderGeneratorType.getTimeAndPowerGeneration`):
//! one fuel item shrunk from the slot for its `calculate` pair. The slot predicate is exact item
//! identity — an ender pearl (`80 * 20` ticks at 40 FE/t) or an ender eye (`160 * 20` ticks at
//! 80 FE/t) — and an empty slot fails to `Pair.of(0, 80)`. The pure state and its tick are this
//! module's; the glue in [`crate::endernet`] only reads the game and writes them back.
//! `src/runtime.rs` is untouched.

/// `MycelialGeneratorTile.getEnergyCapacity()`.
pub const CAPACITY_FE: i32 = 100_000;
/// `MycelialGeneratorTile.getExtractingEnergy()` — the buffer's extract limit (upstream receive is 0).
pub const EXTRACTING_FE: i32 = 100_000;
/// `calculate` for an ender pearl: `Pair.of(80 * 20, 40)` — ticks lasts and FE/t.
pub const PEARL_DURATION: i32 = 1600;
/// `calculate` for an ender pearl: FE added per generating tick.
pub const PEARL_RATE: i32 = 40;
/// `calculate` for an ender eye: `Pair.of(160 * 20, 80)` — ticks lasts and FE/t.
pub const EYE_DURATION: i32 = 3200;
/// `calculate` for an ender eye: FE added per generating tick.
pub const EYE_RATE: i32 = 80;
/// `Pair.of(0, 80)` — the rate a failed start leaves in `powerGeneration`.
pub const RATE_FALLBACK: i32 = 80;
/// `powerGeneration = 10` in the tile constructor, before the first burn starts.
pub const RATE_INITIAL: i32 = 10;
/// `ProgressBarComponent(30, 20, 0, 100)` — the bar's length before the first burn.
pub const BAR_MAX_INITIAL: i32 = 100;
/// `SidedInventoryComponent(name, …, 1, i)`: exactly one slot (the fuel slot).
pub const INPUT_SLOTS: usize = 1;
/// `EnderGeneratorType.getSlotSize()`.
pub const SLOT_SIZE: i32 = 64;
/// The slot predicate's pearl (`Items.ENDER_PEARL`).
pub const PEARL_ID: &str = "minecraft:ender_pearl";
/// The slot predicate's eye (`Items.ENDER_EYE`).
pub const EYE_ID: &str = "minecraft:ender_eye";

/// One fuel item's `calculate` pair.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Fuel {
    /// Ticks this burn lasts (`Pair`'s left).
    pub duration: i32,
    /// FE added per tick for this burn (`powerGeneration`).
    pub rate: i32,
}

/// `EnderGeneratorType.calculate`: an eye is `160 * 20` at 80 FE/t, a pearl `80 * 20` at 40 FE/t.
/// `None` for any other item id (the slot predicate admits only these two).
#[must_use]
pub fn fuel_for(item_id: &str) -> Option<Fuel> {
    match item_id {
        PEARL_ID => Some(Fuel {
            duration: PEARL_DURATION,
            rate: PEARL_RATE,
        }),
        EYE_ID => Some(Fuel {
            duration: EYE_DURATION,
            rate: EYE_RATE,
        }),
        _ => None,
    }
}

/// What starting one burn consumed and set (`getTimeAndPowerGeneration`'s pair).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Burn {
    /// Ticks this burn lasts (`Pair`'s left).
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

    /// `EnderGeneratorType`'s slot predicate, enforced at burn start: the slot item is one of
    /// the two fuels. `fuel` is the glue's answer to "the slot item's fuel row" (`None` for an
    /// empty slot or an item the predicate refuses).
    #[must_use]
    pub fn can_start(fuel: Option<Fuel>) -> bool {
        fuel.is_some()
    }

    /// `GeneratorTile`'s smart gate: the bar runs only while the buffer has room for one more rate.
    #[must_use]
    pub fn has_room(&self) -> bool {
        CAPACITY_FE - self.energy >= self.rate
    }

    /// One server tick. `fuel` is the slot item's fuel row right now.
    pub fn tick(&mut self, fuel: Option<Fuel>) -> Step {
        // Titanium's `MultiProgressBarHandler.update` over a decreasing bar, with `GeneratorTile`'s
        // smart `canIncrease` and Titanium's `canReset` (`canStart && progress == 0`).
        if !self.has_room() {
            if self.progress == 0 && Self::can_start(fuel) {
                self.progress = self.max_progress;
            }
            return Step::Idle;
        }
        let mut started = None;
        if self.progress == self.max_progress {
            started = Some(self.consume_fuel(fuel));
        }
        if self.progress > 0 {
            self.progress -= 1;
            self.energy = (self.energy + self.rate).min(CAPACITY_FE);
            if self.progress == 0 && Self::can_start(fuel) {
                // `tickBar`'s reset: a finished bar returns to full ready for the next start.
                self.progress = self.max_progress;
            }
            return Step::Generating(started);
        }
        if Self::can_start(fuel) {
            // `tickBar`'s reset on an untouched bar: full, but nothing consumed yet.
            self.progress = self.max_progress;
        }
        Step::Idle
    }

    /// `consumeFuel` for the ender type: take the fuel item, set the bar to its row.
    fn consume_fuel(&mut self, fuel: Option<Fuel>) -> Burn {
        if let Some(fuel) = fuel {
            self.rate = fuel.rate;
            self.max_progress = fuel.duration;
            self.progress = fuel.duration;
            Burn {
                duration: fuel.duration,
                rate: fuel.rate,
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

    const PEARL: Fuel = Fuel {
        duration: PEARL_DURATION,
        rate: PEARL_RATE,
    };
    const EYE: Fuel = Fuel {
        duration: EYE_DURATION,
        rate: EYE_RATE,
    };

    #[test]
    fn the_constants_are_the_artefact_own_fields() {
        assert_eq!(CAPACITY_FE, 100_000);
        assert_eq!(EXTRACTING_FE, 100_000);
        assert_eq!(PEARL_DURATION, 1600);
        assert_eq!(PEARL_RATE, 40);
        assert_eq!(EYE_DURATION, 3200);
        assert_eq!(EYE_RATE, 80);
        assert_eq!(RATE_FALLBACK, 80);
        assert_eq!(RATE_INITIAL, 10);
        assert_eq!(BAR_MAX_INITIAL, 100);
        assert_eq!(INPUT_SLOTS, 1);
        assert_eq!(SLOT_SIZE, 64);
    }

    #[test]
    fn the_two_row_table_is_pearl_1600_at_40_eye_3200_at_80() {
        assert_eq!(fuel_for(PEARL_ID), Some(PEARL));
        assert_eq!(fuel_for(EYE_ID), Some(EYE));
        assert_eq!(fuel_for("minecraft:stone"), None);
        assert_eq!(fuel_for("minecraft:coal"), None);
        assert_eq!(fuel_for(""), None);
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
        let machine = Machine::from_saved(900_000, Some(4_000), Some(1600), Some(40));
        assert_eq!(machine.energy, CAPACITY_FE);
        assert_eq!(
            machine.progress, 4_000,
            "a saved bar is not re-clamped to its length"
        );
        assert_eq!(machine.max_progress, 1600);
        assert_eq!(machine.rate, 40);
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
    fn can_start_needs_a_fuel_row() {
        assert!(!Machine::can_start(None));
        assert!(Machine::can_start(Some(PEARL)));
        assert!(Machine::can_start(Some(EYE)));
    }

    #[test]
    fn an_idle_bar_with_fuel_only_resets_to_full_without_consuming() {
        // MultiProgressBarHandler: progress 0 of max 100 with fuel present sets progress = max;
        // the fuel is consumed on the *next* tick's onStart.
        let mut machine = Machine::from_saved(0, Some(0), Some(100), Some(10));
        assert_eq!(machine.tick(Some(PEARL)), Step::Idle);
        assert_eq!(machine.progress, 100);
        assert_eq!(machine.energy, 0);
        assert_eq!(machine.rate, RATE_INITIAL);
    }

    #[test]
    fn a_primed_full_bar_consumes_one_pearl_and_generates_at_forty() {
        let mut machine = Machine::from_saved(0, Some(100), Some(100), Some(10));
        assert_eq!(
            machine.tick(Some(PEARL)),
            Step::Generating(Some(Burn {
                duration: PEARL_DURATION,
                rate: PEARL_RATE,
                consumed: true,
            }))
        );
        assert_eq!(machine.energy, PEARL_RATE);
        assert_eq!(machine.progress, PEARL_DURATION - 1);
        assert_eq!(machine.max_progress, PEARL_DURATION);
        assert_eq!(machine.rate, PEARL_RATE);
    }

    #[test]
    fn a_primed_full_bar_consumes_one_eye_and_generates_at_eighty() {
        let mut machine = Machine::from_saved(0, Some(100), Some(100), Some(10));
        assert_eq!(
            machine.tick(Some(EYE)),
            Step::Generating(Some(Burn {
                duration: EYE_DURATION,
                rate: EYE_RATE,
                consumed: true,
            }))
        );
        assert_eq!(machine.energy, EYE_RATE);
        assert_eq!(machine.progress, EYE_DURATION - 1);
        assert_eq!(machine.max_progress, EYE_DURATION);
        assert_eq!(machine.rate, EYE_RATE);
    }

    #[test]
    fn the_rate_stays_for_the_rest_of_the_burn() {
        let mut machine = Machine::from_saved(0, Some(100), Some(100), Some(10));
        assert!(matches!(
            machine.tick(Some(PEARL)),
            Step::Generating(Some(Burn { consumed: true, .. }))
        ));
        assert_eq!(machine.tick(None), Step::Generating(None));
        assert_eq!(machine.energy, 2 * PEARL_RATE);
        assert_eq!(machine.progress, PEARL_DURATION - 2);
    }

    #[test]
    fn a_full_pearl_burn_runs_1600_generating_ticks() {
        let mut machine = Machine::from_saved(0, Some(100), Some(100), Some(10));
        // The buffer caps at 100,000 FE (a pearl burn makes 64,000 FE), so no drain is needed;
        // assert every tick generates and the finished bar resets full with fuel remaining.
        for _ in 0..PEARL_DURATION {
            assert!(matches!(machine.tick(Some(PEARL)), Step::Generating(_)));
        }
        assert_eq!(machine.energy, PEARL_DURATION * PEARL_RATE);
        assert_eq!(
            machine.progress, PEARL_DURATION,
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
        // The slot predicate (exact pearl/eye identity) is enforced at burn start: a stone
        // that reached the slot by another path maps to no fuel row and is left untouched.
        let mut machine = Machine::from_saved(5_000, Some(100), Some(100), Some(10));
        assert_eq!(machine.tick(fuel_for("minecraft:stone")), Step::Idle);
        assert_eq!(machine.energy, 5_000);
        assert_eq!(machine.rate, RATE_FALLBACK);
        assert_eq!(machine.max_progress, 0);
    }

    #[test]
    fn a_full_buffer_pauses_mid_burn_without_generating() {
        let mut machine = Machine::from_saved(
            CAPACITY_FE - 10,
            Some(250),
            Some(PEARL_DURATION),
            Some(PEARL_RATE),
        );
        assert!(!machine.has_room());
        assert_eq!(machine.tick(Some(PEARL)), Step::Idle);
        assert_eq!(machine.energy, CAPACITY_FE - 10);
        assert_eq!(machine.progress, 250, "the bar freezes where it paused");
    }

    #[test]
    fn a_full_buffer_at_burn_start_consumes_no_fuel() {
        let mut machine = Machine::from_saved(CAPACITY_FE, Some(100), Some(100), Some(PEARL_RATE));
        assert_eq!(machine.tick(Some(PEARL)), Step::Idle);
        assert_eq!(machine.progress, 100);
    }

    #[test]
    fn exactly_one_rate_of_room_still_generates() {
        let mut machine = Machine::from_saved(
            CAPACITY_FE - PEARL_RATE,
            Some(1),
            Some(PEARL_DURATION),
            Some(PEARL_RATE),
        );
        assert!(machine.has_room());
        assert_eq!(machine.tick(Some(PEARL)), Step::Generating(None));
        assert_eq!(machine.energy, CAPACITY_FE);
    }
}
