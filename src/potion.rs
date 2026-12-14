//! Pure rules of the **Potion Mycelial Generator** (`MycelialGeneratorTile` +
//! `PotionGeneratorType` at `ce2852db`).
//!
//! Upstream the generator is Titanium's `GeneratorTile`, not a working tile: a bar counts **down**
//! from the burn's length, every tick adds `powerGeneration` FE to a 100,000 FE buffer, and the fuel
//! is taken when the bar starts (`consumeFuel` -> `PotionGeneratorType.getTimeAndPowerGeneration`):
//! a potion item for its computed `calculate` pair, leaving a glass bottle behind when the stack
//! held one, or shrinking by one when it held more. The slot predicate is the item class
//! (`stack.getItem() instanceof PotionItem` — the drink, splash and lingering potion items), and
//! `calculate` computes the pair from the stack's effects: `80 + sum(durations)` ticks at
//! `(int) (pow(1 + sum(amplifiers), powValue) * 10)` FE/t, the exponent 2, 2.5 for a throwable
//! (splash) potion or 3 for a lingering one. An empty slot fails to `Pair.of(0, 80)`. The pure
//! state and its tick are this module's; the glue in [`crate::potionnet`] only reads the game and
//! writes them back. `src/runtime.rs` is untouched.

/// `MycelialGeneratorTile.getEnergyCapacity()`.
pub const CAPACITY_FE: i32 = 100_000;
/// `MycelialGeneratorTile.getExtractingEnergy()` — the buffer's extract limit (upstream receive is 0).
pub const EXTRACTING_FE: i32 = 100_000;
/// `calculate`'s starting duration: every burn lasts 80 ticks plus its effects' durations.
pub const BASE_DURATION: i32 = 80;
/// `Pair.of(0, 80)` — the rate a failed start leaves in `powerGeneration` (the empty slot in
/// `getTimeAndPowerGeneration`).
pub const RATE_FALLBACK: i32 = 80;
/// `powerGeneration = 10` in the tile constructor, before the first burn starts.
pub const RATE_INITIAL: i32 = 10;
/// `ProgressBarComponent(30, 20, 0, 100)` — the bar's length before the first burn.
pub const BAR_MAX_INITIAL: i32 = 100;
/// `SidedInventoryComponent(name, …, 1, i)`: exactly one slot (the fuel slot).
pub const INPUT_SLOTS: usize = 1;
/// `PotionGeneratorType.getSlotSize()`.
pub const SLOT_SIZE: i32 = 1;
/// The slot predicate's item classes (`PotionItem` and its throwable subclasses).
pub const DRINK_POTION_ID: &str = "minecraft:potion";
/// The slot predicate's item classes (`ThrowablePotionItem`).
pub const SPLASH_POTION_ID: &str = "minecraft:splash_potion";
/// The slot predicate's item classes (`LingeringPotionItem`).
pub const LINGERING_POTION_ID: &str = "minecraft:lingering_potion";
/// The remainder a one-stack burn leaves (`Items.GLASS_BOTTLE`).
pub const GLASS_BOTTLE_ID: &str = "minecraft:glass_bottle";
/// The contents component `calculate` reads through (`DataComponents.POTION_CONTENTS`).
pub const POTION_CONTENTS_COMPONENT: &str = "minecraft:potion_contents";
/// The worked row's brewed potion (`minecraft:strong_strength`: strength 1800 ticks at
/// amplifier 1), also the recipe-free seed of the phase-FK leg.
pub const STRONG_STRENGTH_ID: &str = "minecraft:strong_strength";

/// Which potion item class a slot stack is: the `instanceof` ladder of
/// `PotionGeneratorType`'s predicate and `calculate`'s exponent branch.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PotionKind {
    /// A drink potion (`PotionItem` itself): exponent 2.
    Drink,
    /// A splash potion (`ThrowablePotionItem`): exponent 2.5.
    Splash,
    /// A lingering potion (`LingeringPotionItem`): exponent 3.
    Lingering,
}

