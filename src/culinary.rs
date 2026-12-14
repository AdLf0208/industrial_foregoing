//! Pure rules of the **Culinary Mycelial Generator** (`MycelialGeneratorTile` +
//! `CulinaryGeneratorType` at `ce2852db`).
//!
//! Upstream the generator is Titanium's `GeneratorTile`, not a working tile: a bar counts **down**
//! from the burn's length, every tick adds `powerGeneration` FE to a 100,000 FE buffer, and the fuel
//! is taken when the bar starts (`consumeFuel` -> `CulinaryGeneratorType.getTimeAndPowerGeneration`):
//! one food item shrunk from the slot for its computed `calculate` pair. The slot predicate is
//! effective food-component presence — the stack's `minecraft:food` component is present — and
//! `calculate` computes the pair from that component: `nutrition * 160` ticks at
//! `(int) (saturation * 80)` FE/t. An empty slot fails to `Pair.of(0, 80)`; `calculate`'s own
//! non-food row is `Pair.of(0, 0)`, which the predicate rejects. The pure state and its tick are
//! this module's; the glue in [`crate::culinarynet`] only reads the game and writes them back.
//! `src/runtime.rs` is untouched.

/// `MycelialGeneratorTile.getEnergyCapacity()`.
pub const CAPACITY_FE: i32 = 100_000;
/// `MycelialGeneratorTile.getExtractingEnergy()` — the buffer's extract limit (upstream receive is 0).
pub const EXTRACTING_FE: i32 = 100_000;
/// `calculate`'s `food.nutrition() * 160`: the ticks per nutrition point.
pub const DURATION_PER_NUTRITION: i32 = 160;
/// `calculate`'s `(int) (food.saturation() * 80)`: the FE rate per saturation point.
pub const RATE_PER_SATURATION: f32 = 80.0;
/// `Pair.of(0, 80)` — the rate a failed start leaves in `powerGeneration` (the empty slot in
/// `getTimeAndPowerGeneration`; `calculate`'s own non-food row is `Pair.of(0, 0)`, which the
/// food-presence slot predicate rejects and this port never takes).
pub const RATE_FALLBACK: i32 = 80;
/// `powerGeneration = 10` in the tile constructor, before the first burn starts.
pub const RATE_INITIAL: i32 = 10;
/// `ProgressBarComponent(30, 20, 0, 100)` — the bar's length before the first burn.
pub const BAR_MAX_INITIAL: i32 = 100;
/// `SidedInventoryComponent(name, …, 1, i)`: exactly one slot (the fuel slot).
pub const INPUT_SLOTS: usize = 1;
/// `CulinaryGeneratorType.getSlotSize()`.
pub const SLOT_SIZE: i32 = 64;
/// The slot predicate's component (`DataComponents.FOOD`).
pub const FOOD_COMPONENT: &str = "minecraft:food";
/// The worked row's item, also the recipe's centre and the type's display (`Items.COOKED_BEEF`).
pub const COOKED_BEEF_ID: &str = "minecraft:cooked_beef";

/// The effective `minecraft:food` component of the slot stack: the two fields
/// `calculate` multiplies. (`FoodProperties` also carries `canAlwaysEat` and the
/// possible effects, which `calculate` never reads.)
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct FoodData {
    /// `food.nutrition()` — the duration is 160 times this.
    pub nutrition: i32,
    /// `food.saturation()` — the rate is 80 times this, cast to `int`.
    pub saturation: f32,
}

/// One food item's `calculate` pair.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Fuel {
    /// Ticks this burn lasts (`Pair`'s left).
    pub duration: i32,
    /// FE added per tick for this burn (`powerGeneration`).
    pub rate: i32,
}

/// `CulinaryGeneratorType.calculate` for an admitted stack (a present food
/// component): `Pair.of(nutrition * 160, (int) (saturation * 80))`.
#[must_use]
pub fn calculate(food: &FoodData) -> Fuel {
    Fuel {
        duration: food.nutrition * DURATION_PER_NUTRITION,
        // Java's `(int) (saturation * 80)` truncates toward zero; the `as` cast does the same.
        rate: (food.saturation * RATE_PER_SATURATION) as i32,
    }
}

