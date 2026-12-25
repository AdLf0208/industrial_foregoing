//! The Animal Baby Separator's rules (`AnimalBabySeparatorTile`), pure and unit-tested.
//!
//! Upstream's tile is an `IndustrialAreaWorkingTile(BEHIND, …)`: a bar that counts **down** from
//! [`MAX_PROGRESS`], a [`CAPACITY_FE`] buffer, and at zero one attempt over every `Animal` in the
//! **single block behind** the machine. The attempt needs [`POWER_PER_OPERATION`] FE (checked
//! before the scan, so no FE means nothing at all); it keeps the animals the jar's
//! `removeIf(a -> !a.isBaby() == !movingAdults)` does not remove (babies by default, adults after
//! the toggle), moves the **first** of them to the block in front, and answers
//! `WorkAction(0.25f, 400)`. Nothing matching answers `WorkAction(1f, 0)`: no FE and the bar back
//! to full.
//!
//! Everything the game supplies — the FE, the bar, the animals behind the machine and where they
//! stand — is this module's input; the glue (`crate::separatornet`) reads and writes it.

use crate::runtime::Augments;

/// `AnimalBabySeparatorConfig.maxProgress`.
pub const MAX_PROGRESS: i32 = 100;
/// `AnimalBabySeparatorConfig.powerPerOperation`.
pub const POWER_PER_OPERATION: i32 = 400;
/// `AnimalBabySeparatorConfig.maxStoredPower`.
pub const CAPACITY_FE: i32 = 10_000;
/// `WorkAction(0.25f, …)`: the fraction of the bar a move leaves behind.
pub const WORK_AMOUNT: f32 = 0.25;
/// `WorkAction(1f, 0)`: the fraction a refused or idle attempt leaves (the whole bar).
pub const IDLE_AMOUNT: f32 = 1.0;

/// One animal in the working area, as `work()`'s filter reads it: `Animal.isBaby()`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Animal {
    /// `isBaby()`: `AgeableMob.getAge() < 0`.
    pub baby: bool,
}

/// Which animals an attempt moves: the saved `movingAdults` boolean, false by default.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Mode {
    /// `movingAdults = false`: `removeIf(a -> !a.isBaby() == true)` keeps the babies.
    #[default]
    Babies,
    /// `movingAdults = true`: keeps the adults.
    Adults,
}

impl Mode {
    /// The mode a saved boolean names.
    #[must_use]
    pub fn from_saved(moving_adults: bool) -> Self {
        if moving_adults {
            Self::Adults
        } else {
            Self::Babies
        }
    }

    /// The boolean the save holds.
    #[must_use]
    pub fn moving_adults(self) -> bool {
        self == Self::Adults
    }

    /// The word the readout prints.
    #[must_use]
    pub fn label(self) -> &'static str {
        match self {
            Self::Babies => "babies",
            Self::Adults => "adults",
        }
    }

    /// The jar's `removeIf(a -> !a.isBaby() == !movingAdults)` keeps what it does not remove:
    /// `isBaby != movingAdults` (babies in babies mode, adults in adults mode).
    #[must_use]
    pub fn keeps(self, baby: bool) -> bool {
        baby != self.moving_adults()
    }
}

/// What one server tick did.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Step {
    /// The bar is still counting down.
    Working,
    /// The attempt ran and moved nobody: no animal of the mode, or not enough FE.
    Idle,
    /// The animal at `at` in the attempt's list is moved out of the working area.
    Move {
        /// Its index in the list the glue scanned.
        at: usize,
    },
}

/// The machine's saved state: the buffer, the bar and the mode.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Separator {
    /// FE in the buffer.
    pub energy: i32,
    /// The bar, `0..=bar length`; the machine starts it full and it counts down.
    pub progress: i32,
    /// Which animals an attempt moves.
    pub mode: Mode,
}

impl Default for Separator {
    fn default() -> Self {
        Self {
            energy: 0,
            progress: MAX_PROGRESS,
            mode: Mode::Babies,
        }
    }
}

impl Separator {
    /// A machine from its saved compound: the buffer clamps, and a bar the save never wrote
    /// starts full (`ProgressBarComponent(maxProgress, maxProgress)`).
    #[must_use]
    pub fn from_saved(energy: i32, progress: Option<i32>, moving_adults: bool) -> Self {
        Self {
            energy: energy.clamp(0, CAPACITY_FE),
            progress: progress.unwrap_or(MAX_PROGRESS).clamp(0, MAX_PROGRESS),
            mode: Mode::from_saved(moving_adults),
        }
    }