impl PotionKind {
    /// `calculate`'s `powValue` for this kind.
    #[must_use]
    pub fn pow_value(self) -> f64 {
        match self {
            Self::Drink => 2.0,
            Self::Splash => 2.5,
            Self::Lingering => 3.0,
        }
    }
}

/// The slot predicate (`stack.getItem() instanceof PotionItem`) as the three
/// vanilla item ids that carry that class. Anything else — a tipped arrow, a
/// glass bottle, a stone — is no fuel row.
#[must_use]
pub fn kind_for(item_id: &str) -> Option<PotionKind> {
    match item_id {
        DRINK_POTION_ID => Some(PotionKind::Drink),
        SPLASH_POTION_ID => Some(PotionKind::Splash),
        LINGERING_POTION_ID => Some(PotionKind::Lingering),
        _ => None,
    }
}

/// One custom effect of a stack's potion contents: the two fields
/// `calculate` sums over `getAllEffects` (the effect id itself never enters
/// the pair).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct EffectData {
    /// `MobEffectInstance.getDuration()` — added to the burn's ticks.
    pub duration: i32,
    /// `MobEffectInstance.getAmplifier()` — added to the exponent's base.
    pub amplifier: i32,
}

/// The effective `minecraft:potion_contents` of a potion stack: the brewed
/// potion it carries, if any, and its custom effects. `getAllEffects` is the
/// brewed potion's effects followed by these custom ones.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PotionData {
    /// The brewed potion id (`minecraft:potion_contents.potion`), `None` for
    /// a plain water bottle or contents with only custom effects.
    pub potion: Option<String>,
    /// `potion_contents.custom_effects`, in order.
    pub custom_effects: Vec<EffectData>,
}

/// One potion item's `calculate` pair.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Fuel {
    /// Ticks this burn lasts (`Pair`'s left).
    pub duration: i32,
    /// FE added per tick for this burn (`powerGeneration`).
    pub rate: i32,
}

/// `PotionGeneratorType.calculate` for an admitted stack:
/// `Pair.of(80 + durations, (int) (pow(1 + amplifiers, powValue) * 10))`, the
/// durations and amplifiers summed over the brewed potion's effects (the
/// vanilla table's row for `potion`) and then the custom ones.
#[must_use]
pub fn calculate(kind: PotionKind, potion: Option<&str>, custom: &[EffectData]) -> Fuel {
    let (brewed_duration, brewed_amplifier) = potion.map_or((0, 0), vanilla_sums);
    let duration =
        BASE_DURATION + brewed_duration + custom.iter().map(|effect| effect.duration).sum::<i32>();
    let amplifier =
        1 + brewed_amplifier + custom.iter().map(|effect| effect.amplifier).sum::<i32>();
    // Java's `(int) (Math.pow(amplifier, powValue) * 10)` truncates toward zero.
    let rate = ((amplifier as f64).powf(kind.pow_value()) * 10.0) as i32;
    Fuel { duration, rate }
}

/// The slot predicate's fuel row: a potion item (`Some` kind) burns for its
/// `calculate` pair — with no contents at all (`None` data, a removed
/// component) it reads as the empty contents upstream's default bottle
/// carries, the 80-tick amplifier-1 row. Anything else maps to no row
/// (`None`), so the literal non-potion eat of `getTimeAndPowerGeneration`
/// stays unreachable exactly as upstream's slot filter keeps it.
#[must_use]
pub fn fuel_for(kind: Option<PotionKind>, data: Option<&PotionData>) -> Option<Fuel> {
    let kind = kind?;
    Some(match data {
        Some(data) => calculate(kind, data.potion.as_deref(), &data.custom_effects),
        // No contents at all reads as the empty contents: the same row the
        // default bottle's `{}` component calculates.
        None => calculate(kind, None, &[]),
    })
}

