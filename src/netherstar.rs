//! Pure rules of the **Netherstar Mycelial Generator** (`MycelialGeneratorTile` +
//! `NetherStarGeneratorType` at `ce2852db`).
//!
//! Upstream the generator is Titanium's `GeneratorTile`, not a working tile: a bar counts **down**
//! from the burn's length, every tick adds `powerGeneration` FE to a 100,000 FE buffer, and the fuel
//! is taken when the bar starts (`consumeFuel` -> `NetherStarGeneratorType.getTimeAndPowerGeneration`):
//! one fuel item shrunk from the slot for its `calculate` pair. The slot predicate is the single
//! exact item `Items.NETHER_STAR`; `calculate` itself is unconditional
//! `Pair.of(2 * 60 * 20, 4000)` — 2,400 ticks at 4000 FE/t — and an empty slot fails to
//! `Pair.of(0, 80)`. `NetherStarGeneratorType.onTick` is overridden: Wither (10 ticks,
//! amplifier 2) to every living entity in the ±3 box, every fifth game tick while the smart
//! gate passes and the bar burns or can start. The pure state and its tick are this module's;
//! the glue in [`crate::netherstarnet`] only reads the game and writes them back.
//! `src/runtime.rs` is untouched.

/// `MycelialGeneratorTile.getEnergyCapacity()`.
pub const CAPACITY_FE: i32 = 100_000;
/// `MycelialGeneratorTile.getExtractingEnergy()` — the buffer's extract limit (upstream receive is 0).
pub const EXTRACTING_FE: i32 = 100_000;
/// `calculate` for a nether star: `Pair.of(2 * 60 * 20, 4000)` — ticks lasts.
pub const NETHER_STAR_DURATION: i32 = 2400;
/// `calculate` for a nether star: FE added per generating tick.
pub const NETHER_STAR_RATE: i32 = 4000;
/// `Pair.of(0, 80)` — the rate a failed start leaves in `powerGeneration` (the empty slot in
/// `getTimeAndPowerGeneration`).
pub const RATE_FALLBACK: i32 = 80;
/// `powerGeneration = 10` in the tile constructor, before the first burn starts.
pub const RATE_INITIAL: i32 = 10;
/// `ProgressBarComponent(30, 20, 0, 100)` — the bar's length before the first burn.
pub const BAR_MAX_INITIAL: i32 = 100;
/// `SidedInventoryComponent(name, …, 1, i)`: exactly one slot (the fuel slot).
pub const INPUT_SLOTS: usize = 1;
/// `NetherStarGeneratorType.getSlotSize()`.
pub const SLOT_SIZE: i32 = 64;
/// The slot predicate's only item (`Items.NETHER_STAR`).
pub const NETHER_STAR_ID: &str = "minecraft:nether_star";
/// `NetherStarGeneratorType.onTick`: `MobEffects.WITHER`.
pub const WITHER_ID: &str = "minecraft:wither";
/// `NetherStarGeneratorType.onTick`: the wither duration (`MobEffectInstance(..., 10, 2)`).
pub const AURA_DURATION: i32 = 10;
/// `NetherStarGeneratorType.onTick`: the wither amplifier (`MobEffectInstance(..., 10, 2)`).
pub const AURA_AMPLIFIER: i32 = 2;
/// `NetherStarGeneratorType.onTick`'s ±3 box half-extent (blocks).
pub const AURA_RADIUS: i32 = 3;
/// `MycelialGeneratorTile`: `onTick` runs every fifth game tick.
pub const AURA_PERIOD_TICKS: i64 = 5;

/// One fuel item's `calculate` pair.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Fuel {
    /// Ticks this burn lasts (`Pair`'s left).
    pub duration: i32,
    /// FE added per tick for this burn (`powerGeneration`).
    pub rate: i32,
}

/// `NetherStarGeneratorType.calculate` under its exact-item slot predicate: a nether star is
/// `Pair.of(2 * 60 * 20, 4000)`. `None` for any other item id (the predicate admits only
/// a nether star; `calculate` itself never looks at the item).
#[must_use]
pub fn fuel_for(item_id: &str) -> Option<Fuel> {
    match item_id {
        NETHER_STAR_ID => Some(Fuel {
            duration: NETHER_STAR_DURATION,
            rate: NETHER_STAR_RATE,
        }),
        _ => None,
    }
}