    /// The bar's length with the seated augments: `floor(100 × efficiency)`, never below 1.
    #[must_use]
    pub fn bar_length(augments: Augments) -> i32 {
        let scaled = (MAX_PROGRESS as f32 * augments.efficiency).floor() as i32;
        scaled.max(1)
    }

    /// The bar `amount` leaves behind: `(int)(maxProgress × amount)`, Java's float arithmetic.
    #[must_use]
    pub fn rest(bar: i32, amount: f32) -> i32 {
        (bar as f32 * amount).floor() as i32
    }

    /// One server tick: fall the bar by this tick's step and, at zero, run one attempt over
    /// `animals` in the level's order.
    pub fn tick(&mut self, augments: Augments, animals: &[Animal]) -> Step {
        let bar = Self::bar_length(augments);
        // `setProgress(progress - progressIncrease)` with the speed augment as the step: the bar
        // falls by its value, and may reach or pass zero.
        self.progress = (self.progress - augments.speed.max(1)).max(0);
        if self.progress > 0 {
            return Step::Working;
        }
        // `if (hasEnergy(powerPerOperation))` wraps the whole scan: an empty buffer moves
        // nothing, not even an animal it could not charge for.
        if self.energy < POWER_PER_OPERATION {
            self.progress = bar;
            return Step::Idle;
        }
        let at = animals
            .iter()
            .position(|animal| self.mode.keeps(animal.baby));
        let Some(at) = at else {
            self.progress = bar;
            return Step::Idle;
        };
        self.energy -= POWER_PER_OPERATION;
        self.progress = Self::rest(bar, WORK_AMOUNT);
        Step::Move { at }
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

    fn adult() -> Animal {
        Animal { baby: false }
    }

    fn baby() -> Animal {
        Animal { baby: true }
    }

    /// A separator with `energy` FE and its bar one tick from the attempt.
    fn ready(energy: i32) -> Separator {
        Separator {
            energy,
            progress: 1,
            ..Separator::default()
        }
    }

    #[test]
    fn the_constants_are_the_config_s_own() {
        assert_eq!(MAX_PROGRESS, 100);
        assert_eq!(POWER_PER_OPERATION, 400);
        assert_eq!(CAPACITY_FE, 10_000);
        assert_eq!(
            Separator::rest(MAX_PROGRESS, WORK_AMOUNT),
            25,
            "floor(100 * 0.25)"
        );
        assert_eq!(Separator::rest(MAX_PROGRESS, IDLE_AMOUNT), 100);
    }

    #[test]
    fn a_fresh_machine_waits_on_a_full_bar_and_moves_babies() {
        let machine = Separator::default();
        assert_eq!(machine.energy, 0);
        assert_eq!(machine.progress, MAX_PROGRESS);
        assert_eq!(machine.mode, Mode::Babies);
        assert!(!machine.mode.moving_adults());
        assert_eq!(Separator::bar_length(Augments::NONE), MAX_PROGRESS);
    }

    #[test]
    fn the_mode_is_the_saved_boolean() {
        assert_eq!(Mode::from_saved(false), Mode::Babies);
        assert_eq!(Mode::from_saved(true), Mode::Adults);
        assert!(Mode::Adults.moving_adults());
        assert!(!Mode::Babies.moving_adults());
        let saved = Separator::from_saved(0, None, true);
        assert_eq!(saved.mode, Mode::Adults);
    }

    #[test]
    fn the_filter_keeps_the_mode_s_own_animals() {
        // Babies mode keeps the babies; adults mode keeps the adults.
        assert!(Mode::Babies.keeps(true));
        assert!(!Mode::Babies.keeps(false));
        assert!(Mode::Adults.keeps(false));
        assert!(!Mode::Adults.keeps(true));
    }

    #[test]
    fn babies_mode_moves_the_first_baby_and_leaves_the_adults() {
        let mut machine = ready(10_000);
        assert_eq!(
            machine.tick(Augments::NONE, &[adult(), baby(), baby()]),
            Step::Move { at: 1 },
            "the first animal the filter keeps"
        );
        assert_eq!(machine.energy, 9_600, "400 FE an operation");
        assert_eq!(machine.progress, 25, "WorkAction(0.25f, 400)");
    }

    #[test]
    fn adults_mode_moves_the_first_adult_and_leaves_the_babies() {
        let mut machine = ready(10_000);
        machine.mode = Mode::Adults;
        assert_eq!(
            machine.tick(Augments::NONE, &[baby(), adult(), adult()]),
            Step::Move { at: 1 }
        );
        assert_eq!(machine.energy, 9_600);
        assert_eq!(machine.progress, 25);
    }

    #[test]
    fn an_empty_pen_spends_nothing_and_rests_the_bar_full() {
        let mut machine = ready(10_000);
        assert_eq!(machine.tick(Augments::NONE, &[]), Step::Idle);
        assert_eq!(machine.energy, 10_000);
        assert_eq!(machine.progress, MAX_PROGRESS);
    }

    #[test]
    fn no_animal_of_the_mode_is_an_idle_attempt() {
        let mut machine = ready(10_000);
        assert_eq!(machine.tick(Augments::NONE, &[adult()]), Step::Idle);
        assert_eq!(machine.energy, 10_000, "a refused attempt spends nothing");
        assert_eq!(machine.progress, MAX_PROGRESS);
        machine.mode = Mode::Adults;
        machine.progress = 1;
        assert_eq!(machine.tick(Augments::NONE, &[baby()]), Step::Idle);
    }

    #[test]
    fn without_four_hundred_fe_nothing_moves() {
        let mut machine = ready(POWER_PER_OPERATION - 1);
        assert_eq!(
            machine.tick(Augments::NONE, &[baby()]),
            Step::Idle,
            "hasEnergy(400) wraps the whole loop"
        );
        assert_eq!(machine.energy, 399);
        assert_eq!(machine.progress, MAX_PROGRESS);
        let mut exact = ready(POWER_PER_OPERATION);
        assert_eq!(exact.tick(Augments::NONE, &[baby()]), Step::Move { at: 0 });
        assert_eq!(exact.energy, 0);
    }

    #[test]
    fn the_bar_is_a_hundred_ticks() {
        let mut machine = Separator::default();
        assert_eq!(machine.tick(Augments::NONE, &[]), Step::Working);
        assert_eq!(machine.progress, 99);
        let mut last = ready(10_000);
        assert_eq!(last.tick(Augments::NONE, &[]), Step::Idle);
        assert_eq!(last.progress, MAX_PROGRESS, "an idle attempt rests it full");
    }

    #[test]
    fn an_efficiency_augment_shortens_the_bar_and_its_rest() {
        let augments = efficiency(0.8);
        assert_eq!(Separator::bar_length(augments), 80, "floor(100 * 0.8)");
        assert_eq!(Separator::rest(80, WORK_AMOUNT), 20, "floor(80 * 0.25)");
        let mut machine = ready(10_000);
        assert_eq!(machine.tick(augments, &[baby()]), Step::Move { at: 0 });
        assert_eq!(machine.progress, 20);
    }

    #[test]
    fn a_speed_augment_falls_the_bar_four_a_tick() {
        let augments = speed(4.0);
        let mut machine = Separator {
            energy: 10_000,
            progress: 20,
            ..Separator::default()
        };
        assert_eq!(machine.tick(augments, &[]), Step::Working);
        assert_eq!(machine.progress, 16, "4 a tick");
        let mut nearly = Separator {
            energy: 10_000,
            progress: 3,
            ..Separator::default()
        };
        assert_eq!(
            nearly.tick(augments, &[baby()]),
            Step::Move { at: 0 },
            "the bar may pass zero, and the attempt runs on that tick"
        );
        assert_eq!(
            nearly.progress, 25,
            "a speed addon does not shorten the bar"
        );
    }

    #[test]
    fn saved_values_clamp_to_the_buffer_and_the_bar() {
        let saved = Separator::from_saved(90_000, Some(-3), false);
        assert_eq!(saved.energy, CAPACITY_FE);
        assert_eq!(saved.progress, 0);
        let saved = Separator::from_saved(-5, Some(4_000), true);
        assert_eq!(saved.energy, 0);
        assert_eq!(saved.progress, MAX_PROGRESS);
        assert_eq!(saved.mode, Mode::Adults);
        let fresh = Separator::from_saved(0, None, false);
        assert_eq!(fresh.progress, MAX_PROGRESS, "a fresh bar is full");
    }
}