/// What a burn start leaves in the slot (`getTimeAndPowerGeneration`'s
/// count branch): a one-stack leaves a glass bottle, a deeper stack shrinks.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Remainder {
    /// `setStackInSlot(0, new ItemStack(Items.GLASS_BOTTLE))` at count 1.
    GlassBottle,
    /// `stack.shrink(1)` above count 1.
    ShrinkOne,
}

/// The remainder branch for a slot stack of `count` potions at burn start.
#[must_use]
pub fn remainder_for(count: u32) -> Remainder {
    if count == 1 {
        Remainder::GlassBottle
    } else {
        Remainder::ShrinkOne
    }
}

/// What starting one burn consumed and set (`getTimeAndPowerGeneration`'s pair).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Burn {
    /// Ticks this burn lasts (`Pair`'s left).
    pub duration: i32,
    /// FE added per tick for this burn (`powerGeneration`).
    pub rate: i32,
    /// Whether one potion left the slot for this burn.
    pub consumed: bool,
    /// What the consumed potion left behind (meaningful only when consumed).
    pub remainder: Remainder,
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

    /// `PotionGeneratorType`'s slot predicate, enforced at burn start: the slot
    /// stack is a potion item. `fuel` is the glue's answer to "the slot item's
    /// fuel row" (`None` for an empty slot or a non-potion stack).
    #[must_use]
    pub fn can_start(fuel: Option<Fuel>) -> bool {
        fuel.is_some()
    }

    /// `GeneratorTile`'s smart gate: the bar runs only while the buffer has room for one more rate.
    #[must_use]
    pub fn has_room(&self) -> bool {
        CAPACITY_FE - self.energy >= self.rate
    }

    /// One server tick. `fuel` is the slot item's fuel row right now, and
    /// `slot_count` the slot stack's count (the remainder branch's test).
    pub fn tick(&mut self, fuel: Option<Fuel>, slot_count: u32) -> Step {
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
            started = Some(self.consume_fuel(fuel, slot_count));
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

    /// `consumeFuel` for the potion type: take the potion, set the bar to its row.
    fn consume_fuel(&mut self, fuel: Option<Fuel>, slot_count: u32) -> Burn {
        if let Some(fuel) = fuel {
            self.rate = fuel.rate;
            self.max_progress = fuel.duration;
            self.progress = fuel.duration;
            Burn {
                duration: fuel.duration,
                rate: fuel.rate,
                consumed: true,
                remainder: remainder_for(slot_count),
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
                remainder: Remainder::ShrinkOne,
            }
        }
    }
}

