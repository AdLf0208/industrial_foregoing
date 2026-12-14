//! Pure rules of the **Disenchantment Mycelial Generator** (`MycelialGeneratorTile` +
//! `DisenchantmentGeneratorType` at `ce2852db`).
//!
//! Upstream the generator is Titanium's `GeneratorTile`, not a working tile: a bar counts **down**
//! from the burn's length, every tick adds `powerGeneration` FE to a 100,000 FE buffer, and the fuel
//! is taken when the bar starts (`consumeFuel` -> `DisenchantmentGeneratorType.getTimeAndPowerGeneration`):
//! this is the dual-input tier — an enchanted item in slot 0 (or an enchanted book) emptied whole
//! at burn start, leaving its disenchanted plain item (a book, for a book) in the empty output
//! slot 1, for its computed `calculate` pair. `calculate` sums the stack's enchantments:
//! `(14 - weight)` per enchantment times 80 ticks, level over max level times 160 FE/t. An empty
//! slot 0 fails to `Pair.of(0, 80)`. The pure state and its tick are this module's; the glue in
//! [`crate::disenchantnet`] only reads the game and writes them back. `src/runtime.rs` is untouched.

/// `MycelialGeneratorTile.getEnergyCapacity()`.
pub const CAPACITY_FE: i32 = 100_000;
/// `MycelialGeneratorTile.getExtractingEnergy()` — the buffer's extract limit (upstream receive is 0).
pub const EXTRACTING_FE: i32 = 100_000;
/// `calculate`'s duration multiplier: `(14 - weight)` summed, times this many ticks.
pub const DURATION_PER_RARITY: i32 = 80;
/// `calculate`'s rate multiplier: the level fraction summed, times this FE/t, cast to `int`.
pub const RATE_PER_LEVEL: f64 = 160.0;
/// `Pair.of(0, 80)` — the rate a failed start leaves in `powerGeneration` (the empty slot in
/// `getTimeAndPowerGeneration`).
pub const RATE_FALLBACK: i32 = 80;
/// `powerGeneration = 10` in the tile constructor, before the first burn starts.
pub const RATE_INITIAL: i32 = 10;
/// `ProgressBarComponent(30, 20, 0, 100)` — the bar's length before the first burn.
pub const BAR_MAX_INITIAL: i32 = 100;
/// Two `SidedInventoryComponent`s of one slot each: the fuel slot and the output slot.
pub const INPUT_SLOTS: usize = 2;
/// Slot 0, the enchanted fuel slot.
pub const FUEL_SLOT: usize = 0;
/// Slot 1, the disenchanted output slot (its upstream predicate is always false).
pub const OUTPUT_SLOT: usize = 1;
/// `DisenchantmentGeneratorType.getSlotSize()`.
pub const SLOT_SIZE: i32 = 1;
/// The item component `calculate` reads for an ordinary stack.
pub const ENCHANTMENTS_COMPONENT: &str = "minecraft:enchantments";
/// The item component `calculate` reads for an enchanted book.
pub const STORED_ENCHANTMENTS_COMPONENT: &str = "minecraft:stored_enchantments";
/// The predicate's item class (`EnchantedBookItem`) as its one vanilla id.
pub const ENCHANTED_BOOK_ID: &str = "minecraft:enchanted_book";
/// The output a burnt enchanted book leaves (`Items.BOOK`).
pub const BOOK_ID: &str = "minecraft:book";
/// The worked row's item, a Sharpness V sword in the phase-FL leg.
pub const DIAMOND_SWORD_ID: &str = "minecraft:diamond_sword";

/// One enchantment on the fuel stack: its id and the level the stack carries
/// it at. `calculate` sums `(14 - weight)` over the entries' definitions and
/// `level / maxLevel` over their rows.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct EnchantmentData {
    /// The enchantment id (`minecraft:sharpness`).
    pub id: String,
    /// `ItemEnchantments.getLevel(holder)` for that entry.
    pub level: i32,
}

