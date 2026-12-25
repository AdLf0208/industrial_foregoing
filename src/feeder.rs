//! The Animal Feeder's rules (`AnimalFeederTile`), pure and unit-tested.
//!
//! Upstream's tile is an `IndustrialAreaWorkingTile(BEHIND, …)`: a bar that counts **down** from
//! [`MAX_PROGRESS`], a [`CAPACITY_FE`] buffer, an [`INPUT_SLOTS`]-slot input, and at zero one
//! attempt over every `Animal` in the **single block behind** the machine. The attempt needs
//! [`POWER_PER_OPERATION`] FE (checked before the scan, so no FE means nothing at all); it refuses
//! an area with no animal or more than [`MAX_ANIMALS`]; it keeps the adults that can fall in love
//! and have food in the input, and pairs the first two of the **same class** by feeding one item
//! from the input to each. A pair answers `WorkAction(0.5f, 400)`; anything else answers
//! `WorkAction(1f, 0)`: no FE spent and the bar back to full.
//!
//! Everything the game supplies - the FE, the bar, the animals behind the machine and the input
//! stacks - is this module's input; the glue (`crate::feedernet`) reads and writes it.

use crate::runtime::Augments;

/// `AnimalFeederConfig.maxProgress`.
pub const MAX_PROGRESS: i32 = 100;
/// `AnimalFeederConfig.powerPerOperation`.
pub const POWER_PER_OPERATION: i32 = 400;
/// `AnimalFeederConfig.maxStoredPower`.
pub const CAPACITY_FE: i32 = 10_000;
/// `AnimalFeederConfig.maxAnimalInTheArea`: more animals than this refuse the attempt.
pub const MAX_ANIMALS: usize = 35;
/// `SidedInventoryComponent("food", …, 6 * 3, 0)`: eighteen input slots, no output.
pub const INPUT_SLOTS: usize = 18;
/// `WorkAction(0.5f, …)`: the fraction of the bar a pair leaves behind.
pub const WORK_AMOUNT: f32 = 0.5;
/// `WorkAction(1f, 0)`: the fraction a refused or idle attempt leaves (the whole bar).
pub const IDLE_AMOUNT: f32 = 1.0;

/// One stack in the input, as the rules read it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Stack {
    /// The item's registry id.
    pub item: String,
    /// How many are left.
    pub count: i32,
}

impl Stack {
    /// One stack of `count` of `item`.
    #[must_use]
    pub fn new(item: impl Into<String>, count: i32) -> Self {
        Self {
            item: item.into(),
            count,
        }
    }
}

/// One animal in the working area, as `work()`'s filter reads it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Animal {
    /// Its entity type id: the jar's `getClass().equals` for same-class pairing.
    pub kind: String,
    /// `getAge() == 0`: an adult, not a baby.
    pub adult: bool,
    /// `canFallInLove()`.
    pub can_love: bool,
    /// `Animal.isFood` for this animal: the item ids it eats.
    pub food: Vec<String>,
}

impl Animal {
    /// Whether `item` is this animal's food.
    #[must_use]
    pub fn eats(&self, item: &str) -> bool {
        self.food.iter().any(|food| food == item)
    }

    /// The jar's filter: `getAge() == 0 && canFallInLove()` (the food check is the input's).
    #[must_use]
    pub fn ready(&self) -> bool {
        self.adult && self.can_love
    }
}

/// What one server tick did.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Step {
    /// The bar is still counting down.
    Working,
    /// The attempt ran and paired nobody: no FE, no animal, too many, or no pair.
    Idle,
    /// The animals at `first`/`second` in the scan were fed from `first_slot`/`second_slot`.
    Pair {
        /// The first parent's index in the list the glue scanned.
        first: usize,
        /// The second parent's.
        second: usize,
        /// The input slot the first parent ate from.
        first_slot: usize,
        /// The input slot the second parent ate from.
        second_slot: usize,
    },
}

/// The machine's saved state: the buffer and the bar.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Feeder {
    /// FE in the buffer.
    pub energy: i32,
    /// The bar, `0..=bar length`; the machine starts it full and it counts down.
    pub progress: i32,
}

