//! The Block Breaker's rules, pure and unit-tested (`BlockBreakerTile`, `BlockBreakerConfig` and
//! `BlockBreakerBlock` at `Buuz135/Industrial-Foregoing` `ce2852db`, read for behaviour;
//! `src/runtime.rs` stays untouched).
//!
//! Upstream's tile is an `IndustrialAreaWorkingTile(RangeType.BEHIND)`: a bar counting **down**
//! from `BlockBreakerConfig.maxProgress` **100**, a 10,000 FE buffer and an 18-slot
//! `SidedInventoryComponent("output", …, 3 * 6, 0)`. At range 0 `BEHIND` is the single cell opposite
//! the six-way `facing`. On a finished bar, with at least `powerPerOperation` **1,000** FE and a
//! loaded, non-empty, harvestable cell, the drops go into the output, the cell is set to air and the
//! tile answers `WorkAction(1, 1000)` — a **100-tick** cooldown. An empty or unharvestable cell or
//! an uncharged buffer answers `WorkAction(1, 0)`: the full bar rests and no FE is spent. Every
//! branch has a work amount of **1**, so the cooldown is the bar length (80 with an efficiency 0.8
//! augment).
//!
//! `powerPerOperation`'s comment says "400FE"; the field says 1000 and the field is the behaviour
//! (as in slices 16–20). Unlike its sibling the Block Placer, this machine has an output container
//! and no input.

use crate::runtime::Augments;

/// `BlockBreakerConfig.maxProgress` (the field; its comment agrees at 100).
pub const MAX_PROGRESS: i32 = 100;
/// `BlockBreakerConfig.powerPerOperation` (the field, not the stale "400FE" comment).
pub const POWER_PER_OPERATION: i32 = 1_000;
/// `BlockBreakerConfig.maxStoredPower`.
pub const CAPACITY_FE: i32 = 10_000;
/// `SidedInventoryComponent("output", 54, 22, 3 * 6, 0)`: eighteen output slots.
pub const SLOTS: usize = 18;
/// `floor(100 × 1)`: every `WorkAction` this tile returns has a work amount of 1.
pub const COOLDOWN: i32 = MAX_PROGRESS;

/// What the game found at the pointed cell on this attempt.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Attempt {
    /// `hasEnergy(powerPerOperation)` failed: the full bar rests, no FE spent.
    NoEnergy,
    /// The pointed cell is air (or unloaded): nothing broken, no FE spent.
    Empty,
    /// The pointed cell is unbreakable: nothing broken, no FE spent.
    Blocked,
    /// The pointed cell was broken and its drop routed into the output.
    Broken,
}

/// What one attempt did to the buffer and the bar.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Step {
    /// The bar was still falling; no attempt ran.
    Working,
    /// `WorkAction(1, 0)`: the full bar rests and nothing is spent.
    Idle { cooldown: i32 },
    /// `WorkAction(1, 1000)`: one block broken, its FE spent.
    Broken { fe: i32, cooldown: i32 },
}

/// The saved numbers: the FE buffer and the falling bar. The output lives in the block entity's
/// container, so only these two are persisted in its own compound.
#[derive(Debug, Clone, PartialEq)]
pub struct BlockBreaker {
    /// FE in the buffer.
    pub energy: i32,
    /// The bar, `0..=bar length`; a fresh machine starts full and counts down.
    pub progress: i32,
}

impl Default for BlockBreaker {
    fn default() -> Self {
        Self {
            energy: 0,
            progress: MAX_PROGRESS,
        }
    }
}