/// `NetherStarGeneratorType.onTick`'s ±3 box around the generator block, as a
/// half-open query range: blocks `pos - 3 ..= pos + 3` on every axis.
#[must_use]
pub fn aura_box(pos: [i32; 3]) -> ([f64; 3], [f64; 3]) {
    let lo = f64::from(AURA_RADIUS);
    let hi = lo + 1.0;
    (
        [
            f64::from(pos[0]) - lo,
            f64::from(pos[1]) - lo,
            f64::from(pos[2]) - lo,
        ],
        [
            f64::from(pos[0]) + hi,
            f64::from(pos[1]) + hi,
            f64::from(pos[2]) + hi,
        ],
    )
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

    /// `NetherStarGeneratorType`'s slot predicate, enforced at burn start: the slot item is
    /// a nether star. `fuel` is the glue's answer to "the slot item's fuel row" (`None` for
    /// an empty slot or an item the predicate refuses).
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

    /// Whether `NetherStarGeneratorType.onTick` runs this tick: every fifth
    /// game tick, while the smart gate passes and the bar is burning or can start.
    #[must_use]
    pub fn aura_due(&self, fuel: Option<Fuel>, game_time: i64) -> bool {
        game_time % AURA_PERIOD_TICKS == 0
            && self.has_room()
            && (self.progress > 0 || Self::can_start(fuel))
    }

    /// `consumeFuel` for the netherstar type: take the fuel item, set the bar to its row.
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

    const NETHER_STAR: Fuel = Fuel {
        duration: NETHER_STAR_DURATION,
        rate: NETHER_STAR_RATE,
    };

    #[test]
    fn the_constants_are_the_artefact_own_fields() {
        assert_eq!(CAPACITY_FE, 100_000);
        assert_eq!(EXTRACTING_FE, 100_000);
        assert_eq!(NETHER_STAR_DURATION, 2400);
        assert_eq!(NETHER_STAR_DURATION, 2 * 60 * 20);
        assert_eq!(NETHER_STAR_RATE, 4000);
        assert_eq!(RATE_FALLBACK, 80);
        assert_eq!(RATE_INITIAL, 10);
        assert_eq!(BAR_MAX_INITIAL, 100);
        assert_eq!(INPUT_SLOTS, 1);
        assert_eq!(SLOT_SIZE, 64);
    }

    #[test]
    fn the_one_row_table_is_a_nether_star_2400_at_4000() {
        assert_eq!(fuel_for(NETHER_STAR_ID), Some(NETHER_STAR));
        assert_eq!(fuel_for("minecraft:stone"), None);
        assert_eq!(fuel_for("minecraft:dragon_breath"), None);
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
        let machine = Machine::from_saved(900_000, Some(2400), Some(2400), Some(4000));
        assert_eq!(machine.energy, CAPACITY_FE);
        assert_eq!(
            machine.progress, 2400,
            "a saved bar is not re-clamped to its length"
        );
        assert_eq!(machine.max_progress, 2400);
        assert_eq!(machine.rate, 4000);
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
        assert!(Machine::can_start(Some(NETHER_STAR)));
    }

    #[test]
    fn an_idle_bar_with_fuel_only_resets_to_full_without_consuming() {
        // MultiProgressBarHandler: progress 0 of max 100 with fuel present sets progress = max;
        // the fuel is consumed on the *next* tick's onStart.
        let mut machine = Machine::from_saved(0, Some(0), Some(100), Some(10));
        assert_eq!(machine.tick(Some(NETHER_STAR)), Step::Idle);
        assert_eq!(machine.progress, 100);
        assert_eq!(machine.energy, 0);
        assert_eq!(machine.rate, RATE_INITIAL);
    }

    #[test]
    fn a_primed_full_bar_consumes_one_nether_star_and_generates_at_four_thousand() {
        let mut machine = Machine::from_saved(0, Some(100), Some(100), Some(10));
        assert_eq!(
            machine.tick(Some(NETHER_STAR)),
            Step::Generating(Some(Burn {
                duration: NETHER_STAR_DURATION,
                rate: NETHER_STAR_RATE,
                consumed: true,
            }))
        );
        assert_eq!(machine.energy, NETHER_STAR_RATE);
        assert_eq!(machine.progress, NETHER_STAR_DURATION - 1);
        assert_eq!(machine.progress, 2399);
        assert_eq!(machine.max_progress, NETHER_STAR_DURATION);
        assert_eq!(machine.max_progress, 2400);
        assert_eq!(machine.rate, NETHER_STAR_RATE);
    }

    #[test]
    fn the_rate_stays_for_the_rest_of_the_burn() {
        let mut machine = Machine::from_saved(0, Some(100), Some(100), Some(10));
        assert!(matches!(
            machine.tick(Some(NETHER_STAR)),
            Step::Generating(Some(Burn { consumed: true, .. }))
        ));
        assert_eq!(machine.tick(None), Step::Generating(None));
        assert_eq!(machine.energy, 2 * NETHER_STAR_RATE);
        assert_eq!(machine.progress, NETHER_STAR_DURATION - 2);
    }

    #[test]
    fn a_full_nether_star_burn_runs_2400_generating_ticks() {
        let mut machine = Machine::from_saved(0, Some(100), Some(100), Some(10));
        for _ in 0..NETHER_STAR_DURATION {
            // The burn's 9,600,000 FE exceeds one bufferful, so neighbours draw it down
            // as a real generator's extract side would; the smart gate then never pauses.
            machine.energy = 0;
            assert!(matches!(
                machine.tick(Some(NETHER_STAR)),
                Step::Generating(_)
            ));
        }
        assert_eq!(machine.energy, NETHER_STAR_RATE);
        assert_eq!(
            machine.progress, NETHER_STAR_DURATION,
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
        // The slot predicate (exact a nether star) is enforced at burn start: a stone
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
            CAPACITY_FE - 4,
            Some(250),
            Some(NETHER_STAR_DURATION),
            Some(NETHER_STAR_RATE),
        );
        assert!(!machine.has_room());
        assert_eq!(machine.tick(Some(NETHER_STAR)), Step::Idle);
        assert_eq!(machine.energy, CAPACITY_FE - 4);
        assert_eq!(machine.progress, 250, "the bar freezes where it paused");
    }

    #[test]
    fn a_full_buffer_at_burn_start_consumes_no_fuel() {
        let mut machine =
            Machine::from_saved(CAPACITY_FE, Some(100), Some(100), Some(NETHER_STAR_RATE));
        assert_eq!(machine.tick(Some(NETHER_STAR)), Step::Idle);
        assert_eq!(machine.progress, 100);
    }

    #[test]
    fn exactly_one_rate_of_room_still_generates() {
        let mut machine = Machine::from_saved(
            CAPACITY_FE - NETHER_STAR_RATE,
            Some(1),
            Some(NETHER_STAR_DURATION),
            Some(NETHER_STAR_RATE),
        );
        assert!(machine.has_room());
        assert_eq!(machine.tick(Some(NETHER_STAR)), Step::Generating(None));
        assert_eq!(machine.energy, CAPACITY_FE);
    }

    #[test]
    fn the_aura_constants_are_the_artefacts_own_fields() {
        assert_eq!(WITHER_ID, "minecraft:wither");
        assert_eq!(AURA_DURATION, 10);
        assert_eq!(AURA_AMPLIFIER, 2);
        assert_eq!(AURA_RADIUS, 3);
        assert_eq!(AURA_PERIOD_TICKS, 5);
    }

    #[test]
    fn the_aura_is_due_only_every_fifth_tick_while_burning() {
        // `onTick` is called from every fifth game tick while the smart gate
        // passes and the bar is burning or can start (MycelialGeneratorTile:144).
        let machine = Machine::from_saved(
            0,
            Some(2399),
            Some(NETHER_STAR_DURATION),
            Some(NETHER_STAR_RATE),
        );
        assert!(machine.aura_due(Some(NETHER_STAR), 100));
        assert!(machine.aura_due(Some(NETHER_STAR), 105));
        assert!(!machine.aura_due(Some(NETHER_STAR), 101));
        assert!(!machine.aura_due(Some(NETHER_STAR), 104));
        assert!(machine.aura_due(Some(NETHER_STAR), 0));
    }

    #[test]
    fn the_aura_is_not_due_when_idle_without_fuel_or_when_the_buffer_is_full() {
        let idle = Machine::from_saved(0, Some(0), Some(0), Some(RATE_FALLBACK));
        assert!(
            !idle.aura_due(None, 100),
            "no burn and no fuel to start one"
        );
        let full = Machine::from_saved(
            CAPACITY_FE - 4,
            Some(2399),
            Some(NETHER_STAR_DURATION),
            Some(NETHER_STAR_RATE),
        );
        assert!(!full.has_room());
        assert!(
            !full.aura_due(Some(NETHER_STAR), 100),
            "the smart gate pauses the aura too"
        );
    }

    #[test]
    fn the_aura_is_due_on_the_can_start_reset_tick() {
        // An untouched bar (progress 0 of 100) with fuel present can start:
        // upstream's onTick runs while the bar can start, not only mid-burn.
        let machine = Machine::from_saved(0, Some(0), Some(BAR_MAX_INITIAL), Some(RATE_INITIAL));
        assert!(machine.aura_due(Some(NETHER_STAR), 100));
        assert!(!machine.aura_due(Some(NETHER_STAR), 101));
    }

    #[test]
    fn the_aura_box_is_the_blocks_pm3_cube() {
        let (min, max) = aura_box([668, 101, 0]);
        assert_eq!(min, [665.0, 98.0, -3.0]);
        assert_eq!(max, [672.0, 105.0, 4.0]);
    }
}
