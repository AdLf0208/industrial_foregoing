//! Pure rules of the **Rocket (Firework) Mycelial Generator** (`MycelialGeneratorTile` +
//! `FireworkGeneratorType` at `ce2852db`).
//!
//! Upstream the generator is Titanium's `GeneratorTile`, not a working tile: a bar counts **down**
//! from the burn's length, every tick adds `powerGeneration` FE to a 100,000 FE buffer, and the fuel
//! is taken when the bar starts (`consumeFuel` -> `FireworkGeneratorType.getTimeAndPowerGeneration`):
//! one rocket shrunk from the slot for its `calculate` pair. The slot predicate is component
//! presence — the rocket item **and** a present `minecraft:fireworks` component — and `calculate`
//! computes the pair from that component: `(int) (80 * power)` ticks at `60 * flight` FE/t, where
//! `power` multiplies the shape modifier, colour and fade counts, trail and twinkle of every
//! explosion. An empty slot fails to `Pair.of(0, 80)`. The pure state and its tick are this module's;
//! the glue in [`crate::fireworknet`] only reads the game and writes them back. `src/runtime.rs` is
//! untouched.

/// `MycelialGeneratorTile.getEnergyCapacity()`.
pub const CAPACITY_FE: i32 = 100_000;
/// `MycelialGeneratorTile.getExtractingEnergy()` — the buffer's extract limit (upstream receive is 0).
pub const EXTRACTING_FE: i32 = 100_000;
/// `calculate`'s `(int) (80 * power)`: the base every burn's ticks are scaled from.
pub const DURATION_BASE: i32 = 80;
/// `calculate`'s `60 * flight`: the FE rate is sixty a tick per flight duration.
pub const RATE_PER_FLIGHT: i32 = 60;
/// `Pair.of(0, 80)` — the rate a failed start leaves in `powerGeneration` (the empty slot in
/// `getTimeAndPowerGeneration`; `calculate`'s own non-fuel row is `Pair.of(0, 0)`, which the
/// component-presence slot predicate rejects and this port never takes).
pub const RATE_FALLBACK: i32 = 80;
/// `powerGeneration = 10` in the tile constructor, before the first burn starts.
pub const RATE_INITIAL: i32 = 10;
/// `ProgressBarComponent(30, 20, 0, 100)` — the bar's length before the first burn.
pub const BAR_MAX_INITIAL: i32 = 100;
/// `SidedInventoryComponent(name, …, 1, i)`: exactly one slot (the fuel slot).
pub const INPUT_SLOTS: usize = 1;
/// `FireworkGeneratorType.getSlotSize()`.
pub const SLOT_SIZE: i32 = 64;
/// The slot predicate's item (`Items.FIREWORK_ROCKET`).
pub const ROCKET_ID: &str = "minecraft:firework_rocket";
/// The slot predicate's component (`DataComponents.FIREWORKS`).
pub const FIREWORKS_COMPONENT: &str = "minecraft:fireworks";
/// `FireworkGeneratorType.onTick`: `MobEffects.LEVITATION`.
pub const LEVITATION_ID: &str = "minecraft:levitation";
/// `FireworkGeneratorType.onTick`: the levitation duration (`MobEffectInstance(..., 10, 2)`).
pub const AURA_DURATION: i32 = 10;
/// `FireworkGeneratorType.onTick`: the levitation amplifier (`MobEffectInstance(..., 10, 2)`).
pub const AURA_AMPLIFIER: i32 = 2;
/// `FireworkGeneratorType.onTick`'s ±3 box half-extent (blocks).
pub const AURA_RADIUS: i32 = 3;
/// `MycelialGeneratorTile`: `onTick` runs every fifth game tick.
pub const AURA_PERIOD_TICKS: i64 = 5;

/// One explosion of the fireworks component, as `calculate` reads it.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Explosion {
    /// The explosion's shape (`STAR`/`BURST`/`CREEPER`/`LARGE_BALL`/default).
    pub shape: Shape,
    /// `explosion.colors().size()` — the colour multiplier's count.
    pub colors: u32,
    /// `explosion.fadeColors().size()` — the fade multiplier's count.
    pub fade_colors: u32,
    /// `explosion.hasTrail()` — multiplies the power by 1.6.
    pub trail: bool,
    /// `explosion.hasTwinkle()` — multiplies the power by 1.4.
    pub twinkle: bool,
}

