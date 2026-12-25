//! Pure rules of the **Mycelial Reactor** (`MycelialReactorTile` + `MycelialDataManager` at
//! `ce2852db`).
//!
//! The reactor is not a structural multiblock: its shape is the **mycelial network** — one
//! running instance of every generator type. A generator records itself every fifth game tick
//! (`MycelialGeneratorTile.serverTick`), and the reactor counts the recorded types; when the
//! network is complete the reactor's five-tick bar adds 25,000,000 FE a tick to a 100,000,000 FE
//! buffer. This module is the rule; [`crate::reactornet`] is the glue that reads and writes the
//! game.

use std::collections::BTreeMap;

/// `MycelialReactorTile.getEnergyCapacity()`.
pub const CAPACITY_FE: i32 = 100_000_000;
/// `MycelialReactorTile.getExtractingEnergy()`: the capacity itself.
pub const EXTRACTING_FE: i32 = 100_000_000;
/// `MycelialReactorTile.getEnergyProducedEveryTick()`.
pub const ENERGY_PER_TICK: i32 = 25_000_000;
/// `MycelialReactorTile.consumeFuel()`: the bar's length once the network starts it.
pub const BAR_TICKS: i32 = 5;
/// `ProgressBarComponent(30, 20, 0, 100)`: the bar's length before the first start.
pub const BAR_MAX_INITIAL: i32 = 100;
/// `MycelialDataManager.getReactorAvailable`: `lastTracked + 5 <= gameTime && lastRun + 5 >= gameTime`.
pub const AVAILABILITY_WINDOW: i64 = 5;
/// `MycelialGeneratorTile.serverTick`: a generator records itself every fifth game tick.
pub const REGISTRATION_PERIOD: i64 = 5;

/// The generator type names this package ships, in the upstream list's order minus
/// `mycelial_slimey` (blocked: the SDK declares no `minecraft:milk` fluid key, so that tier
/// cannot work). Upstream requires all sixteen; this package counts what it ships.
pub const SHIPPED_TYPES: [&str; 15] = [
    "furnace",
    "culinary",
    "potion",
    "disenchantment",
    "ender",
    "explosive",
    "frosty",
    "halitosis",
    "magma",
    "pink",
    "netherstar",
    "death",
    "rocket",
    "crimed",
    "meatallurgic",
];

/// One running generator: where it stands, when it last ran, and when a reactor last counted it
/// (`MycelialDataManager.GeneratorInfo` without the dimension, which the glue keys by level).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Run {
    /// The generator's block position.
    pub pos: [i32; 3],
    /// `lastRun`: the last tick the generator recorded itself.
    pub last_run: i64,
    /// `lastTracked`: the last tick a reactor consumed this type's entry.
    pub last_tracked: i64,
}

/// `MycelialDataManager`'s per-owner map, flattened to the entries this package can see: one
/// list of runs per generator type.
#[derive(Debug, Default, Clone, PartialEq, Eq)]
pub struct Network {
    runs: BTreeMap<&'static str, Vec<Run>>,
}

impl Network {
    /// `MycelialDataManager.setGeneratorInfo`: a running generator at `pos` refreshes its
    /// `lastRun` (one entry per position), or is added.
    pub fn note(&mut self, kind: &'static str, pos: [i32; 3], now: i64) {
        let runs = self.runs.entry(kind).or_default();
        if let Some(run) = runs.iter_mut().find(|run| run.pos == pos) {
            run.last_run = now;
        } else {
            runs.push(Run {
                pos,
                last_run: now,
                last_tracked: 0,
            });
        }
    }

