//! Pure rules of the **Explosive Mycelial Generator** (`MycelialGeneratorTile` +
//! `ExplosiveGeneratorType` at `ce2852db`).
//!
//! Upstream the generator is Titanium's `GeneratorTile`, not a working tile: a bar counts **down**
//! from the burn's length, every tick adds `powerGeneration` FE to a 100,000 FE buffer, and the fuel
//! is taken when the bar starts (`consumeFuel` -> `ExplosiveGeneratorType.getTimeAndPowerGeneration`):
//! one fuel item shrunk from the slot for its `calculate` pair. The slot predicate is exact item
//! identity — gunpowder (`20 * 20` ticks at 160 FE/t) or TNT (`160 * 20` ticks at 160 FE/t) — and
//! an empty slot fails to `Pair.of(0, 80)`. The pure state and its tick are this module's; the
//! glue in [`crate::explosivenet`] only reads the game and writes them back.
//! `src/runtime.rs` is untouched.

/// `MycelialGeneratorTile.getEnergyCapacity()`.
pub const CAPACITY_FE: i32 = 100_000;
/// `MycelialGeneratorTile.getExtractingEnergy()` — the buffer's extract limit (upstream receive is 0).
pub const EXTRACTING_FE: i32 = 100_000;
/// `calculate` for gunpowder: `Pair.of(20 * 20, 160)` — ticks lasts and FE/t.
pub const GUNPOWDER_DURATION: i32 = 400;
/// `calculate` for gunpowder: FE added per generating tick.
pub const GUNPOWDER_RATE: i32 = 160;
/// `calculate` for TNT: `Pair.of(160 * 20, 160)` — ticks lasts and FE/t.
pub const TNT_DURATION: i32 = 3200;
/// `calculate` for TNT: FE added per generating tick (the same rate as gunpowder).
pub const TNT_RATE: i32 = 160;
/// `Pair.of(0, 80)` — the rate a failed start leaves in `powerGeneration`.
pub const RATE_FALLBACK: i32 = 80;
/// `powerGeneration = 10` in the tile constructor, before the first burn starts.
pub const RATE_INITIAL: i32 = 10;
/// `ProgressBarComponent(30, 20, 0, 100)` — the bar's length before the first burn.
pub const BAR_MAX_INITIAL: i32 = 100;
/// `SidedInventoryComponent(name, …, 1, i)`: exactly one slot (the fuel slot).
pub const INPUT_SLOTS: usize = 1;
/// `ExplosiveGeneratorType.getSlotSize()`.
pub const SLOT_SIZE: i32 = 64;
/// The slot predicate's gunpowder (`Items.GUNPOWDER`).
pub const GUNPOWDER_ID: &str = "minecraft:gunpowder";
/// The slot predicate's TNT (`Items.TNT`).
pub const TNT_ID: &str = "minecraft:tnt";
/// `ExplosiveGeneratorType.onTick`'s blast radius: `world.explode(…, 3, …)`.
pub const EXPLOSION_RADIUS: f32 = 3.0;
/// `MycelialGeneratorTile.serverTick`'s cadence for `onTick`: `gameTime % 5 == 0`.
pub const EXPLOSION_PERIOD_TICKS: i64 = 5;

/// One fuel item's `calculate` pair.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Fuel {
    /// Ticks this burn lasts (`Pair`'s left).
    pub duration: i32,
    /// FE added per tick for this burn (`powerGeneration`).
    pub rate: i32,
}

/// `ExplosiveGeneratorType.calculate`: TNT is `160 * 20` at 160 FE/t, gunpowder `20 * 20` at 160 FE/t.
/// `None` for any other item id (the slot predicate admits only these two).
#[must_use]
pub fn fuel_for(item_id: &str) -> Option<Fuel> {
    match item_id {
        GUNPOWDER_ID => Some(Fuel {
            duration: GUNPOWDER_DURATION,
            rate: GUNPOWDER_RATE,
        }),
        TNT_ID => Some(Fuel {
            duration: TNT_DURATION,
            rate: TNT_RATE,
        }),
        _ => None,
    }
}