/// One enchanted stack's `calculate` pair.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Fuel {
    /// Ticks this burn lasts (`Pair`'s left).
    pub duration: i32,
    /// FE added per tick for this burn (`powerGeneration`).
    pub rate: i32,
}

/// `DisenchantmentGeneratorType.calculate` for an admitted stack:
/// `Pair.of(80 * rarity, (int) (160 * level))` with rarity and level summed
/// over the entries the vanilla table knows (an unknown id contributes to
/// neither sum — the embedded-table limit).
#[must_use]
pub fn calculate(entries: &[EnchantmentData]) -> Fuel {
    let mut rarity = 0;
    let mut level = 0.0_f64;
    for entry in entries {
        if let Some((weight, max_level)) = vanilla_row(&entry.id) {
            rarity += 14 - weight;
            level += f64::from(entry.level) / f64::from(max_level);
        }
    }
    // Java's `(int) (160 * level)` truncates toward zero; the `as` cast does the same.
    Fuel {
        duration: rarity * DURATION_PER_RARITY,
        rate: (RATE_PER_LEVEL * level) as i32,
    }
}

/// The slot predicates' fuel row: an enchanted stack (entries on its
/// component) or an enchanted book (the class predicate, entries or not)
/// burns for its `calculate` pair; anything else maps to no row (`None`), so
/// the literal non-enchanted eat of `getTimeAndPowerGeneration` stays
/// unreachable exactly as upstream's slot filter keeps it.
#[must_use]
pub fn fuel_for(is_enchanted_book: bool, entries: &[EnchantmentData]) -> Option<Fuel> {
    if is_enchanted_book || !entries.is_empty() {
        Some(calculate(entries))
    } else {
        None
    }
}

/// The vanilla 26.3 enchantment definitions `calculate` reads through
/// (`(weight, max_level)` per id, from the prepared data files): an id
/// outside the table has no row.
#[must_use]
pub fn vanilla_row(enchantment_id: &str) -> Option<(i32, i32)> {
    let namespaced;
    let id = if enchantment_id.contains(':') {
        enchantment_id
    } else {
        namespaced = format!("minecraft:{enchantment_id}");
        &namespaced
    };
    VANILLA_ENCHANTMENTS
        .iter()
        .find(|(entry, _)| *entry == id)
        .map(|(_, row)| *row)
}

/// What starting one burn consumed and set (`getTimeAndPowerGeneration`'s pair).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Burn {
    /// Ticks this burn lasts (`Pair`'s left).
    pub duration: i32,
    /// FE added per tick for this burn (`powerGeneration`).
    pub rate: i32,
    /// Whether the fuel stack left slot 0 for this burn.
    pub consumed: bool,
    /// Whether slot 1 receives a plain book (the fuel was an enchanted book)
    /// rather than a fresh plain stack of the fuel item.
    pub output_book: bool,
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

    /// `DisenchantmentGeneratorType`'s and the tile's start guard, enforced
    /// at burn start: a fuel row (an enchanted slot 0) **and** an empty output
    /// slot. `fuel` is the glue's answer to "the slot item's fuel row".
    #[must_use]
    pub fn can_start(fuel: Option<Fuel>, output_empty: bool) -> bool {
        fuel.is_some() && output_empty
    }

    /// `GeneratorTile`'s smart gate: the bar runs only while the buffer has room for one more rate.
    #[must_use]
    pub fn has_room(&self) -> bool {
        CAPACITY_FE - self.energy >= self.rate
    }

    /// One server tick. `fuel` is the slot item's fuel row right now,
    /// `output_book` whether that item is an enchanted book, and
    /// `output_empty` whether slot 1 holds nothing.
    pub fn tick(&mut self, fuel: Option<Fuel>, output_book: bool, output_empty: bool) -> Step {
        // Titanium's `MultiProgressBarHandler.update` over a decreasing bar, with `GeneratorTile`'s
        // smart `canIncrease` and Titanium's `canReset` (`canStart && progress == 0`).
        if !self.has_room() {
            if self.progress == 0 && Self::can_start(fuel, output_empty) {
                self.progress = self.max_progress;
            }
            return Step::Idle;
        }
        let mut started = None;
        if self.progress == self.max_progress {
            started = Some(self.consume_fuel(fuel, output_book, output_empty));
        }
        if self.progress > 0 {
            self.progress -= 1;
            self.energy = (self.energy + self.rate).min(CAPACITY_FE);
            if self.progress == 0 && Self::can_start(fuel, output_empty) {
                // `tickBar`'s reset: a finished bar returns to full ready for the next start.
                self.progress = self.max_progress;
            }
            return Step::Generating(started);
        }
        if Self::can_start(fuel, output_empty) {
            // `tickBar`'s reset on an untouched bar: full, but nothing consumed yet.
            self.progress = self.max_progress;
        }
        Step::Idle
    }

    /// `consumeFuel` for the disenchantment type: take the fuel stack, set the bar to its row.
    fn consume_fuel(&mut self, fuel: Option<Fuel>, output_book: bool, output_empty: bool) -> Burn {
        if Self::can_start(fuel, output_empty) {
            let fuel = fuel.expect("can_start implies a fuel row");
            self.rate = fuel.rate;
            self.max_progress = fuel.duration;
            self.progress = fuel.duration;
            Burn {
                duration: fuel.duration,
                rate: fuel.rate,
                consumed: true,
                output_book,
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
                output_book: false,
            }
        }
    }
}