    /// `MycelialDataManager.getReactorAvailable`: for each shipped type, in order, the first
    /// run with `last_tracked + 5 <= now && last_run + 5 >= now` counts; with `execute` that
    /// run's `last_tracked` moves to `now`. One entry per type.
    pub fn available(&mut self, now: i64, execute: bool) -> Vec<&'static str> {
        let mut names = Vec::new();
        for kind in SHIPPED_TYPES {
            let Some(runs) = self.runs.get_mut(kind) else {
                continue;
            };
            for run in runs.iter_mut() {
                if run.last_tracked + AVAILABILITY_WINDOW <= now
                    && run.last_run + AVAILABILITY_WINDOW >= now
                {
                    names.push(kind);
                    if execute {
                        run.last_tracked = now;
                    }
                    break;
                }
            }
        }
        names
    }

    /// Whether the network has one running instance of every shipped type.
    pub fn formed(&mut self, now: i64) -> bool {
        self.available(now, false).len() == SHIPPED_TYPES.len()
    }

    /// How many shipped types have a run inside the five-tick run window, whatever a reactor
    /// has already consumed (`last_tracked` ignored): what is running now.
    pub fn running(&self, now: i64) -> usize {
        SHIPPED_TYPES
            .iter()
            .filter(|kind| {
                self.runs.get(*kind).is_some_and(|runs| {
                    runs.iter()
                        .any(|run| run.last_run + AVAILABILITY_WINDOW >= now)
                })
            })
            .count()
    }

    /// Types with any recorded run (the harness readout's `noted`).
    pub fn noted(&self) -> usize {
        self.runs.values().filter(|runs| !runs.is_empty()).count()
    }

    /// The newest recorded run time, or `None` (the harness readout's `newest`).
    pub fn newest(&self) -> Option<i64> {
        self.runs
            .values()
            .flat_map(|runs| runs.iter().map(|run| run.last_run))
            .max()
    }
}

/// What one bar tick did.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Step {
    /// The bar ran a tick and its energy was added; `started` when the network started it.
    pub started: bool,
    /// FE was added this tick.
    pub generated: bool,
}

impl Step {
    /// No work this tick.
    pub const IDLE: Self = Self {
        started: false,
        generated: false,
    };
}

/// The reactor's saved bar and buffer (`GeneratorTile`'s progress bar plus `canWork`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Machine {
    /// FE in the 100,000,000 FE buffer.
    pub energy: i32,
    /// The bar, counting down from `max_progress`.
    pub progress: i32,
    /// The bar's current length.
    pub max_progress: i32,
    /// `MycelialReactorTile.canWork`: the latched answer of the previous network scan.
    pub can_work: bool,
}

impl Default for Machine {
    fn default() -> Self {
        Self::from_saved(0, None, None, false)
    }
}

impl Machine {
    /// A machine from its save: the buffer clamps to the capacity, a missing bar takes the
    /// constructor's values, and the latch starts false when it was never written.
    #[must_use]
    pub fn from_saved(
        energy: i32,
        progress: Option<i32>,
        max_progress: Option<i32>,
        can_work: bool,
    ) -> Self {
        Self {
            energy: energy.clamp(0, CAPACITY_FE),
            progress: progress.unwrap_or(0).max(0),
            max_progress: max_progress.unwrap_or(BAR_MAX_INITIAL).max(0),
            can_work,
        }
    }

    /// The smart gate: the buffer has room for one more tick's production.
    #[must_use]
    pub fn has_room(&self) -> bool {
        CAPACITY_FE - self.energy >= ENERGY_PER_TICK
    }