impl Default for Feeder {
    fn default() -> Self {
        Self {
            energy: 0,
            progress: MAX_PROGRESS,
        }
    }
}

impl Feeder {
    /// A machine from its saved compound: the buffer clamps, and a bar the save never wrote
    /// starts full (`ProgressBarComponent(maxProgress, maxProgress)`).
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
        let scaled = (MAX_PROGRESS as f32 * augments.efficiency).floor() as i32;
        scaled.max(1)
    }

    /// The bar `amount` leaves behind: `(int)(maxProgress × amount)`, Java's float arithmetic.
    #[must_use]
    pub fn rest(bar: i32, amount: f32) -> i32 {
        (bar as f32 * amount).floor() as i32
    }

    /// One server tick: fall the bar by this tick's step and, at zero, run one attempt over
    /// `animals` with `slots` as the input.
    pub fn tick(
        &mut self,
        augments: Augments,
        animals: &[Animal],
        slots: &mut [Option<Stack>],
    ) -> Step {
        let bar = Self::bar_length(augments);
        // `setProgress(progress - progressIncrease)` with the speed augment as the step.
        self.progress = (self.progress - augments.speed.max(1)).max(0);
        if self.progress > 0 {
            return Step::Working;
        }
        // `if (hasEnergy(powerPerOperation))` wraps the whole scan: an empty buffer feeds nobody.
        if self.energy < POWER_PER_OPERATION {
            self.progress = bar;
            return Step::Idle;
        }
        // `mobs.size() == 0 || mobs.size() > maxAnimalInTheArea`.
        if animals.is_empty() || animals.len() > MAX_ANIMALS {
            self.progress = bar;
            return Step::Idle;
        }
        // The jar's `removeIf`: keep the adults that can fall in love and have food in the input.
        let mut candidates: Vec<usize> = Vec::new();
        for (at, animal) in animals.iter().enumerate() {
            if animal.ready() && feeding_slot(slots, animal).is_some() {
                candidates.push(at);
            }
        }
        for &first in &candidates {
            for &second in &candidates {
                if first == second || animals[first].kind != animals[second].kind {
                    continue;
                }
                let Some(first_slot) = feeding_slot(slots, &animals[first]) else {
                    continue;
                };
                let Some(first_stack) = slots[first_slot].clone() else {
                    continue;
                };
                take_from(slots, first_slot);
                let Some(second_slot) = feeding_slot(slots, &animals[second]) else {
                    // The second parent found nothing: the first's item goes back.
                    put_back(slots, first_slot, first_stack);
                    continue;
                };
                take_from(slots, second_slot);
                self.energy -= POWER_PER_OPERATION;
                self.progress = Self::rest(bar, WORK_AMOUNT);
                return Step::Pair {
                    first,
                    second,
                    first_slot,
                    second_slot,
                };
            }
        }
        self.progress = bar;
        Step::Idle
    }
}

/// The jar's `getFeedingItem`: the first input slot holding `animal`'s food.
fn feeding_slot(slots: &[Option<Stack>], animal: &Animal) -> Option<usize> {
    slots.iter().position(|slot| {
        slot.as_ref()
            .is_some_and(|stack| stack.count > 0 && animal.eats(&stack.item))
    })
}

/// `stack.shrink(1)`: an emptied slot becomes empty, as the container's does.
fn take_from(slots: &mut [Option<Stack>], slot: usize) {
    let emptied = {
        let Some(stack) = slots.get_mut(slot).and_then(Option::as_mut) else {
            return;
        };
        stack.count -= 1;
        stack.count <= 0
    };
    if emptied {
        slots[slot] = None;
    }
}

/// The restore `ItemHandlerHelper.insertItem` does when the second parent has no food: `taken`
/// (the stack as it was) goes back, one item at a time.
fn put_back(slots: &mut [Option<Stack>], slot: usize, mut taken: Stack) {
    if let Some(stack) = slots.get_mut(slot).and_then(Option::as_mut) {
        stack.count += 1;
    } else {
        taken.count = 1;
        slots[slot] = Some(taken);
    }
}

