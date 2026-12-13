//! Pure rules of the **Fermentation Station** (`FermentationStationTile` at `ce2852db`).
//!
//! Upstream's `IndustrialProcessingTile` runs a bar **rising** from 0 to the production type's
//! tick count; every working tick costs `powerPerTick` FE, and a completed bar drains the sealed
//! amount of `raw_ore_meat` and fills `fermented_ore_meat` at the production type's multiplier.
//! The three tanks, the buffer and the bar are this module's numbers; the glue in
//! [`crate::fermentationnet`] only reads the game and writes them back. `src/runtime.rs` is untouched.

use crate::runtime::Augments;

/// `FermentationStationConfig.maxStoredPower`.
pub const CAPACITY_FE: i32 = 10_000;
/// `FermentationStationConfig.powerPerTick` — charged on **every** working tick.
pub const POWER_PER_TICK: i32 = 40;
/// `SidedFluidTankComponent("input", 4000, …)` with `Action.FILL`.
pub const INPUT_CAPACITY_MB: i32 = 4_000;
/// `SidedFluidTankComponent("output", 32000, …)` with `Action.DRAIN`.
pub const OUTPUT_CAPACITY_MB: i32 = 32_000;
/// `SidedFluidTankComponent("catalyst", 2000, …)` with `Action.FILL`.
pub const CATALYST_CAPACITY_MB: i32 = 2_000;
/// `ModuleCore.RAW_ORE_MEAT.getSourceFluid()`, the input tank's validator.
pub const INPUT_FLUID: &str = "industrialforegoing:raw_ore_meat";
/// `ModuleCore.FERMENTED_ORE_MEAT.getSourceFluid()`, the output the completion forces.
pub const OUTPUT_FLUID: &str = "industrialforegoing:fermented_ore_meat";
/// The catalyst tank's two accepted fluids (pink slime for X_4, ether gas for X_5).
pub const CATALYST_FLUIDS: [&str; 2] = [
    "industrialforegoing:pink_slime",
    "industrialforegoing:ether_gas",
];

/// `FermentationStationTile.ProductionType` — the four GUI button states, X_2 the default.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Production {
    /// `amount 2`, `ticksFor2XProduction`, no catalyst.
    X2,
    /// `amount 3`, `ticksFor3XProduction`, no catalyst.
    X3,
    /// `amount 4`, `ticksFor4XProduction`, 2 mB of pink slime per 100 mB of input.
    X4,
    /// `amount 5`, `ticksFor5XProduction`, 1 mB of ether gas per 100 mB of input.
    X5,
}

impl Production {
    /// All four states in button order (`values()`).
    pub const ALL: [Self; 4] = [Self::X2, Self::X3, Self::X4, Self::X5];

    /// `production` from its saved index; out-of-range values fall back to X_2.
    #[must_use]
    pub fn from_index(index: i32) -> Self {
        Self::ALL
            .get(index.max(0) as usize)
            .copied()
            .unwrap_or(Self::X2)
    }

    /// The index saved in the block entity's `production` int.
    #[must_use]
    pub fn index(self) -> i32 {
        Self::ALL.iter().position(|mode| *mode == self).unwrap_or(0) as i32
    }

    /// `ProductionType.amount` — the output multiplier.
    #[must_use]
    pub fn amount(self) -> i32 {
        match self {
            Self::X2 => 2,
            Self::X3 => 3,
            Self::X4 => 4,
            Self::X5 => 5,
        }
    }

    /// `ProductionType.ticks` — the rising bar's length (`getMaxProgress`).
    #[must_use]
    pub fn ticks(self) -> i32 {
        // The artefact's config fields, not the "`20 * 5 FE`" style comments.
        match self {
            Self::X2 => 20 * 5,
            Self::X3 => 20 * 45,
            Self::X4 => 20 * 60 * 2,
            Self::X5 => 20 * 60 * 5,
        }
    }

    /// `ProductionType.neededFluid.getAmount()` per 100 mB of input, 0 when none.
    #[must_use]
    pub fn needed_mb(self) -> i32 {
        match self {
            Self::X2 | Self::X3 => 0,
            Self::X4 => 2,
            Self::X5 => 1,
        }
    }

    /// `ProductionType.neededFluid.getFluid()`, when one is required.
    #[must_use]
    pub fn needed_fluid(self) -> Option<&'static str> {
        match self {
            Self::X2 | Self::X3 => None,
            Self::X4 => Some(CATALYST_FLUIDS[0]),
            Self::X5 => Some(CATALYST_FLUIDS[1]),
        }
    }
}