    /// One server tick, as Titanium's `MultiProgressBarHandler.update` runs the bar and
    /// `MycelialReactorTile`'s level-tick scan sets the latch. `formed_now` is this tick's
    /// network scan (it takes effect for the *next* tick, as the scan runs after the tick).
    pub fn tick(&mut self, formed_now: bool) -> Step {
        let mut step = Step::IDLE;
        if self.has_room() {
            // MultiProgressBarHandler.update: a full bar starts before it is ticked.
            if self.progress == self.max_progress {
                self.progress = BAR_TICKS;
                self.max_progress = BAR_TICKS;
                self.can_work = false;
                step.started = true;
            }
            // ProgressBarComponent.tickBar, a decreasing bar.
            if self.progress > 0 {
                self.progress -= 1;
                self.energy = (self.energy + ENERGY_PER_TICK).min(CAPACITY_FE);
                step.generated = true;
            }
            if self.progress == 0 && self.can_work {
                self.progress = self.max_progress;
            }
        } else if self.progress == 0 && self.can_work {
            self.progress = self.max_progress;
        }
        // The level-tick scan runs after the reactor's own tick: its answer is next tick's.
        if formed_now {
            self.can_work = true;
        }
        step
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn network_all(now: i64) -> Network {
        let mut network = Network::default();
        for (i, kind) in SHIPPED_TYPES.iter().enumerate() {
            network.note(kind, [i as i32, 100, 0], now);
        }
        network
    }

    #[test]
    fn the_constants_are_the_artefact_own_fields() {
        assert_eq!(CAPACITY_FE, 100_000_000);
        assert_eq!(EXTRACTING_FE, CAPACITY_FE);
        assert_eq!(ENERGY_PER_TICK, 25_000_000);
        assert_eq!(BAR_TICKS, 5);
        assert_eq!(BAR_MAX_INITIAL, 100);
        assert_eq!(AVAILABILITY_WINDOW, 5);
    }

    #[test]
    fn the_shipped_network_is_fifteen_types_without_slimey() {
        assert_eq!(SHIPPED_TYPES.len(), 15);
        assert!(
            !SHIPPED_TYPES.contains(&"slimey"),
            "Slimey is blocked, not shipped"
        );
        let mut sorted = SHIPPED_TYPES.to_vec();
        sorted.sort_unstable();
        let count = sorted.len();
        sorted.dedup();
        assert_eq!(sorted.len(), count, "no type is listed twice");
    }

    #[test]
    fn a_fresh_network_has_nothing_available_and_is_not_formed() {
        let mut network = Network::default();
        assert_eq!(network.available(100, false), Vec::<&'static str>::new());
        assert!(!network.formed(100));
    }

    #[test]
    fn a_running_generator_is_available_inside_the_five_tick_window_only() {
        let mut network = Network::default();
        network.note("magma", [1, 2, 3], 100);
        assert_eq!(network.available(100, false), vec!["magma"]);
        assert_eq!(network.available(105, false), vec!["magma"]);
        assert_eq!(
            network.available(106, false),
            Vec::<&'static str>::new(),
            "lastRun + 5 >= gameTime"
        );
    }

    #[test]
    fn one_type_counts_once_however_many_instances_run() {
        let mut network = Network::default();
        network.note("magma", [1, 2, 3], 100);
        network.note("magma", [4, 5, 6], 100);
        assert_eq!(network.available(100, false), vec!["magma"]);
    }

    #[test]
    fn a_note_refreshes_the_same_position_instead_of_adding_one() {
        let mut network = Network::default();
        network.note("magma", [1, 2, 3], 100);
        network.note("magma", [1, 2, 3], 104);
        assert_eq!(network.available(108, false), vec!["magma"]);
        assert_eq!(network.available(110, false), Vec::<&'static str>::new());
    }

    #[test]
    fn running_counts_fresh_runs_whatever_was_consumed() {
        let network = network_all(100);
        assert_eq!(network.running(100), SHIPPED_TYPES.len());
        assert_eq!(network.running(105), SHIPPED_TYPES.len(), "window edge");
        assert_eq!(network.running(106), 0, "five ticks later they are stale");
        assert_eq!(network.noted(), SHIPPED_TYPES.len());
        assert_eq!(network.newest(), Some(100));
        let empty = Network::default();
        assert_eq!(empty.running(0), 0);
        assert_eq!(empty.noted(), 0);
        assert_eq!(empty.newest(), None);
    }

    #[test]
    fn execute_marks_last_tracked_so_the_same_network_is_not_consumed_twice() {
        let mut network = network_all(100);
        assert!(network.formed(100));
        assert_eq!(network.available(100, true).len(), SHIPPED_TYPES.len());
        assert_eq!(
            network.available(101, false).len(),
            0,
            "lastTracked moved to 100: 100 + 5 <= 101 is false"
        );
        assert_eq!(network.available(105, false).len(), SHIPPED_TYPES.len());
        assert_eq!(
            network.available(105, true).len(),
            SHIPPED_TYPES.len(),
            "a fresh execute at the window's edge is allowed again"
        );
    }

    #[test]
    fn without_execute_last_tracked_never_moves() {
        let mut network = network_all(100);
        for _ in 0..3 {
            assert!(network.formed(100));
        }
        assert_eq!(network.available(100, true).len(), SHIPPED_TYPES.len());
    }

    #[test]
    fn formed_needs_every_shipped_type() {
        let mut network = network_all(100);
        assert!(network.formed(100));
        let mut missing = Network::default();
        for kind in &SHIPPED_TYPES[1..] {
            missing.note(kind, [0, 100, 0], 100);
        }
        assert!(!missing.formed(100), "fourteen of fifteen is not formed");
    }

    #[test]
    fn a_fresh_machine_has_no_buffer_no_bar_and_no_latch() {
        let machine = Machine::default();
        assert_eq!(machine.energy, 0);
        assert_eq!(machine.progress, 0);
        assert_eq!(machine.max_progress, BAR_MAX_INITIAL);
        assert!(!machine.can_work);
    }

    #[test]
    fn the_smart_gate_needs_room_for_one_more_tick() {
        let machine = Machine::from_saved(CAPACITY_FE - ENERGY_PER_TICK, None, None, false);
        assert!(machine.has_room());
        let machine = Machine::from_saved(CAPACITY_FE - ENERGY_PER_TICK + 1, None, None, false);
        assert!(!machine.has_room());
    }

    #[test]
    fn the_scan_latches_one_tick_then_primes_the_bar() {
        let mut machine = Machine::default();
        assert_eq!(machine.tick(true), Step::IDLE);
        assert!(machine.can_work, "the scan latches for the next tick");
        assert_eq!(machine.tick(false), Step::IDLE);
        assert_eq!(machine.progress, BAR_MAX_INITIAL, "canReset primes the bar");
        assert!(
            machine.can_work,
            "the latch holds until the bar consumes it, as consumeFuel only clears it on a start"
        );
    }

    #[test]
    fn a_primed_bar_makes_four_ticks_before_the_buffer_is_full() {
        let mut machine = Machine::from_saved(0, Some(100), Some(100), true);
        let first = machine.tick(false);
        assert_eq!(
            first,
            Step {
                started: true,
                generated: true
            }
        );
        assert_eq!(machine.max_progress, BAR_TICKS);
        assert_eq!(machine.progress, BAR_TICKS - 1);
        assert_eq!(machine.energy, ENERGY_PER_TICK);
        for _ in 0..3 {
            assert!(machine.tick(false).generated);
        }
        // The 100,000,000 FE buffer is four ticks of 25,000,000: the smart gate holds the fifth.
        assert_eq!(machine.progress, 1);
        assert_eq!(machine.energy, CAPACITY_FE);
        assert_eq!(machine.tick(false), Step::IDLE);
        assert_eq!(
            machine.progress, 1,
            "a full buffer leaves the bar where it was"
        );
        assert_eq!(machine.energy, CAPACITY_FE);
    }

    #[test]
    fn the_smart_gate_allows_exactly_one_more_tick() {
        let mut machine =
            Machine::from_saved(CAPACITY_FE - ENERGY_PER_TICK, Some(100), Some(100), true);
        assert!(machine.has_room(), "capacity - stored >= one tick");
        assert_eq!(
            machine.tick(false),
            Step {
                started: true,
                generated: true
            }
        );
        assert_eq!(machine.energy, CAPACITY_FE);
        assert!(!machine.has_room());
        let before = machine;
        assert_eq!(machine.tick(true), Step::IDLE);
        assert_eq!(machine.energy, before.energy);
        assert_eq!(machine.progress, before.progress);
    }

    #[test]
    fn an_unformed_network_never_produces() {
        let mut machine = Machine::default();
        for _ in 0..20 {
            assert_eq!(machine.tick(false), Step::IDLE);
        }
        assert_eq!(machine.energy, 0);
        assert_eq!(machine.progress, 0);
    }
}
