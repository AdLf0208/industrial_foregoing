//! The Fluid Collector's rules, pure and unit-tested (`FluidCollectorTile`, `FluidCollectorConfig`
//! and `FluidCollectorBlock` at `Buuz135/Industrial-Foregoing` `ce2852db`, read for behaviour;
//! `src/runtime.rs` stays untouched).
//!
//! Upstream's tile is an `IndustrialAreaWorkingTile(RangeType.BEHIND)`: a bar counting **down**
//! from `FluidCollectorConfig.maxProgress` **100**, a 10,000 FE buffer and one externally
//! drain-only 16,000 mB `SidedFluidTankComponent("output", …)`. At range 0 `BEHIND` is the single
//! cell opposite the six-way `facing`. On a finished bar, with at least
//! `powerPerOperation` **1,000** FE and a loaded, non-empty, breakable pointed cell whose fluid
//! state is a source, and with room for one `FluidType.BUCKET_VOLUME` **1,000** mB of that fluid in
//! the output tank, the cell is cleared (a waterlogged target is unwrapped, otherwise set to air),
//! one bucket is forced into the tank and the tile answers `WorkAction(1, 1000)` — a **100-tick**
//! cooldown. Every branch has a work amount of **1**, so the cooldown is the bar length (80 with an
//! efficiency 0.8 augment). A missing source cell, a full/different-fluid tank or an uncharged
//! buffer answers `WorkAction(1, 0)`: the full bar rests and no FE is spent.
//!
//! Two of the config's comments are stale: `powerPerOperation` says "400FE" (the field is 1000)
//! and `maxOutputTankSize` says "8000mB" (the field is 16000). The fields are the behaviour.

use crate::runtime::Augments;

/// `FluidCollectorConfig.maxProgress` (the field; its comment agrees at 100).
pub const MAX_PROGRESS: i32 = 100;
/// `FluidCollectorConfig.powerPerOperation` (the field, not the stale "400FE" comment).
pub const POWER_PER_OPERATION: i32 = 1_000;
/// `FluidCollectorConfig.maxStoredPower`.
pub const CAPACITY_FE: i32 = 10_000;
/// `FluidCollectorConfig.maxOutputTankSize` (the field, not the stale "8000mB" comment).
pub const TANK_CAPACITY_MB: i32 = 16_000;
/// `FluidType.BUCKET_VOLUME`: one operation collects exactly one bucket.
pub const BUCKET_MB: i32 = 1_000;
/// `floor(100 × 1)`: every `WorkAction` this tile returns has a work amount of 1.
pub const COOLDOWN: i32 = MAX_PROGRESS;

/// What the game found at the pointed cell on this attempt.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Attempt {
    /// `hasEnergy(powerPerOperation)` failed: the full bar rests, no FE spent.
    NoEnergy,
    /// The pointed cell is unloaded, empty or has no source fluid: nothing collected, no FE spent.
    NoFluid,
    /// The tank holds a different fluid or has no room for one bucket: nothing collected.
    Full,
    /// The pointed source was cleared and one bucket was forced into the tank.
    Collected,
}

/// What one attempt did to the buffer, the tank and the bar.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Step {
    /// The bar was still falling; no attempt ran.
    Working,
    /// `WorkAction(1, 0)`: the full bar rests and nothing is spent.
    Idle { cooldown: i32 },
    /// `WorkAction(1, 1000)`: one bucket collected, its FE spent and the bar rested.
    Collected { fe: i32, mb: i32, cooldown: i32 },
}

/// The saved numbers: the FE buffer, the output tank and the falling bar.
#[derive(Debug, Clone, PartialEq)]
pub struct FluidCollector {
    /// FE in the buffer.
    pub energy: i32,
    /// Collected fluid in the output tank, in mB.
    pub collected_mb: i32,
    /// The bar, `0..=bar length`; a fresh machine starts full and counts down.
    pub progress: i32,
}

impl Default for FluidCollector {
    fn default() -> Self {
        Self {
            energy: 0,
            collected_mb: 0,
            progress: MAX_PROGRESS,
        }
    }
}

