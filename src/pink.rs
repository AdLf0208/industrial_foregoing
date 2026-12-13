//! Pure rules of the **Pink Mycelial Generator** (`MycelialGeneratorTile` +
//! `PinkGeneratorType` at `ce2852db`).
//!
//! Upstream the generator is Titanium's `GeneratorTile`, not a working tile: a bar counts **down**
//! from the burn's length, every tick adds `powerGeneration` FE to a 100,000 FE buffer, and the fuel
//! is taken when the bar starts (`consumeFuel` -> `PinkGeneratorType.getTimeAndPowerGeneration`):
//! one fuel item shrunk from the slot for its `calculate` pair. The slot predicate is a registry-path
//! substring — `getKey(item).getPath().contains("pink")` — not an exact item and not `calculate > 0`;
//! `calculate` itself is unconditional `Pair.of(69, 135)`, so every pink-path item burns 69 ticks at
//! 135 FE/t, and an empty slot fails to `Pair.of(0, 80)`. The pure state and its tick are this
//! module's; the glue in [`crate::pinknet`] only reads the game and writes them back.
//! `src/runtime.rs` is untouched.

/// `MycelialGeneratorTile.getEnergyCapacity()`.
pub const CAPACITY_FE: i32 = 100_000;
/// `MycelialGeneratorTile.getExtractingEnergy()` — the buffer's extract limit (upstream receive is 0).
pub const EXTRACTING_FE: i32 = 100_000;
/// `calculate` for a pink-path item: `Pair.of(69, 135)` — ticks lasts.
pub const PINK_DURATION: i32 = 69;
/// `calculate` for a pink-path item: FE added per generating tick.
pub const PINK_RATE: i32 = 135;
/// `Pair.of(0, 80)` — the rate a failed start leaves in `powerGeneration` (the empty slot in
/// `getTimeAndPowerGeneration`).
pub const RATE_FALLBACK: i32 = 80;
/// `powerGeneration = 10` in the tile constructor, before the first burn starts.
pub const RATE_INITIAL: i32 = 10;
/// `ProgressBarComponent(30, 20, 0, 100)` — the bar's length before the first burn.
pub const BAR_MAX_INITIAL: i32 = 100;
/// `SidedInventoryComponent(name, …, 1, i)`: exactly one slot (the fuel slot).
pub const INPUT_SLOTS: usize = 1;
/// `PinkGeneratorType.getSlotSize()`.
pub const SLOT_SIZE: i32 = 64;
/// The e2e fuel and upstream's display item (`Items.PINK_DYE`); one of the candidates below.
pub const PINK_DYE_ID: &str = "minecraft:pink_dye";
/// The known pink-path item ids the glue resolves through the registry (the pin has no reverse
/// key->id read; see the gate log). Every entry's path contains "pink", so the pure predicate
/// admits each of them; an unlisted pink-path item from another mod is not reachable.
pub const CANDIDATE_IDS: &[&str] = &[
    PINK_DYE_ID,
    "minecraft:pink_wool",
    "minecraft:pink_carpet",
    "minecraft:pink_bed",
    "minecraft:pink_banner",
    "minecraft:pink_concrete",
    "minecraft:pink_concrete_powder",
    "minecraft:pink_concrete_slab",
    "minecraft:pink_concrete_stairs",
    "minecraft:pink_glazed_terracotta",
    "minecraft:pink_terracotta",
    "minecraft:pink_stained_glass",
    "minecraft:pink_stained_glass_pane",
    "minecraft:pink_shulker_box",
    "minecraft:pink_candle",
    "minecraft:pink_tulip",
    "minecraft:pink_petals",
    "industrialforegoing:pink_slime",
    "industrialforegoing:pink_slime_ingot",
    "industrialforegoing:pink_slime_block",
];

/// One fuel item's `calculate` pair.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Fuel {
    /// Ticks this burn lasts (`Pair`'s left).
    pub duration: i32,
    /// FE added per tick for this burn (`powerGeneration`).
    pub rate: i32,
}