/// A firework explosion's shape; `getShapeModifier`'s five cases.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Shape {
    /// `STAR` — 1.2.
    Star,
    /// `BURST` — 1.05.
    Burst,
    /// `CREEPER` — 1.5.
    Creeper,
    /// `LARGE_BALL` — 1.1.
    LargeBall,
    /// Everything else (`SMALL_BALL` and any unknown name) — 1.01.
    Default,
}

impl Shape {
    /// `FireworkGeneratorType.getShapeModifier`.
    #[must_use]
    pub fn modifier(self) -> f64 {
        match self {
            Shape::Star => 1.2,
            Shape::Burst => 1.05,
            Shape::Creeper => 1.5,
            Shape::LargeBall => 1.1,
            Shape::Default => 1.01,
        }
    }

    /// The shape a component tag names (`small_ball`, `large_ball`, `star`,
    /// `creeper`, `burst`); anything else is the default case, as upstream's
    /// `switch` default and `get`'s `SMALL_BALL` fallback.
    #[must_use]
    pub fn from_name(name: &str) -> Self {
        match name.strip_prefix("minecraft:").unwrap_or(name) {
            "star" => Shape::Star,
            "burst" => Shape::Burst,
            "creeper" => Shape::Creeper,
            "large_ball" => Shape::LargeBall,
            _ => Shape::Default,
        }
    }
}

/// The effective `minecraft:fireworks` component of the slot stack: the flight
/// duration and the explosions `calculate` multiplies over.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FireworksData {
    /// `fireworks.flightDuration()` — the rate is sixty times this.
    pub flight: i32,
    /// `fireworks.explosions()` — empty for a plain rocket.
    pub explosions: Vec<Explosion>,
}

/// One rocket's `calculate` pair.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Fuel {
    /// Ticks this burn lasts (`Pair`'s left).
    pub duration: i32,
    /// FE added per tick for this burn (`powerGeneration`).
    pub rate: i32,
}

/// `FireworkGeneratorType.calculate` for an admitted stack (rocket item with a
/// present fireworks component): `(int) (80 * power)` ticks at `60 * flight` FE/t,
/// `power` built explosion by explosion in upstream's order.
#[must_use]
pub fn calculate(data: &FireworksData) -> Fuel {
    let mut power = 1.0f64;
    for explosion in &data.explosions {
        power *= explosion.shape.modifier();
        power *= 1.0 + f64::from(explosion.colors) / 100.0;
        power *= 1.0 + f64::from(explosion.fade_colors) / 90.0;
        if explosion.trail {
            power *= 1.6;
        }
        if explosion.twinkle {
            power *= 1.4;
        }
    }
    Fuel {
        // Java's `(int) (80 * power)` truncates toward zero; power is >= 1 here.
        duration: (f64::from(DURATION_BASE) * power) as i32,
        rate: RATE_PER_FLIGHT * data.flight,
    }
}

/// The slot predicate's fuel row: a rocket whose effective fireworks component is
/// present (`Some`) burns for its `calculate` pair; anything else — another item,
/// a rocket with the component removed — maps to no row (`None`), so the
/// `Pair.of(0, 0)` non-fuel row is unreachable here exactly as upstream's slot
/// filter keeps it unreachable.
#[must_use]
pub fn fuel_for(data: Option<&FireworksData>) -> Option<Fuel> {
    data.map(calculate)
}

