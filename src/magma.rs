//! Pure rules of the **Magma Mycelial Generator** (`MycelialGeneratorTile` +
//! `MagmaGeneratorType` at `ce2852db`).
//!
//! Upstream the generator is Titanium's `GeneratorTile`, not a working tile: a bar counts **down**
//! from the burn's length, every tick adds `powerGeneration` FE to a 100,000 FE buffer, and the fuel
//! is taken when the bar starts (`consumeFuel` -> `MagmaGeneratorType.getTimeAndPowerGeneration`):
//! 250 mB of lava, plus one redstone dust from the slot when one is present, for `2 * 250` ticks at
//! 100 FE/t with the dust or 50 FE/t without. The buffer is smart: the bar only runs while
//! `capacity - stored >= rate`. The pure state and its tick are this module's; the glue in
//! [`crate::magmanet`] only reads the game and writes them back. `src/runtime.rs` is untouched.

/// `MycelialGeneratorTile.getEnergyCapacity()`.
pub const CAPACITY_FE: i32 = 100_000;
/// `MycelialGeneratorTile.getExtractingEnergy()` — the buffer's extract limit (upstream receive is 0).
pub const EXTRACTING_FE: i32 = 100_000;
/// `SidedFluidTankComponent(name, 8000, …)` for a `TANK` input in the tile constructor.
pub const TANK_CAPACITY_MB: i32 = 8_000;
/// `MagmaGeneratorType`: `getFluidAmount() >= 250` and `drainForced(250, EXECUTE)`.
pub const FUEL_MB: i32 = 250;
/// `Pair.of(2 * 250, …)` — the burn length in ticks.
pub const DURATION_TICKS: i32 = 2 * 250;
/// `Pair.of(2 * 250, 50)` without redstone.
pub const RATE_PLAIN: i32 = 50;
/// `Pair.of(2 * 250, 100)` with redstone.
pub const RATE_REDSTONE: i32 = 100;
/// `Pair.of(0, 80)` — the rate a failed start leaves in `powerGeneration`.
pub const RATE_FALLBACK: i32 = 80;
/// `powerGeneration = 10` in the tile constructor, before the first burn starts.
pub const RATE_INITIAL: i32 = 10;
/// `ProgressBarComponent(30, 20, 0, 100)` — the bar's length before the first burn.
pub const BAR_MAX_INITIAL: i32 = 100;
/// `SidedInventoryComponent(name, …, 1, i)`: exactly one slot (the redstone slot).
pub const INPUT_SLOTS: usize = 1;
/// `MagmaGeneratorType.getSlotSize()`.
pub const SLOT_SIZE: i32 = 64;
/// `Fluids.LAVA`, the tank input's validator.
pub const FUEL_FLUID: &str = "minecraft:lava";
/// `Tags.Items.DUSTS_REDSTONE`, the slot input's predicate.
pub const REDSTONE_TAG: &str = "c:dusts/redstone";

/// What starting one burn consumed and set (`getTimeAndPowerGeneration`'s pair).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Burn {
    /// mB forced out of the lava tank when the burn started.
    pub drain_mb: i32,
    /// Whether one redstone dust left the slot for this burn.
    pub redstone_used: bool,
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

/// The saved state: buffer, the counting-down bar and its length, the rate and the lava tank.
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
    /// Lava in the fill-only tank, in mB.
    pub lava_mb: i32,
}

impl Default for Machine {
    fn default() -> Self {
        Self {
            energy: 0,
            progress: 0,
            max_progress: BAR_MAX_INITIAL,
            rate: RATE_INITIAL,
            lava_mb: 0,
        }
    }
}

impl Machine {
    /// A machine from its save: buffer and tank clamp to their capacities, halves the save never
    /// wrote take the constructor's values, and a saved bar is not re-clamped to its length.
    #[must_use]
    pub fn from_saved(
        energy: i32,
        lava_mb: i32,
        progress: Option<i32>,
        max_progress: Option<i32>,
        rate: Option<i32>,
    ) -> Self {
        Self {
            energy: energy.clamp(0, CAPACITY_FE),
            progress: progress.unwrap_or(0).max(0),
            max_progress: max_progress.unwrap_or(BAR_MAX_INITIAL).max(0),
            rate: rate.unwrap_or(RATE_INITIAL).max(0),
            lava_mb: lava_mb.clamp(0, TANK_CAPACITY_MB),
        }
    }

    /// `MagmaGeneratorType.canStart`: at least [`FUEL_MB`] of lava (the slot is never required).
    #[must_use]
    pub fn can_start(lava_mb: i32) -> bool {
        lava_mb >= FUEL_MB
    }

    /// `GeneratorTile`'s smart gate: the bar runs only while the buffer has room for one more rate.
    #[must_use]
    pub fn has_room(&self) -> bool {
        CAPACITY_FE - self.energy >= self.rate
    }