/// The blast's centre: `ExplosiveGeneratorType.onTick` passes `pos.getX()`, `pos.getY()` and
/// `pos.getZ()` (the block's corner as doubles), not its centre.
#[must_use]
pub fn explosion_center(pos: [i32; 3]) -> [f64; 3] {
    [f64::from(pos[0]), f64::from(pos[1]), f64::from(pos[2])]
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

    /// `ExplosiveGeneratorType`'s slot predicate, enforced at burn start: the slot item is one of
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

    /// `ExplosiveGeneratorType.onTick`'s due check: every fifth game tick while the smart gate
    /// passes and the bar is burning or can start (`MycelialGeneratorTile.serverTick`).
    #[must_use]
    pub fn explosion_due(&self, fuel: Option<Fuel>, game_time: i64) -> bool {
        game_time % EXPLOSION_PERIOD_TICKS == 0
            && self.has_room()
            && (self.progress > 0 || Self::can_start(fuel))
    }

    /// `consumeFuel` for the explosive type: take the fuel item, set the bar to its row.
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

    const GUNPOWDER: Fuel = Fuel {
        duration: GUNPOWDER_DURATION,
        rate: GUNPOWDER_RATE,
    };
    const TNT: Fuel = Fuel {
        duration: TNT_DURATION,
        rate: TNT_RATE,
    };

    #[test]
    fn the_constants_are_the_artefact_own_fields() {
        assert_eq!(CAPACITY_FE, 100_000);
        assert_eq!(EXTRACTING_FE, 100_000);
        assert_eq!(GUNPOWDER_DURATION, 400);
        assert_eq!(GUNPOWDER_RATE, 160);
        assert_eq!(TNT_DURATION, 3200);
        assert_eq!(TNT_RATE, 160);
        assert_eq!(RATE_FALLBACK, 80);
        assert_eq!(RATE_INITIAL, 10);
        assert_eq!(BAR_MAX_INITIAL, 100);
        assert_eq!(INPUT_SLOTS, 1);
        assert_eq!(SLOT_SIZE, 64);
    }

    #[test]
    fn the_two_row_table_is_gunpowder_400_at_160_tnt_3200_at_160() {
        assert_eq!(fuel_for(GUNPOWDER_ID), Some(GUNPOWDER));
        assert_eq!(fuel_for(TNT_ID), Some(TNT));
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
        let machine = Machine::from_saved(900_000, Some(4_000), Some(400), Some(160));
        assert_eq!(machine.energy, CAPACITY_FE);
        assert_eq!(
            machine.progress, 4_000,
            "a saved bar is not re-clamped to its length"
        );
        assert_eq!(machine.max_progress, 400);
        assert_eq!(machine.rate, 160);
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
        assert!(Machine::can_start(Some(GUNPOWDER)));
        assert!(Machine::can_start(Some(TNT)));
    }

    #[test]
    fn an_idle_bar_with_fuel_only_resets_to_full_without_consuming() {
        // MultiProgressBarHandler: progress 0 of max 100 with fuel present sets progress = max;
        // the fuel is consumed on the *next* tick's onStart.
        let mut machine = Machine::from_saved(0, Some(0), Some(100), Some(10));
        assert_eq!(machine.tick(Some(GUNPOWDER)), Step::Idle);
        assert_eq!(machine.progress, 100);
        assert_eq!(machine.energy, 0);
        assert_eq!(machine.rate, RATE_INITIAL);
    }

    #[test]
    fn a_primed_full_bar_consumes_one_gunpowder_and_generates_at_one_sixty() {
        let mut machine = Machine::from_saved(0, Some(100), Some(100), Some(10));
        assert_eq!(
            machine.tick(Some(GUNPOWDER)),
            Step::Generating(Some(Burn {
                duration: GUNPOWDER_DURATION,
                rate: GUNPOWDER_RATE,
                consumed: true,
            }))
        );
        assert_eq!(machine.energy, GUNPOWDER_RATE);
        assert_eq!(machine.progress, GUNPOWDER_DURATION - 1);
        assert_eq!(machine.max_progress, GUNPOWDER_DURATION);
        assert_eq!(machine.rate, GUNPOWDER_RATE);
    }

    #[test]
    fn a_primed_full_bar_consumes_one_tnt_and_generates_at_one_sixty() {
        let mut machine = Machine::from_saved(0, Some(100), Some(100), Some(10));
        assert_eq!(
            machine.tick(Some(TNT)),
            Step::Generating(Some(Burn {
                duration: TNT_DURATION,
                rate: TNT_RATE,
                consumed: true,
            }))
        );
        assert_eq!(machine.energy, TNT_RATE);
        assert_eq!(machine.progress, TNT_DURATION - 1);
        assert_eq!(machine.max_progress, TNT_DURATION);
        assert_eq!(machine.rate, TNT_RATE);
    }

    #[test]
    fn the_rate_stays_for_the_rest_of_the_burn() {
        let mut machine = Machine::from_saved(0, Some(100), Some(100), Some(10));
        assert!(matches!(
            machine.tick(Some(GUNPOWDER)),
            Step::Generating(Some(Burn { consumed: true, .. }))
        ));
        assert_eq!(machine.tick(None), Step::Generating(None));
        assert_eq!(machine.energy, 2 * GUNPOWDER_RATE);
        assert_eq!(machine.progress, GUNPOWDER_DURATION - 2);
    }

    #[test]
    fn a_full_gunpowder_burn_runs_400_generating_ticks() {
        let mut machine = Machine::from_saved(0, Some(100), Some(100), Some(10));
        // The buffer caps at 100,000 FE (a gunpowder burn makes 64,000 FE), so no drain is needed;
        // assert every tick generates and the finished bar resets full with fuel remaining.
        for _ in 0..GUNPOWDER_DURATION {
            assert!(matches!(machine.tick(Some(GUNPOWDER)), Step::Generating(_)));
        }
        assert_eq!(machine.energy, GUNPOWDER_DURATION * GUNPOWDER_RATE);
        assert_eq!(
            machine.progress, GUNPOWDER_DURATION,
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
        // The slot predicate (exact gunpowder/TNT identity) is enforced at burn start: a stone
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
            Some(GUNPOWDER_DURATION),
            Some(GUNPOWDER_RATE),
        );
        assert!(!machine.has_room());
        assert_eq!(machine.tick(Some(GUNPOWDER)), Step::Idle);
        assert_eq!(machine.energy, CAPACITY_FE - 10);
        assert_eq!(machine.progress, 250, "the bar freezes where it paused");
    }

    #[test]
    fn a_full_buffer_at_burn_start_consumes_no_fuel() {
        let mut machine =
            Machine::from_saved(CAPACITY_FE, Some(100), Some(100), Some(GUNPOWDER_RATE));
        assert_eq!(machine.tick(Some(GUNPOWDER)), Step::Idle);
        assert_eq!(machine.progress, 100);
    }

    #[test]
    fn the_explosion_constants_are_the_artefacts_own_fields() {
        assert_eq!(EXPLOSION_RADIUS, 3.0);
        assert_eq!(EXPLOSION_PERIOD_TICKS, 5);
    }

    #[test]
    fn the_explosion_is_due_only_every_fifth_tick_while_burning() {
        // `onTick` is called from every fifth game tick while the smart gate
        // passes and the bar is burning or can start (MycelialGeneratorTile:144).
        let machine = Machine::from_saved(0, Some(399), Some(400), Some(160));
        let gunpowder = fuel_for(GUNPOWDER_ID);
        assert!(machine.explosion_due(gunpowder, 100));
        assert!(machine.explosion_due(gunpowder, 105));
        assert!(!machine.explosion_due(gunpowder, 101));
        assert!(!machine.explosion_due(gunpowder, 104));
        assert!(machine.explosion_due(gunpowder, 0));
    }

    #[test]
    fn the_explosion_is_not_due_when_idle_without_fuel_or_when_the_buffer_is_full() {
        let idle = Machine::from_saved(0, Some(0), Some(0), Some(RATE_FALLBACK));
        assert!(
            !idle.explosion_due(None, 100),
            "no burn and no fuel to start one"
        );
        let full = Machine::from_saved(CAPACITY_FE - 4, Some(399), Some(400), Some(160));
        assert!(!full.has_room());
        assert!(
            !full.explosion_due(fuel_for(GUNPOWDER_ID), 100),
            "the smart gate pauses the explosion too"
        );
    }

    #[test]
    fn the_explosion_is_due_on_the_can_start_reset_tick() {
        // An untouched bar (progress 0 of 100) with fuel present can start:
        // upstream's onTick runs while the bar can start, not only mid-burn.
        let machine = Machine::from_saved(0, Some(0), Some(BAR_MAX_INITIAL), Some(RATE_INITIAL));
        let gunpowder = fuel_for(GUNPOWDER_ID);
        assert!(machine.explosion_due(gunpowder, 100));
        assert!(!machine.explosion_due(gunpowder, 101));
    }

    #[test]
    fn the_explosion_centre_is_the_blocks_own_corner() {
        assert_eq!(explosion_center([540, 101, -7]), [540.0, 101.0, -7.0]);
    }

    #[test]
    fn exactly_one_rate_of_room_still_generates() {
        let mut machine = Machine::from_saved(
            CAPACITY_FE - GUNPOWDER_RATE,
            Some(1),
            Some(GUNPOWDER_DURATION),
            Some(GUNPOWDER_RATE),
        );
        assert!(machine.has_room());
        assert_eq!(machine.tick(Some(GUNPOWDER)), Step::Generating(None));
        assert_eq!(machine.energy, CAPACITY_FE);
    }
}
