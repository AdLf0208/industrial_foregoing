//! Pure rules of the **Crimed Mycelial Generator** (`MycelialGeneratorTile` +
//! `CrimedGeneratorType` at `ce2852db`).
//!
//! Upstream the generator is Titanium's `GeneratorTile`, not a working tile: a bar counts **down**
//! from the burn's length, every tick adds `powerGeneration` FE to a 100,000 FE buffer, and the fuel
//! is taken when the bar starts (`consumeFuel` -> `CrimedGeneratorType.getTimeAndPowerGeneration`):
//! one fuel item shrunk from the slot for its `calculate` pair. The slot predicate is
//! `calculate(stack).getLeft() > 0` — ten exact nether-flora items in three rows: seven
//! (`crimson_fungus`, `crimson_roots`, `weeping_vines`, `warped_fungus`, `warped_roots`,
//! `nether_sprouts`, `twisting_vines`) at `Pair.of(10 * 20, 20)`, `shroomlight` at
//! `Pair.of(10 * 20, 40)`, and the two wart blocks at `Pair.of(20 * 20, 40)` — and an empty
//! slot fails to `Pair.of(0, 80)` (which is also `calculate`'s own unknown row). The pure
//! state and its tick are this module's; the glue in [`crate::crimednet`] only reads the game
//! and writes them back. `src/runtime.rs` is untouched.

/// `MycelialGeneratorTile.getEnergyCapacity()`.
pub const CAPACITY_FE: i32 = 100_000;
/// `MycelialGeneratorTile.getExtractingEnergy()` — the buffer's extract limit (upstream receive is 0).
pub const EXTRACTING_FE: i32 = 100_000;
/// `calculate` for the seven flora rows: `Pair.of(10 * 20, 20)` — ticks lasts.
pub const FLORA_DURATION: i32 = 200;
/// `calculate` for the seven flora rows: FE added per generating tick.
pub const FLORA_RATE: i32 = 20;
/// `calculate` for shroomlight: `Pair.of(10 * 20, 40)` — ticks lasts.
pub const SHROOMLIGHT_DURATION: i32 = 200;
/// `calculate` for shroomlight: FE added per generating tick.
pub const SHROOMLIGHT_RATE: i32 = 40;
/// `calculate` for the two wart blocks: `Pair.of(20 * 20, 40)` — ticks lasts.
pub const WART_BLOCK_DURATION: i32 = 400;
/// `calculate` for the two wart blocks: FE added per generating tick.
pub const WART_BLOCK_RATE: i32 = 40;
/// `Pair.of(0, 80)` — the rate a failed start leaves in `powerGeneration` (the empty slot in
/// `getTimeAndPowerGeneration`; `calculate`'s own unknown row is the same `Pair.of(0, 80)`,
/// which the `calculate > 0` slot predicate rejects and this port never takes).
pub const RATE_FALLBACK: i32 = 80;
/// `powerGeneration = 10` in the tile constructor, before the first burn starts.
pub const RATE_INITIAL: i32 = 10;
/// `ProgressBarComponent(30, 20, 0, 100)` — the bar's length before the first burn.
pub const BAR_MAX_INITIAL: i32 = 100;
/// `SidedInventoryComponent(name, …, 1, i)`: exactly one slot (the fuel slot).
pub const INPUT_SLOTS: usize = 1;
/// `CrimedGeneratorType.getSlotSize()`.
pub const SLOT_SIZE: i32 = 64;
/// The slot predicate's crimson fungus (`Items.CRIMSON_FUNGUS`).
pub const CRIMSON_FUNGUS_ID: &str = "minecraft:crimson_fungus";
/// The slot predicate's crimson roots (`Items.CRIMSON_ROOTS`).
pub const CRIMSON_ROOTS_ID: &str = "minecraft:crimson_roots";
/// The slot predicate's weeping vines (`Items.WEEPING_VINES`).
pub const WEEPING_VINES_ID: &str = "minecraft:weeping_vines";
/// The slot predicate's warped fungus (`Items.WARPED_FUNGUS`).
pub const WARPED_FUNGUS_ID: &str = "minecraft:warped_fungus";
/// The slot predicate's warped roots (`Items.WARPED_ROOTS`).
pub const WARPED_ROOTS_ID: &str = "minecraft:warped_roots";
/// The slot predicate's nether sprouts (`Items.NETHER_SPROUTS`).
pub const NETHER_SPROUTS_ID: &str = "minecraft:nether_sprouts";
/// The slot predicate's twisting vines (`Items.TWISTING_VINES`).
pub const TWISTING_VINES_ID: &str = "minecraft:twisting_vines";
/// The slot predicate's shroomlight (`Items.SHROOMLIGHT`).
pub const SHROOMLIGHT_ID: &str = "minecraft:shroomlight";
/// The slot predicate's nether wart block (`Items.NETHER_WART_BLOCK`).
pub const NETHER_WART_BLOCK_ID: &str = "minecraft:nether_wart_block";
/// The slot predicate's warped wart block (`Items.WARPED_WART_BLOCK`).
pub const WARPED_WART_BLOCK_ID: &str = "minecraft:warped_wart_block";