/// `FermentationStationTile.SealType` — the three input-seal states, FULL the default.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Seal {
    /// The input tank must be full and the whole tank is drained.
    Full,
    /// The input tank must be at least half full and half the tank is drained.
    Half,
    /// The input tank must hold at least 1,000 mB and 1,000 mB is drained.
    One,
}

impl Seal {
    /// All three states in button order (`values()`).
    pub const ALL: [Self; 3] = [Self::Full, Self::Half, Self::One];

    /// `seal` from its saved index; out-of-range values fall back to FULL.
    #[must_use]
    pub fn from_index(index: i32) -> Self {
        Self::ALL
            .get(index.max(0) as usize)
            .copied()
            .unwrap_or(Self::Full)
    }

    /// The index saved in the block entity's `seal` int.
    #[must_use]
    pub fn index(self) -> i32 {
        Self::ALL.iter().position(|mode| *mode == self).unwrap_or(0) as i32
    }

    /// `SealType.sealAmount.apply(input)` — the mB one completion takes.
    #[must_use]
    pub fn drain_mb(self) -> i32 {
        match self {
            Self::Full => INPUT_CAPACITY_MB,
            Self::Half => INPUT_CAPACITY_MB / 2,
            Self::One => 1_000,
        }
    }

    /// `SealType.canSeal.test(input)` — whether the input seals the machine.
    #[must_use]
    pub fn is_sealed(self, input_mb: i32) -> bool {
        input_mb >= self.drain_mb()
    }
}

/// What one completion hands the glue to write (`onFinish`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Completion {
    /// mB forced out of the `raw_ore_meat` input tank.
    pub drain_mb: i32,
    /// mB forced into the `fermented_ore_meat` output tank.
    pub insert_mb: i32,
    /// mB forced out of the catalyst tank, 0 for X_2/X_3.
    pub catalyst_mb: i32,
}

/// What one tick did.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Step {
    /// `canIncrease()` failed (or the buffer was under one tick's power): bar 0, no FE.
    Idle,
    /// The bar rose and [`POWER_PER_TICK`] FE was taken.
    Working,
    /// The bar reached its length: [`onFinish`](Completion) ran once.
    Completed(Completion),
}

/// The saved state: buffer, rising bar, the three tanks, the production type and the seal.
#[derive(Debug, Clone, PartialEq)]
pub struct Machine {
    /// FE in the buffer.
    pub energy: i32,
    /// The bar, `0..=length`; 0 is a bar that has not started.
    pub progress: i32,
    /// Titanium's `progressIncrease`: last tick's rate, 1 until a speed augment sets it.
    pub increase: i32,
    /// `raw_ore_meat` in the fill-only input tank, in mB.
    pub input_mb: i32,
    /// `fermented_ore_meat` in the drain-only output tank, in mB.
    pub output_mb: i32,
    /// Catalyst fluid in the third tank, in mB.
    pub catalyst_mb: i32,
    /// The selected ProductionType.
    pub production: Production,
    /// The selected SealType.
    pub seal: Seal,
}

impl Default for Machine {
    fn default() -> Self {
        Self {
            energy: 0,
            progress: 0,
            increase: 1,
            input_mb: 0,
            output_mb: 0,
            catalyst_mb: 0,
            production: Production::X2,
            seal: Seal::Full,
        }
    }
}

impl Machine {
    /// A machine from its save: values outside the capacities clamp, a bar the save never wrote
    /// starts at 0, and an out-of-range mode falls back to the artefact's X_2/FULL defaults.
    #[must_use]
    pub fn from_saved(
        energy: i32,
        input_mb: i32,
        output_mb: i32,
        catalyst_mb: i32,
        progress: Option<i32>,
        production: i32,
        seal: i32,
    ) -> Self {
        Self {
            energy: energy.clamp(0, CAPACITY_FE),
            progress: progress.unwrap_or(0).max(0),
            increase: 1,
            input_mb: input_mb.clamp(0, INPUT_CAPACITY_MB),
            output_mb: output_mb.clamp(0, OUTPUT_CAPACITY_MB),
            catalyst_mb: catalyst_mb.clamp(0, CATALYST_CAPACITY_MB),
            production: Production::from_index(production),
            seal: Seal::from_index(seal),
        }
    }