/// The vanilla 26.3 enchantment definitions (`weight`, `max_level` per id,
/// from the prepared `data/minecraft/enchantment/*.json` files): the only
/// two numbers `calculate` reads per entry.
const VANILLA_ENCHANTMENTS: &[(&str, (i32, i32))] = &[
    ("minecraft:aqua_affinity", (2, 1)),
    ("minecraft:bane_of_arthropods", (5, 5)),
    ("minecraft:binding_curse", (1, 1)),
    ("minecraft:blast_protection", (2, 4)),
    ("minecraft:breach", (2, 4)),
    ("minecraft:channeling", (1, 1)),
    ("minecraft:density", (5, 5)),
    ("minecraft:depth_strider", (2, 3)),
    ("minecraft:efficiency", (10, 5)),
    ("minecraft:feather_falling", (5, 4)),
    ("minecraft:fire_aspect", (2, 2)),
    ("minecraft:fire_protection", (5, 4)),
    ("minecraft:flame", (2, 1)),
    ("minecraft:fortune", (2, 3)),
    ("minecraft:frost_walker", (2, 2)),
    ("minecraft:impaling", (2, 5)),
    ("minecraft:infinity", (1, 1)),
    ("minecraft:knockback", (5, 2)),
    ("minecraft:looting", (2, 3)),
    ("minecraft:loyalty", (5, 3)),
    ("minecraft:luck_of_the_sea", (2, 3)),
    ("minecraft:lunge", (5, 3)),
    ("minecraft:lure", (2, 3)),
    ("minecraft:mending", (2, 1)),
    ("minecraft:multishot", (2, 1)),
    ("minecraft:piercing", (10, 4)),
    ("minecraft:power", (10, 5)),
    ("minecraft:projectile_protection", (5, 4)),
    ("minecraft:protection", (10, 4)),
    ("minecraft:punch", (2, 2)),
    ("minecraft:quick_charge", (5, 3)),
    ("minecraft:respiration", (2, 3)),
    ("minecraft:riptide", (2, 3)),
    ("minecraft:sharpness", (10, 5)),
    ("minecraft:silk_touch", (1, 1)),
    ("minecraft:smite", (5, 5)),
    ("minecraft:soul_speed", (1, 3)),
    ("minecraft:sweeping_edge", (2, 3)),
    ("minecraft:swift_sneak", (1, 3)),
    ("minecraft:thorns", (1, 3)),
    ("minecraft:unbreaking", (5, 3)),
    ("minecraft:vanishing_curse", (1, 1)),
    ("minecraft:wind_burst", (2, 3)),
];

#[cfg(test)]
mod tests {
    use super::*;

    fn enchantment(id: &str, level: i32) -> EnchantmentData {
        EnchantmentData {
            id: id.to_owned(),
            level,
        }
    }