    /// One server tick. `has_redstone` is the glue's answer to "the slot holds redstone dust".
    pub fn tick(&mut self, has_redstone: bool) -> Step {
        // Titanium's `MultiProgressBarHandler.update` over a decreasing bar, with `GeneratorTile`'s
        // smart `canIncrease` and Titanium's `canReset` (`canStart && progress == 0`).
        if !self.has_room() {
            if self.progress == 0 && Self::can_start(self.lava_mb) {
                self.progress = self.max_progress;
            }
            return Step::Idle;
        }
        let mut started = None;
        if self.progress == self.max_progress {
            started = Some(self.consume_fuel(has_redstone));
        }
        if self.progress > 0 {
            self.progress -= 1;
            self.energy = (self.energy + self.rate).min(CAPACITY_FE);
            if self.progress == 0 && Self::can_start(self.lava_mb) {
                // `tickBar`'s reset: a finished bar returns to full ready for the next start.
                self.progress = self.max_progress;
            }
            return Step::Generating(started);
        }
        if Self::can_start(self.lava_mb) {
            // `tickBar`'s reset on an untouched bar: full, but nothing consumed yet.
            self.progress = self.max_progress;
        }
        Step::Idle
    }

    /// `consumeFuel` for the magma type: drain the fuel, take the dust if present, set the bar.
    fn consume_fuel(&mut self, has_redstone: bool) -> Burn {
        if Self::can_start(self.lava_mb) {
            self.lava_mb -= FUEL_MB;
            self.rate = if has_redstone {
                RATE_REDSTONE
            } else {
                RATE_PLAIN
            };
            self.max_progress = DURATION_TICKS;
            self.progress = DURATION_TICKS;
            Burn {
                drain_mb: FUEL_MB,
                redstone_used: has_redstone,
                rate: self.rate,
            }
        } else {
            // `Pair.of(0, 80)`: the bar collapses to zero length and the rate falls back.
            self.rate = RATE_FALLBACK;
            self.max_progress = 0;
            self.progress = 0;
            Burn {
                drain_mb: 0,
                redstone_used: false,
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
        assert_eq!(DURATION_TICKS, 500);
        assert_eq!(RATE_PLAIN, 50);
        assert_eq!(RATE_REDSTONE, 100);
        assert_eq!(RATE_FALLBACK, 80);
        assert_eq!(RATE_INITIAL, 10);
        assert_eq!(BAR_MAX_INITIAL, 100);
        assert_eq!(INPUT_SLOTS, 1);
        assert_eq!(SLOT_SIZE, 64);
        assert_eq!(FUEL_FLUID, "minecraft:lava");
        assert_eq!(REDSTONE_TAG, "c:dusts/redstone");
    }

    #[test]
    fn a_fresh_machine_has_an_unstarted_bar_and_no_fuel() {
        let machine = Machine::default();
        assert_eq!(machine.energy, 0);
        assert_eq!(machine.progress, 0);
        assert_eq!(machine.max_progress, BAR_MAX_INITIAL);
        assert_eq!(machine.rate, RATE_INITIAL);
        assert_eq!(machine.lava_mb, 0);
    }

    #[test]
    fn saved_values_clamp_to_the_buffer_tank_and_bar() {
        let machine = Machine::from_saved(900_000, 99_999, Some(4_000), Some(500), Some(50));
        assert_eq!(machine.energy, CAPACITY_FE);
        assert_eq!(machine.lava_mb, TANK_CAPACITY_MB);
        assert_eq!(
            machine.progress, 4_000,
            "a saved bar is not re-clamped to its length"
        );
        assert_eq!(machine.max_progress, 500);
        assert_eq!(machine.rate, 50);
        let machine = Machine::from_saved(-5, -5, None, None, None);
        assert_eq!(machine.energy, 0);
        assert_eq!(machine.lava_mb, 0);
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
    fn can_start_needs_two_hundred_fifty_mb_of_lava() {
        assert!(!Machine::can_start(0));
        assert!(!Machine::can_start(249));
        assert!(Machine::can_start(250));
        assert!(Machine::can_start(TANK_CAPACITY_MB));
    }

    #[test]
    fn an_idle_bar_with_fuel_only_resets_to_full_without_draining() {
        // MultiProgressBarHandler: progress 0 of max 100 with fuel present sets progress = max;
        // the fuel is consumed on the *next* tick's onStart.
        let mut machine = Machine::from_saved(0, 1_000, Some(0), Some(100), Some(10));
        assert_eq!(machine.tick(false), Step::Idle);
        assert_eq!(machine.progress, 100);
        assert_eq!(machine.lava_mb, 1_000);
        assert_eq!(machine.energy, 0);
        assert_eq!(machine.rate, RATE_INITIAL);
    }

    #[test]
    fn a_primed_full_bar_drains_the_fuel_and_generates_at_the_plain_rate() {
        let mut machine = Machine::from_saved(0, 1_000, Some(100), Some(100), Some(10));
        assert_eq!(
            machine.tick(false),
            Step::Generating(Some(Burn {
                drain_mb: FUEL_MB,
                redstone_used: false,
                rate: RATE_PLAIN,
            }))
        );
        assert_eq!(machine.lava_mb, 750);
        assert_eq!(machine.energy, RATE_PLAIN);
        assert_eq!(machine.progress, DURATION_TICKS - 1);
        assert_eq!(machine.max_progress, DURATION_TICKS);
        assert_eq!(machine.rate, RATE_PLAIN);
    }

    #[test]
    fn redstone_in_the_slot_doubles_the_rate_for_that_burn() {
        let mut machine = Machine::from_saved(0, 1_000, Some(100), Some(100), Some(10));
        assert_eq!(
            machine.tick(true),
            Step::Generating(Some(Burn {
                drain_mb: FUEL_MB,
                redstone_used: true,
                rate: RATE_REDSTONE,
            }))
        );
        assert_eq!(machine.energy, RATE_REDSTONE);
        assert_eq!(machine.rate, RATE_REDSTONE);
        // The rate stays for the burn's remaining ticks.
        assert_eq!(machine.tick(false), Step::Generating(None));
        assert_eq!(machine.energy, 2 * RATE_REDSTONE);
        assert_eq!(machine.progress, DURATION_TICKS - 2);
    }

    #[test]
    fn a_full_plain_burn_makes_exactly_twenty_five_thousand_fe() {
        let mut machine = Machine::from_saved(0, 1_000, Some(100), Some(100), Some(10));
        for _ in 0..DURATION_TICKS {
            assert!(matches!(machine.tick(false), Step::Generating(_)));
        }
        assert_eq!(machine.energy, DURATION_TICKS * RATE_PLAIN);
        assert_eq!(machine.lava_mb, 750);
        assert_eq!(
            machine.progress, DURATION_TICKS,
            "fuel remains, so the finished bar resets to full for the next start"
        );
    }

    #[test]
    fn the_last_tick_without_fuel_left_leaves_the_bar_at_zero() {
        let mut machine =
            Machine::from_saved(1_000, 0, Some(1), Some(DURATION_TICKS), Some(RATE_PLAIN));
        assert_eq!(machine.tick(false), Step::Generating(None));
        assert_eq!(machine.progress, 0);
        assert_eq!(machine.energy, 1_000 + RATE_PLAIN);
        assert_eq!(machine.tick(false), Step::Idle);
        assert_eq!(
            machine.progress, 0,
            "nothing to burn: the bar does not reset"
        );
        assert_eq!(machine.energy, 1_000 + RATE_PLAIN);
    }

    #[test]
    fn a_failed_start_sets_the_fallback_rate_and_drains_nothing() {
        // consumeFuel's Pair.of(0, 80): maxProgress and progress go to 0, rate to 80, no FE.
        let mut machine = Machine::from_saved(5_000, 249, Some(100), Some(100), Some(10));
        assert_eq!(machine.tick(true), Step::Idle);
        assert_eq!(machine.rate, RATE_FALLBACK);
        assert_eq!(machine.max_progress, 0);
        assert_eq!(machine.progress, 0);
        assert_eq!(machine.lava_mb, 249);
        assert_eq!(machine.energy, 5_000);
    }

    #[test]
    fn a_full_buffer_pauses_mid_burn_without_draining_or_generating() {
        let mut machine = Machine::from_saved(
            CAPACITY_FE - 10,
            1_000,
            Some(250),
            Some(DURATION_TICKS),
            Some(RATE_PLAIN),
        );
        assert!(!machine.has_room());
        assert_eq!(machine.tick(false), Step::Idle);
        assert_eq!(machine.energy, CAPACITY_FE - 10);
        assert_eq!(machine.progress, 250, "the bar freezes where it paused");
        assert_eq!(machine.lava_mb, 1_000);
    }

    #[test]
    fn a_full_buffer_at_burn_start_consumes_no_fuel() {
        let mut machine =
            Machine::from_saved(CAPACITY_FE, 1_000, Some(100), Some(100), Some(RATE_PLAIN));
        assert_eq!(machine.tick(true), Step::Idle);
        assert_eq!(
            machine.lava_mb, 1_000,
            "onStart never ran, so nothing was drained"
        );
        assert_eq!(machine.progress, 100);
    }

    #[test]
    fn exactly_one_rate_of_room_still_generates() {
        let mut machine = Machine::from_saved(
            CAPACITY_FE - RATE_PLAIN,
            0,
            Some(1),
            Some(DURATION_TICKS),
            Some(RATE_PLAIN),
        );
        assert!(machine.has_room());
        assert_eq!(machine.tick(false), Step::Generating(None));
        assert_eq!(machine.energy, CAPACITY_FE);
    }
}