/// The vanilla 26.3 brewed potions' effect sums (`Potions` in the pin's own
/// `horizon-client-core` table): each potion id to the `(duration sum,
/// amplifier sum)` of its effects — the only two numbers `calculate` reads.
/// An id outside the table (a command-crafted or modded potion the pin does
/// not know) contributes no brewed effects.
const VANILLA_POTION_SUMS: &[(&str, (i32, i32))] = &[
    ("minecraft:water", (0, 0)),
    ("minecraft:mundane", (0, 0)),
    ("minecraft:thick", (0, 0)),
    ("minecraft:awkward", (0, 0)),
    ("minecraft:night_vision", (3600, 0)),
    ("minecraft:long_night_vision", (9600, 0)),
    ("minecraft:invisibility", (3600, 0)),
    ("minecraft:long_invisibility", (9600, 0)),
    ("minecraft:leaping", (3600, 0)),
    ("minecraft:long_leaping", (9600, 0)),
    ("minecraft:strong_leaping", (1800, 1)),
    ("minecraft:fire_resistance", (3600, 0)),
    ("minecraft:long_fire_resistance", (9600, 0)),
    ("minecraft:swiftness", (3600, 0)),
    ("minecraft:long_swiftness", (9600, 0)),
    ("minecraft:strong_swiftness", (1800, 1)),
    ("minecraft:slowness", (1800, 0)),
    ("minecraft:long_slowness", (4800, 0)),
    ("minecraft:strong_slowness", (400, 3)),
    ("minecraft:turtle_master", (800, 5)),
    ("minecraft:long_turtle_master", (1600, 5)),
    ("minecraft:strong_turtle_master", (800, 8)),
    ("minecraft:water_breathing", (3600, 0)),
    ("minecraft:long_water_breathing", (9600, 0)),
    ("minecraft:healing", (1, 0)),
    ("minecraft:strong_healing", (1, 1)),
    ("minecraft:harming", (1, 0)),
    ("minecraft:strong_harming", (1, 1)),
    ("minecraft:poison", (900, 0)),
    ("minecraft:long_poison", (1800, 0)),
    ("minecraft:strong_poison", (432, 1)),
    ("minecraft:regeneration", (900, 0)),
    ("minecraft:long_regeneration", (1800, 0)),
    ("minecraft:strong_regeneration", (450, 1)),
    ("minecraft:strength", (3600, 0)),
    ("minecraft:long_strength", (9600, 0)),
    ("minecraft:strong_strength", (1800, 1)),
    ("minecraft:weakness", (1800, 0)),
    ("minecraft:long_weakness", (4800, 0)),
    ("minecraft:luck", (6000, 0)),
    ("minecraft:slow_falling", (1800, 0)),
    ("minecraft:wind_charged", (3600, 0)),
    ("minecraft:weaving", (3600, 0)),
    ("minecraft:oozing", (3600, 0)),
    ("minecraft:infested", (3600, 0)),
];