/// `PinkGeneratorType.calculate` under its path predicate: any item whose registry path (the part
/// after the namespace colon) contains "pink" is `Pair.of(69, 135)`. `None` for any other id —
/// the predicate is case-sensitive, as Java's `String.contains` is, and `calculate` itself never
/// looks at the item, so there is no dead zero-duration row.
#[must_use]
pub fn fuel_for(item_id: &str) -> Option<Fuel> {
    // `BuiltInRegistries.ITEM.getKey(item).getPath().contains("pink")`: the path is the part
    // after the namespace colon (the whole string when there is no colon).
    let path = item_id.split_once(':').map_or(item_id, |(_, path)| path);
    if path.contains("pink") {
        Some(Fuel {
            duration: PINK_DURATION,
            rate: PINK_RATE,
        })
    } else {
        None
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

    /// `PinkGeneratorType`'s slot predicate, enforced at burn start: the slot item's path
    /// contains "pink". `fuel` is the glue's answer to "the slot item's fuel row" (`None` for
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

    /// `consumeFuel` for the pink type: take the fuel item, set the bar to its row.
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

    const PINK: Fuel = Fuel {
        duration: PINK_DURATION,
        rate: PINK_RATE,
    };

    #[test]
    fn the_constants_are_the_artefact_own_fields() {
        assert_eq!(CAPACITY_FE, 100_000);
        assert_eq!(EXTRACTING_FE, 100_000);
        assert_eq!(PINK_DURATION, 69);
        assert_eq!(PINK_RATE, 135);
        assert_eq!(RATE_FALLBACK, 80);
        assert_eq!(RATE_INITIAL, 10);
        assert_eq!(BAR_MAX_INITIAL, 100);
        assert_eq!(INPUT_SLOTS, 1);
        assert_eq!(SLOT_SIZE, 64);
        assert_eq!(PINK_DYE_ID, "minecraft:pink_dye");
    }

    #[test]
    fn every_pink_path_item_burns_69_at_135() {
        assert_eq!(fuel_for("minecraft:pink_dye"), Some(PINK));
        assert_eq!(fuel_for("minecraft:pink_wool"), Some(PINK));
        assert_eq!(fuel_for("minecraft:pink_petals"), Some(PINK));
        assert_eq!(fuel_for("industrialforegoing:pink_slime"), Some(PINK));
        assert_eq!(fuel_for("industrialforegoing:pink_slime_ingot"), Some(PINK));
        assert_eq!(fuel_for("someothermod:a_pink_thing"), Some(PINK));
        assert_eq!(fuel_for("pink_dye"), Some(PINK));
    }

    #[test]
    fn a_non_pink_path_is_no_fuel_and_the_match_is_case_sensitive() {
        assert_eq!(fuel_for("minecraft:stone"), None);
        assert_eq!(fuel_for("minecraft:dragon_breath"), None);
        assert_eq!(fuel_for("minecraft:PINK_dye"), None);
        assert_eq!(fuel_for("pinkns:stone"), None);
        assert_eq!(fuel_for(""), None);
    }

    #[test]
    fn every_glue_candidate_is_admitted_by_the_pure_predicate() {
        for id in CANDIDATE_IDS {
            assert_eq!(fuel_for(id), Some(PINK), "candidate {id}");
        }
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
        let machine = Machine::from_saved(900_000, Some(69), Some(69), Some(135));
        assert_eq!(machine.energy, CAPACITY_FE);
        assert_eq!(
            machine.progress, 69,
            "a saved bar is not re-clamped to its length"
        );
        assert_eq!(machine.max_progress, 69);
        assert_eq!(machine.rate, 135);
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
        assert!(Machine::can_start(Some(PINK)));
    }

    #[test]
    fn an_idle_bar_with_fuel_only_resets_to_full_without_consuming() {
        let mut machine = Machine::from_saved(0, Some(0), Some(100), Some(10));
        assert_eq!(machine.tick(Some(PINK)), Step::Idle);
        assert_eq!(machine.progress, 100);
        assert_eq!(machine.energy, 0);
        assert_eq!(machine.rate, RATE_INITIAL);
    }

    #[test]
    fn a_primed_full_bar_consumes_one_pink_item_and_generates_at_135() {
        let mut machine = Machine::from_saved(0, Some(100), Some(100), Some(10));
        assert_eq!(
            machine.tick(Some(PINK)),
            Step::Generating(Some(Burn {
                duration: PINK_DURATION,
                rate: PINK_RATE,
                consumed: true,
            }))
        );
        assert_eq!(machine.energy, PINK_RATE);
        assert_eq!(machine.progress, PINK_DURATION - 1);
        assert_eq!(machine.progress, 68);
        assert_eq!(machine.max_progress, PINK_DURATION);
        assert_eq!(machine.rate, PINK_RATE);
    }

    #[test]
    fn the_rate_stays_for_the_rest_of_the_burn() {
        let mut machine = Machine::from_saved(0, Some(100), Some(100), Some(10));
        assert!(matches!(
            machine.tick(Some(PINK)),
            Step::Generating(Some(Burn { consumed: true, .. }))
        ));
        assert_eq!(machine.tick(None), Step::Generating(None));
        assert_eq!(machine.energy, 2 * PINK_RATE);
        assert_eq!(machine.progress, PINK_DURATION - 2);
    }

    #[test]
    fn a_full_pink_burn_runs_69_generating_ticks() {
        let mut machine = Machine::from_saved(0, Some(100), Some(100), Some(10));
        for _ in 0..PINK_DURATION {
            assert!(matches!(machine.tick(Some(PINK)), Step::Generating(_)));
        }
        assert_eq!(machine.energy, PINK_DURATION * PINK_RATE);
        assert_eq!(
            machine.progress, PINK_DURATION,
            "fuel remains, so the finished bar resets to full for the next start"
        );
    }

    #[test]
    fn a_failed_start_with_no_fuel_sets_the_fallback_and_consumes_nothing() {
        let mut machine = Machine::from_saved(5_000, Some(100), Some(100), Some(10));
        assert_eq!(machine.tick(None), Step::Idle);
        assert_eq!(machine.rate, RATE_FALLBACK);
        assert_eq!(machine.max_progress, 0);
        assert_eq!(machine.progress, 0);
        assert_eq!(machine.energy, 5_000);
    }

    #[test]
    fn a_non_fuel_item_never_starts_a_burn() {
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
            Some(25),
            Some(PINK_DURATION),
            Some(PINK_RATE),
        );
        assert!(!machine.has_room());
        assert_eq!(machine.tick(Some(PINK)), Step::Idle);
        assert_eq!(machine.energy, CAPACITY_FE - 4);
        assert_eq!(machine.progress, 25, "the bar freezes where it paused");
    }

    #[test]
    fn a_full_buffer_at_burn_start_consumes_no_fuel() {
        let mut machine = Machine::from_saved(CAPACITY_FE, Some(100), Some(100), Some(PINK_RATE));
        assert_eq!(machine.tick(Some(PINK)), Step::Idle);
        assert_eq!(machine.progress, 100);
    }

    #[test]
    fn exactly_one_rate_of_room_still_generates() {
        let mut machine = Machine::from_saved(
            CAPACITY_FE - PINK_RATE,
            Some(1),
            Some(PINK_DURATION),
            Some(PINK_RATE),
        );
        assert!(machine.has_room());
        assert_eq!(machine.tick(Some(PINK)), Step::Generating(None));
        assert_eq!(machine.energy, CAPACITY_FE);
    }
}