/// One fuel item's `calculate` pair.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Fuel {
    /// Ticks this burn lasts (`Pair`'s left).
    pub duration: i32,
    /// FE added per tick for this burn (`powerGeneration`).
    pub rate: i32,
}

/// `CrimedGeneratorType.calculate`: the ten-row table above (three pairs).
/// `None` for any other item id (the slot predicate `calculate > 0` admits only these ten;
/// `calculate`'s own unknown row is `Pair.of(0, 80)`, which the predicate rejects).
#[must_use]
pub fn fuel_for(item_id: &str) -> Option<Fuel> {
    match item_id {
        CRIMSON_FUNGUS_ID | CRIMSON_ROOTS_ID | WEEPING_VINES_ID | WARPED_FUNGUS_ID
        | WARPED_ROOTS_ID | NETHER_SPROUTS_ID | TWISTING_VINES_ID => Some(Fuel {
            duration: FLORA_DURATION,
            rate: FLORA_RATE,
        }),
        SHROOMLIGHT_ID => Some(Fuel {
            duration: SHROOMLIGHT_DURATION,
            rate: SHROOMLIGHT_RATE,
        }),
        NETHER_WART_BLOCK_ID | WARPED_WART_BLOCK_ID => Some(Fuel {
            duration: WART_BLOCK_DURATION,
            rate: WART_BLOCK_RATE,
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

    /// `CrimedGeneratorType`'s slot predicate, enforced at burn start: the slot item is one of
    /// the ten fuels. `fuel` is the glue's answer to "the slot item's fuel row" (`None` for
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

    /// `consumeFuel` for the crimed type: take the fuel item, set the bar to its row.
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

    const FLORA: Fuel = Fuel {
        duration: FLORA_DURATION,
        rate: FLORA_RATE,
    };
    const SHROOMLIGHT: Fuel = Fuel {
        duration: SHROOMLIGHT_DURATION,
        rate: SHROOMLIGHT_RATE,
    };
    const WART_BLOCK: Fuel = Fuel {
        duration: WART_BLOCK_DURATION,
        rate: WART_BLOCK_RATE,
    };

    #[test]
    fn the_constants_are_the_artefact_own_fields() {
        assert_eq!(CAPACITY_FE, 100_000);
        assert_eq!(EXTRACTING_FE, 100_000);
        assert_eq!(FLORA_DURATION, 200);
        assert_eq!(FLORA_DURATION, 10 * 20);
        assert_eq!(FLORA_RATE, 20);
        assert_eq!(SHROOMLIGHT_DURATION, 200);
        assert_eq!(SHROOMLIGHT_DURATION, 10 * 20);
        assert_eq!(SHROOMLIGHT_RATE, 40);
        assert_eq!(WART_BLOCK_DURATION, 400);
        assert_eq!(WART_BLOCK_DURATION, 20 * 20);
        assert_eq!(WART_BLOCK_RATE, 40);
        assert_eq!(RATE_FALLBACK, 80);
        assert_eq!(RATE_INITIAL, 10);
        assert_eq!(BAR_MAX_INITIAL, 100);
        assert_eq!(INPUT_SLOTS, 1);
        assert_eq!(SLOT_SIZE, 64);
    }

    #[test]
    fn the_ten_row_table_is_three_pairs() {
        for id in [
            CRIMSON_FUNGUS_ID,
            CRIMSON_ROOTS_ID,
            WEEPING_VINES_ID,
            WARPED_FUNGUS_ID,
            WARPED_ROOTS_ID,
            NETHER_SPROUTS_ID,
            TWISTING_VINES_ID,
        ] {
            assert_eq!(fuel_for(id), Some(FLORA), "{id} is a 200-tick 20 FE/t fuel");
        }
        assert_eq!(fuel_for(SHROOMLIGHT_ID), Some(SHROOMLIGHT));
        assert_eq!(fuel_for(NETHER_WART_BLOCK_ID), Some(WART_BLOCK));
        assert_eq!(fuel_for(WARPED_WART_BLOCK_ID), Some(WART_BLOCK));
        assert_eq!(fuel_for("minecraft:stone"), None);
        assert_eq!(fuel_for("minecraft:nether_star"), None);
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
        let machine = Machine::from_saved(900_000, Some(200), Some(200), Some(20));
        assert_eq!(machine.energy, CAPACITY_FE);
        assert_eq!(
            machine.progress, 200,
            "a saved bar is not re-clamped to its length"
        );
        assert_eq!(machine.max_progress, 200);
        assert_eq!(machine.rate, 20);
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
        assert!(Machine::can_start(Some(FLORA)));
        assert!(Machine::can_start(Some(SHROOMLIGHT)));
        assert!(Machine::can_start(Some(WART_BLOCK)));
    }

    #[test]
    fn an_idle_bar_with_fuel_only_resets_to_full_without_consuming() {
        // MultiProgressBarHandler: progress 0 of max 100 with fuel present sets progress = max;
        // the fuel is consumed on the *next* tick's onStart.
        let mut machine = Machine::from_saved(0, Some(0), Some(100), Some(10));
        assert_eq!(machine.tick(Some(FLORA)), Step::Idle);
        assert_eq!(machine.progress, 100);
        assert_eq!(machine.energy, 0);
        assert_eq!(machine.rate, RATE_INITIAL);
    }

    #[test]
    fn a_primed_full_bar_consumes_one_crimson_fungus_and_generates_at_twenty() {
        let mut machine = Machine::from_saved(0, Some(100), Some(100), Some(10));
        assert_eq!(
            machine.tick(Some(FLORA)),
            Step::Generating(Some(Burn {
                duration: FLORA_DURATION,
                rate: FLORA_RATE,
                consumed: true,
            }))
        );
        assert_eq!(machine.energy, FLORA_RATE);
        assert_eq!(machine.progress, FLORA_DURATION - 1);
        assert_eq!(machine.progress, 199);
        assert_eq!(machine.max_progress, FLORA_DURATION);
        assert_eq!(machine.max_progress, 200);
        assert_eq!(machine.rate, FLORA_RATE);
    }

    #[test]
    fn a_primed_full_bar_consumes_one_shroomlight_and_generates_at_forty() {
        let mut machine = Machine::from_saved(0, Some(100), Some(100), Some(10));
        assert_eq!(
            machine.tick(Some(SHROOMLIGHT)),
            Step::Generating(Some(Burn {
                duration: SHROOMLIGHT_DURATION,
                rate: SHROOMLIGHT_RATE,
                consumed: true,
            }))
        );
        assert_eq!(machine.energy, SHROOMLIGHT_RATE);
        assert_eq!(machine.progress, SHROOMLIGHT_DURATION - 1);
        assert_eq!(machine.progress, 199);
        assert_eq!(machine.max_progress, SHROOMLIGHT_DURATION);
        assert_eq!(machine.rate, SHROOMLIGHT_RATE);
    }

    #[test]
    fn a_primed_full_bar_consumes_one_wart_block_and_generates_at_forty_for_400() {
        let mut machine = Machine::from_saved(0, Some(100), Some(100), Some(10));
        assert_eq!(
            machine.tick(Some(WART_BLOCK)),
            Step::Generating(Some(Burn {
                duration: WART_BLOCK_DURATION,
                rate: WART_BLOCK_RATE,
                consumed: true,
            }))
        );
        assert_eq!(machine.energy, WART_BLOCK_RATE);
        assert_eq!(machine.progress, WART_BLOCK_DURATION - 1);
        assert_eq!(machine.progress, 399);
        assert_eq!(machine.max_progress, WART_BLOCK_DURATION);
        assert_eq!(machine.max_progress, 400);
        assert_eq!(machine.rate, WART_BLOCK_RATE);
    }

    #[test]
    fn the_rate_stays_for_the_rest_of_the_burn() {
        let mut machine = Machine::from_saved(0, Some(100), Some(100), Some(10));
        assert!(matches!(
            machine.tick(Some(SHROOMLIGHT)),
            Step::Generating(Some(Burn { consumed: true, .. }))
        ));
        assert_eq!(machine.tick(None), Step::Generating(None));
        assert_eq!(machine.energy, 2 * SHROOMLIGHT_RATE);
        assert_eq!(machine.progress, SHROOMLIGHT_DURATION - 2);
    }

    #[test]
    fn a_full_flora_burn_runs_200_generating_ticks() {
        let mut machine = Machine::from_saved(0, Some(100), Some(100), Some(10));
        for _ in 0..FLORA_DURATION {
            assert!(matches!(machine.tick(Some(FLORA)), Step::Generating(_)));
        }
        assert_eq!(machine.energy, FLORA_DURATION * FLORA_RATE);
        assert_eq!(
            machine.progress, FLORA_DURATION,
            "fuel remains, so the finished bar resets to full for the next start"
        );
    }

    #[test]
    fn a_full_wart_block_burn_runs_400_generating_ticks() {
        let mut machine = Machine::from_saved(0, Some(100), Some(100), Some(10));
        for _ in 0..WART_BLOCK_DURATION {
            assert!(matches!(
                machine.tick(Some(WART_BLOCK)),
                Step::Generating(_)
            ));
        }
        assert_eq!(machine.energy, WART_BLOCK_DURATION * WART_BLOCK_RATE);
        assert_eq!(machine.progress, WART_BLOCK_DURATION);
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
        // The slot predicate (calculate > 0 over the ten rows) is enforced at burn start:
        // a stone that reached the slot by another path maps to no fuel row and is left
        // untouched (upstream would shrink it for the same Pair.of(0, 80) — deviation 133).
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
            Some(WART_BLOCK_DURATION),
            Some(WART_BLOCK_RATE),
        );
        assert!(!machine.has_room());
        assert_eq!(machine.tick(Some(WART_BLOCK)), Step::Idle);
        assert_eq!(machine.energy, CAPACITY_FE - 4);
        assert_eq!(machine.progress, 250, "the bar freezes where it paused");
    }

    #[test]
    fn a_full_buffer_at_burn_start_consumes_no_fuel() {
        let mut machine = Machine::from_saved(CAPACITY_FE, Some(100), Some(100), Some(FLORA_RATE));
        assert_eq!(machine.tick(Some(FLORA)), Step::Idle);
        assert_eq!(machine.progress, 100);
    }

    #[test]
    fn exactly_one_rate_of_room_still_generates() {
        let mut machine = Machine::from_saved(
            CAPACITY_FE - FLORA_RATE,
            Some(1),
            Some(FLORA_DURATION),
            Some(FLORA_RATE),
        );
        assert!(machine.has_room());
        assert_eq!(machine.tick(Some(FLORA)), Step::Generating(None));
        assert_eq!(machine.energy, CAPACITY_FE);
    }
}