impl FluidCollector {
    /// A machine from its save: the buffer and tank clamp, and a bar the save never wrote starts
    /// full (`ProgressBarComponent(100, 100)`).
    #[must_use]
    pub fn from_saved(energy: i32, collected_mb: i32, progress: Option<i32>) -> Self {
        Self {
            energy: energy.clamp(0, CAPACITY_FE),
            collected_mb: collected_mb.clamp(0, TANK_CAPACITY_MB),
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
            Attempt::NoEnergy | Attempt::NoFluid | Attempt::Full => {
                self.progress = bar;
                Step::Idle { cooldown: bar }
            }
            // `WorkAction(1, powerPerOperation)`: one bucket was forced into the tank.
            // `fillForced` clamps, so the tank never exceeds its declared capacity.
            Attempt::Collected => {
                self.energy -= POWER_PER_OPERATION;
                self.collected_mb = (self.collected_mb + BUCKET_MB).min(TANK_CAPACITY_MB);
                self.progress = bar;
                Step::Collected {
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

    /// A machine one tick from its attempt, holding one bucket of room and a full buffer.
    fn ready() -> FluidCollector {
        FluidCollector {
            energy: 10_000,
            collected_mb: 1_000,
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
        let collector = FluidCollector::default();
        assert_eq!(collector.progress, 100);
        assert_eq!(collector.energy, 0);
        assert_eq!(collector.collected_mb, 0);
    }

    #[test]
    fn saved_values_clamp_to_the_buffer_tank_and_bar() {
        let collector = FluidCollector::from_saved(90_000, 99_999, Some(4_000));
        assert_eq!(collector.energy, 10_000);
        assert_eq!(collector.collected_mb, 16_000);
        assert_eq!(collector.progress, 100);
        let collector = FluidCollector::from_saved(-5, -5, None);
        assert_eq!(collector.energy, 0);
        assert_eq!(collector.collected_mb, 0);
        assert_eq!(collector.progress, 100);
    }

    #[test]
    fn the_bar_length_follows_efficiency() {
        assert_eq!(FluidCollector::bar_length(Augments::NONE), 100);
        assert_eq!(FluidCollector::bar_length(efficiency(0.8)), 80);
        assert_eq!(FluidCollector::bar_length(efficiency(0.0)), 1);
    }

    #[test]
    fn a_bar_that_has_not_fallen_only_falls() {
        let mut collector = FluidCollector::from_saved(10_000, 1_000, Some(100));
        assert_eq!(
            collector.tick(Augments::NONE, Attempt::Collected),
            Step::Working
        );
        assert_eq!(collector.progress, 99, "the bar falls one a tick");
        assert_eq!(collector.energy, 10_000, "no attempt, no FE");
        assert_eq!(collector.collected_mb, 1_000, "no attempt, no fluid");
    }

    #[test]
    fn one_collection_spends_a_bucket_a_thousand_fe_and_a_full_bar() {
        let mut collector = ready();
        assert_eq!(
            collector.tick(Augments::NONE, Attempt::Collected),
            Step::Collected {
                fe: 1_000,
                mb: 1_000,
                cooldown: 100
            },
            "WorkAction(1, 1000): floor(100 * 1) = 100"
        );
        assert_eq!(collector.energy, 9_000);
        assert_eq!(collector.collected_mb, 2_000);
        assert_eq!(collector.progress, 100);
    }

    #[test]
    fn an_efficiency_augment_shortens_the_collection_cooldown() {
        let mut collector = ready();
        assert_eq!(
            collector.tick(efficiency(0.8), Attempt::Collected),
            Step::Collected {
                fe: 1_000,
                mb: 1_000,
                cooldown: 80
            },
            "floor(80 * 1) = 80"
        );
        assert_eq!(collector.collected_mb, 2_000);
        assert_eq!(collector.progress, 80);
    }

    #[test]
    fn a_source_less_cell_leaves_the_buffer_and_the_tank_full() {
        let mut collector = ready();
        assert_eq!(
            collector.tick(Augments::NONE, Attempt::NoFluid),
            Step::Idle { cooldown: 100 }
        );
        assert_eq!(collector.energy, 10_000, "an empty cell spends no FE");
        assert_eq!(
            collector.collected_mb, 1_000,
            "an empty cell collects nothing"
        );
        assert_eq!(collector.progress, 100);
    }

    #[test]
    fn an_unpowered_machine_collects_nothing_and_spends_nothing() {
        let mut collector = FluidCollector {
            energy: 999,
            collected_mb: 1_000,
            progress: 1,
        };
        assert_eq!(
            collector.tick(Augments::NONE, Attempt::NoEnergy),
            Step::Idle { cooldown: 100 }
        );
        assert_eq!(collector.energy, 999);
        assert_eq!(collector.collected_mb, 1_000);
        assert_eq!(collector.progress, 100);
    }

    #[test]
    fn a_full_tank_spends_nothing() {
        let mut collector = FluidCollector {
            energy: 10_000,
            collected_mb: 16_000,
            progress: 1,
        };
        assert_eq!(
            collector.tick(Augments::NONE, Attempt::Full),
            Step::Idle { cooldown: 100 }
        );
        assert_eq!(collector.energy, 10_000);
        assert_eq!(collector.collected_mb, 16_000);
        assert_eq!(collector.progress, 100);
    }

    #[test]
    fn a_speed_augment_falls_the_bar_faster_but_the_cooldown_uses_the_short_bar() {
        let mut collector = FluidCollector::from_saved(10_000, 1_000, Some(100));
        assert_eq!(
            collector.tick(speed(4.0), Attempt::Collected),
            Step::Working
        );
        assert_eq!(collector.progress, 96);
        let mut collector = ready();
        assert_eq!(
            collector.tick(speed(4.0), Attempt::Collected),
            Step::Collected {
                fe: 1_000,
                mb: 1_000,
                cooldown: 100
            }
        );
        assert_eq!(collector.energy, 9_000);
    }
}
