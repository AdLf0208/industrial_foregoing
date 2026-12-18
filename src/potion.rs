//! Pure rules of the **Potion Mycelial Generator** (`MycelialGeneratorTile` +
//! `PotionGeneratorType` at `ce2852db`).
//!
//! Upstream the generator is Titanium's `GeneratorTile`, not a working tile: a bar counts **down**
//! from the burn's length, every tick adds `powerGeneration` FE to a 100,000 FE buffer, and the fuel
//! is taken when the bar starts (`consumeFuel` -> `PotionGeneratorType.getTimeAndPowerGeneration`):
//! a potion item for its computed `calculate` pair, leaving a glass bottle behind when the stack
//! held one, or shrinking by one when it held more. The slot predicate is the item class
//! (`stack.getItem() instanceof PotionItem` — the drink, splash and lingering potion items), and
//! `calculate` computes the pair from the stack's custom effects: `80 + sum(durations)` ticks at
//! `(int) (pow(1 + sum(amplifiers), powValue) * 10)` FE/t, the exponent 2, 2.5 for a throwable
//! (splash) potion or 3 for a lingering one. A stack carrying a brewed potion id is deferred
//! (`blocked(potion_effects_readback)` — the pin has no surface resolving a brewed id to its
//! effects, so its sums are never faked), and an empty slot fails to `Pair.of(0, 80)`. The pure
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
/// The deferral marker the harness readout reports for a brewed potion: the
/// pin has no surface resolving a brewed potion id to its effects, so those
/// stacks are `blocked(potion_effects_readback)` rather than burned at faked
/// sums (see `fuel_for`).
pub const BREWED_BLOCKED: &str = "blocked(potion_effects_readback)";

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

/// `PotionGeneratorType.calculate` over the effects the stack carries
/// itself: `Pair.of(80 + durations, (int) (pow(1 + amplifiers, powValue) * 10))`
/// summed over the custom effects. A brewed potion's own effects are not
/// summed here — `fuel_for` defers those stacks (no pin surface resolves a
/// brewed id to its effects).
#[must_use]
pub fn calculate(kind: PotionKind, custom: &[EffectData]) -> Fuel {
    let duration = BASE_DURATION + custom.iter().map(|effect| effect.duration).sum::<i32>();
    let amplifier = 1 + custom.iter().map(|effect| effect.amplifier).sum::<i32>();
    // Java's `(int) (Math.pow(amplifier, powValue) * 10)` truncates toward zero.
    let rate = ((amplifier as f64).powf(kind.pow_value()) * 10.0) as i32;
    Fuel { duration, rate }
}

/// Whether these contents carry a brewed potion id: the part of
/// `getAllEffects` this port cannot resolve at the pin, so the stack is
/// deferred (`blocked(potion_effects_readback)`) instead of burned at faked
/// sums. No contents, a plain bottle and custom-effects-only contents are
/// not blocked.
#[must_use]
pub fn brewed_blocked(data: Option<&PotionData>) -> bool {
    data.is_some_and(|data| data.potion.is_some())
}