/// The slot predicate's fuel row: a stack whose effective food component is
/// present (`Some`) burns for its `calculate` pair; anything else — another item,
/// a food with the component removed — maps to no row (`None`), so the
/// `Pair.of(0, 0)` non-food row is unreachable here exactly as upstream's slot
/// filter keeps it unreachable.
#[must_use]
pub fn fuel_for(food: Option<&FoodData>) -> Option<Fuel> {
    food.map(calculate)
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

    /// `CulinaryGeneratorType`'s slot predicate, enforced at burn start: the slot
    /// stack carries a present food component. `fuel` is the glue's answer to "the
    /// slot item's fuel row" (`None` for an empty slot or a stack with no food
    /// component).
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

    /// `consumeFuel` for the culinary type: take the food item, set the bar to its row.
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

    /// The worked row: cooked beef's `FoodProperties(8, 12.8)`.
    const COOKED_BEEF: FoodData = FoodData {
        nutrition: 8,
        saturation: 12.8,
    };
    /// Bread's `FoodProperties(5, 6.0)`.
    const BREAD: FoodData = FoodData {
        nutrition: 5,
        saturation: 6.0,
    };

    #[test]
    fn the_constants_are_the_artefact_own_fields() {
        assert_eq!(CAPACITY_FE, 100_000);
        assert_eq!(EXTRACTING_FE, 100_000);
        assert_eq!(DURATION_PER_NUTRITION, 160);
        assert_eq!(RATE_PER_SATURATION, 80.0);
        assert_eq!(RATE_FALLBACK, 80);
        assert_eq!(RATE_INITIAL, 10);
        assert_eq!(BAR_MAX_INITIAL, 100);
        assert_eq!(INPUT_SLOTS, 1);
        assert_eq!(SLOT_SIZE, 64);
        assert_eq!(FOOD_COMPONENT, "minecraft:food");
        assert_eq!(COOKED_BEEF_ID, "minecraft:cooked_beef");
    }

    #[test]
    fn a_cooked_beef_burns_1280_ticks_at_1024() {
        // Pair.of(8 * 160, (int) (12.8 * 80)) = Pair.of(1280, 1024).
        assert_eq!(
            calculate(&COOKED_BEEF),
            Fuel {
                duration: 1280,
                rate: 1024
            }
        );
        assert_eq!(
            fuel_for(Some(&COOKED_BEEF)),
            Some(Fuel {
                duration: 1280,
                rate: 1024
            })
        );
    }

    #[test]
    fn a_bread_burns_800_ticks_at_480() {
        assert_eq!(
            calculate(&BREAD),
            Fuel {
                duration: 800,
                rate: 480
            }
        );
    }

    #[test]
    fn the_saturation_cast_truncates_like_javas_int_cast() {
        // An apple: (int) (2.4 * 80) = 192.
        assert_eq!(
            calculate(&FoodData {
                nutrition: 4,
                saturation: 2.4
            }),
            Fuel {
                duration: 640,
                rate: 192
            }
        );
        // (int) (0.999 * 80) = (int) 79.92 = 79, not 80.
        assert_eq!(
            calculate(&FoodData {
                nutrition: 1,
                saturation: 0.999
            })
            .rate,
            79
        );
        assert_eq!(
            calculate(&FoodData {
                nutrition: 1,
                saturation: 0.1
            })
            .rate,
            8
        );
    }

    #[test]
    fn without_the_component_there_is_no_fuel_row() {
        // The predicate half: no effective component (empty slot, another item, or
        // a food with the component removed) admits nothing — the Pair.of(0, 0)
        // row stays unreachable, as upstream's slot filter keeps it.
        assert_eq!(fuel_for(None), None);
    }

    #[test]
    fn a_present_component_admits_even_at_zero_nutrition() {
        // calculate's own arithmetic: Pair.of(0 * 160, (int) (0.5 * 80)) — the
        // predicate tests presence, not the row's left>0, so the item is taken
        // for a zero-tick burn, exactly as upstream computes it.
        assert_eq!(
            fuel_for(Some(&FoodData {
                nutrition: 0,
                saturation: 0.5
            })),
            Some(Fuel {
                duration: 0,
                rate: 40
            })
        );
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
        let machine = Machine::from_saved(900_000, Some(1280), Some(1280), Some(1024));
        assert_eq!(machine.energy, CAPACITY_FE);
        assert_eq!(
            machine.progress, 1280,
            "a saved bar is not re-clamped to its length"
        );
        assert_eq!(machine.max_progress, 1280);
        assert_eq!(machine.rate, 1024);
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
        assert!(Machine::can_start(fuel_for(Some(&COOKED_BEEF))));
        assert!(Machine::can_start(fuel_for(Some(&BREAD))));
    }

    #[test]
    fn an_idle_bar_with_fuel_only_resets_to_full_without_consuming() {
        // MultiProgressBarHandler: progress 0 of max 100 with fuel present sets progress = max;
        // the fuel is consumed on the *next* tick's onStart.
        let mut machine = Machine::from_saved(0, Some(0), Some(100), Some(10));
        assert_eq!(machine.tick(fuel_for(Some(&COOKED_BEEF))), Step::Idle);
        assert_eq!(machine.progress, 100);
        assert_eq!(machine.energy, 0);
        assert_eq!(machine.rate, RATE_INITIAL);
    }

    #[test]
    fn a_primed_full_bar_consumes_one_cooked_beef_and_generates_at_1024() {
        let mut machine = Machine::from_saved(0, Some(100), Some(100), Some(10));
        assert_eq!(
            machine.tick(fuel_for(Some(&COOKED_BEEF))),
            Step::Generating(Some(Burn {
                duration: 1280,
                rate: 1024,
                consumed: true,
            }))
        );
        assert_eq!(machine.energy, 1024);
        assert_eq!(machine.progress, 1279);
        assert_eq!(machine.max_progress, 1280);
        assert_eq!(machine.rate, 1024);
    }

    #[test]
    fn the_rate_stays_for_the_rest_of_the_burn() {
        let mut machine = Machine::from_saved(0, Some(100), Some(100), Some(10));
        assert!(matches!(
            machine.tick(fuel_for(Some(&BREAD))),
            Step::Generating(Some(Burn { consumed: true, .. }))
        ));
        assert_eq!(machine.tick(None), Step::Generating(None));
        assert_eq!(machine.energy, 2 * 480);
        assert_eq!(machine.progress, 798);
    }

    #[test]
    fn a_full_small_burn_runs_its_generating_ticks() {
        // nutrition 1, saturation 0.1: Pair.of(160, 8) — a burn whose whole
        // output fits the buffer, unlike the cooked beef's 1280 * 1024.
        let snack = FoodData {
            nutrition: 1,
            saturation: 0.1,
        };
        let mut machine = Machine::from_saved(0, Some(100), Some(100), Some(10));
        for _ in 0..160 {
            assert!(matches!(
                machine.tick(fuel_for(Some(&snack))),
                Step::Generating(_)
            ));
        }
        assert_eq!(machine.energy, 160 * 8);
        assert_eq!(
            machine.progress, 160,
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
        // The slot predicate (present food component) is enforced at burn start:
        // an item with no fuel row is left untouched (upstream would shrink it
        // for Pair.of(0, 0) — the enforced-predicate deviation).
        let mut machine = Machine::from_saved(5_000, Some(100), Some(100), Some(10));
        assert_eq!(machine.tick(fuel_for(None)), Step::Idle);
        assert_eq!(machine.energy, 5_000);
        assert_eq!(machine.rate, RATE_FALLBACK);
        assert_eq!(machine.max_progress, 0);
    }

    #[test]
    fn a_full_buffer_pauses_mid_burn_without_generating() {
        let mut machine = Machine::from_saved(CAPACITY_FE - 4, Some(640), Some(1280), Some(1024));
        assert!(!machine.has_room());
        assert_eq!(machine.tick(fuel_for(Some(&COOKED_BEEF))), Step::Idle);
        assert_eq!(machine.energy, CAPACITY_FE - 4);
        assert_eq!(machine.progress, 640, "the bar freezes where it paused");
    }

    #[test]
    fn a_full_buffer_at_burn_start_consumes_no_fuel() {
        let mut machine = Machine::from_saved(CAPACITY_FE, Some(100), Some(100), Some(1024));
        assert_eq!(machine.tick(fuel_for(Some(&COOKED_BEEF))), Step::Idle);
        assert_eq!(machine.progress, 100);
    }

    #[test]
    fn exactly_one_rate_of_room_still_generates() {
        let mut machine = Machine::from_saved(CAPACITY_FE - 1024, Some(1), Some(1280), Some(1024));
        assert!(machine.has_room());
        assert_eq!(
            machine.tick(fuel_for(Some(&COOKED_BEEF))),
            Step::Generating(None)
        );
        assert_eq!(machine.energy, CAPACITY_FE);
    }
}