    /// The worked row's entries: Sharpness V on a diamond sword.
    fn sharpness_v() -> Vec<EnchantmentData> {
        vec![enchantment("minecraft:sharpness", 5)]
    }

    #[test]
    fn the_constants_are_the_artefact_own_fields() {
        assert_eq!(CAPACITY_FE, 100_000);
        assert_eq!(EXTRACTING_FE, 100_000);
        assert_eq!(DURATION_PER_RARITY, 80);
        assert_eq!(RATE_PER_LEVEL, 160.0);
        assert_eq!(RATE_FALLBACK, 80);
        assert_eq!(RATE_INITIAL, 10);
        assert_eq!(BAR_MAX_INITIAL, 100);
        assert_eq!(INPUT_SLOTS, 2);
        assert_eq!(FUEL_SLOT, 0);
        assert_eq!(OUTPUT_SLOT, 1);
        assert_eq!(SLOT_SIZE, 1);
        assert_eq!(ENCHANTMENTS_COMPONENT, "minecraft:enchantments");
        assert_eq!(
            STORED_ENCHANTMENTS_COMPONENT,
            "minecraft:stored_enchantments"
        );
        assert_eq!(ENCHANTED_BOOK_ID, "minecraft:enchanted_book");
        assert_eq!(BOOK_ID, "minecraft:book");
        assert_eq!(DIAMOND_SWORD_ID, "minecraft:diamond_sword");
    }

    #[test]
    fn the_vanilla_table_is_the_26_3_definitions() {
        assert_eq!(vanilla_row("minecraft:sharpness"), Some((10, 5)));
        assert_eq!(vanilla_row("sharpness"), Some((10, 5)));
        assert_eq!(vanilla_row("minecraft:protection"), Some((10, 4)));
        assert_eq!(vanilla_row("minecraft:mending"), Some((2, 1)));
        assert_eq!(vanilla_row("minecraft:not_an_enchantment"), None);
        assert_eq!(VANILLA_ENCHANTMENTS.len(), 43);
    }

    #[test]
    fn a_sharpness_v_sword_burns_320_ticks_at_160() {
        // Pair.of((14 - 10) * 80, (int) (160 * (5 / 5))) = Pair.of(320, 160).
        assert_eq!(
            calculate(&sharpness_v()),
            Fuel {
                duration: 320,
                rate: 160
            }
        );
        assert_eq!(
            fuel_for(false, &sharpness_v()),
            Some(Fuel {
                duration: 320,
                rate: 160
            })
        );
    }

    #[test]
    fn every_entry_adds_its_rarity_and_its_level_fraction() {
        // Sharpness V ((14-10), 5/5) + Unbreaking III ((14-5), 3/3):
        // rarity 4 + 9 = 13 -> 1040 ticks; level 2.0 -> 320 FE/t.
        let entries = vec![
            enchantment("minecraft:sharpness", 5),
            enchantment("minecraft:unbreaking", 3),
        ];
        assert_eq!(
            calculate(&entries),
            Fuel {
                duration: 1040,
                rate: 320
            }
        );
    }

    #[test]
    fn the_rate_cast_truncates_like_javas_int_cast() {
        // Sharpness III: level 3/5 = 0.6, (int) (160 * 0.6) = 96.
        assert_eq!(
            calculate(&[enchantment("minecraft:sharpness", 3)]),
            Fuel {
                duration: 320,
                rate: 96
            }
        );
        // Mending I: rarity (14-2) = 12 -> 960 ticks at (int) (160 * 1) = 160.
        assert_eq!(
            calculate(&[enchantment("minecraft:mending", 1)]),
            Fuel {
                duration: 960,
                rate: 160
            }
        );
    }

    #[test]
    fn an_empty_component_calculates_zero_zero() {
        assert_eq!(
            calculate(&[]),
            Fuel {
                duration: 0,
                rate: 0
            }
        );
    }