/// The brewed potion row's `(duration sum, amplifier sum)`: the table's row
/// for the id (a bare `strong_strength` reads as `minecraft:strong_strength`),
/// or `(0, 0)` for no potion / an unknown one.
#[must_use]
pub fn vanilla_sums(potion_id: &str) -> (i32, i32) {
    let namespaced;
    let id = if potion_id.contains(':') {
        potion_id
    } else {
        namespaced = format!("minecraft:{potion_id}");
        &namespaced
    };
    VANILLA_POTION_SUMS
        .iter()
        .find(|(entry, _)| *entry == id)
        .map_or((0, 0), |(_, sums)| *sums)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The worked row's contents: a strong_strength drink potion.
    fn strong_strength() -> PotionData {
        PotionData {
            potion: Some(STRONG_STRENGTH_ID.to_owned()),
            custom_effects: Vec::new(),
        }
    }

    #[test]
    fn the_constants_are_the_artefact_own_fields() {
        assert_eq!(CAPACITY_FE, 100_000);
        assert_eq!(EXTRACTING_FE, 100_000);
        assert_eq!(BASE_DURATION, 80);
        assert_eq!(RATE_FALLBACK, 80);
        assert_eq!(RATE_INITIAL, 10);
        assert_eq!(BAR_MAX_INITIAL, 100);
        assert_eq!(INPUT_SLOTS, 1);
        assert_eq!(SLOT_SIZE, 1);
        assert_eq!(DRINK_POTION_ID, "minecraft:potion");
        assert_eq!(SPLASH_POTION_ID, "minecraft:splash_potion");
        assert_eq!(LINGERING_POTION_ID, "minecraft:lingering_potion");
        assert_eq!(GLASS_BOTTLE_ID, "minecraft:glass_bottle");
        assert_eq!(POTION_CONTENTS_COMPONENT, "minecraft:potion_contents");
        assert_eq!(STRONG_STRENGTH_ID, "minecraft:strong_strength");
    }

    #[test]
    fn the_predicate_is_the_potion_item_classes() {
        // `instanceof PotionItem`: the drink, splash and lingering items, and
        // nothing else — a tipped arrow carries potion contents but is no
        // PotionItem, and a glass bottle is the remainder, not a fuel.
        assert_eq!(kind_for(DRINK_POTION_ID), Some(PotionKind::Drink));
        assert_eq!(kind_for(SPLASH_POTION_ID), Some(PotionKind::Splash));
        assert_eq!(kind_for(LINGERING_POTION_ID), Some(PotionKind::Lingering));
        assert_eq!(kind_for("minecraft:tipped_arrow"), None);
        assert_eq!(kind_for(GLASS_BOTTLE_ID), None);
        assert_eq!(kind_for("minecraft:stone"), None);
        assert_eq!(kind_for(""), None);
    }

    #[test]
    fn the_exponents_are_the_artefact_own_ladder() {
        assert_eq!(PotionKind::Drink.pow_value(), 2.0);
        assert_eq!(PotionKind::Splash.pow_value(), 2.5);
        assert_eq!(PotionKind::Lingering.pow_value(), 3.0);
    }

    #[test]
    fn a_strong_strength_drink_burns_1880_ticks_at_40() {
        // Pair.of(80 + 1800, (int) (pow(1 + 1, 2) * 10)) = Pair.of(1880, 40).
        assert_eq!(
            calculate(
                PotionKind::Drink,
                Some(STRONG_STRENGTH_ID),
                &strong_strength().custom_effects
            ),
            Fuel {
                duration: 1880,
                rate: 40
            }
        );
        assert_eq!(
            fuel_for(Some(PotionKind::Drink), Some(&strong_strength())),
            Some(Fuel {
                duration: 1880,
                rate: 40
            })
        );
    }

    #[test]
    fn the_same_contents_burn_hotter_as_splash_and_lingering() {
        // pow(2, 2.5) * 10 = 56.56.. truncates to 56; pow(2, 3) * 10 = 80.
        let data = strong_strength();
        assert_eq!(
            fuel_for(Some(PotionKind::Splash), Some(&data)),
            Some(Fuel {
                duration: 1880,
                rate: 56
            })
        );
        assert_eq!(
            fuel_for(Some(PotionKind::Lingering), Some(&data)),
            Some(Fuel {
                duration: 1880,
                rate: 80
            })
        );
    }

    #[test]
    fn a_plain_bottle_is_the_empty_contents_row_at_every_exponent() {
        // No effects: duration 80, amplifier 1, and pow(1, anything) = 1, so
        // every kind burns 80 ticks at 10 FE/t — with the contents present
        // (the default bottle) and with them absent (a removed component).
        let plain = PotionData {
            potion: None,
            custom_effects: Vec::new(),
        };
        for kind in [PotionKind::Drink, PotionKind::Splash, PotionKind::Lingering] {
            assert_eq!(
                fuel_for(Some(kind), Some(&plain)),
                Some(Fuel {
                    duration: 80,
                    rate: 10
                })
            );
            assert_eq!(
                fuel_for(Some(kind), None),
                Some(Fuel {
                    duration: 80,
                    rate: 10
                })
            );
        }
        assert_eq!(
            calculate(PotionKind::Drink, Some("minecraft:water"), &[]),
            Fuel {
                duration: 80,
                rate: 10
            }
        );
    }

    #[test]
    fn custom_effects_add_to_the_brewed_ones() {
        // Swiftness (3600, amp 0) plus a custom (600, amp 2): duration
        // 80 + 3600 + 600 = 4280, amplifier 1 + 0 + 2 = 3, pow(3, 2) * 10 = 90.
        let data = PotionData {
            potion: Some("minecraft:swiftness".to_owned()),
            custom_effects: vec![EffectData {
                duration: 600,
                amplifier: 2,
            }],
        };
        assert_eq!(
            fuel_for(Some(PotionKind::Drink), Some(&data)),
            Some(Fuel {
                duration: 4280,
                rate: 90
            })
        );
    }

    #[test]
    fn a_multi_effect_potion_sums_every_effect() {
        // Turtle master: slowness (400, amp 3) + resistance (400, amp 2):
        // duration 80 + 800 = 880, amplifier 1 + 5 = 6, pow(6, 2) * 10 = 360.
        assert_eq!(
            calculate(PotionKind::Drink, Some("minecraft:turtle_master"), &[]),
            Fuel {
                duration: 880,
                rate: 360
            }
        );
    }

    #[test]
    fn an_unknown_potion_id_contributes_no_brewed_effects() {
        // The table limit: an id outside the vanilla table reads as no brewed
        // effects (custom ones still count).
        assert_eq!(vanilla_sums("minecraft:strong_strength"), (1800, 1));
        assert_eq!(vanilla_sums("strong_strength"), (1800, 1));
        assert_eq!(vanilla_sums("minecraft:not_a_potion"), (0, 0));
        assert_eq!(
            calculate(
                PotionKind::Drink,
                Some("minecraft:not_a_potion"),
                &[EffectData {
                    duration: 20,
                    amplifier: 0
                }]
            ),
            Fuel {
                duration: 100,
                rate: 10
            }
        );
    }

    #[test]
    fn without_a_potion_item_there_is_no_fuel_row() {
        assert_eq!(fuel_for(None, Some(&strong_strength())), None);
        assert_eq!(fuel_for(None, None), None);
        assert_eq!(fuel_for(kind_for("minecraft:stone"), None), None);
    }

    #[test]
    fn the_remainder_branch_is_the_count_test() {
        // `getTimeAndPowerGeneration`: count == 1 leaves a glass bottle, a
        // deeper stack shrinks by one.
        assert_eq!(remainder_for(1), Remainder::GlassBottle);
        assert_eq!(remainder_for(2), Remainder::ShrinkOne);
        assert_eq!(remainder_for(64), Remainder::ShrinkOne);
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
        let machine = Machine::from_saved(900_000, Some(1880), Some(1880), Some(40));
        assert_eq!(machine.energy, CAPACITY_FE);
        assert_eq!(
            machine.progress, 1880,
            "a saved bar is not re-clamped to its length"
        );
        assert_eq!(machine.max_progress, 1880);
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
        assert!(Machine::can_start(fuel_for(
            Some(PotionKind::Drink),
            Some(&strong_strength())
        )));
        assert!(Machine::can_start(fuel_for(Some(PotionKind::Drink), None)));
    }

    #[test]
    fn an_idle_bar_with_fuel_only_resets_to_full_without_consuming() {
        // MultiProgressBarHandler: progress 0 of max 100 with fuel present sets progress = max;
        // the fuel is consumed on the *next* tick's onStart.
        let data = strong_strength();
        let fuel = fuel_for(Some(PotionKind::Drink), Some(&data));
        let mut machine = Machine::from_saved(0, Some(0), Some(100), Some(10));
        assert_eq!(machine.tick(fuel, 1), Step::Idle);
        assert_eq!(machine.progress, 100);
        assert_eq!(machine.energy, 0);
        assert_eq!(machine.rate, RATE_INITIAL);
    }

    #[test]
    fn a_primed_full_bar_consumes_one_potion_and_generates_at_40() {
        // The count-1 burn: the slot's potion leaves a glass bottle behind.
        let data = strong_strength();
        let fuel = fuel_for(Some(PotionKind::Drink), Some(&data));
        let mut machine = Machine::from_saved(0, Some(100), Some(100), Some(10));
        assert_eq!(
            machine.tick(fuel, 1),
            Step::Generating(Some(Burn {
                duration: 1880,
                rate: 40,
                consumed: true,
                remainder: Remainder::GlassBottle,
            }))
        );
        assert_eq!(machine.energy, 40);
        assert_eq!(machine.progress, 1879);
        assert_eq!(machine.max_progress, 1880);
        assert_eq!(machine.rate, 40);
    }

    #[test]
    fn a_deeper_stack_shrinks_instead_of_leaving_a_bottle() {
        let data = strong_strength();
        let fuel = fuel_for(Some(PotionKind::Drink), Some(&data));
        let mut machine = Machine::from_saved(0, Some(100), Some(100), Some(10));
        assert_eq!(
            machine.tick(fuel, 2),
            Step::Generating(Some(Burn {
                duration: 1880,
                rate: 40,
                consumed: true,
                remainder: Remainder::ShrinkOne,
            }))
        );
        assert_eq!(machine.energy, 40);
        assert_eq!(machine.progress, 1879);
    }

    #[test]
    fn the_rate_stays_for_the_rest_of_the_burn() {
        let data = strong_strength();
        let fuel = fuel_for(Some(PotionKind::Drink), Some(&data));
        let mut machine = Machine::from_saved(0, Some(100), Some(100), Some(10));
        assert!(matches!(
            machine.tick(fuel, 1),
            Step::Generating(Some(Burn { consumed: true, .. }))
        ));
        assert_eq!(machine.tick(None, 0), Step::Generating(None));
        assert_eq!(machine.energy, 2 * 40);
        assert_eq!(machine.progress, 1878);
    }

    #[test]
    fn a_failed_start_with_no_fuel_sets_the_fallback_and_consumes_nothing() {
        // consumeFuel's Pair.of(0, 80): maxProgress and progress go to 0, rate to 80, no FE.
        let mut machine = Machine::from_saved(5_000, Some(100), Some(100), Some(10));
        assert_eq!(machine.tick(None, 0), Step::Idle);
        assert_eq!(machine.rate, RATE_FALLBACK);
        assert_eq!(machine.max_progress, 0);
        assert_eq!(machine.progress, 0);
        assert_eq!(machine.energy, 5_000);
    }

    #[test]
    fn a_non_potion_item_never_starts_a_burn() {
        // The slot predicate (potion item class) is enforced at burn start:
        // a non-potion is left untouched (upstream's literal guard would eat
        // it for calculate's absent-contents dereference — the enforced-
        // predicate deviation).
        let mut machine = Machine::from_saved(5_000, Some(100), Some(100), Some(10));
        assert_eq!(
            machine.tick(fuel_for(kind_for("minecraft:stone"), None), 3),
            Step::Idle
        );
        assert_eq!(machine.energy, 5_000);
        assert_eq!(machine.rate, RATE_FALLBACK);
        assert_eq!(machine.max_progress, 0);
    }

    #[test]
    fn a_full_buffer_pauses_mid_burn_without_generating() {
        let data = strong_strength();
        let fuel = fuel_for(Some(PotionKind::Drink), Some(&data));
        let mut machine = Machine::from_saved(CAPACITY_FE - 4, Some(900), Some(1880), Some(40));
        assert!(!machine.has_room());
        assert_eq!(machine.tick(fuel, 1), Step::Idle);
        assert_eq!(machine.energy, CAPACITY_FE - 4);
        assert_eq!(machine.progress, 900, "the bar freezes where it paused");
    }

    #[test]
    fn a_full_buffer_at_burn_start_consumes_no_fuel() {
        let data = strong_strength();
        let fuel = fuel_for(Some(PotionKind::Drink), Some(&data));
        let mut machine = Machine::from_saved(CAPACITY_FE, Some(100), Some(100), Some(40));
        assert_eq!(machine.tick(fuel, 1), Step::Idle);
        assert_eq!(machine.progress, 100);
    }

    #[test]
    fn exactly_one_rate_of_room_still_generates() {
        let data = strong_strength();
        let fuel = fuel_for(Some(PotionKind::Drink), Some(&data));
        let mut machine = Machine::from_saved(CAPACITY_FE - 40, Some(1), Some(1880), Some(40));
        assert!(machine.has_room());
        assert_eq!(machine.tick(fuel, 1), Step::Generating(None));
        assert_eq!(machine.energy, CAPACITY_FE);
    }
}