/// `FireworkGeneratorType.onTick`'s ±3 box around the generator block, as a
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

    /// `FireworkGeneratorType`'s slot predicate, enforced at burn start: the slot
    /// stack is a rocket with a present fireworks component. `fuel` is the glue's
    /// answer to "the slot item's fuel row" (`None` for an empty slot, another
    /// item, or a rocket without the component).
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

    /// Whether `FireworkGeneratorType.onTick` runs this tick: every fifth
    /// game tick, while the smart gate passes and the bar is burning or can start.
    #[must_use]
    pub fn aura_due(&self, fuel: Option<Fuel>, game_time: i64) -> bool {
        game_time % AURA_PERIOD_TICKS == 0
            && self.has_room()
            && (self.progress > 0 || Self::can_start(fuel))
    }

    /// `consumeFuel` for the rocket type: take the rocket, set the bar to its row.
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

    fn data(flight: i32, explosions: Vec<Explosion>) -> FireworksData {
        FireworksData { flight, explosions }
    }

    fn explosion(shape: Shape) -> Explosion {
        Explosion {
            shape,
            colors: 0,
            fade_colors: 0,
            trail: false,
            twinkle: false,
        }
    }

    /// A plain rocket: the item prototype's `Fireworks(1, [])`.
    fn plain() -> FireworksData {
        data(1, Vec::new())
    }

    #[test]
    fn the_constants_are_the_artefact_own_fields() {
        assert_eq!(CAPACITY_FE, 100_000);
        assert_eq!(EXTRACTING_FE, 100_000);
        assert_eq!(DURATION_BASE, 80);
        assert_eq!(RATE_PER_FLIGHT, 60);
        assert_eq!(RATE_FALLBACK, 80);
        assert_eq!(RATE_INITIAL, 10);
        assert_eq!(BAR_MAX_INITIAL, 100);
        assert_eq!(INPUT_SLOTS, 1);
        assert_eq!(SLOT_SIZE, 64);
        assert_eq!(ROCKET_ID, "minecraft:firework_rocket");
        assert_eq!(FIREWORKS_COMPONENT, "minecraft:fireworks");
    }

    #[test]
    fn a_plain_rocket_burns_eighty_ticks_at_sixty() {
        // Fireworks(1, []): power stays 1, so Pair.of(80 * 1, 60 * 1).
        assert_eq!(
            fuel_for(Some(&plain())),
            Some(Fuel {
                duration: 80,
                rate: 60
            })
        );
        assert_eq!(
            calculate(&plain()),
            Fuel {
                duration: 80,
                rate: 60
            }
        );
    }

    #[test]
    fn flight_scales_the_rate_and_not_the_duration() {
        assert_eq!(
            calculate(&data(3, Vec::new())),
            Fuel {
                duration: 80,
                rate: 180
            }
        );
        assert_eq!(calculate(&data(0, Vec::new())).rate, 0);
        assert_eq!(calculate(&data(0, Vec::new())).duration, 80);
    }

    #[test]
    fn without_the_component_there_is_no_fuel_row() {
        // The predicate half: no effective component (empty slot, another item, or
        // a rocket with the component removed) admits nothing — the Pair.of(0, 0)
        // row stays unreachable, as upstream's slot filter keeps it.
        assert_eq!(fuel_for(None), None);
    }

    #[test]
    fn the_shape_modifiers_are_the_switch_cases() {
        assert_eq!(
            calculate(&data(1, vec![explosion(Shape::Star)])),
            Fuel {
                duration: 96,
                rate: 60
            }
        );
        assert_eq!(
            calculate(&data(1, vec![explosion(Shape::Burst)])),
            Fuel {
                duration: 84,
                rate: 60
            }
        );
        assert_eq!(
            calculate(&data(1, vec![explosion(Shape::Creeper)])),
            Fuel {
                duration: 120,
                rate: 60
            }
        );
        assert_eq!(
            calculate(&data(1, vec![explosion(Shape::LargeBall)])),
            Fuel {
                duration: 88,
                rate: 60
            }
        );
        assert_eq!(
            calculate(&data(1, vec![explosion(Shape::Default)])),
            Fuel {
                duration: 80,
                rate: 60
            }
        );
    }

    #[test]
    fn shape_names_parse_like_the_codec_names() {
        assert_eq!(Shape::from_name("star"), Shape::Star);
        assert_eq!(Shape::from_name("burst"), Shape::Burst);
        assert_eq!(Shape::from_name("creeper"), Shape::Creeper);
        assert_eq!(Shape::from_name("large_ball"), Shape::LargeBall);
        assert_eq!(Shape::from_name("small_ball"), Shape::Default);
        assert_eq!(Shape::from_name("minecraft:star"), Shape::Star);
        assert_eq!(Shape::from_name(""), Shape::Default);
        assert_eq!(Shape::from_name("bogus"), Shape::Default);
    }

    #[test]
    fn colours_and_fades_scale_the_power_by_their_counts() {
        // small_ball x (1 + 2/100) x (1 + 1/90) = 1.04168... ticks at flight 1.
        let mut e = explosion(Shape::Default);
        e.colors = 2;
        e.fade_colors = 1;
        assert_eq!(calculate(&data(1, vec![e])).duration, 83);
    }

    #[test]
    fn trail_and_twinkle_multiply_by_1_6_and_1_4() {
        let mut trail = explosion(Shape::Default);
        trail.trail = true;
        assert_eq!(calculate(&data(1, vec![trail])).duration, 129);
        let mut twinkle = explosion(Shape::Default);
        twinkle.twinkle = true;
        assert_eq!(calculate(&data(1, vec![twinkle])).duration, 113);
    }

    #[test]
    fn explosions_multiply_in_order_and_truncate_like_the_cast() {
        // The gate's worked row: flight 2, one creeper with 2 colours, 1 fade,
        // trail and twinkle: 1.5 * 1.02 * 1.0111 * 1.6 * 1.4 = 3.46528, whose
        // eightyfold cast truncates to 277 ticks at 120 FE/t.
        let e = Explosion {
            shape: Shape::Creeper,
            colors: 2,
            fade_colors: 1,
            trail: true,
            twinkle: true,
        };
        assert_eq!(
            calculate(&data(2, vec![e])),
            Fuel {
                duration: 277,
                rate: 120
            }
        );
        // Two default explosions: 1.01^2 * 80 = 81.608 truncates to 81.
        assert_eq!(
            calculate(&data(
                1,
                vec![explosion(Shape::Default), explosion(Shape::Default)]
            ))
            .duration,
            81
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
        let machine = Machine::from_saved(900_000, Some(80), Some(80), Some(60));
        assert_eq!(machine.energy, CAPACITY_FE);
        assert_eq!(
            machine.progress, 80,
            "a saved bar is not re-clamped to its length"
        );
        assert_eq!(machine.max_progress, 80);
        assert_eq!(machine.rate, 60);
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
        assert!(Machine::can_start(fuel_for(Some(&plain()))));
    }

    #[test]
    fn an_idle_bar_with_fuel_only_resets_to_full_without_consuming() {
        // MultiProgressBarHandler: progress 0 of max 100 with fuel present sets progress = max;
        // the fuel is consumed on the *next* tick's onStart.
        let mut machine = Machine::from_saved(0, Some(0), Some(100), Some(10));
        assert_eq!(machine.tick(fuel_for(Some(&plain()))), Step::Idle);
        assert_eq!(machine.progress, 100);
        assert_eq!(machine.energy, 0);
        assert_eq!(machine.rate, RATE_INITIAL);
    }

    #[test]
    fn a_primed_full_bar_consumes_one_plain_rocket_and_generates_at_sixty() {
        let mut machine = Machine::from_saved(0, Some(100), Some(100), Some(10));
        assert_eq!(
            machine.tick(fuel_for(Some(&plain()))),
            Step::Generating(Some(Burn {
                duration: 80,
                rate: 60,
                consumed: true,
            }))
        );
        assert_eq!(machine.energy, 60);
        assert_eq!(machine.progress, 79);
        assert_eq!(machine.max_progress, 80);
        assert_eq!(machine.rate, 60);
    }

    #[test]
    fn the_rate_stays_for_the_rest_of_the_burn() {
        let mut machine = Machine::from_saved(0, Some(100), Some(100), Some(10));
        assert!(matches!(
            machine.tick(fuel_for(Some(&plain()))),
            Step::Generating(Some(Burn { consumed: true, .. }))
        ));
        assert_eq!(machine.tick(None), Step::Generating(None));
        assert_eq!(machine.energy, 120);
        assert_eq!(machine.progress, 78);
    }

    #[test]
    fn a_full_plain_burn_runs_eighty_generating_ticks() {
        let mut machine = Machine::from_saved(0, Some(100), Some(100), Some(10));
        for _ in 0..80 {
            assert!(matches!(
                machine.tick(fuel_for(Some(&plain()))),
                Step::Generating(_)
            ));
        }
        assert_eq!(machine.energy, 80 * 60);
        assert_eq!(
            machine.progress, 80,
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
        // The slot predicate (rocket item + present component) is enforced at burn
        // start: an item with no fuel row is left untouched.
        let mut machine = Machine::from_saved(5_000, Some(100), Some(100), Some(10));
        assert_eq!(machine.tick(fuel_for(None)), Step::Idle);
        assert_eq!(machine.energy, 5_000);
        assert_eq!(machine.rate, RATE_FALLBACK);
        assert_eq!(machine.max_progress, 0);
    }

    #[test]
    fn a_full_buffer_pauses_mid_burn_without_generating() {
        let mut machine = Machine::from_saved(CAPACITY_FE - 4, Some(40), Some(80), Some(60));
        assert!(!machine.has_room());
        assert_eq!(machine.tick(fuel_for(Some(&plain()))), Step::Idle);
        assert_eq!(machine.energy, CAPACITY_FE - 4);
        assert_eq!(machine.progress, 40, "the bar freezes where it paused");
    }

    #[test]
    fn a_full_buffer_at_burn_start_consumes_no_fuel() {
        let mut machine = Machine::from_saved(CAPACITY_FE, Some(100), Some(100), Some(60));
        assert_eq!(machine.tick(fuel_for(Some(&plain()))), Step::Idle);
        assert_eq!(machine.progress, 100);
    }

    #[test]
    fn exactly_one_rate_of_room_still_generates() {
        let mut machine = Machine::from_saved(CAPACITY_FE - 60, Some(1), Some(80), Some(60));
        assert!(machine.has_room());
        assert_eq!(
            machine.tick(fuel_for(Some(&plain()))),
            Step::Generating(None)
        );
        assert_eq!(machine.energy, CAPACITY_FE);
    }

    #[test]
    fn the_aura_constants_are_the_artefacts_own_fields() {
        assert_eq!(LEVITATION_ID, "minecraft:levitation");
        assert_eq!(AURA_DURATION, 10);
        assert_eq!(AURA_AMPLIFIER, 2);
        assert_eq!(AURA_RADIUS, 3);
        assert_eq!(AURA_PERIOD_TICKS, 5);
    }

    #[test]
    fn the_aura_is_due_only_every_fifth_tick_while_burning() {
        // `onTick` is called from every fifth game tick while the smart gate
        // passes and the bar is burning or can start (MycelialGeneratorTile:144).
        let machine = Machine::from_saved(0, Some(79), Some(80), Some(60));
        let rocket = fuel_for(Some(&plain()));
        assert!(machine.aura_due(rocket, 100));
        assert!(machine.aura_due(rocket, 105));
        assert!(!machine.aura_due(rocket, 101));
        assert!(!machine.aura_due(rocket, 104));
        assert!(machine.aura_due(rocket, 0));
    }

    #[test]
    fn the_aura_is_not_due_when_idle_without_fuel_or_when_the_buffer_is_full() {
        let idle = Machine::from_saved(0, Some(0), Some(0), Some(RATE_FALLBACK));
        assert!(
            !idle.aura_due(None, 100),
            "no burn and no fuel to start one"
        );
        let full = Machine::from_saved(CAPACITY_FE - 4, Some(79), Some(80), Some(60));
        assert!(!full.has_room());
        assert!(
            !full.aura_due(fuel_for(Some(&plain())), 100),
            "the smart gate pauses the aura too"
        );
    }

    #[test]
    fn the_aura_is_due_on_the_can_start_reset_tick() {
        // An untouched bar (progress 0 of 100) with fuel present can start:
        // upstream's onTick runs while the bar can start, not only mid-burn.
        let machine = Machine::from_saved(0, Some(0), Some(BAR_MAX_INITIAL), Some(RATE_INITIAL));
        let rocket = fuel_for(Some(&plain()));
        assert!(machine.aura_due(rocket, 100));
        assert!(!machine.aura_due(rocket, 101));
    }

    #[test]
    fn the_aura_box_is_the_blocks_pm3_cube() {
        let (min, max) = aura_box([540, 101, 0]);
        assert_eq!(min, [537.0, 98.0, -3.0]);
        assert_eq!(max, [544.0, 105.0, 4.0]);
    }
}