    #[test]
    fn an_unknown_enchantment_contributes_nothing() {
        // The embedded-table limit: an id outside the vanilla table adds to
        // neither sum (custom/modded definitions are unreachable here).
        let entries = vec![
            enchantment("minecraft:not_an_enchantment", 5),
            enchantment("minecraft:sharpness", 5),
        ];
        assert_eq!(
            calculate(&entries),
            Fuel {
                duration: 320,
                rate: 160
            }
        );
        assert_eq!(
            calculate(&[enchantment("minecraft:not_an_enchantment", 5)]),
            Fuel {
                duration: 0,
                rate: 0
            }
        );
    }

    #[test]
    fn the_predicate_is_enchanted_or_the_book_class() {
        // `isEnchanted() || instanceof EnchantedBookItem`: entries admit any
        // item; the book class admits even with no entries (its Pair.of(0, 0)
        // row); a plain stack admits nothing.
        assert_eq!(
            fuel_for(true, &[]),
            Some(Fuel {
                duration: 0,
                rate: 0
            })
        );
        assert_eq!(
            fuel_for(true, &sharpness_v()),
            Some(Fuel {
                duration: 320,
                rate: 160
            })
        );
        assert_eq!(fuel_for(false, &[]), None);
        assert!(fuel_for(false, &sharpness_v()).is_some());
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
        let machine = Machine::from_saved(900_000, Some(320), Some(320), Some(160));
        assert_eq!(machine.energy, CAPACITY_FE);
        assert_eq!(
            machine.progress, 320,
            "a saved bar is not re-clamped to its length"
        );
        assert_eq!(machine.max_progress, 320);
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
    fn can_start_needs_a_fuel_row_and_an_empty_output() {
        let fuel = fuel_for(false, &sharpness_v());
        assert!(Machine::can_start(fuel, true));
        assert!(!Machine::can_start(fuel, false), "slot 1 must be empty");
        assert!(!Machine::can_start(None, true));
        assert!(!Machine::can_start(None, false));
    }

    #[test]
    fn an_idle_bar_with_fuel_only_resets_to_full_without_consuming() {
        // MultiProgressBarHandler: progress 0 of max 100 with fuel present sets progress = max;
        // the fuel is consumed on the *next* tick's onStart.
        let fuel = fuel_for(false, &sharpness_v());
        let mut machine = Machine::from_saved(0, Some(0), Some(100), Some(10));
        assert_eq!(machine.tick(fuel, false, true), Step::Idle);
        assert_eq!(machine.progress, 100);
        assert_eq!(machine.energy, 0);
        assert_eq!(machine.rate, RATE_INITIAL);
    }

    #[test]
    fn a_primed_full_bar_consumes_one_sword_and_generates_at_160() {
        let fuel = fuel_for(false, &sharpness_v());
        let mut machine = Machine::from_saved(0, Some(100), Some(100), Some(10));
        assert_eq!(
            machine.tick(fuel, false, true),
            Step::Generating(Some(Burn {
                duration: 320,
                rate: 160,
                consumed: true,
                output_book: false,
            }))
        );
        assert_eq!(machine.energy, 160);
        assert_eq!(machine.progress, 319);
        assert_eq!(machine.max_progress, 320);
        assert_eq!(machine.rate, 160);
    }

    #[test]
    fn a_primed_enchanted_book_leaves_a_book_in_the_output() {
        let fuel = fuel_for(true, &sharpness_v());
        let mut machine = Machine::from_saved(0, Some(100), Some(100), Some(10));
        assert_eq!(
            machine.tick(fuel, true, true),
            Step::Generating(Some(Burn {
                duration: 320,
                rate: 160,
                consumed: true,
                output_book: true,
            }))
        );
        assert_eq!(machine.energy, 160);
        assert_eq!(machine.progress, 319);
    }

    #[test]
    fn an_empty_book_burns_for_zero_ticks_at_zero_rate() {
        // calculate's own arithmetic for the class-admitted empty book:
        // Pair.of(0, 0) — the bar collapses with nothing generated, exactly
        // as upstream computes it (the potion plain-bottle row's shape).
        let fuel = fuel_for(true, &[]);
        let mut machine = Machine::from_saved(5_000, Some(100), Some(100), Some(10));
        assert_eq!(machine.tick(fuel, true, true), Step::Idle);
        assert_eq!(machine.energy, 5_000);
        assert_eq!(machine.rate, 0);
        assert_eq!(machine.max_progress, 0);
        assert_eq!(machine.progress, 0);
    }

    #[test]
    fn an_occupied_output_never_starts_a_burn() {
        // canStart's slot1-empty arm: with the output occupied the primed bar
        // fails to the fallback and neither slot moves (the enforced-
        // predicate deviation's occupied-output half).
        let fuel = fuel_for(false, &sharpness_v());
        let mut machine = Machine::from_saved(5_000, Some(100), Some(100), Some(10));
        assert_eq!(machine.tick(fuel, false, false), Step::Idle);
        assert_eq!(machine.energy, 5_000);
        assert_eq!(machine.rate, RATE_FALLBACK);
        assert_eq!(machine.max_progress, 0);
    }

    #[test]
    fn the_rate_stays_for_the_rest_of_the_burn() {
        let fuel = fuel_for(false, &sharpness_v());
        let mut machine = Machine::from_saved(0, Some(100), Some(100), Some(10));
        assert!(matches!(
            machine.tick(fuel, false, true),
            Step::Generating(Some(Burn { consumed: true, .. }))
        ));
        assert_eq!(machine.tick(None, false, false), Step::Generating(None));
        assert_eq!(machine.energy, 2 * 160);
        assert_eq!(machine.progress, 318);
    }

    #[test]
    fn a_failed_start_with_no_fuel_sets_the_fallback_and_consumes_nothing() {
        // consumeFuel's Pair.of(0, 80): maxProgress and progress go to 0, rate to 80, no FE.
        let mut machine = Machine::from_saved(5_000, Some(100), Some(100), Some(10));
        assert_eq!(machine.tick(None, false, true), Step::Idle);
        assert_eq!(machine.rate, RATE_FALLBACK);
        assert_eq!(machine.max_progress, 0);
        assert_eq!(machine.progress, 0);
        assert_eq!(machine.energy, 5_000);
    }

    #[test]
    fn a_plain_item_never_starts_a_burn() {
        // The slot predicates are enforced at burn start: a non-enchanted
        // stack is left untouched (upstream's literal guard would empty it
        // into slot 1 and dereference its absent component — the enforced-
        // predicate deviation).
        let mut machine = Machine::from_saved(5_000, Some(100), Some(100), Some(10));
        assert_eq!(machine.tick(fuel_for(false, &[]), false, true), Step::Idle);
        assert_eq!(machine.energy, 5_000);
        assert_eq!(machine.rate, RATE_FALLBACK);
        assert_eq!(machine.max_progress, 0);
    }

    #[test]
    fn a_full_buffer_pauses_mid_burn_without_generating() {
        let fuel = fuel_for(false, &sharpness_v());
        let mut machine = Machine::from_saved(CAPACITY_FE - 4, Some(160), Some(320), Some(160));
        assert!(!machine.has_room());
        assert_eq!(machine.tick(fuel, false, true), Step::Idle);
        assert_eq!(machine.energy, CAPACITY_FE - 4);
        assert_eq!(machine.progress, 160, "the bar freezes where it paused");
    }

    #[test]
    fn a_full_buffer_at_burn_start_consumes_no_fuel() {
        let fuel = fuel_for(false, &sharpness_v());
        let mut machine = Machine::from_saved(CAPACITY_FE, Some(100), Some(100), Some(160));
        assert_eq!(machine.tick(fuel, false, true), Step::Idle);
        assert_eq!(machine.progress, 100);
    }

    #[test]
    fn exactly_one_rate_of_room_still_generates() {
        let fuel = fuel_for(false, &sharpness_v());
        let mut machine = Machine::from_saved(CAPACITY_FE - 160, Some(1), Some(320), Some(160));
        assert!(machine.has_room());
        assert_eq!(machine.tick(fuel, false, true), Step::Generating(None));
        assert_eq!(machine.energy, CAPACITY_FE);
    }
}