    /// The bar's length with the seated efficiency augment:
    /// `floor(production.ticks × efficiency)`, never 0.
    #[must_use]
    pub fn bar_length(augments: Augments, production: Production) -> i32 {
        // Java's `(int) Math.floor(getMaxProgress() * float)`, in f32 as upstream's is.
        let scaled = (production.ticks() as f32 * augments.efficiency).floor() as i32;
        scaled.max(1)
    }

    /// Upstream's `canIncrease()`: sealed, room for `amount × input` in the output tank, and a
    /// full enough catalyst tank when the production type needs one. Power is a separate gate.
    #[must_use]
    pub fn can_increase(
        input_mb: i32,
        output_mb: i32,
        catalyst_mb: i32,
        production: Production,
        seal: Seal,
    ) -> bool {
        let multiplied = production.amount() * input_mb;
        seal.is_sealed(input_mb)
            && output_mb <= OUTPUT_CAPACITY_MB - multiplied
            && match production.needed_fluid() {
                None => true,
                Some(_) => catalyst_mb >= production.needed_mb() * input_mb / 100,
            }
    }

    /// One server tick. `can_work` is the glue's answer to `canIncrease()` **and** the one-tick
    /// power gate. A bar that cannot work resets and spends nothing.
    pub fn tick(&mut self, augments: Augments, can_work: bool) -> Step {
        // Titanium's `MultiProgressBarHandler.update`: a bar that cannot work resets and takes
        // no FE, leaving all three tanks untouched.
        if !can_work {
            self.progress = 0;
            return Step::Idle;
        }
        let length = Self::bar_length(augments, self.production);
        // `ProgressBarComponent.tickBar`: the rise uses last tick's `progressIncrease`, which
        // `onTickWork` sets *after* this tick — so a speed augment shows from the second tick.
        self.progress += self.increase.max(1);
        self.energy = self.energy.saturating_sub(POWER_PER_TICK);
        self.increase = augments.speed.max(1);
        if self.progress < length {
            return Step::Working;
        }
        // `tickBar` resets the bar, then `onFinishWork` runs `onFinish` once: `toDrain` is the
        // seal's amount clamped to what the input holds, the output is multiplied and clamped,
        // and the catalyst drains its per-100 mB requirement for the amount actually drained.
        self.progress = 0;
        let to_drain = self.seal.drain_mb().min(self.input_mb);
        let insert = self.production.amount() * to_drain;
        let catalyst = if self.production.needed_fluid().is_some() {
            self.production.needed_mb() * to_drain / 100
        } else {
            0
        };
        self.input_mb = (self.input_mb - to_drain).max(0);
        let inserted = insert.min(OUTPUT_CAPACITY_MB - self.output_mb);
        self.output_mb += inserted;
        self.catalyst_mb = (self.catalyst_mb - catalyst).max(0);
        Step::Completed(Completion {
            drain_mb: to_drain,
            insert_mb: inserted,
            catalyst_mb: catalyst,
        })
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

    #[test]
    fn the_constants_are_the_artefact_own_fields() {
        assert_eq!(CAPACITY_FE, 10_000);
        assert_eq!(POWER_PER_TICK, 40);
        assert_eq!(INPUT_CAPACITY_MB, 4_000);
        assert_eq!(OUTPUT_CAPACITY_MB, 32_000);
        assert_eq!(CATALYST_CAPACITY_MB, 2_000);
        assert_eq!(INPUT_FLUID, "industrialforegoing:raw_ore_meat");
        assert_eq!(OUTPUT_FLUID, "industrialforegoing:fermented_ore_meat");
        assert_eq!(
            CATALYST_FLUIDS,
            [
                "industrialforegoing:pink_slime",
                "industrialforegoing:ether_gas"
            ]
        );
    }

    #[test]
    fn the_production_types_carry_the_config_field_values() {
        assert_eq!(Production::X2.ticks(), 100);
        assert_eq!(Production::X3.ticks(), 900);
        assert_eq!(Production::X4.ticks(), 2_400);
        assert_eq!(Production::X5.ticks(), 6_000);
        assert_eq!(Production::ALL.map(Production::amount), [2, 3, 4, 5]);
        assert_eq!(Production::X2.needed_mb(), 0);
        assert_eq!(Production::X4.needed_mb(), 2);
        assert_eq!(Production::X5.needed_mb(), 1);
        assert_eq!(Production::X2.needed_fluid(), None);
        assert_eq!(
            Production::X4.needed_fluid(),
            Some("industrialforegoing:pink_slime")
        );
        assert_eq!(
            Production::X5.needed_fluid(),
            Some("industrialforegoing:ether_gas")
        );
        for (index, mode) in Production::ALL.into_iter().enumerate() {
            assert_eq!(Production::from_index(index as i32), mode);
            assert_eq!(mode.index(), index as i32);
        }
        assert_eq!(Production::from_index(-1), Production::X2);
        assert_eq!(Production::from_index(9), Production::X2);
    }

    #[test]
    fn the_seal_types_carry_the_tile_field_values() {
        assert_eq!(Seal::Full.drain_mb(), 4_000);
        assert_eq!(Seal::Half.drain_mb(), 2_000);
        assert_eq!(Seal::One.drain_mb(), 1_000);
        assert!(Seal::Full.is_sealed(4_000));
        assert!(!Seal::Full.is_sealed(3_999));
        assert!(Seal::Half.is_sealed(2_000));
        assert!(!Seal::Half.is_sealed(1_999));
        assert!(Seal::One.is_sealed(1_000));
        assert!(!Seal::One.is_sealed(999));
        for (index, mode) in Seal::ALL.into_iter().enumerate() {
            assert_eq!(Seal::from_index(index as i32), mode);
            assert_eq!(mode.index(), index as i32);
        }
        assert_eq!(Seal::from_index(7), Seal::Full);
    }

    #[test]
    fn a_fresh_machine_has_the_artefact_defaults() {
        let machine = Machine::default();
        assert_eq!(machine.production, Production::X2);
        assert_eq!(machine.seal, Seal::Full);
        assert_eq!(machine.progress, 0);
        assert_eq!(machine.increase, 1);
        assert_eq!(
            (
                machine.energy,
                machine.input_mb,
                machine.output_mb,
                machine.catalyst_mb
            ),
            (0, 0, 0, 0)
        );
    }

    #[test]
    fn saved_values_clamp_to_the_buffer_tanks_bar_and_modes() {
        let machine = Machine::from_saved(90_000, 99_999, 99_999, 99_999, Some(4_000), 2, 2);
        assert_eq!(machine.energy, 10_000);
        assert_eq!(machine.input_mb, 4_000);
        assert_eq!(machine.output_mb, 32_000);
        assert_eq!(machine.catalyst_mb, 2_000);
        assert_eq!(
            machine.progress, 4_000,
            "a saved bar is not re-clamped to its length"
        );
        assert_eq!(machine.production, Production::X4);
        assert_eq!(machine.seal, Seal::One);
        let machine = Machine::from_saved(-5, -5, -5, -5, None, -1, 9);
        assert_eq!(
            (
                machine.energy,
                machine.input_mb,
                machine.output_mb,
                machine.catalyst_mb
            ),
            (0, 0, 0, 0)
        );
        assert_eq!(machine.progress, 0);
        assert_eq!(
            (machine.production, machine.seal),
            (Production::X2, Seal::Full)
        );
    }

    #[test]
    fn can_increase_needs_a_seal_output_room_and_the_catalyst() {
        assert!(Machine::can_increase(
            4_000,
            0,
            0,
            Production::X2,
            Seal::Full
        ));
        assert!(!Machine::can_increase(
            3_999,
            0,
            0,
            Production::X2,
            Seal::Full
        ));
        assert!(Machine::can_increase(
            2_000,
            0,
            0,
            Production::X2,
            Seal::Half
        ));
        assert!(!Machine::can_increase(
            1_999,
            0,
            0,
            Production::X2,
            Seal::Half
        ));
        // X_2 at a full tank needs room for 2 x 4,000 = 8,000 mB.
        assert!(Machine::can_increase(
            4_000,
            24_000,
            0,
            Production::X2,
            Seal::Full
        ));
        assert!(!Machine::can_increase(
            4_000,
            24_001,
            0,
            Production::X2,
            Seal::Full
        ));
        // X_4 needs 2 mB of pink slime per 100 mB of input, i.e. 80 mB for a full tank.
        assert!(!Machine::can_increase(
            4_000,
            0,
            79,
            Production::X4,
            Seal::Full
        ));
        assert!(Machine::can_increase(
            4_000,
            0,
            80,
            Production::X4,
            Seal::Full
        ));
        // X_5 needs 1 mB of ether per 100 mB of input, i.e. 40 mB for a full tank.
        assert!(!Machine::can_increase(
            4_000,
            0,
            39,
            Production::X5,
            Seal::Full
        ));
        assert!(Machine::can_increase(
            4_000,
            0,
            40,
            Production::X5,
            Seal::Full
        ));
    }

    #[test]
    fn an_idle_bar_resets_to_zero_and_takes_no_fe_or_fluid() {
        let mut machine = Machine::from_saved(10_000, 4_000, 1_000, 100, Some(60), 0, 0);
        assert_eq!(machine.tick(Augments::NONE, false), Step::Idle);
        assert_eq!(machine.progress, 0);
        assert_eq!(machine.energy, 10_000);
        assert_eq!(machine.input_mb, 4_000);
        assert_eq!(machine.output_mb, 1_000);
        assert_eq!(machine.catalyst_mb, 100);
    }

    #[test]
    fn one_working_tick_rises_the_bar_and_spends_forty_fe() {
        let mut machine = Machine::from_saved(10_000, 4_000, 0, 0, Some(0), 0, 0);
        assert_eq!(machine.tick(Augments::NONE, true), Step::Working);
        assert_eq!(machine.progress, 1);
        assert_eq!(machine.energy, 9_960);
        assert_eq!(machine.input_mb, 4_000);
    }

    #[test]
    fn a_full_hundred_tick_run_ferments_once_for_four_thousand_fe() {
        let mut machine = Machine::from_saved(10_000, 4_000, 0, 0, Some(99), 0, 0);
        assert_eq!(
            machine.tick(Augments::NONE, true),
            Step::Completed(Completion {
                drain_mb: 4_000,
                insert_mb: 8_000,
                catalyst_mb: 0
            })
        );
        assert_eq!(machine.energy, 9_960);
        assert_eq!(machine.input_mb, 0);
        assert_eq!(machine.output_mb, 8_000);
        assert_eq!(machine.progress, 0, "the bar restarts after onFinish");
    }

    #[test]
    fn a_half_seal_takes_two_thousand_and_a_one_seal_takes_one_thousand() {
        let mut machine = Machine::from_saved(10_000, 4_000, 0, 0, Some(99), 0, 1);
        assert_eq!(
            machine.tick(Augments::NONE, true),
            Step::Completed(Completion {
                drain_mb: 2_000,
                insert_mb: 4_000,
                catalyst_mb: 0
            })
        );
        assert_eq!(machine.input_mb, 2_000);
        let mut machine = Machine::from_saved(10_000, 4_000, 0, 0, Some(99), 0, 2);
        assert_eq!(
            machine.tick(Augments::NONE, true),
            Step::Completed(Completion {
                drain_mb: 1_000,
                insert_mb: 2_000,
                catalyst_mb: 0
            })
        );
        assert_eq!(machine.input_mb, 3_000);
    }

    #[test]
    fn x4_drains_eighty_mb_of_catalyst_and_makes_sixteen_thousand_mb() {
        let mut machine = Machine::from_saved(10_000, 4_000, 0, 2_000, Some(2_399), 2, 0);
        assert_eq!(
            machine.tick(Augments::NONE, true),
            Step::Completed(Completion {
                drain_mb: 4_000,
                insert_mb: 16_000,
                catalyst_mb: 80
            })
        );
        assert_eq!(machine.output_mb, 16_000);
        assert_eq!(machine.catalyst_mb, 1_920);
    }

    #[test]
    fn the_bar_length_follows_efficiency_and_the_production_ticks() {
        assert_eq!(Machine::bar_length(Augments::NONE, Production::X2), 100);
        assert_eq!(Machine::bar_length(Augments::NONE, Production::X3), 900);
        assert_eq!(Machine::bar_length(efficiency(0.8), Production::X2), 80);
        assert_eq!(Machine::bar_length(efficiency(0.0), Production::X2), 1);
    }

    #[test]
    fn a_speed_augment_takes_effect_from_the_second_tick() {
        let mut machine = Machine::from_saved(10_000, 4_000, 0, 0, Some(0), 0, 0);
        assert_eq!(machine.tick(speed(4.0), true), Step::Working);
        assert_eq!(
            machine.progress, 1,
            "the first tick uses last tick's rate of one"
        );
        assert_eq!(machine.tick(speed(4.0), true), Step::Working);
        assert_eq!(machine.progress, 5);
        assert_eq!(machine.energy, 9_920);
    }

    #[test]
    fn a_completion_never_overfills_the_output_tank() {
        let mut machine = Machine::from_saved(10_000, 4_000, 24_001, 0, Some(99), 0, 0);
        assert!(!Machine::can_increase(
            4_000,
            24_001,
            0,
            Production::X2,
            Seal::Full
        ));
        assert_eq!(machine.tick(Augments::NONE, false), Step::Idle);
        assert_eq!(machine.output_mb, 24_001);
        assert_eq!(machine.energy, 10_000);
    }
}