/// `Animal.isFood` for the entity type `kind`: the vanilla 26.3 item tag it tests, expanded.
///
/// The pin has no animal-food query, so this table carries the tags
/// (`data/minecraft/tags/item/*_food.json`, nested tags expanded) for the animal types the pin
/// ships. A pack that edits those tags is not seen; an unknown type eats nothing.
#[must_use]
pub fn food_items(kind: &str) -> &'static [&'static str] {
    match kind {
        "minecraft:cow" | "minecraft:mooshroom" => &["minecraft:wheat"],
        "minecraft:pig" => &["minecraft:carrot", "minecraft:potato", "minecraft:beetroot"],
        "minecraft:sheep" => &["minecraft:wheat"],
        "minecraft:chicken" => &[
            "minecraft:wheat_seeds",
            "minecraft:melon_seeds",
            "minecraft:pumpkin_seeds",
            "minecraft:beetroot_seeds",
            "minecraft:torchflower_seeds",
            "minecraft:pitcher_pod",
        ],
        "minecraft:rabbit" => &[
            "minecraft:carrot",
            "minecraft:golden_carrot",
            "minecraft:dandelion",
        ],
        "minecraft:horse" | "minecraft:donkey" | "minecraft:mule" => &[
            "minecraft:wheat",
            "minecraft:sugar",
            "minecraft:hay_block",
            "minecraft:apple",
            "minecraft:carrot",
            "minecraft:golden_carrot",
            "minecraft:golden_apple",
            "minecraft:enchanted_golden_apple",
        ],
        "minecraft:zombie_horse" => &["minecraft:red_mushroom"],
        "minecraft:llama" | "minecraft:trader_llama" => &["minecraft:wheat", "minecraft:hay_block"],
        "minecraft:goat" => &["minecraft:wheat"],
        "minecraft:sniffer" => &["minecraft:torchflower_seeds"],
        "minecraft:happy_ghast" => &["minecraft:snowball"],
        "minecraft:camel" => &["minecraft:cactus"],
        "minecraft:camel_husk" => &["minecraft:rabbit_foot"],
        "minecraft:nautilus" | "minecraft:zombie_nautilus" => &[
            "minecraft:cod",
            "minecraft:cooked_cod",
            "minecraft:salmon",
            "minecraft:cooked_salmon",
            "minecraft:pufferfish",
            "minecraft:tropical_fish",
            "minecraft:pufferfish_bucket",
            "minecraft:cod_bucket",
            "minecraft:salmon_bucket",
            "minecraft:tropical_fish_bucket",
        ],
        "minecraft:sulfur_cube" => &["minecraft:slime_ball"],
        "minecraft:panda" => &["minecraft:bamboo"],
        "minecraft:fox" => &["minecraft:sweet_berries", "minecraft:glow_berries"],
        "minecraft:wolf" => &[
            "minecraft:beef",
            "minecraft:chicken",
            "minecraft:cooked_beef",
            "minecraft:cooked_chicken",
            "minecraft:cooked_mutton",
            "minecraft:cooked_porkchop",
            "minecraft:cooked_rabbit",
            "minecraft:mutton",
            "minecraft:porkchop",
            "minecraft:rabbit",
            "minecraft:rotten_flesh",
            "minecraft:cod",
            "minecraft:cooked_cod",
            "minecraft:salmon",
            "minecraft:cooked_salmon",
            "minecraft:tropical_fish",
            "minecraft:pufferfish",
            "minecraft:rabbit_stew",
        ],
        "minecraft:cat" | "minecraft:ocelot" => &["minecraft:cod", "minecraft:salmon"],
        "minecraft:parrot" => &[
            "minecraft:wheat_seeds",
            "minecraft:melon_seeds",
            "minecraft:pumpkin_seeds",
            "minecraft:beetroot_seeds",
            "minecraft:torchflower_seeds",
            "minecraft:pitcher_pod",
        ],
        "minecraft:bee" => &[
            "minecraft:dandelion",
            "minecraft:open_eyeblossom",
            "minecraft:poppy",
            "minecraft:blue_orchid",
            "minecraft:allium",
            "minecraft:azure_bluet",
            "minecraft:red_tulip",
            "minecraft:orange_tulip",
            "minecraft:white_tulip",
            "minecraft:pink_tulip",
            "minecraft:oxeye_daisy",
            "minecraft:cornflower",
            "minecraft:lily_of_the_valley",
            "minecraft:wither_rose",
            "minecraft:torchflower",
            "minecraft:sunflower",
            "minecraft:lilac",
            "minecraft:peony",
            "minecraft:rose_bush",
            "minecraft:pitcher_plant",
            "minecraft:flowering_azalea_leaves",
            "minecraft:flowering_azalea",
            "minecraft:mangrove_propagule",
            "minecraft:cherry_leaves",
            "minecraft:pink_petals",
            "minecraft:wildflowers",
            "minecraft:chorus_flower",
            "minecraft:spore_blossom",
            "minecraft:cactus_flower",
        ],
        "minecraft:turtle" => &["minecraft:seagrass"],
        "minecraft:armadillo" => &["minecraft:spider_eye"],
        "minecraft:frog" | "minecraft:tadpole" => &["minecraft:slime_ball"],
        "minecraft:axolotl" => &["minecraft:tropical_fish_bucket"],
        "minecraft:hoglin" => &["minecraft:crimson_fungus"],
        "minecraft:strider" => &["minecraft:warped_fungus"],
        "minecraft:piglin" => &["minecraft:porkchop", "minecraft:cooked_porkchop"],
        _ => &[],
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

    /// An adult cow that can love, eating wheat.
    fn cow() -> Animal {
        Animal {
            kind: "minecraft:cow".to_owned(),
            adult: true,
            can_love: true,
            food: vec!["minecraft:wheat".to_owned()],
        }
    }

    fn pig() -> Animal {
        Animal {
            kind: "minecraft:pig".to_owned(),
            adult: true,
            can_love: true,
            food: vec!["minecraft:carrot".to_owned()],
        }
    }

    fn wheat(count: i32) -> Option<Stack> {
        Some(Stack::new("minecraft:wheat", count))
    }

    /// A feeder with `energy` FE and its bar one tick from the attempt.
    fn ready(energy: i32) -> Feeder {
        Feeder {
            energy,
            progress: 1,
        }
    }

    #[test]
    fn the_constants_are_the_config_s_own() {
        assert_eq!(MAX_PROGRESS, 100);
        assert_eq!(POWER_PER_OPERATION, 400);
        assert_eq!(CAPACITY_FE, 10_000);
        assert_eq!(MAX_ANIMALS, 35);
        assert_eq!(INPUT_SLOTS, 18);
        assert_eq!(Feeder::rest(MAX_PROGRESS, WORK_AMOUNT), 50);
        assert_eq!(Feeder::rest(MAX_PROGRESS, IDLE_AMOUNT), 100);
    }

    #[test]
    fn a_fresh_machine_waits_on_a_full_bar() {
        let machine = Feeder::default();
        assert_eq!(machine.energy, 0);
        assert_eq!(machine.progress, MAX_PROGRESS);
        assert_eq!(Feeder::bar_length(Augments::NONE), MAX_PROGRESS);
    }

    #[test]
    fn the_bar_is_a_hundred_ticks() {
        let mut machine = Feeder::default();
        assert_eq!(machine.tick(Augments::NONE, &[], &mut []), Step::Working);
        assert_eq!(machine.progress, 99);
        let mut last = ready(10_000);
        assert_eq!(last.tick(Augments::NONE, &[], &mut []), Step::Idle);
        assert_eq!(last.progress, MAX_PROGRESS, "an idle attempt rests it full");
    }

    #[test]
    fn no_four_hundred_fe_feeds_nobody() {
        let mut machine = ready(POWER_PER_OPERATION - 1);
        let mut slots = [wheat(2)];
        assert_eq!(
            machine.tick(Augments::NONE, &[cow(), cow()], &mut slots),
            Step::Idle,
            "hasEnergy(400) wraps the whole attempt"
        );
        assert_eq!(machine.energy, 399);
        assert_eq!(slots[0].as_ref().map(|s| s.count), Some(2));
        let mut exact = ready(POWER_PER_OPERATION);
        assert_eq!(
            exact.tick(Augments::NONE, &[cow(), cow()], &mut slots),
            Step::Pair {
                first: 0,
                second: 1,
                first_slot: 0,
                second_slot: 0,
            }
        );
        assert_eq!(exact.energy, 0);
    }

    #[test]
    fn an_empty_pen_spends_nothing_and_rests_the_bar_full() {
        let mut machine = ready(10_000);
        let mut slots = [wheat(2)];
        assert_eq!(machine.tick(Augments::NONE, &[], &mut slots), Step::Idle);
        assert_eq!(machine.energy, 10_000);
        assert_eq!(machine.progress, MAX_PROGRESS);
        assert_eq!(slots[0].as_ref().map(|s| s.count), Some(2));
    }

    #[test]
    fn more_than_thirty_five_animals_refuse_the_attempt() {
        let mut machine = ready(10_000);
        let many: Vec<Animal> = (0..36).map(|_| cow()).collect();
        let mut slots = [wheat(4)];
        assert_eq!(
            machine.tick(Augments::NONE, &many, &mut slots),
            Step::Idle,
            "mobs.size() > maxAnimalInTheArea"
        );
        assert_eq!(machine.energy, 10_000);
        assert_eq!(slots[0].as_ref().map(|s| s.count), Some(4));
        let exactly: Vec<Animal> = (0..35).map(|_| cow()).collect();
        machine.progress = 1;
        assert!(matches!(
            machine.tick(Augments::NONE, &exactly, &mut slots),
            Step::Pair { .. }
        ));
    }

    #[test]
    fn a_same_class_pair_is_fed_and_rests_the_bar_half() {
        let mut machine = ready(10_000);
        let mut slots = [wheat(3)];
        assert_eq!(
            machine.tick(Augments::NONE, &[cow(), cow()], &mut slots),
            Step::Pair {
                first: 0,
                second: 1,
                first_slot: 0,
                second_slot: 0,
            }
        );
        assert_eq!(machine.energy, 9_600, "400 FE an operation");
        assert_eq!(machine.progress, 50, "WorkAction(0.5f, 400)");
        assert_eq!(slots[0].as_ref().map(|s| s.count), Some(1), "two eaten");
    }

    #[test]
    fn different_classes_do_not_pair() {
        let mut machine = ready(10_000);
        let mut slots = [wheat(2)];
        assert_eq!(
            machine.tick(Augments::NONE, &[cow(), pig()], &mut slots),
            Step::Idle
        );
        assert_eq!(machine.energy, 10_000);
        assert_eq!(slots[0].as_ref().map(|s| s.count), Some(2));
    }

    #[test]
    fn babies_and_animals_already_in_love_are_not_candidates() {
        let mut machine = ready(10_000);
        let mut slots = [wheat(4)];
        let mut baby = cow();
        baby.adult = false;
        let mut loved = cow();
        loved.can_love = false;
        assert_eq!(
            machine.tick(Augments::NONE, &[baby, loved, cow()], &mut slots),
            Step::Idle,
            "one eligible cow has no partner"
        );
        assert_eq!(machine.energy, 10_000);
    }

    #[test]
    fn an_animal_without_food_in_the_input_is_not_a_candidate() {
        let mut machine = ready(10_000);
        let mut slots = [Some(Stack::new("minecraft:stone", 2))];
        assert_eq!(
            machine.tick(Augments::NONE, &[cow(), cow()], &mut slots),
            Step::Idle
        );
        assert_eq!(machine.energy, 10_000);
        assert_eq!(
            slots[0].as_ref().map(|s| s.item.as_str()),
            Some("minecraft:stone")
        );
    }

    #[test]
    fn the_first_pair_in_the_scans_order_is_fed() {
        let mut machine = ready(10_000);
        let mut slots = [wheat(2)];
        let mut first = cow();
        first.kind = "minecraft:sheep".to_owned();
        let mut second = cow();
        second.kind = "minecraft:mooshroom".to_owned();
        assert_eq!(
            machine.tick(Augments::NONE, &[first, cow(), second, cow()], &mut slots),
            Step::Pair {
                first: 1,
                second: 3,
                first_slot: 0,
                second_slot: 0,
            },
            "index 1 pairs with index 3, not with a different class"
        );
    }

    #[test]
    fn one_item_cannot_feed_two_animals() {
        let mut machine = ready(10_000);
        let mut slots = [wheat(1)];
        assert_eq!(
            machine.tick(Augments::NONE, &[cow(), cow()], &mut slots),
            Step::Idle,
            "the first eats the last wheat, the second finds none, and it is put back"
        );
        assert_eq!(machine.energy, 10_000);
        assert_eq!(slots[0].as_ref().map(|s| s.count), Some(1));
    }

    #[test]
    fn the_second_parent_may_find_its_food_in_another_slot() {
        let mut machine = ready(10_000);
        let mut slots = [wheat(1), wheat(1)];
        assert_eq!(
            machine.tick(Augments::NONE, &[cow(), cow()], &mut slots),
            Step::Pair {
                first: 0,
                second: 1,
                first_slot: 0,
                second_slot: 1,
            },
            "slot 0 empties; the second parent reads slot 1"
        );
        assert_eq!(slots[0], None);
        assert_eq!(slots[1], None);
    }

    #[test]
    fn a_speed_augment_falls_the_bar_four_a_tick() {
        let augments = speed(4.0);
        let mut machine = Feeder {
            energy: 10_000,
            progress: 20,
        };
        assert_eq!(machine.tick(augments, &[], &mut []), Step::Working);
        assert_eq!(machine.progress, 16, "4 a tick");
        let mut nearly = Feeder {
            energy: 10_000,
            progress: 3,
        };
        assert_eq!(
            nearly.tick(augments, &[cow(), cow()], &mut [wheat(2)]),
            Step::Pair {
                first: 0,
                second: 1,
                first_slot: 0,
                second_slot: 0,
            },
            "the bar may pass zero, and the attempt runs on that tick"
        );
        assert_eq!(
            nearly.progress, 50,
            "a speed addon does not shorten the bar"
        );
    }

    #[test]
    fn an_efficiency_augment_shortens_the_bar_and_its_rest() {
        let augments = efficiency(0.8);
        assert_eq!(Feeder::bar_length(augments), 80, "floor(100 * 0.8)");
        assert_eq!(Feeder::rest(80, WORK_AMOUNT), 40, "floor(80 * 0.5)");
        let mut machine = ready(10_000);
        assert_eq!(
            machine.tick(augments, &[cow(), cow()], &mut [wheat(2)]),
            Step::Pair {
                first: 0,
                second: 1,
                first_slot: 0,
                second_slot: 0,
            }
        );
        assert_eq!(machine.progress, 40);
    }

    #[test]
    fn saved_values_clamp_to_the_buffer_and_the_bar() {
        let saved = Feeder::from_saved(90_000, Some(-3));
        assert_eq!(saved.energy, CAPACITY_FE);
        assert_eq!(saved.progress, 0);
        let saved = Feeder::from_saved(-5, Some(4_000));
        assert_eq!(saved.energy, 0);
        assert_eq!(saved.progress, MAX_PROGRESS);
        let fresh = Feeder::from_saved(0, None);
        assert_eq!(fresh.progress, MAX_PROGRESS, "a fresh bar is full");
    }

    #[test]
    fn the_food_table_is_the_vanilla_tags_expanded() {
        assert_eq!(food_items("minecraft:cow"), ["minecraft:wheat"].as_slice());
        assert_eq!(
            food_items("minecraft:mooshroom"),
            ["minecraft:wheat"].as_slice()
        );
        assert_eq!(
            food_items("minecraft:pig"),
            ["minecraft:carrot", "minecraft:potato", "minecraft:beetroot"].as_slice()
        );
        assert!(
            food_items("minecraft:chicken").contains(&"minecraft:wheat_seeds"),
            "chicken_food"
        );
        assert!(
            food_items("minecraft:wolf").contains(&"minecraft:cooked_beef"),
            "wolf_food names #minecraft:meat, expanded"
        );
        assert!(
            food_items("minecraft:nautilus").contains(&"minecraft:salmon"),
            "nautilus_food names #minecraft:fishes, expanded"
        );
        assert!(food_items("minecraft:zombie").is_empty(), "no food tag");
        assert!(food_items("minecraft:no_such_mob").is_empty());
        assert!(!food_items("minecraft:cow").contains(&"minecraft:stone"));
    }
}
