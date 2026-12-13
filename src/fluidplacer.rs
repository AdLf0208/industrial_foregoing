//! The Fluid Placer's rules, pure and unit-tested (`FluidPlacerTile`, `FluidPlacerConfig` and
//! `FluidPlacerBlock` at `Buuz135/Industrial-Foregoing` `ce2852db`, read for behaviour;
//! `src/runtime.rs` stays untouched).
//!
//! Upstream's tile is an `IndustrialAreaWorkingTile(RangeType.BEHIND)`: a bar counting **down**
//! from `FluidPlacerConfig.maxProgress` **100**, a 10,000 FE buffer, and one externally fill-only
//! 16,000 mB tank. At range 0 `BEHIND` is the single cell opposite the six-way `facing`. On a
//! finished bar, with at least `powerPerOperation` **1,000** FE, a loaded and breakable cell whose
//! fluid is not a source, and at least one `BUCKET_VOLUME` **1,000** mB in the tank, it waterlogs an
//! un-waterlogged waterloggable target or sets the fluid's default block in an empty/flowing cell,
//! force-drains 1,000 mB and answers `WorkAction(1, 1000)`. Every branch returns a work amount of
//! **1**, so the cooldown is always the bar length: 100 ticks (80 with an efficiency 0.8 augment).
//! An empty tank, a blocked cell or an uncharged buffer spends no FE at all.
//!
//! Two of the config's comments are stale: `powerPerOperation` says "400FE" (the field is 1000)
//! and `maxInputTankSize` says "8000mB" (the field is 16000). The fields are the behaviour.

use crate::runtime::Augments;

/// `FluidPlacerConfig.maxProgress` (the field; its comment agrees at 100).
pub const MAX_PROGRESS: i32 = 100;
/// `FluidPlacerConfig.powerPerOperation` (the field, not the stale "400FE" comment).
pub const POWER_PER_OPERATION: i32 = 1_000;
/// `FluidPlacerConfig.maxStoredPower`.
pub const CAPACITY_FE: i32 = 10_000;
/// `FluidPlacerConfig.maxInputTankSize` (the field, not the stale "8000mB" comment).
pub const TANK_CAPACITY_MB: i32 = 16_000;
/// `FluidType.BUCKET_VOLUME`: one operation drains exactly one bucket.
pub const BUCKET_MB: i32 = 1_000;
/// `floor(100 × 1)`: every `WorkAction` this tile returns has a work amount of 1.
pub const COOLDOWN: i32 = MAX_PROGRESS;

/// What the game found at the pointed cell on this attempt.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Attempt {
    /// `hasEnergy(powerPerOperation)` failed: the full bar rests, no FE spent.
    NoEnergy,
    /// The tank holds less than one bucket (or not water): nothing written, no FE spent.
    NoFluid,
    /// The fluid's block was placed (or the cell was waterlogged) and a bucket was drained.
    Placed,
    /// The target is unloaded, protected, or already holds a source fluid: nothing spent.
    Blocked,
}

/// What one attempt did to the buffer, the tank and the bar.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Step {
    /// The bar was still falling; no attempt ran.
    Working,
    /// `WorkAction(1, 0)`: the full bar rests and nothing is spent.
    Idle { cooldown: i32 },
    /// `WorkAction(1, 1000)`: one bucket written, its FE and mB spent.
    Placed { fe: i32, mb: i32, cooldown: i32 },
}

/// The saved numbers: the FE buffer, the input tank and the falling bar.
#[derive(Debug, Clone, PartialEq)]
pub struct FluidPlacer {
    /// FE in the buffer.
    pub energy: i32,
    /// Water in the input tank, in mB.
    pub water_mb: i32,
    /// The bar, `0..=bar length`; a fresh machine starts full and counts down.
    pub progress: i32,
}

impl Default for FluidPlacer {
    fn default() -> Self {
        Self {
            energy: 0,
            water_mb: 0,
            progress: MAX_PROGRESS,
        }
    }
}