/// The slot predicate's fuel row: a potion item (`Some` kind) without a
/// brewed potion burns for its `calculate` pair over its custom effects —
/// with no contents at all (`None` data, a removed component) it reads as
/// the empty contents upstream's default bottle carries, the 80-tick
/// amplifier-1 row. A stack carrying a brewed potion id is deferred
/// (`None`, honestly reported via `brewed_blocked`): the pin has no surface
/// resolving that id to its effects, and faking the brewed sums as zero
/// would burn strong potions at plain-bottle numbers. Anything else maps
/// to no row (`None`), so the literal non-potion eat of
/// `getTimeAndPowerGeneration` stays unreachable exactly as upstream's slot
/// filter keeps it.
#[must_use]
pub fn fuel_for(kind: Option<PotionKind>, data: Option<&PotionData>) -> Option<Fuel> {
    let kind = kind?;
    if brewed_blocked(data) {
        return None;
    }
    Some(match data {
        Some(data) => calculate(kind, &data.custom_effects),
        // No contents at all reads as the empty contents: the same row the
        // default bottle's `{}` component calculates.
        None => calculate(kind, &[]),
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

#[cfg(test)]
mod tests {
    use super::*;

    /// Synthetic contents: one custom effect (600 ticks, amplifier 2) and no
    /// brewed potion — the expressible shape the phase-FK leg seeds.
    fn custom_potion() -> PotionData {
        PotionData {
            potion: None,
            custom_effects: vec![EffectData {
                duration: 600,
                amplifier: 2,
            }],
        }
    }

    /// Synthetic brewed contents: an invented brewed id plus a custom effect.
    fn brewed_potion() -> PotionData {
        PotionData {
            potion: Some("example:brew".to_owned()),
            custom_effects: vec![EffectData {
                duration: 600,
                amplifier: 2,
            }],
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
        assert_eq!(BREWED_BLOCKED, "blocked(potion_effects_readback)");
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
    fn a_custom_effect_drink_burns_680_ticks_at_90() {
        // Pair.of(80 + 600, (int) (pow(1 + 2, 2) * 10)) = Pair.of(680, 90).
        assert_eq!(
            calculate(PotionKind::Drink, &custom_potion().custom_effects),
            Fuel {
                duration: 680,
                rate: 90
            }
        );
        assert_eq!(
            fuel_for(Some(PotionKind::Drink), Some(&custom_potion())),
            Some(Fuel {
                duration: 680,
                rate: 90
            })
        );
    }

    #[test]
    fn the_same_contents_burn_hotter_as_splash_and_lingering() {
        // pow(3, 2.5) * 10 = 155.88.. truncates to 155; pow(3, 3) * 10 = 270.
        let data = custom_potion();
        assert_eq!(
            fuel_for(Some(PotionKind::Splash), Some(&data)),
            Some(Fuel {
                duration: 680,
                rate: 155
            })
        );
        assert_eq!(
            fuel_for(Some(PotionKind::Lingering), Some(&data)),
            Some(Fuel {
                duration: 680,
                rate: 270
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
            calculate(PotionKind::Drink, &[]),
            Fuel {
                duration: 80,
                rate: 10
            }
        );
    }

    #[test]
    fn a_brewed_potion_is_deferred_at_every_exponent() {
        // Any brewed id is blocked(potion_effects_readback): the pin has no
        // surface resolving it, so the stack — custom effects and all — is
        // never burned at faked (zero) brewed sums. Contents without a
        // brewed id, and absent contents, are not blocked.
        let data = brewed_potion();
        assert!(brewed_blocked(Some(&data)));
        for kind in [PotionKind::Drink, PotionKind::Splash, PotionKind::Lingering] {
            assert_eq!(fuel_for(Some(kind), Some(&data)), None);
        }
        assert!(!brewed_blocked(Some(&custom_potion())));
        assert!(!brewed_blocked(None));
    }

    #[test]
    fn a_multi_effect_potion_sums_every_effect() {
        // Two synthetic custom effects (400, amp 3) + (400, amp 2):
        // duration 80 + 800 = 880, amplifier 1 + 5 = 6, pow(6, 2) * 10 = 360.
        assert_eq!(
            calculate(
                PotionKind::Drink,
                &[
                    EffectData {
                        duration: 400,
                        amplifier: 3
                    },
                    EffectData {
                        duration: 400,
                        amplifier: 2
                    },
                ]
            ),
            Fuel {
                duration: 880,
                rate: 360
            }
        );
    }

    #[test]
    fn custom_effects_alone_are_summed_without_any_brewed_potion() {
        // No brewed id: the custom row alone — 80 + 20 ticks, amplifier
        // 1 + 0, pow(1, 2) * 10 = 10.
        assert_eq!(
            calculate(
                PotionKind::Drink,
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
        assert_eq!(fuel_for(None, Some(&custom_potion())), None);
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
        let machine = Machine::from_saved(900_000, Some(680), Some(680), Some(90));
        assert_eq!(machine.energy, CAPACITY_FE);
        assert_eq!(
            machine.progress, 680,
            "a saved bar is not re-clamped to its length"
        );
        assert_eq!(machine.max_progress, 680);
        assert_eq!(machine.rate, 90);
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
            Some(&custom_potion())
        )));
        assert!(Machine::can_start(fuel_for(Some(PotionKind::Drink), None)));
        assert!(
            !Machine::can_start(fuel_for(Some(PotionKind::Drink), Some(&brewed_potion()))),
            "a deferred brewed potion never starts a burn"
        );
    }

    #[test]
    fn an_idle_bar_with_fuel_only_resets_to_full_without_consuming() {
        // MultiProgressBarHandler: progress 0 of max 100 with fuel present sets progress = max;
        // the fuel is consumed on the *next* tick's onStart.
        let data = custom_potion();
        let fuel = fuel_for(Some(PotionKind::Drink), Some(&data));
        let mut machine = Machine::from_saved(0, Some(0), Some(100), Some(10));
        assert_eq!(machine.tick(fuel, 1), Step::Idle);
        assert_eq!(machine.progress, 100);
        assert_eq!(machine.energy, 0);
        assert_eq!(machine.rate, RATE_INITIAL);
    }

    #[test]
    fn a_primed_full_bar_consumes_one_potion_and_generates_at_90() {
        // The count-1 burn: the slot's potion leaves a glass bottle behind.
        let data = custom_potion();
        let fuel = fuel_for(Some(PotionKind::Drink), Some(&data));
        let mut machine = Machine::from_saved(0, Some(100), Some(100), Some(10));
        assert_eq!(
            machine.tick(fuel, 1),
            Step::Generating(Some(Burn {
                duration: 680,
                rate: 90,
                consumed: true,
                remainder: Remainder::GlassBottle,
            }))
        );
        assert_eq!(machine.energy, 90);
        assert_eq!(machine.progress, 679);
        assert_eq!(machine.max_progress, 680);
        assert_eq!(machine.rate, 90);
    }

    #[test]
    fn a_deeper_stack_shrinks_instead_of_leaving_a_bottle() {
        let data = custom_potion();
        let fuel = fuel_for(Some(PotionKind::Drink), Some(&data));
        let mut machine = Machine::from_saved(0, Some(100), Some(100), Some(10));
        assert_eq!(
            machine.tick(fuel, 2),
            Step::Generating(Some(Burn {
                duration: 680,
                rate: 90,
                consumed: true,
                remainder: Remainder::ShrinkOne,
            }))
        );
        assert_eq!(machine.energy, 90);
        assert_eq!(machine.progress, 679);
    }

    #[test]
    fn the_rate_stays_for_the_rest_of_the_burn() {
        let data = custom_potion();
        let fuel = fuel_for(Some(PotionKind::Drink), Some(&data));
        let mut machine = Machine::from_saved(0, Some(100), Some(100), Some(10));
        assert!(matches!(
            machine.tick(fuel, 1),
            Step::Generating(Some(Burn { consumed: true, .. }))
        ));
        assert_eq!(machine.tick(None, 0), Step::Generating(None));
        assert_eq!(machine.energy, 2 * 90);
        assert_eq!(machine.progress, 678);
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
        let data = custom_potion();
        let fuel = fuel_for(Some(PotionKind::Drink), Some(&data));
        let mut machine = Machine::from_saved(CAPACITY_FE - 4, Some(340), Some(680), Some(90));
        assert!(!machine.has_room());
        assert_eq!(machine.tick(fuel, 1), Step::Idle);
        assert_eq!(machine.energy, CAPACITY_FE - 4);
        assert_eq!(machine.progress, 340, "the bar freezes where it paused");
    }

    #[test]
    fn a_full_buffer_at_burn_start_consumes_no_fuel() {
        let data = custom_potion();
        let fuel = fuel_for(Some(PotionKind::Drink), Some(&data));
        let mut machine = Machine::from_saved(CAPACITY_FE, Some(100), Some(100), Some(90));
        assert_eq!(machine.tick(fuel, 1), Step::Idle);
        assert_eq!(machine.progress, 100);
    }

    #[test]
    fn exactly_one_rate_of_room_still_generates() {
        let data = custom_potion();
        let fuel = fuel_for(Some(PotionKind::Drink), Some(&data));
        let mut machine = Machine::from_saved(CAPACITY_FE - 90, Some(1), Some(680), Some(90));
        assert!(machine.has_room());
        assert_eq!(machine.tick(fuel, 1), Step::Generating(None));
        assert_eq!(machine.energy, CAPACITY_FE);
    }
}