impl BlockBreaker {
    /// A machine from its save: the buffer clamps, and a bar the save never wrote starts full
    /// (`ProgressBarComponent(100, 100)`).
    #[must_use]
    pub fn from_saved(energy: i32, progress: Option<i32>) -> Self {
        Self {
            energy: energy.clamp(0, CAPACITY_FE),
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
            // `WorkAction(1, 0)`: the full bar rests and the buffer is untouched.
            Attempt::NoEnergy | Attempt::Empty | Attempt::Blocked => {
                self.progress = bar;
                Step::Idle { cooldown: bar }
            }
            // `WorkAction(1, powerPerOperation)`: one block was broken and its drop routed.
            Attempt::Broken => {
                self.energy -= POWER_PER_OPERATION;
                self.progress = bar;
                Step::Broken {
                    fe: POWER_PER_OPERATION,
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

    /// A machine one tick from its attempt, with a full buffer.
    fn ready() -> BlockBreaker {
        BlockBreaker {
            energy: 10_000,
            progress: 1,
        }
    }

    #[test]
    fn the_constants_are_the_artefact_own_fields() {
        assert_eq!(MAX_PROGRESS, 100);
        assert_eq!(POWER_PER_OPERATION, 1_000);
        assert_eq!(CAPACITY_FE, 10_000);
        assert_eq!(SLOTS, 18);
        assert_eq!(COOLDOWN, 100);
    }

    #[test]
    fn a_fresh_machine_has_a_full_bar_and_no_power() {
        let breaker = BlockBreaker::default();
        assert_eq!(breaker.progress, 100);
        assert_eq!(breaker.energy, 0);
    }

    #[test]
    fn saved_values_clamp_to_the_buffer_and_bar() {
        let breaker = BlockBreaker::from_saved(90_000, Some(4_000));
        assert_eq!(breaker.energy, 10_000);
        assert_eq!(breaker.progress, 100);
        let breaker = BlockBreaker::from_saved(-5, None);
        assert_eq!(breaker.energy, 0);
        assert_eq!(breaker.progress, 100);
    }

    #[test]
    fn the_bar_length_follows_efficiency() {
        assert_eq!(BlockBreaker::bar_length(Augments::NONE), 100);
        assert_eq!(BlockBreaker::bar_length(efficiency(0.8)), 80);
        assert_eq!(BlockBreaker::bar_length(efficiency(0.0)), 1);
    }

    #[test]
    fn a_bar_that_has_not_fallen_only_falls() {
        let mut breaker = BlockBreaker::from_saved(10_000, Some(100));
        assert_eq!(breaker.tick(Augments::NONE, Attempt::Broken), Step::Working);
        assert_eq!(breaker.progress, 99, "the bar falls one a tick");
        assert_eq!(breaker.energy, 10_000, "no attempt, no FE");
    }

    #[test]
    fn one_break_spends_a_thousand_fe_and_a_full_bar() {
        let mut breaker = ready();
        assert_eq!(
            breaker.tick(Augments::NONE, Attempt::Broken),
            Step::Broken {
                fe: 1_000,
                cooldown: 100
            },
            "WorkAction(1, 1000): floor(100 * 1) = 100"
        );
        assert_eq!(breaker.energy, 9_000);
        assert_eq!(breaker.progress, 100);
    }

    #[test]
    fn an_efficiency_augment_shortens_the_break_cooldown() {
        let mut breaker = ready();
        assert_eq!(
            breaker.tick(efficiency(0.8), Attempt::Broken),
            Step::Broken {
                fe: 1_000,
                cooldown: 80
            },
            "floor(80 * 1) = 80"
        );
        assert_eq!(breaker.energy, 9_000);
        assert_eq!(breaker.progress, 80);
    }

    #[test]
    fn an_empty_cell_leaves_the_buffer_and_the_bar_full() {
        let mut breaker = ready();
        assert_eq!(
            breaker.tick(Augments::NONE, Attempt::Empty),
            Step::Idle { cooldown: 100 }
        );
        assert_eq!(breaker.energy, 10_000, "an empty cell spends no FE");
        assert_eq!(breaker.progress, 100);
    }

    #[test]
    fn an_unpowered_machine_breaks_nothing_and_spends_nothing() {
        let mut breaker = BlockBreaker {
            energy: 999,
            progress: 1,
        };
        assert_eq!(
            breaker.tick(Augments::NONE, Attempt::NoEnergy),
            Step::Idle { cooldown: 100 }
        );
        assert_eq!(breaker.energy, 999);
        assert_eq!(breaker.progress, 100);
    }

    #[test]
    fn an_unbreakable_cell_spends_nothing() {
        let mut breaker = ready();
        assert_eq!(
            breaker.tick(Augments::NONE, Attempt::Blocked),
            Step::Idle { cooldown: 100 }
        );
        assert_eq!(breaker.energy, 10_000);
        assert_eq!(breaker.progress, 100);
    }

    #[test]
    fn a_speed_augment_falls_the_bar_faster_but_the_cooldown_uses_the_short_bar() {
        let mut breaker = BlockBreaker::from_saved(10_000, Some(100));
        assert_eq!(breaker.tick(speed(4.0), Attempt::Broken), Step::Working);
        assert_eq!(breaker.progress, 96);
        let mut breaker = ready();
        assert_eq!(
            breaker.tick(speed(4.0), Attempt::Broken),
            Step::Broken {
                fe: 1_000,
                cooldown: 100
            }
        );
        assert_eq!(breaker.energy, 9_000);
    }
}