impl FluidPlacer {
    /// A machine from its save: the buffer and tank clamp, and a bar the save never wrote starts
    /// full (`ProgressBarComponent(100, 100)`).
    #[must_use]
    pub fn from_saved(energy: i32, water_mb: i32, progress: Option<i32>) -> Self {
        Self {
            energy: energy.clamp(0, CAPACITY_FE),
            water_mb: water_mb.clamp(0, TANK_CAPACITY_MB),
            progress: progress.unwrap_or(MAX_PROGRESS).clamp(0, MAX_PROGRESS),
        }
    }

    /// The bar's length with the seated augments: `floor(100 × efficiency)`, never below 1.
    #[must_use]
    pub fn bar_length(augments: Augments) -> i32 {
        (f64::from(MAX_PROGRESS) * f64::from(augments.efficiency))
            .floor()
            .max(1.0) as i32
    }

    /// One server tick: fall the bar by the speed-augmented step and, at zero, run the attempt.
    /// Every branch answers `workAmount = 1`, so the cooldown is the (augmented) bar length.
    pub fn tick(&mut self, augments: Augments, attempt: Attempt) -> Step {
        let bar = Self::bar_length(augments);
        self.progress = (self.progress - augments.speed.max(1)).max(0);
        if self.progress > 0 {
            return Step::Working;
        }
        match attempt {
            // `WorkAction(1, 0)`: the full bar rests and neither buffer nor tank is touched.
            Attempt::NoEnergy | Attempt::NoFluid | Attempt::Blocked => {
                self.progress = bar;
                Step::Idle { cooldown: bar }
            }
            // `WorkAction(1, powerPerOperation)`: one bucket was written; `drainForced` took
            // exactly BUCKET_VOLUME mB even if the tank held more.
            Attempt::Placed => {
                self.energy -= POWER_PER_OPERATION;
                self.water_mb -= BUCKET_MB;
                self.progress = bar;
                Step::Placed {
                    fe: POWER_PER_OPERATION,
                    mb: BUCKET_MB,
                    cooldown: bar,
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::runtime::{Augment, AugmentType};

    fn speed(value: f32) -> Augments {
        Augments::from_slots([
            Some(Augment {
                kind: AugmentType::Speed,
                value,
            }),
            None,
        ])
    }

    fn efficiency(value: f32) -> Augments {
        Augments::from_slots([
            Some(Augment {
                kind: AugmentType::Efficiency,
                value,
            }),
            None,
        ])
    }

    /// A machine one tick from its attempt, holding two buckets and a full buffer.
    fn ready() -> FluidPlacer {
        FluidPlacer {
            energy: 10_000,
            water_mb: 2_000,
            progress: 1,
        }
    }

    #[test]
    fn the_constants_are_the_artefact_own_fields() {
        assert_eq!(MAX_PROGRESS, 100);
        assert_eq!(POWER_PER_OPERATION, 1_000);
        assert_eq!(CAPACITY_FE, 10_000);
        assert_eq!(TANK_CAPACITY_MB, 16_000);
        assert_eq!(BUCKET_MB, 1_000);
        assert_eq!(COOLDOWN, 100);
    }

    #[test]
    fn a_fresh_machine_has_a_full_bar_and_no_power_or_fluid() {
        let placer = FluidPlacer::default();
        assert_eq!(placer.progress, 100);
        assert_eq!(placer.energy, 0);
        assert_eq!(placer.water_mb, 0);
    }

    #[test]
    fn saved_values_clamp_to_the_buffer_tank_and_bar() {
        let placer = FluidPlacer::from_saved(90_000, 99_999, Some(4_000));
        assert_eq!(placer.energy, 10_000);
        assert_eq!(placer.water_mb, 16_000);
        assert_eq!(placer.progress, 100);
        let placer = FluidPlacer::from_saved(-5, -5, None);
        assert_eq!(placer.energy, 0);
        assert_eq!(placer.water_mb, 0);
        assert_eq!(placer.progress, 100);
    }

    #[test]
    fn the_bar_length_follows_efficiency() {
        assert_eq!(FluidPlacer::bar_length(Augments::NONE), 100);
        assert_eq!(FluidPlacer::bar_length(efficiency(0.8)), 80);
        assert_eq!(FluidPlacer::bar_length(efficiency(0.0)), 1);
    }

    #[test]
    fn a_bar_that_has_not_fallen_only_falls() {
        let mut placer = FluidPlacer::from_saved(10_000, 2_000, Some(100));
        assert_eq!(placer.tick(Augments::NONE, Attempt::Placed), Step::Working);
        assert_eq!(placer.progress, 99, "the bar falls one a tick");
        assert_eq!(placer.energy, 10_000, "no attempt, no FE");
        assert_eq!(placer.water_mb, 2_000, "no attempt, no fluid");
    }

    #[test]
    fn one_placement_spends_a_bucket_a_thousand_fe_and_a_full_bar() {
        let mut placer = ready();
        assert_eq!(
            placer.tick(Augments::NONE, Attempt::Placed),
            Step::Placed {
                fe: 1_000,
                mb: 1_000,
                cooldown: 100
            },
            "WorkAction(1, 1000): floor(100 * 1) = 100"
        );
        assert_eq!(placer.energy, 9_000);
        assert_eq!(placer.water_mb, 1_000);
        assert_eq!(placer.progress, 100);
    }

    #[test]
    fn an_efficiency_augment_shortens_the_placement_cooldown() {
        let mut placer = ready();
        assert_eq!(
            placer.tick(efficiency(0.8), Attempt::Placed),
            Step::Placed {
                fe: 1_000,
                mb: 1_000,
                cooldown: 80
            },
            "floor(80 * 1) = 80"
        );
        assert_eq!(placer.water_mb, 1_000);
        assert_eq!(placer.progress, 80);
    }

    #[test]
    fn an_empty_tank_leaves_the_buffer_and_the_bar_full() {
        let mut placer = FluidPlacer {
            energy: 10_000,
            water_mb: 999,
            progress: 1,
        };
        assert_eq!(
            placer.tick(Augments::NONE, Attempt::NoFluid),
            Step::Idle { cooldown: 100 }
        );
        assert_eq!(placer.energy, 10_000, "an empty tank spends no FE");
        assert_eq!(placer.water_mb, 999, "an empty tank drains nothing");
        assert_eq!(placer.progress, 100);
    }

    #[test]
    fn an_unpowered_machine_places_nothing_and_spends_nothing() {
        let mut placer = FluidPlacer {
            energy: 999,
            water_mb: 2_000,
            progress: 1,
        };
        assert_eq!(
            placer.tick(Augments::NONE, Attempt::NoEnergy),
            Step::Idle { cooldown: 100 }
        );
        assert_eq!(placer.energy, 999);
        assert_eq!(placer.water_mb, 2_000);
        assert_eq!(placer.progress, 100);
    }

    #[test]
    fn a_blocked_cell_spends_nothing() {
        let mut placer = ready();
        assert_eq!(
            placer.tick(Augments::NONE, Attempt::Blocked),
            Step::Idle { cooldown: 100 }
        );
        assert_eq!(placer.energy, 10_000);
        assert_eq!(placer.water_mb, 2_000);
        assert_eq!(placer.progress, 100);
    }

    #[test]
    fn a_speed_augment_falls_the_bar_faster_but_the_cooldown_uses_the_short_bar() {
        let mut placer = FluidPlacer::from_saved(10_000, 2_000, Some(100));
        assert_eq!(placer.tick(speed(4.0), Attempt::Placed), Step::Working);
        assert_eq!(placer.progress, 96);
        let mut placer = ready();
        assert_eq!(
            placer.tick(speed(4.0), Attempt::Placed),
            Step::Placed {
                fe: 1_000,
                mb: 1_000,
                cooldown: 100
            }
        );
        assert_eq!(placer.energy, 9_000);
    }
}
