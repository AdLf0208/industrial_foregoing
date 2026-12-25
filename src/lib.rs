//! Industrial Foregoing for Horizon — slice 1: the Water Condensator.
//!
//! Ported from Industrial Foregoing 1.21-3.6.39 (`Buuz135/Industrial-Foregoing`, MIT). Upstream the
//! machine is `WaterCondensatorTile` over Titanium's `IndustrialWorkingTile`: a block entity with a
//! 10,000 FE buffer, a 16,000 mB drain-only water tank and a bar that counts down; at zero it counts
//! the water source blocks on its six sides and runs one attempt. [`runtime`] is that arithmetic —
//! byte-identical to the retired `.hnmod` port's `runtime.rs`, tests included — and this file is the
//! glue: every number comes from `runtime`, and nothing but the shape of the game call is decided here.
//!
//! # Where the retired container's hooks went
//!
//! The 2026-11-17 mod-API merge (#16941, launcher ≥ 0.2.70) retired `.hnmod`: the plan, the injection
//! points and the per-hook helper files are gone, and a hook is a typed method or, for a moment that
//! belongs to one object, a Part. The mapping is:
//!
//! | `.hnmod` hook (API) | here |
//! |---|---|
//! | `block_entity` (15) | the block entity **type** declared in [`Hooks::register`] — a declared type starts with an empty compound |
//! | `block_entity_ticks` (15) | [`Machine::block_entity_ticks`] |
//! | `block_entity_energy` (142) | [`Registrar::block_energy`] in [`Hooks::register`] |
//! | `block_entity_fluids` (54) | [`Registrar::block_fluids`] in [`Hooks::register`] |
//! | `block_entity_tick` (17) | [`Machine::block_entity_tick`] |
//! | `state_for_placement` (76) | [`Machine::state_for_placement`] |
//! | `register_commands` (8) | [`Hooks::register_commands`] |
//! | `perform_command` (8) | [`Hooks::run_mod_command`] |
//! | the `content_root` injection (AE2 pattern) | gone: one flat `.hmod` carries `assets/` and `data/` itself |
//!
//! The machine has no item slots and its GUI is Titanium's bars, so the numbers are exposed through
//! `/industrialforegoing` commands instead of a screen — upstream registers no commands of its own.
//!
//! # Slice 2: the machine keeps its contents when it is broken
//!
//! Upstream's block item carries the block entity's saved compound, so a machine broken with FE and
//! water in it is placed back full. The pin has the same route vanilla's chests use: [`Machine`]'s
//! [`Hooks::block_drops`] writes the block entity's saved compound onto the dropped stack as the
//! vanilla `minecraft:block_entity_data` component (tagged with the type id), placement merges that
//! component into the new block entity, and [`MachineItem::on_block_placed_by`] clamps the numbers
//! back to the three capacities. An empty machine's item stays plain.
pub mod animalrancher;
pub mod biofuel;
pub mod biofuelnet;
pub mod bioreactor;
pub mod bioreactornet;
pub mod blockbreaker;
pub mod blockbreakernet;
pub mod blockplacer;
pub mod blockplacernet;
pub mod chamber;
pub mod crimed;
pub mod crimednet;
pub mod crusher;
pub mod culinary;
pub mod culinarynet;
pub mod death;
pub mod deathnet;
pub mod disenchant;
pub mod disenchantnet;
pub mod dissolution;
pub mod duplicator;
pub mod ender;
pub mod endernet;
pub mod explosive;
pub mod explosivenet;
pub mod feeder;
pub mod feedernet;
pub mod fermentation;
pub mod fermentationnet;
pub mod firework;
pub mod fireworknet;
pub mod fluidbase;
pub mod fluidchain;
pub mod fluidcollector;
pub mod fluidcollectornet;
pub mod fluidlaser;
pub mod fluidplacer;
pub mod fluidplacernet;
pub mod fluidsieving;
pub mod fluidsievingnet;
pub mod frosty;
pub mod frostynet;
pub mod furnace;
pub mod furnacenet;
pub mod generator;
pub mod halitosis;
pub mod halitosisnet;
pub mod laser;
pub mod laserdrill;
pub mod latex;
pub mod magma;
pub mod magmanet;
pub mod meatallurgic;
pub mod meatallurgicnet;
pub mod mobcrusher;
pub mod mobduplicator;
pub mod mobslaughter;
pub mod netherstar;
pub mod netherstarnet;
pub mod pink;
pub mod pinknet;
pub mod pitiful;
pub mod pitifulnet;
pub mod plantfert;
pub mod plantgather;
pub mod plantgathernet;
pub mod plantnet;
pub mod plantsower;
pub mod plantsowernet;
pub mod potion;
pub mod potionnet;
pub mod rancher;
pub mod reactor;
pub mod reactornet;
pub mod resourceful;
pub mod resourcefulnet;
pub mod runtime;
pub mod separator;
pub mod separatornet;
pub mod sewage;
pub mod sewernet;
pub mod slaughter;
pub mod sludge;
pub mod sludgenet;
pub mod washing;
pub mod washingnet;

use std::array;
use std::sync::{Mutex, OnceLock};

use mod_api::{
    self, BlockDropsEvent, BlockEntityPart, BlockEntityRef, BlockEntityTickEvent,
    BlockEntityTicksEvent, BlockEntityTypeKey, BlockPart, BlockState, Command,
    CommandArgumentValue, CommandInvocation, ComponentTypesEvent, Compound, Direction, ENERGY,
    FLUIDS, Flow, FluidIdentity, Hand, Hooks, Host, HostSide, HostTransaction, InteractionResult,
    ItemKey, ItemPart, ItemStack, LevelHost, LevelRef, LevelTickPostEvent, LivingDropsEvent,
    LivingExperienceDropEvent, ModEnergyBuffer, ModFluidTanks, OnBlockPlacedByEvent,
    RegisterCommandsEvent, Registrar, RegistrationContext, RunModCommandEvent, ServerHost,
    StateForPlacementEvent, Tag, Text, UseItemOnEvent, move_energy,
};

use crate::runtime::{
    AUGMENT_COMPONENT, AUGMENT_SLOTS, Augment, AugmentType, Augments, CAPACITY_FE, Condensator,
    MAX_PROGRESS, TANK_CAPACITY_MB,
};

/// The machine (`ModuleResourceProduction.WATER_CONDENSATOR`).
pub const BLOCK: &str = "industrialforegoing:water_condensator";
/// The block state property Titanium's `RotationType.FOUR_WAY` sets.
pub const SUBFACING: &str = "subfacing";
/// The saved keys: the buffer's amount (the energy declaration's own), the bar and the tank.
const KEY_ENERGY: &str = "energy";
const KEY_PROGRESS: &str = "progress";
/// The two augment slots, each an item's `titanium:augments` component.
const KEY_AUGMENTS: &str = "augments";
/// `minecraft:water`, the only fluid the tank takes.
const WATER: &str = "minecraft:water";
/// A side the tank is read and drained through (all six reach it).
const READ_FACE: Direction = Direction::Up;
/// The mod command's root word.
const COMMAND: &str = "industrialforegoing";

/// The machine's item, resolved once in `register`: `block_drops` runs with a read-only level host,
/// which cannot name an item, so the drop is only given the machine when it is ours.
static MACHINE_ITEM: OnceLock<ItemKey> = OnceLock::new();

/// The block entity type `register` declares, kept so a queued augment seating can prove the block
/// entity it writes to is still this machine — wherever in the world it is, without swapping a level.
static MACHINE_KIND: OnceLock<BlockEntityTypeKey> = OnceLock::new();

/// An augment seating a right-click asked for, applied after the level ticks: a block-entity write
/// made during a tick can be overwritten by that entity's own write-back (HANDOVER §9d.10), so the
/// seat and the held stack's shrink both land in `level_tick_post`.
pub(crate) struct Seating {
    /// The clicking player's UUID (`BlockClick.player`).
    player: u128,
    /// The level the machine stands in, so only that level's tick applies it.
    dimension: &'static str,
    /// The clicked machine.
    pos: [i32; 3],
    /// The hand the augment came from, to shrink the right slot.
    hand: Hand,
    /// The stack as it was clicked, to give back one fewer of it.
    stack: ItemStack,
    /// Which yield the augment moves, for the one-of-each-type rule.
    kind: AugmentType,
    /// The component's value, saved into the slot unchanged.
    component: Compound,
}

/// The seatings queued by `use_item_on`, in click order.
static SEATING: Mutex<Vec<Seating>> = Mutex::new(Vec::new());

/// One generator's pending neighbour push (`Titanium GeneratorTile.serverTick`): the level it
/// stands in, where it stands, and how much one side may take (`getExtractingEnergy()`).
#[derive(Clone, Copy)]
struct Push {
    /// The level the generator stands in, so only that level's tick serves it.
    dimension: &'static str,
    /// The generator.
    pos: [i32; 3],
    /// The most one side may take in one tick.
    limit: i32,
}

/// The pushes queued by the generators' ticks, served after the level ticks: a block entity is
/// out of the world during its own tick, so its own energy capability is only readable here.
static PUSH: Mutex<Vec<Push>> = Mutex::new(Vec::new());

/// The six sides, in `Direction`'s order (down, up, north, south, west, east).
const SIDES: [[i32; 3]; 6] = [
    [0, -1, 0],
    [0, 1, 0],
    [0, 0, -1],
    [0, 0, 1],
    [-1, 0, 0],
    [1, 0, 0],
];

/// The mod has no settings: everything it keeps is in the block entity's saved compound.
#[derive(Default)]
struct Mod;

#[mod_api::horizon_mod]
impl Hooks for Mod {
    /// Declare what the game answers for the machine (`EntityBlock` plus NeoForge's
    /// `RegisterCapabilitiesEvent`): the block entity type, the 10,000 FE buffer, the 16,000 mB
    /// drain-only tank, and the Part that ticks and rotates it.
    fn register(&self, r: &mut dyn Registrar, _cx: &RegistrationContext) {
        let block = r.block_key(BLOCK);
        let item = r.item_key(BLOCK);
        // `block_drops` has no game host, so the one item it may write to is resolved here.
        let _ = MACHINE_ITEM.set(item);
        // The item half of slice 2: a placed machine clamps what its item carried.
        r.item_part(item, MachineItem);
        // The declaration is what the retired `block_entity` hook returned: the game makes one block
        // entity for each of the type's blocks, starting from an empty compound.
        let kind = r
            .block_entity_type("water_condensator")
            .blocks(&["water_condensator"])
            .build();
        let _ = MACHINE_KIND.set(kind);
        // One Part, attached once, to the block entity type: `block_entity_part` also puts its
        // block half on every block of the type (`expand_block_entity_parts`), which is what makes
        // the block's own moments — `block_entity_ticks` and the placement rotation — reach it.
        // A `block_part` call for the same type as well attaches it twice, and the engine refuses
        // the whole package ("… is attached to … twice").
        r.block_entity_part(&kind, Machine)
            .expect("the ticker attaches to the block entity type this mod just declared");
        // Titanium's `EnergyStorageComponent(10000, 10, 20)` takes and gives up to its capacity on
        // any side; the amount lives in the compound's `energy` int.
        r.block_energy(
            &block,
            ModEnergyBuffer {
                capacity: CAPACITY_FE,
                max_insert: CAPACITY_FE,
                max_extract: CAPACITY_FE,
                insert_faces: [true; 6],
                extract_faces: [true; 6],
            },
        );
        // `SidedFluidTankComponent` with `Action.DRAIN`: every face reaches the tank for reading and
        // draining, no face may fill it — the machine fills it itself.
        let all = vec![0usize];
        let mut tanks = ModFluidTanks::default();
        tanks.tanks = vec![TANK_CAPACITY_MB];
        tanks.faces = array::from_fn(|_| all.clone());
        tanks.outputs = vec![0];
        r.block_fluids(&block, tanks);
        // The dissolution chamber (slice 5): its block entity type, container, tanks, buffer
        // and Parts, declared in one place.
        dissolution::declare(r);
        // The latex chain (slice 6): the fluid extractor and the latex processing unit.
        fluidchain::declare(r);
        // The laser drill and its ore base (slice 7), and their own recipe type below.
        laserdrill::declare(r);
        // The fluid laser base (slice 8): its tank, lens slot and tick.
        fluidbase::declare(r);
        // The mob slaughter factory (slice 9): its two tanks, its buffer and its tick.
        mobslaughter::declare(r);
        // The mob crusher (slice 11): its tank, its output container, its buffer and its tick.
        mobcrusher::declare(r);
        // The mob duplicator and its Mob Imprisonment Tool (slice 12).
        mobduplicator::declare(r);
        // The animal rancher (slice 13): its tank, its output container, its buffer and its tick.
        animalrancher::declare(r);
        // The sewage chain (slice 15): the sewer's drain-only tank and the composter's fill-only
        // tank, 12-slot output container, buffers and ticks.
        sewernet::declare(r);
        // The plant fertilizer (slice 16): its buffer, 18-slot input container and tick.
        plantnet::declare(r);
        // The plant gatherer (slice 17): its buffer, 15-slot output container and tick.
        plantgathernet::declare(r);
        // The plant sower (slice 18): its buffer, 9-slot input container and tick.
        plantsowernet::declare(r);
        // The fluid placer (slice 19): its buffer, fill-only 16,000 mB tank and tick.
        fluidplacernet::declare(r);
        // The block placer (slice 20): its buffer, 18-slot input container and tick.
        blockplacernet::declare(r);
        // The block breaker (slice 21): its buffer, 18-slot output container and tick.
        blockbreakernet::declare(r);
        // The fluid collector (slice 22): its buffer, drain-only 16,000 mB tank and tick.
        fluidcollectornet::declare(r);
        // The fluid sieving machine (slice 23): its buffer, fill-only 8,000 mB tank, five-slot
        // container and tick. Its fluid key is declared in that module.
        fluidsievingnet::declare(r);
        // The washing factory (slice 24): its buffer, two tanks, one-slot container and tick.
        // Its output fluid key is declared in that module (`meat` is already declared above).
        washingnet::declare(r);
        // The fermentation station (slice 25): its buffer, three tanks, four-way Part and tick.
        // Its input and output fluid keys (slice 24/23) and its catalyst keys (slice 5) are declared
        // already, so no new fluid key is needed — the gate was checked before any code was written.
        fermentationnet::declare(r);
        // The magma mycelial generator (slice 26, one tier of sixteen): its extract-only buffer,
        // fill-only lava tank, one-slot container and tick. Vanilla lava is already a declared key.
        magmanet::declare(r);
        // The furnace mycelial generator (slice 27, the SLOT-only tier): its extract-only buffer,
        // one fuel slot and tick. No tank, so no fuel-fluid declaration is needed.
        furnacenet::declare(r);
        // The ender mycelial generator (slice 28, the SLOT-only tier with a two-row fuel
        // table): its extract-only buffer, one fuel slot and tick. No tank.
        endernet::declare(r);
        // The explosive mycelial generator (slice 29, the SLOT-only tier with a two-row fuel
        // table at one rate): its extract-only buffer, one fuel slot and tick. No tank.
        explosivenet::declare(r);
        // The frosty mycelial generator (slice 30, the SLOT-only tier with a six-row fuel
        // table): its extract-only buffer, one fuel slot and tick. No tank.
        frostynet::declare(r);
        // The halitosis mycelial generator (slice 31, the SLOT-only tier with a one-row fuel
        // table): its extract-only buffer, one fuel slot and tick. No tank.
        halitosisnet::declare(r);
        // The pink mycelial generator (slice 32, the SLOT-only tier whose predicate is a
        // registry-path substring): its extract-only buffer, one fuel slot and tick. No tank.
        pinknet::declare(r);
        // The netherstar mycelial generator (slice 33, the SLOT-only tier with a one-row fuel
        // table at 4000 FE/t): its extract-only buffer, one fuel slot and tick. No tank.
        netherstarnet::declare(r);
        // The death mycelial generator (slice 34, the SLOT-only tier whose predicate is
        // `calculate > 0` over four fuels at one rate): its extract-only buffer, one fuel
        // slot and tick. No tank.
        deathnet::declare(r);
        // The rocket (firework) mycelial generator (slice 35, the SLOT-only tier whose
        // predicate is component presence — rocket item plus a present fireworks
        // component — with the burn pair computed from that component): its
        // extract-only buffer, one fuel slot and tick. No tank.
        fireworknet::declare(r);
        // The crimed mycelial generator (slice 36, the SLOT-only tier whose predicate is
        // `calculate > 0` over ten fuels in three rows): its extract-only buffer, one fuel
        // slot and tick. No tank.
        crimednet::declare(r);
        // The meatallurgic mycelial generator (slice 37, the dual-input tier: 250 mB of meat
        // plus one c:ingots item per 400-tick 200 FE/t burn): its extract-only buffer,
        // fill-only tank, one ingot slot and tick.
        meatallurgicnet::declare(r);
        // The culinary mycelial generator (slice 38, the SLOT-only tier whose predicate is
        // effective food-component presence, with the burn pair computed from that
        // component): its extract-only buffer, one fuel slot and tick. No tank.
        culinarynet::declare(r);
        // The potion mycelial generator (slice 39, the SLOT-only tier whose predicate is the
        // potion item classes, with the burn pair computed from the stack's potion contents):
        // its extract-only buffer, one fuel slot and tick. No tank.
        potionnet::declare(r);
        // The disenchantment mycelial generator (slice 40, the dual-slot tier: an enchanted
        // item or enchanted book in slot 0 emptied whole at burn start, its disenchanted plain
        // item landing in the empty output slot 1): its extract-only buffer, two-slot
        // container and tick. No tank.
        disenchantnet::declare(r);
        // The Mycelial Reactor (slice 50): the controller of the mycelial network, its
        // 100,000,000 FE buffer and its tick.
        reactornet::declare(r);
        // The BioReactor (slice 51): its 10,000 FE buffer, water and biofuel tanks, 9-slot
        // container and tick; declares the biofuel fluid key.
        bioreactornet::declare(r);
        // The Biofuel Generator (slice 52): its extract-only 1,000,000 FE buffer, 4,000 mB
        // biofuel tank and tick. The biofuel fluid key is already declared above.
        biofuelnet::declare(r);
        // The Pitiful Generator (slice 53): its extract-only 100,000 FE buffer, one fuel slot
        // and tick. No tank, so no fuel-fluid declaration is needed.
        pitifulnet::declare(r);
        // The Resourceful Furnace (slice 54): its buffer, drain-only essence tank, six-slot
        // container and tick. `industrialforegoing:essence` is already a declared key.
        resourcefulnet::declare(r);
        // The Sludge Refiner (slice 55): its buffer, fill-only sludge tank, fifteen-slot output
        // container and tick; declares the sludge fluid key.
        sludgenet::declare(r);
        // The animal baby separator (slice 56): its buffer, four-way Part and tick.
        separatornet::declare(r);
        // The animal feeder (slice 58): its buffer, eighteen-slot input container, four-way
        // Part and tick.
        feedernet::declare(r);
        // Its own recipe type **and** the read-only serializer for it: the game refuses a file
        // whose type has no serializer ("unregistered recipe serializer
        // industrialforegoing:dissolution_chamber", measured in game), and API 36's machine route
        // is exactly this pair — the type declared, the serializer keeping the file's JSON for the
        // mod to read through `recipes_of_type` (the game never matches it).
        r.register_recipe_type(chamber::RECIPE_TYPE);
        r.register_raw_recipe_serializer("dissolution_chamber", chamber::RECIPE_TYPE);
        // The fluid extractor's own type (API 36's machine route, as the chamber's): the
        // serializer keeps each file's JSON for `/industrialforegoing info` and the tick to read
        // through `recipes_of_type`.
        r.register_recipe_type(fluidchain::RECIPE_TYPE);
        r.register_raw_recipe_serializer("fluid_extractor", fluidchain::RECIPE_TYPE);
        // The laser drill's ore recipes (slice 7): the type an add-on's own files load
        // under (`industrialforegoingsouls` is blocked on it), kept by the same read-only
        // serializer, so the base's table can decode every file of the type.
        r.register_recipe_type(laserdrill::RECIPE_TYPE);
        r.register_raw_recipe_serializer("laser_drill_ore", laserdrill::RECIPE_TYPE);
        // The fluid base's own recipes (slice 8): the type whose three files name lava, a
        // pack's oil and this mod's ether gas, kept by the same read-only serializer.
        r.register_recipe_type(fluidbase::RECIPE_TYPE);
        r.register_raw_recipe_serializer("laser_drill_fluid", fluidbase::RECIPE_TYPE);
        // The BioReactor's display type (slice 51): upstream `IndustrialRecipeTypes.BIOREACTOR`
        // is a JEI grouping filled from the input tags, never consulted by the tile; declaring
        // it keeps add-on files of the type loadable while the machine reads its tags.
        r.register_recipe_type(bioreactor::RECIPE_TYPE);
        r.register_raw_recipe_serializer("bioreactor", bioreactor::RECIPE_TYPE);
        // The fluids its recipes name, as declared fluid keys: 26.3 has no world fluid for them
        // (there is no latex/plastic machine in this port yet), but a declared key is what lets
        // a tank hold one and the readout resolve it.
        for fluid in dissolution::DECLARED_FLUIDS {
            let _ = r.declare_fluid(fluid.strip_prefix("industrialforegoing:").unwrap_or(fluid));
        }
    }

    /// `component_types` (`RegisterDataComponentsEvent`): the one component an augment item carries,
    /// frozen before any content loads so this package's `horizon/item/` files may set it.
    /// `titanium:augments` is Titanium's `AugmentWrapper.ATTACHMENT`, the key every IF add-on
    /// (and `mifa`) puts on its addon items.
    fn component_types(&self, _context: &RegistrationContext, event: &mut ComponentTypesEvent<'_>) {
        event.types.push(AUGMENT_COMPONENT.to_owned());
        event.types.push(mobduplicator::TOOL_COMPONENT.to_owned());
    }

    /// After a level's tick pass: apply the augment seatings its right-clicks asked for. A block
    /// entity written during a tick can be overwritten by that entity's own write-back (HANDOVER
    /// §9d.10), so both the slot and the shrunk held stack are written here, never inside the tick.
    fn level_tick_post(&self, host: HostSide, event: &mut LevelTickPostEvent) {
        let HostSide::Server(host) = host else {
            return;
        };
        let dimension = event.level.dimension_id();
        let queued = take_seatings();
        let mut later = Vec::new();
        for seat in queued {
            if seat.dimension != dimension {
                later.push(seat);
                continue;
            }
            seat_augment(host, event.level, &seat);
        }
        if !later.is_empty() {
            queue_seatings(later);
        }
        // The generators' neighbour push, for the same reason the seating is here: the tick's
        // own write-back is done, and the generator is back in the world.
        let queued = take_pushes();
        let mut later = Vec::new();
        for push in queued {
            if push.dimension != dimension {
                later.push(push);
                continue;
            }
            push_energy(host, event.level, push);
        }
        if !later.is_empty() {
            queue_pushes(later);
        }
    }

    /// `BlockDropsEvent`: a broken machine's own item carries the machine's FE, water and bar, so
    /// placing it puts them back. The pin applies `minecraft:block_entity_data` to the new block
    /// entity before the block is placed, which is how a vanilla chest keeps its contents; upstream
    /// copies the block entity onto the drop the same way. An empty machine's item stays plain.
    fn block_drops(&self, level: &dyn LevelHost, event: &mut BlockDropsEvent<'_>) -> Flow {
        let Some(block) = level.state_block(event.state) else {
            return Flow::Continue;
        };
        // Explosions have already removed the block entity, so only a break that still holds it
        // (a player's, a mob's) can carry the contents.
        let Some(entity) = event.block_entity else {
            return Flow::Continue;
        };
        let Some(saved) = level.block_entity_data(entity) else {
            return Flow::Continue;
        };
        let (carries, item, patch) = if block == dissolution::BLOCK {
            (
                dissolution::has_contents(&saved),
                dissolution::item(),
                dissolution::carried_patch(&saved),
            )
        } else if block == BLOCK {
            (
                has_contents(&saved),
                MACHINE_ITEM.get().copied(),
                carried_patch(BLOCK_ENTITY_TYPE_ID, &saved),
            )
        } else if block == fluidchain::EXTRACTOR_BLOCK {
            let id = fluidchain::EXTRACTOR_BLOCK;
            (
                fluidchain::has_contents(id, &saved),
                fluidchain::item(id),
                fluidchain::carried_patch(id, &saved),
            )
        } else if block == fluidchain::UNIT_BLOCK {
            let id = fluidchain::UNIT_BLOCK;
            (
                fluidchain::has_contents(id, &saved),
                fluidchain::item(id),
                fluidchain::carried_patch(id, &saved),
            )
        } else if block == laserdrill::DRILL_BLOCK || block == laserdrill::BASE_BLOCK {
            (
                laserdrill::has_contents(block, &saved),
                laserdrill::item(block),
                laserdrill::carried_patch(block, &saved),
            )
        } else if block == fluidbase::BLOCK {
            (
                fluidbase::has_contents(&saved),
                fluidbase::item(),
                fluidbase::carried_patch(&saved),
            )
        } else if block == mobslaughter::BLOCK {
            (
                mobslaughter::has_contents(&saved),
                mobslaughter::item(),
                mobslaughter::carried_patch(&saved),
            )
        } else if block == mobcrusher::BLOCK {
            (
                mobcrusher::has_contents(&saved),
                mobcrusher::item(),
                mobcrusher::carried_patch(&saved),
            )
        } else if block == mobduplicator::BLOCK {
            (
                mobduplicator::has_contents(&saved),
                mobduplicator::item(),
                mobduplicator::carried_patch(&saved),
            )
        } else if block == animalrancher::BLOCK {
            (
                animalrancher::has_contents(&saved),
                animalrancher::item(),
                animalrancher::carried_patch(&saved),
            )
        } else if block == separatornet::BLOCK {
            (
                separatornet::has_contents(&saved),
                separatornet::item(),
                separatornet::carried_patch(&saved),
            )
        } else if block == feedernet::BLOCK {
            (
                feedernet::has_contents(&saved),
                feedernet::item(),
                feedernet::carried_patch(&saved),
            )
        } else if block == sewernet::BLOCK || block == sewernet::COMPOSTER_BLOCK {
            (
                sewernet::has_contents(block, &saved),
                sewernet::item(block),
                sewernet::carried_patch(block, &saved),
            )
        } else if block == plantnet::BLOCK {
            (
                plantnet::has_contents(&saved),
                plantnet::item(),
                plantnet::carried_patch(&saved),
            )
        } else if block == plantgathernet::BLOCK {
            (
                plantgathernet::has_contents(&saved),
                plantgathernet::item(),
                plantgathernet::carried_patch(&saved),
            )
        } else if block == plantsowernet::BLOCK {
            (
                plantsowernet::has_contents(&saved),
                plantsowernet::item(),
                plantsowernet::carried_patch(&saved),
            )
        } else if block == fluidplacernet::BLOCK {
            (
                fluidplacernet::has_contents(&saved),
                fluidplacernet::item(),
                fluidplacernet::carried_patch(&saved),
            )
        } else if block == blockplacernet::BLOCK {
            (
                blockplacernet::has_contents(&saved),
                blockplacernet::item(),
                blockplacernet::carried_patch(&saved),
            )
        } else if block == blockbreakernet::BLOCK {
            (
                blockbreakernet::has_contents(&saved),
                blockbreakernet::item(),
                blockbreakernet::carried_patch(&saved),
            )
        } else if block == fluidcollectornet::BLOCK {
            (
                fluidcollectornet::has_contents(&saved),
                fluidcollectornet::item(),
                fluidcollectornet::carried_patch(&saved),
            )
        } else if block == fluidsievingnet::BLOCK {
            (
                fluidsievingnet::has_contents(&saved),
                fluidsievingnet::item(),
                fluidsievingnet::carried_patch(&saved),
            )
        } else if block == washingnet::BLOCK {
            (
                washingnet::has_contents(&saved),
                washingnet::item(),
                washingnet::carried_patch(&saved),
            )
        } else if block == fermentationnet::BLOCK {
            (
                fermentationnet::has_contents(&saved),
                fermentationnet::item(),
                fermentationnet::carried_patch(&saved),
            )
        } else if block == magmanet::BLOCK {
            (
                magmanet::has_contents(&saved),
                magmanet::item(),
                magmanet::carried_patch(&saved),
            )
        } else if block == furnacenet::BLOCK {
            (
                furnacenet::has_contents(&saved),
                furnacenet::item(),
                furnacenet::carried_patch(&saved),
            )
        } else if block == endernet::BLOCK {
            (
                endernet::has_contents(&saved),
                endernet::item(),
                endernet::carried_patch(&saved),
            )
        } else if block == explosivenet::BLOCK {
            (
                explosivenet::has_contents(&saved),
                explosivenet::item(),
                explosivenet::carried_patch(&saved),
            )
        } else if block == frostynet::BLOCK {
            (
                frostynet::has_contents(&saved),
                frostynet::item(),
                frostynet::carried_patch(&saved),
            )
        } else if block == halitosisnet::BLOCK {
            (
                halitosisnet::has_contents(&saved),
                halitosisnet::item(),
                halitosisnet::carried_patch(&saved),
            )
        } else if block == pinknet::BLOCK {
            (
                pinknet::has_contents(&saved),
                pinknet::item(),
                pinknet::carried_patch(&saved),
            )
        } else if block == netherstarnet::BLOCK {
            (
                netherstarnet::has_contents(&saved),
                netherstarnet::item(),
                netherstarnet::carried_patch(&saved),
            )
        } else if block == deathnet::BLOCK {
            (
                deathnet::has_contents(&saved),
                deathnet::item(),
                deathnet::carried_patch(&saved),
            )
        } else if block == fireworknet::BLOCK {
            (
                fireworknet::has_contents(&saved),
                fireworknet::item(),
                fireworknet::carried_patch(&saved),
            )
        } else if block == crimednet::BLOCK {
            (
                crimednet::has_contents(&saved),
                crimednet::item(),
                crimednet::carried_patch(&saved),
            )
        } else if block == meatallurgicnet::BLOCK {
            (
                meatallurgicnet::has_contents(&saved),
                meatallurgicnet::item(),
                meatallurgicnet::carried_patch(&saved),
            )
        } else if block == culinarynet::BLOCK {
            (
                culinarynet::has_contents(&saved),
                culinarynet::item(),
                culinarynet::carried_patch(&saved),
            )
        } else if block == potionnet::BLOCK {
            (
                potionnet::has_contents(&saved),
                potionnet::item(),
                potionnet::carried_patch(&saved),
            )
        } else if block == disenchantnet::BLOCK {
            (
                disenchantnet::has_contents(&saved),
                disenchantnet::item(),
                disenchantnet::carried_patch(&saved),
            )
        } else if block == reactornet::BLOCK {
            (
                reactornet::has_contents(&saved),
                reactornet::item(),
                reactornet::carried_patch(&saved),
            )
        } else if block == bioreactornet::BLOCK {
            (
                bioreactornet::has_contents(&saved),
                bioreactornet::item(),
                bioreactornet::carried_patch(&saved),
            )
        } else if block == biofuelnet::BLOCK {
            (
                biofuelnet::has_contents(&saved),
                biofuelnet::item(),
                biofuelnet::carried_patch(&saved),
            )
        } else if block == pitifulnet::BLOCK {
            (
                pitifulnet::has_contents(&saved),
                pitifulnet::item(),
                pitifulnet::carried_patch(&saved),
            )
        } else if block == resourcefulnet::BLOCK {
            (
                resourcefulnet::has_contents(&saved),
                resourcefulnet::item(),
                resourcefulnet::carried_patch(&saved),
            )
        } else if block == sludgenet::BLOCK {
            (
                sludgenet::has_contents(&saved),
                sludgenet::item(),
                sludgenet::carried_patch(&saved),
            )
        } else {
            return Flow::Continue;
        };
        // A kill whose reward is still queued when its machine breaks belongs to no machine any
        // more: the loot rides on this break's drop list and the experience on its orbs, rather
        // than waiting for whatever is placed here next.
        if block == mobcrusher::BLOCK
            && let Some(machine) = mobcrusher::machine_in(&saved)
        {
            let (stacks, points) = mobcrusher::take_pending(machine);
            let position = [
                f64::from(event.pos.x) + 0.5,
                f64::from(event.pos.y) + 0.5,
                f64::from(event.pos.z) + 0.5,
            ];
            for stack in stacks {
                event
                    .drops
                    .push(mod_api::ItemDrop::new(stack, position, [0.0, 0.0, 0.0], 10));
            }
            if points > 0 {
                event.experience = event
                    .experience
                    .saturating_add(u32::try_from(points).unwrap_or(u32::MAX));
            }
        }
        if !carries {
            return Flow::Continue;
        }
        let Some(item) = item else {
            return Flow::Continue;
        };
        for drop in event.drops.iter_mut() {
            if drop.stack.item() == item {
                let _ = drop.stack.apply_components(&patch);
            }
        }
        Flow::Continue
    }

    /// `LivingDropsEvent`: a mob the mob crusher just killed drops its whole list into the
    /// machine's output container instead of the world (upstream's
    /// `ItemHandlerHelper.insertItem(this.output, …)`), which is why the crusher's harvest is its
    /// own tick's write and not this hook's. Only a death this package's crusher caused is taken:
    /// every other mob's drops pass untouched.
    fn living_drops(&self, _host: &mut dyn ServerHost, event: &mut LivingDropsEvent<'_>) -> Flow {
        let Some(attempt) = mobcrusher::attempt_for(event.entity) else {
            return Flow::Continue;
        };
        let stacks: Vec<ItemStack> = std::mem::take(event.drops)
            .into_iter()
            .map(|drop| drop.stack)
            .collect();
        mobcrusher::queue_loot(attempt.machine, &attempt.dimension, attempt.pos, stacks);
        Flow::Cancel
    }

    /// `LivingExperienceDropEvent`: the crusher's kill turns the victim's experience into essence
    /// — 20 mB a point into its 32,000 mB tank — and no orbs spawn. Upstream's
    /// `getExperienceReward(level, fakePlayer) * 20` is the same arithmetic on the same points.
    ///
    /// At this pin `living_experience_drop` fires **before** `living_drops` (the SDK pins that
    /// order), so this hook only peeks at the attempt — removing it here made the loot hook find
    /// no machine and the cow's drops fell on the floor (hosted run 51709509091 phase CO).
    fn living_experience_drop(
        &self,
        _host: &mut dyn ServerHost,
        event: &mut LivingExperienceDropEvent<'_>,
    ) -> Flow {
        let Some(attempt) = mobcrusher::attempt_for(event.entity) else {
            return Flow::Continue;
        };
        if event.amount <= 0 {
            return Flow::Continue;
        }
        mobcrusher::queue_gain(
            attempt.machine,
            &attempt.dimension,
            attempt.pos,
            event.amount,
        );
        Flow::Cancel
    }

    /// The harness commands (`RegisterCommandsEvent`). Upstream has none: they exist so a machine can
    /// be read and set without its GUI (precedent: `/powah info|set`, `/charginggadgets energy`).
    fn register_commands(&self, _host: &mut dyn ServerHost, event: &mut RegisterCommandsEvent<'_>) {
        event
            .commands
            .push(Command::new("industrialforegoing info <pos:block_pos>"));
        for usage in [
            "industrialforegoing energy <pos:block_pos> <amount:integer>",
            "industrialforegoing water <pos:block_pos> <amount:integer>",
            "industrialforegoing progress <pos:block_pos> <ticks:integer>",
            "industrialforegoing drain <pos:block_pos> <amount:integer>",
            "industrialforegoing fill <pos:block_pos> <fluid:word> <amount:integer>",
            "industrialforegoing fluid <pos:block_pos> <fluid:word> <amount:integer>",
            "industrialforegoing extraction <pos:block_pos> <hits:integer>",
            "industrialforegoing roll <pos:block_pos> <value:number>",
            "industrialforegoing depth <pos:block_pos> <y:integer>",
            "industrialforegoing essence <pos:block_pos> <amount:integer>",
            "industrialforegoing milk <pos:block_pos> <amount:integer>",
            "industrialforegoing draws <pos:block_pos> <wool:integer> <dye:integer>",
            "industrialforegoing mode <pos:block_pos> <adults:integer>",
            "industrialforegoing sewage <pos:block_pos> <amount:integer>",
            "industrialforegoing biofuel <pos:block_pos> <amount:integer>",
            "industrialforegoing sludge <pos:block_pos> <amount:integer>",
            "industrialforegoing pick <pos:block_pos> <index:integer>",
        ] {
            event.commands.push(Command::op(usage, 2));
        }
    }

    /// The bodies of those commands (`run_mod_command`), on the typed invocation: the dispatcher has
    /// already parsed and resolved every argument, so nothing here splits a line.
    fn run_mod_command(
        &self,
        host: &mut dyn ServerHost,
        event: &mut RunModCommandEvent<'_>,
    ) -> Flow {
        let invocation = event.command;
        if invocation.literals.first().map(String::as_str) != Some(COMMAND) {
            return Flow::Continue;
        }
        let Some(sub) = invocation.literals.get(1).map(String::as_str) else {
            say(
                host,
                "usage: /industrialforegoing info|energy|water|progress|drain ...",
            );
            return Flow::Cancel;
        };
        let Some(pos) = block_pos(invocation) else {
            say(host, &usage(sub));
            return Flow::Cancel;
        };
        // The latex chain (slice 6) first: its two machines take the same harness commands, with
        // their own readouts and their own tank order.
        if let Some(block) = current_block(host, pos)
            && (block == fluidchain::EXTRACTOR_BLOCK || block == fluidchain::UNIT_BLOCK)
        {
            latex_command(host, invocation, pos, &block, sub);
            return Flow::Cancel;
        }
        // The laser drill and its ore base (slice 7): their own readouts and setters.
        if let Some(block) = current_block(host, pos)
            && (block == laserdrill::DRILL_BLOCK
                || block == laserdrill::BASE_BLOCK
                || block == fluidbase::BLOCK)
        {
            laser_command(host, invocation, pos, &block, sub);
            return Flow::Cancel;
        }
        // The mob slaughter factory (slice 9): its own readout, setters and drain.
        if current_block(host, pos).as_deref() == Some(mobslaughter::BLOCK) {
            slaughter_command(host, invocation, pos, sub);
            return Flow::Cancel;
        }
        // The mob crusher (slice 11): its own readout, setters and drain.
        if current_block(host, pos).as_deref() == Some(mobcrusher::BLOCK) {
            crusher_command(host, invocation, pos, sub);
            return Flow::Cancel;
        }
        // The mob duplicator (slice 12): its own readout, setters and essence.
        if current_block(host, pos).as_deref() == Some(mobduplicator::BLOCK) {
            duplicator_command(host, invocation, pos, sub);
            return Flow::Cancel;
        }
        // The animal rancher (slice 13): its own readout, setters and pinned draws.
        if current_block(host, pos).as_deref() == Some(animalrancher::BLOCK) {
            rancher_command(host, invocation, pos, sub);
            return Flow::Cancel;
        }
        // The animal baby separator (slice 56): its own readout, setters and mode.
        if current_block(host, pos).as_deref() == Some(separatornet::BLOCK) {
            separator_command(host, invocation, pos, sub);
            return Flow::Cancel;
        }
        // The animal feeder (slice 58): its own readout and setters.
        if current_block(host, pos).as_deref() == Some(feedernet::BLOCK) {
            feeder_command(host, invocation, pos, sub);
            return Flow::Cancel;
        }
        // The sewage chain (slice 15): the sewer and composter readouts and setters.
        if let Some(block) = current_block(host, pos)
            && (block == sewernet::BLOCK || block == sewernet::COMPOSTER_BLOCK)
        {
            sewage_command(host, invocation, pos, &block, sub);
            return Flow::Cancel;
        }
        // The plant fertilizer (slice 16): its own readout and FE/bar setters.
        if current_block(host, pos).as_deref() == Some(plantnet::BLOCK) {
            plantfert_command(host, invocation, pos, sub);
            return Flow::Cancel;
        }
        // The plant gatherer (slice 17): its own readout and FE/bar setters.
        if current_block(host, pos).as_deref() == Some(plantgathernet::BLOCK) {
            plantgather_command(host, invocation, pos, sub);
            return Flow::Cancel;
        }
        // The plant sower (slice 18): its own readout and FE/bar setters.
        if current_block(host, pos).as_deref() == Some(plantsowernet::BLOCK) {
            plantsower_command(host, invocation, pos, sub);
            return Flow::Cancel;
        }
        // The fluid placer (slice 19): its own readout, FE/bar setters and tank seed.
        if current_block(host, pos).as_deref() == Some(fluidplacernet::BLOCK) {
            fluidplacer_command(host, invocation, pos, sub);
            return Flow::Cancel;
        }
        // The block placer (slice 20): its own readout and FE/bar setters.
        if current_block(host, pos).as_deref() == Some(blockplacernet::BLOCK) {
            blockplacer_command(host, invocation, pos, sub);
            return Flow::Cancel;
        }
        // The block breaker (slice 21): its own readout and FE/bar setters.
        if current_block(host, pos).as_deref() == Some(blockbreakernet::BLOCK) {
            blockbreaker_command(host, invocation, pos, sub);
            return Flow::Cancel;
        }
        // The fluid collector (slice 22): its own readout and FE/bar setters.
        if current_block(host, pos).as_deref() == Some(fluidcollectornet::BLOCK) {
            fluidcollector_command(host, invocation, pos, sub);
            return Flow::Cancel;
        }
        // The fluid sieving machine (slice 23): its readout, FE/bar setters and tank seed.
        if current_block(host, pos).as_deref() == Some(fluidsievingnet::BLOCK) {
            fluidsieving_command(host, invocation, pos, sub);
            return Flow::Cancel;
        }
        // The washing factory (slice 24): its readout, FE/bar setters and `meat` tank seed.
        if current_block(host, pos).as_deref() == Some(washingnet::BLOCK) {
            washing_command(host, invocation, pos, sub);
            return Flow::Cancel;
        }
        // The fermentation station (slice 25): its readout, FE/bar setters and tank seed.
        if current_block(host, pos).as_deref() == Some(fermentationnet::BLOCK) {
            fermentation_command(host, invocation, pos, sub);
            return Flow::Cancel;
        }
        // The magma mycelial generator (slice 26): its readout, FE/bar setters and lava seed.
        if current_block(host, pos).as_deref() == Some(magmanet::BLOCK) {
            magma_command(host, invocation, pos, sub);
            return Flow::Cancel;
        }
        // The furnace mycelial generator (slice 27): its readout and FE/bar setters.
        if current_block(host, pos).as_deref() == Some(furnacenet::BLOCK) {
            furnace_command(host, invocation, pos, sub);
            return Flow::Cancel;
        }
        // The ender mycelial generator (slice 28): its readout and FE/bar setters.
        if current_block(host, pos).as_deref() == Some(endernet::BLOCK) {
            ender_command(host, invocation, pos, sub);
            return Flow::Cancel;
        }
        // The explosive mycelial generator (slice 29): its readout and FE/bar setters.
        if current_block(host, pos).as_deref() == Some(explosivenet::BLOCK) {
            explosive_command(host, invocation, pos, sub);
            return Flow::Cancel;
        }
        // The frosty mycelial generator (slice 30): its readout and FE/bar setters.
        if current_block(host, pos).as_deref() == Some(frostynet::BLOCK) {
            frosty_command(host, invocation, pos, sub);
            return Flow::Cancel;
        }
        // The halitosis mycelial generator (slice 31): its readout and FE/bar setters.
        if current_block(host, pos).as_deref() == Some(halitosisnet::BLOCK) {
            halitosis_command(host, invocation, pos, sub);
            return Flow::Cancel;
        }
        // The pink mycelial generator (slice 32): its readout and FE/bar setters.
        if current_block(host, pos).as_deref() == Some(pinknet::BLOCK) {
            pink_command(host, invocation, pos, sub);
            return Flow::Cancel;
        }
        // The netherstar mycelial generator (slice 33): its readout and FE/bar setters.
        if current_block(host, pos).as_deref() == Some(netherstarnet::BLOCK) {
            netherstar_command(host, invocation, pos, sub);
            return Flow::Cancel;
        }
        // The death mycelial generator (slice 34): its readout and FE/bar setters.
        if current_block(host, pos).as_deref() == Some(deathnet::BLOCK) {
            death_command(host, invocation, pos, sub);
            return Flow::Cancel;
        }
        // The rocket mycelial generator (slice 35): its readout and FE/bar setters.
        if current_block(host, pos).as_deref() == Some(fireworknet::BLOCK) {
            firework_command(host, invocation, pos, sub);
            return Flow::Cancel;
        }
        // The crimed mycelial generator (slice 36): its readout and FE/bar setters.
        if current_block(host, pos).as_deref() == Some(crimednet::BLOCK) {
            crimed_command(host, invocation, pos, sub);
            return Flow::Cancel;
        }
        // The meatallurgic mycelial generator (slice 37): its readout and FE/bar/fluid setters.
        if current_block(host, pos).as_deref() == Some(meatallurgicnet::BLOCK) {
            meatallurgic_command(host, invocation, pos, sub);
            return Flow::Cancel;
        }
        // The culinary mycelial generator (slice 38): its readout and FE/bar setters.
        if current_block(host, pos).as_deref() == Some(culinarynet::BLOCK) {
            culinary_command(host, invocation, pos, sub);
            return Flow::Cancel;
        }
        // The potion mycelial generator (slice 39): its readout and FE/bar setters.
        if current_block(host, pos).as_deref() == Some(potionnet::BLOCK) {
            potion_command(host, invocation, pos, sub);
            return Flow::Cancel;
        }
        // The disenchantment mycelial generator (slice 40): its readout and FE/bar setters.
        if current_block(host, pos).as_deref() == Some(disenchantnet::BLOCK) {
            disenchant_command(host, invocation, pos, sub);
            return Flow::Cancel;
        }
        // The Mycelial Reactor (slice 50): its readout and FE/bar setters.
        if current_block(host, pos).as_deref() == Some(reactornet::BLOCK) {
            reactor_command(host, invocation, pos, sub);
            return Flow::Cancel;
        }
        // The BioReactor (slice 51): its readout, FE/bar setters and water/biofuel tank seeds.
        if current_block(host, pos).as_deref() == Some(bioreactornet::BLOCK) {
            bioreactor_command(host, invocation, pos, sub);
            return Flow::Cancel;
        }
        // The Biofuel Generator (slice 52): its readout, FE/bar setters and biofuel tank seed.
        if current_block(host, pos).as_deref() == Some(biofuelnet::BLOCK) {
            biofuel_command(host, invocation, pos, sub);
            return Flow::Cancel;
        }
        // The Pitiful Generator (slice 53): its readout and FE/bar setters.
        if current_block(host, pos).as_deref() == Some(pitifulnet::BLOCK) {
            pitiful_command(host, invocation, pos, sub);
            return Flow::Cancel;
        }
        // The Resourceful Furnace (slice 54): its readout, FE/bar setters, tank seed and drain.
        if current_block(host, pos).as_deref() == Some(resourcefulnet::BLOCK) {
            resourceful_command(host, invocation, pos, sub);
            return Flow::Cancel;
        }
        // The Sludge Refiner (slice 55): its readout, FE/bar setters, tank seed and pinned draw.
        if current_block(host, pos).as_deref() == Some(sludgenet::BLOCK) {
            sludge_command(host, invocation, pos, sub);
            return Flow::Cancel;
        }
        if sub == "fluid" {
            let Some(fluid) = string(invocation, "fluid") else {
                say(host, &usage(sub));
                return Flow::Cancel;
            };
            let Some(amount) = integer(invocation, "amount") else {
                say(host, &usage(sub));
                return Flow::Cancel;
            };
            let fluid = qualify_fluid(fluid);
            dissolution::set_fluid(host, pos, &fluid, amount);
            return Flow::Cancel;
        }
        match sub {
            "info" => {
                let line = match current_block(host, pos).as_deref() {
                    Some(dissolution::BLOCK) => dissolution::readout(host, pos),
                    _ => readout(host, pos),
                };
                say(host, &line);
            }
            "energy" | "water" | "progress" => {
                let (argument, full, unit, field) = match sub {
                    "energy" => ("amount", CAPACITY_FE, "FE", Field::Int(KEY_ENERGY)),
                    "water" => ("amount", TANK_CAPACITY_MB, "mB of water", Field::Tank),
                    _ => (
                        "ticks",
                        MAX_PROGRESS,
                        "ticks of bar",
                        Field::Int(KEY_PROGRESS),
                    ),
                };
                let Some(value) = integer(invocation, argument) else {
                    say(host, &usage(sub));
                    return Flow::Cancel;
                };
                let chamber = current_block(host, pos).as_deref() == Some(dissolution::BLOCK);
                if chamber {
                    // The chamber's bar is its recipe's, and its buffer the same 10,000 FE.
                    let (full, unit) = match sub {
                        "energy" => (CAPACITY_FE, "FE"),
                        "progress" => (i32::MAX, "ticks of bar"),
                        _ => (TANK_CAPACITY_MB, "mB of water"),
                    };
                    let value = value.clamp(0, full);
                    let key = if sub == "water" {
                        KEY_PROGRESS
                    } else {
                        field_key(field)
                    };
                    let changed = dissolution::set_int(host, pos, key, value);
                    say(
                        host,
                        &if changed {
                            format!("Dissolution Chamber at {pos:?}: {value}/{full} {unit}.")
                        } else {
                            format!("{pos:?} is not a dissolution chamber.")
                        },
                    );
                    return Flow::Cancel;
                }
                let value = value.clamp(0, full);
                let changed = set(host, pos, field, value);
                say(
                    host,
                    &if changed {
                        format!("Water Condensator at {pos:?}: {value}/{full} {unit}.")
                    } else {
                        format!("{pos:?} is not a water condensator.")
                    },
                );
            }
            "drain" => drain(host, invocation, pos),
            _ => say(host, &usage(sub)),
        }
        Flow::Cancel
    }
}

/// The machine's Part, attached to the block (whether it ticks, and the state a placement takes) and
/// to the block entity type (the server tick). The game asks a Part only for the objects it is
/// attached to, so none of these methods has to check that the object is this machine.
struct Machine;

#[mod_api::horizon_part]
impl BlockPart for Machine {
    /// A placed machine faces its placer (`RotationType.FOUR_WAY` with the four `subfacing` values).
    fn state_for_placement(
        &self,
        level: &dyn LevelHost,
        event: &mut StateForPlacementEvent<'_>,
    ) -> Option<Option<BlockState>> {
        let faced =
            level.state_with_property(event.state, SUBFACING, placement_facing(event.context)?)?;
        Some(Some(faced))
    }

    /// `AddonItem.useOn`: right-clicking the machine with an addon seats one in the first empty
    /// augment slot and takes one from the hand. The game asks a block's Part only for that block,
    /// so this never fires for another machine; a stack without `titanium:augments` passes, as
    /// `canAcceptAugment` refuses it and upstream falls through to the item.
    ///
    /// The seating is queued, not written here: the write lands in [`Mod::level_tick_post`]. The
    /// click is consumed either way, as upstream answers `CONSUME_PARTIAL` once it seats and the
    /// machine has nothing else to use; a refused second augment simply changes nothing.
    fn use_item_on(
        &self,
        host: &mut dyn ServerHost,
        event: &mut UseItemOnEvent<'_>,
    ) -> Option<InteractionResult> {
        seat_from_click(host, event)
    }
}

/// `AddonItem.useOn` for every machine of this package: right-clicking it with an addon queues a
/// seating for the level's `level_tick_post` and consumes the click. A stack without
/// `titanium:augments` passes through, as `canAcceptAugment` refuses it and upstream falls through
/// to the item.
pub(crate) fn seat_from_click(
    host: &mut dyn ServerHost,
    event: &mut UseItemOnEvent<'_>,
) -> Option<InteractionResult> {
    let click = event.click;
    let stack = click.stack?;
    let component = augment_component(&*host, stack)?;
    let augment = decode_augment(&component)?;
    queue_seatings(vec![Seating {
        player: click.player,
        dimension: click.dimension.key().id(),
        pos: click.pos,
        hand: click.hand,
        stack: stack.clone(),
        kind: augment.kind,
        component,
    }]);
    Some(InteractionResult::Consume)
}

#[mod_api::horizon_part]
impl BlockEntityPart for Machine {
    /// The machine ticks on the server (`EntityBlock.getTicker`).
    fn block_entity_ticks(&self, _host: &dyn Host, event: &mut BlockEntityTicksEvent<'_>) {
        event.ticks = true;
    }

    /// One server tick: count the bar down, and at zero pass the water sources beside it to the pure
    /// attempt, then write back what changed. The view's write-back is checked: the default reply
    /// (`Changed`) keeps the edits and marks the chunk, so nothing here calls `setChanged`.
    fn block_entity_tick(&self, host: &mut dyn ServerHost, event: &mut BlockEntityTickEvent<'_>) {
        let pos = event.pos;
        let mut machine = Condensator::from_saved(
            read_int(&event.entity.nbt, KEY_ENERGY),
            read_tank(&event.entity.nbt),
            read_progress(&event.entity.nbt),
        );
        let before = (machine.energy, machine.water_mb, machine.progress);
        machine.tick_with_augments(water_sources(host, pos), read_augments(&event.entity.nbt));
        if machine.energy != before.0 {
            write_int(&mut event.entity.nbt, KEY_ENERGY, machine.energy);
        }
        if machine.water_mb != before.1 {
            write_tank(&mut event.entity.nbt, machine.water_mb);
        }
        if machine.progress != before.2 {
            write_int(&mut event.entity.nbt, KEY_PROGRESS, machine.progress);
        }
    }
}

/// The machine's item (slice 2): the drop carries the contents, and placing it clamps them back to
/// the capacities. The game asks a Part only for the item it is attached to.
struct MachineItem;

#[mod_api::horizon_part]
impl ItemPart for MachineItem {
    /// A placed machine takes the numbers its item carried — vanilla merged the item's
    /// `minecraft:block_entity_data` into the new block entity before this runs — and out-of-range
    /// values are clamped to the three capacities, as upstream's components clamp on load.
    fn on_block_placed_by(&self, host: &mut dyn ServerHost, event: &mut OnBlockPlacedByEvent<'_>) {
        let Some(player) = event.placer else {
            return;
        };
        let Some(level) = player.level(&*host) else {
            return;
        };
        let Some(entity) = host.block_entity(level, event.pos) else {
            return;
        };
        let Some(saved) = entity.data(&*host) else {
            return;
        };
        let Some(patch) = clamp_patch(&saved) else {
            return;
        };
        let _ = entity.merge_data(host, patch);
    }
}

/// The `facing` a `SIX_WAY` block takes when a placer with `yaw`/`pitch` places it: Titanium's
/// `getNearestLookingDirection().getOpposite()` — the block faces its placer, so a placer
/// looking down gives `up`, and the horizontal quarters are [`facing_for_yaw`]'s.
pub(crate) fn facing_for_placement(yaw: f32, pitch: f32) -> &'static str {
    if pitch > 40.0 {
        "up"
    } else if pitch < -40.0 {
        "down"
    } else {
        facing_for_yaw(yaw)
    }
}

/// The water source blocks on the six sides of `pos` (`getWaterSources`: a `FluidState.isSource`,
/// which for water is the still, non-falling state — the block registry's default `minecraft:water`
/// state; flowing water and a waterlogged block's water are not).
fn water_sources(host: &mut dyn ServerHost, pos: [i32; 3]) -> u32 {
    let Some(level) = host.level(host.dimension()) else {
        return 0;
    };
    // Compare against the resolved default water state: a flowing neighbour has a different
    // `level` property, and a solid block that still holds a fluid layer is not a water block.
    // (The pin's FluidState answer counts fluid in stone cells, so it is not the jar's block test.)
    let Some(water) = host.block_state_id(WATER) else {
        return 0;
    };
    SIDES
        .iter()
        .filter(|[dx, dy, dz]| {
            level.block_state(&*host, [pos[0] + dx, pos[1] + dy, pos[2] + dz]) == Some(water)
        })
        .count() as u32
}

/// The horizontal `subfacing` a machine takes when a placer with `yaw` places it: Titanium's
/// `FOUR_WAY` turns the block toward the placer.
pub(crate) fn facing_for_yaw(yaw: f32) -> &'static str {
    let quarter = ((f64::from(yaw) / 90.0 + 0.5).floor() as i64 & 3) as u8;
    match quarter {
        0 => "north",
        1 => "east",
        2 => "south",
        _ => "west",
    }
}

/// The horizontal `subfacing` a placement takes: a player's yaw, or a directional placer's
/// own direction (`PlacementSource`, which replaced the context's bare yaw/pitch fields at
/// c666da0). `None` when the source has no horizontal facing (a dispenser aimed up or down).
pub(crate) fn placement_facing(context: &mod_api::PlacementContext) -> Option<&'static str> {
    match context.source {
        mod_api::PlacementSource::Player { yaw, .. } => Some(facing_for_yaw(yaw)),
        mod_api::PlacementSource::Directional { direction } => horizontal_name(direction),
        _ => None,
    }
}

/// [`placement_facing`] for a six-way property: a player looking steeply up or down places
/// `up`/`down` ([`facing_for_placement`]), and a directional placer carries its own axis.
pub(crate) fn placement_facing_6(context: &mod_api::PlacementContext) -> Option<&'static str> {
    match context.source {
        mod_api::PlacementSource::Player { yaw, pitch, .. } => {
            Some(facing_for_placement(yaw, pitch))
        }
        mod_api::PlacementSource::Directional { direction } => Some(direction_name(direction)),
        _ => None,
    }
}

/// A direction's property name, all six.
fn direction_name(direction: mod_api::Direction) -> &'static str {
    match direction {
        mod_api::Direction::Down => "down",
        mod_api::Direction::Up => "up",
        mod_api::Direction::North => "north",
        mod_api::Direction::South => "south",
        mod_api::Direction::West => "west",
        mod_api::Direction::East => "east",
    }
}

/// A direction's horizontal property name: the four-way `subfacing` properties take no
/// `up`/`down`.
fn horizontal_name(direction: mod_api::Direction) -> Option<&'static str> {
    match direction_name(direction) {
        "up" | "down" => None,
        name => Some(name),
    }
}

// ---------------------------------------------------------------------------
// The `/industrialforegoing` commands
// ---------------------------------------------------------------------------

/// The usage line for `sub`, as a player who mistyped it is told.
fn usage(sub: &str) -> String {
    match sub {
        "info" => "usage: /industrialforegoing info <x> <y> <z>".to_owned(),
        "progress" => "usage: /industrialforegoing progress <x> <y> <z> <ticks>".to_owned(),
        "fluid" => "usage: /industrialforegoing fluid <x> <y> <z> <fluid> <amount>".to_owned(),
        "fill" => "usage: /industrialforegoing fill <x> <y> <z> <fluid> <amount>".to_owned(),
        "extraction" => "usage: /industrialforegoing extraction <x> <y> <z> <hits>".to_owned(),
        "roll" => "usage: /industrialforegoing roll <x> <y> <z> <0..1>".to_owned(),
        "milk" => "usage: /industrialforegoing milk <x> <y> <z> <mB>".to_owned(),
        "draws" => "usage: /industrialforegoing draws <x> <y> <z> <wool 0..2> <dye 0|1>".to_owned(),
        "mode" => "usage: /industrialforegoing mode <x> <y> <z> <0 babies|1 adults>".to_owned(),
        "depth" => "usage: /industrialforegoing depth <x> <y> <z> <mining y>".to_owned(),
        other => format!("usage: /industrialforegoing {other} <x> <y> <z> <amount>"),
    }
}

/// One feedback line to the command's source, vanilla's silence and track-output rules included.
pub(crate) fn say(host: &mut dyn ServerHost, line: &str) {
    let _ = host.commands().feedback(Text::literal(line));
}

/// The `pos` argument every usage starts with.
fn block_pos(invocation: &CommandInvocation) -> Option<[i32; 3]> {
    match invocation.argument("pos")? {
        CommandArgumentValue::BlockPos(pos) => Some(*pos),
        _ => None,
    }
}

/// The integer argument `name`.
fn integer(invocation: &CommandInvocation, name: &str) -> Option<i32> {
    match invocation.argument(name)? {
        CommandArgumentValue::Integer(value) => Some(*value),
        _ => None,
    }
}

/// The `word` argument `name`.
fn string<'a>(invocation: &'a CommandInvocation, name: &str) -> Option<&'a str> {
    match invocation.argument(name)? {
        CommandArgumentValue::String(value) => Some(value.as_str()),
        _ => None,
    }
}

/// The `number` argument `name`.
fn decimal(invocation: &CommandInvocation, name: &str) -> Option<f64> {
    match invocation.argument(name)? {
        CommandArgumentValue::Number(value) => Some(*value),
        _ => None,
    }
}

/// A fluid name as the command takes it: `latex` is this mod's own, `water`/`lava` are vanilla's,
/// and a namespaced id is taken as written.
fn qualify_fluid(fluid: &str) -> String {
    if fluid.contains(':') {
        fluid.to_owned()
    } else if fluid == "water" || fluid == "lava" {
        format!("minecraft:{fluid}")
    } else {
        format!("industrialforegoing:{fluid}")
    }
}

/// The id of the block at `pos` in the command's dimension.
pub(crate) fn current_block(host: &mut dyn ServerHost, pos: [i32; 3]) -> Option<String> {
    let level = host.level(host.dimension())?;
    level.block(host, pos).map(|key| key.id(&*host))
}

/// The saved key a [`Field`] writes.
fn field_key(field: Field) -> &'static str {
    match field {
        Field::Int(key) => key,
        Field::Tank => "fluids",
    }
}

/// Which saved value `/industrialforegoing` writes.
#[derive(Clone, Copy)]
enum Field {
    /// One int of the compound (`energy`, `progress`).
    Int(&'static str),
    /// The single tank under `fluids`.
    Tank,
}

/// The machine's block entity at `pos`, when the block there is `block` of this mod.
pub(crate) fn our_entity(
    host: &mut dyn ServerHost,
    pos: [i32; 3],
    block: &str,
) -> Option<BlockEntityRef> {
    let level = host.level(host.dimension())?;
    let wanted = host.block_key(block)?;
    if level.block(host, pos) != Some(wanted) {
        return None;
    }
    host.block_entity(level, pos)
}

/// Write `value` into the machine at `pos` by merging it into the block entity's saved compound, as
/// `/data merge block` does; whether it landed.
fn set(host: &mut dyn ServerHost, pos: [i32; 3], field: Field, value: i32) -> bool {
    let Some(entity) = our_entity(host, pos, BLOCK) else {
        return false;
    };
    let mut patch = Compound::new();
    match field {
        Field::Int(key) => write_int(&mut patch, key, value),
        Field::Tank => write_tank(&mut patch, value),
    }
    entity.merge_data(host, patch).unwrap_or(false)
}

/// `/industrialforegoing drain <pos> <amount>`: take water out through the declared tank, which is
/// what makes it a capability rather than a private counter.
fn drain(host: &mut dyn ServerHost, invocation: &CommandInvocation, pos: [i32; 3]) {
    let amount = integer(invocation, "amount").unwrap_or(0).max(0);
    let want = u32::try_from(amount).unwrap_or(u32::MAX);
    let Some(level) = host.level(host.dimension()) else {
        say(host, &format!("{pos:?} is not a water condensator."));
        return;
    };
    let answer = host
        .transaction::<String, ()>(|host, tx| {
            let Some(tanks) = level.capability(host, &FLUIDS, pos, Some(READ_FACE)) else {
                return Ok(format!("Water Condensator at {pos:?}: no drainable fluid."));
            };
            let Some(resource) = tanks.resource(host, 0) else {
                return Ok(format!("Water Condensator at {pos:?}: no drainable fluid."));
            };
            let taken = tanks.extract(host, tx, 0, &resource, want);
            if taken == 0 {
                return Ok(format!("Water Condensator at {pos:?}: no drainable fluid."));
            }
            let name = match resource.fluid() {
                FluidIdentity::Resolved(fluid) => fluid.id(host),
                FluidIdentity::Unresolved(fluid) => fluid.id(host),
                _ => "an unknown fluid".to_owned(),
            };
            Ok(format!(
                "Water Condensator at {pos:?}: drained {taken} mB of {name}."
            ))
        })
        .unwrap_or_else(|()| format!("{pos:?} is not a water condensator."));
    say(host, &answer);
}

/// The harness commands of the latex chain's two machines (`fluidchain`'s readout, tanks and the
/// extractor's shared hit counter). Everything a machine cannot be told through its GUI is told
/// through here, as for the condensator and the chamber.
fn latex_command(
    host: &mut dyn ServerHost,
    invocation: &CommandInvocation,
    pos: [i32; 3],
    block: &str,
    sub: &str,
) {
    let extractor = block == fluidchain::EXTRACTOR_BLOCK;
    let label = if extractor {
        "Fluid Extractor"
    } else {
        "Latex Processing Unit"
    };
    match sub {
        "info" => {
            let line = if extractor {
                fluidchain::extractor_readout(host, pos)
            } else {
                fluidchain::unit_readout(host, pos)
            };
            say(host, &line);
        }
        "energy" | "progress" => {
            let (argument, full, unit, key) = if sub == "energy" {
                (
                    "amount",
                    crate::latex::EXTRACTOR_CAPACITY_FE,
                    "FE",
                    KEY_ENERGY,
                )
            } else {
                (
                    "ticks",
                    crate::latex::EXTRACTOR_MAX_PROGRESS,
                    "ticks of bar",
                    KEY_PROGRESS,
                )
            };
            let Some(value) = integer(invocation, argument) else {
                say(host, &usage(sub));
                return;
            };
            let value = value.clamp(0, full);
            let changed = fluidchain::set_int(host, pos, block, key, value);
            say(
                host,
                &if changed {
                    format!("{label} at {pos:?}: {value}/{full} {unit}.")
                } else {
                    format!("{pos:?} is not a mod block entity.")
                },
            );
        }
        "water" if !extractor => {
            let Some(value) = integer(invocation, "amount") else {
                say(host, &usage(sub));
                return;
            };
            fluidchain::set_fluid(host, pos, block, fluidchain::WATER, value);
        }
        "drain" => {
            let amount = integer(invocation, "amount").unwrap_or(0).max(0);
            fluidchain::drain(host, pos, block, amount);
        }
        "fill" | "fluid" => {
            let Some(fluid) = string(invocation, "fluid") else {
                say(host, &usage(sub));
                return;
            };
            let Some(amount) = integer(invocation, "amount") else {
                say(host, &usage(sub));
                return;
            };
            let fluid = qualify_fluid(fluid);
            if sub == "fill" {
                fluidchain::fill(host, pos, block, &fluid, amount);
            } else {
                fluidchain::set_fluid(host, pos, block, &fluid, amount);
            }
        }
        "extraction" => {
            let Some(hits) = integer(invocation, "hits") else {
                say(host, &usage(sub));
                return;
            };
            fluidchain::extraction(host, pos, block, Some(hits));
        }
        "roll" => {
            let Some(value) = decimal(invocation, "value") else {
                say(host, &usage(sub));
                return;
            };
            fluidchain::roll(host, pos, block, value as f32);
        }
        _ => say(host, &usage(sub)),
    }
}

/// The harness commands of the laser drill and its ore base: the readouts, the FE and bar
/// setters, and the base's `miningDepth` (upstream's GUI field).
fn laser_command(
    host: &mut dyn ServerHost,
    invocation: &CommandInvocation,
    pos: [i32; 3],
    block: &str,
    sub: &str,
) {
    let drill = block == laserdrill::DRILL_BLOCK;
    let fluid = block == fluidbase::BLOCK;
    let label = if drill {
        "Laser Drill"
    } else if fluid {
        "Fluid Laser Base"
    } else {
        "Ore Laser Base"
    };
    match sub {
        "info" => {
            let line = if drill {
                laserdrill::drill_readout(host, pos)
            } else if fluid {
                fluidbase::readout(host, pos)
            } else {
                laserdrill::base_readout(host, pos)
            };
            say(host, &line);
        }
        "energy" if drill => {
            let Some(value) = integer(invocation, "amount") else {
                say(host, &usage(sub));
                return;
            };
            let full = crate::laser::DRILL_CAPACITY_FE;
            let value = value.clamp(0, full);
            let changed = laserdrill::set_int(host, pos, block, KEY_ENERGY, value);
            say(
                host,
                &if changed {
                    format!("{label} at {pos:?}: {value}/{full} FE.")
                } else {
                    format!("{pos:?} is not a mod block entity.")
                },
            );
        }
        "progress" => {
            let Some(value) = integer(invocation, "ticks") else {
                say(host, &usage(sub));
                return;
            };
            let (full, key) = if drill {
                (crate::laser::DRILL_MAX_PROGRESS, KEY_PROGRESS)
            } else if fluid {
                (crate::fluidlaser::BASE_MAX_PROGRESS, KEY_PROGRESS)
            } else {
                (crate::laser::BASE_MAX_PROGRESS, KEY_PROGRESS)
            };
            let value = value.clamp(0, full);
            let changed = if fluid {
                fluidbase::set_int(host, pos, key, value)
            } else {
                laserdrill::set_int(host, pos, block, key, value)
            };
            say(
                host,
                &if changed {
                    format!("{label} at {pos:?}: {value}/{full} ticks of bar.")
                } else {
                    format!("{pos:?} is not a mod block entity.")
                },
            );
        }
        "depth" if !drill => {
            let Some(value) = integer(invocation, "y") else {
                say(host, &usage(sub));
                return;
            };
            let changed = if fluid {
                fluidbase::set_depth(host, pos, value)
            } else {
                laserdrill::set_depth(host, pos, block, value)
            };
            say(
                host,
                &if changed {
                    format!("{label} at {pos:?}: its mining depth is {value}.")
                } else {
                    format!("{pos:?} is not a mod block entity.")
                },
            );
        }
        "drain" if fluid => {
            let amount = integer(invocation, "amount").unwrap_or(0).max(0);
            fluidbase::drain(host, pos, amount);
        }
        _ => say(host, &usage(sub)),
    }
}

/// The harness commands of the mob slaughter factory: the readout, the FE and bar setters, and the
/// drain of both declared tanks. Upstream's GUI is the only control it has.
fn slaughter_command(
    host: &mut dyn ServerHost,
    invocation: &CommandInvocation,
    pos: [i32; 3],
    sub: &str,
) {
    match sub {
        "info" => {
            let line = mobslaughter::readout(host, pos);
            say(host, &line);
        }
        "energy" | "progress" => {
            let (argument, full, unit, key) = if sub == "energy" {
                ("amount", crate::slaughter::CAPACITY_FE, "FE", KEY_ENERGY)
            } else {
                (
                    "ticks",
                    crate::slaughter::MAX_PROGRESS,
                    "ticks of bar",
                    KEY_PROGRESS,
                )
            };
            let Some(value) = integer(invocation, argument) else {
                say(host, &usage(sub));
                return;
            };
            let value = value.clamp(0, full);
            let changed = mobslaughter::set_int(host, pos, key, value);
            say(
                host,
                &if changed {
                    format!("Mob Slaughter Factory at {pos:?}: {value}/{full} {unit}.")
                } else {
                    format!("{pos:?} is not a mob slaughter factory.")
                },
            );
        }
        "drain" => {
            let amount = integer(invocation, "amount").unwrap_or(0).max(0);
            mobslaughter::drain(host, pos, amount);
        }
        _ => say(host, &usage(sub)),
    }
}

/// The harness commands of the mob crusher (slice 11): its readout, its two setters and the
/// drain that proves its tank is a declared handler.
fn crusher_command(
    host: &mut dyn ServerHost,
    invocation: &CommandInvocation,
    pos: [i32; 3],
    sub: &str,
) {
    match sub {
        "info" => {
            let line = mobcrusher::readout(host, pos);
            say(host, &line);
        }
        "energy" | "progress" => {
            let (argument, full, unit, key) = if sub == "energy" {
                ("amount", crate::crusher::CAPACITY_FE, "FE", KEY_ENERGY)
            } else {
                (
                    "ticks",
                    crate::crusher::MAX_PROGRESS,
                    "ticks of bar",
                    KEY_PROGRESS,
                )
            };
            let Some(value) = integer(invocation, argument) else {
                say(host, &usage(sub));
                return;
            };
            let value = value.clamp(0, full);
            let changed = mobcrusher::set_int(host, pos, key, value);
            say(
                host,
                &if changed {
                    format!("Mob Crusher at {pos:?}: {value}/{full} {unit}.")
                } else {
                    format!("{pos:?} is not a mob crusher.")
                },
            );
        }
        "drain" => {
            let amount = integer(invocation, "amount").unwrap_or(0).max(0);
            mobcrusher::drain(host, pos, amount);
        }
        _ => say(host, &usage(sub)),
    }
}

/// The mob duplicator's own commands (slice 12): its readout, its buffer, its bar and its essence.
fn duplicator_command(
    host: &mut dyn ServerHost,
    invocation: &CommandInvocation,
    pos: [i32; 3],
    sub: &str,
) {
    match sub {
        "info" => {
            let line = mobduplicator::readout(host, pos);
            say(host, &line);
        }
        "energy" | "progress" | "essence" => {
            let (argument, full, unit, key) = match sub {
                "energy" => ("amount", crate::duplicator::CAPACITY_FE, "FE", KEY_ENERGY),
                "progress" => (
                    "ticks",
                    crate::duplicator::MAX_PROGRESS,
                    "ticks of bar",
                    KEY_PROGRESS,
                ),
                _ => (
                    "amount",
                    crate::duplicator::TANK_MB,
                    "mB of essence",
                    "essence",
                ),
            };
            let Some(value) = integer(invocation, argument) else {
                say(host, &usage(sub));
                return;
            };
            let value = value.clamp(0, full);
            let changed = if sub == "essence" {
                mobduplicator::set_essence(host, pos, value)
            } else {
                mobduplicator::set_int(host, pos, key, value)
            };
            say(
                host,
                &if changed {
                    format!("Mob Duplicator at {pos:?}: {value}/{full} {unit}.")
                } else {
                    format!("{pos:?} is not a mob duplicator.")
                },
            );
        }
        _ => say(host, &usage(sub)),
    }
}

/// The harness commands of the animal rancher: its readout, the FE and bar setters, its milk tank,
/// the drain and the pinned draws (the squid's 1/16 gate cannot be hit deterministically otherwise).
/// `/industrialforegoing info|energy|progress|sewage|drain` on the sewer and the composter.
fn sewage_command(
    host: &mut dyn ServerHost,
    invocation: &CommandInvocation,
    pos: [i32; 3],
    block: &str,
    sub: &str,
) {
    match sub {
        "info" => {
            let line = sewernet::readout(host, pos, block);
            say(host, &line);
        }
        "energy" | "progress" | "sewage" => {
            let (argument, full, unit, key) = match sub {
                "energy" => ("amount", crate::sewage::CAPACITY_FE, "FE", KEY_ENERGY),
                "progress" => (
                    "ticks",
                    crate::sewage::SEWER_MAX_PROGRESS,
                    "ticks of bar",
                    KEY_PROGRESS,
                ),
                _ => ("amount", crate::sewage::TANK_MB, "mB of sewage", ""),
            };
            let Some(value) = integer(invocation, argument) else {
                say(host, &usage(sub));
                return;
            };
            let value = value.clamp(0, full);
            let changed = if sub == "sewage" {
                sewernet::set_sewage(host, pos, value)
            } else {
                sewernet::set_int(host, pos, block, key, value)
            };
            let name = if block == sewernet::BLOCK {
                "Sewer"
            } else {
                "Sewage Composter"
            };
            say(
                host,
                &if changed {
                    format!("{name} at {pos:?}: {value}/{full} {unit}.")
                } else {
                    format!("{pos:?} is not a sewage machine.")
                },
            );
        }
        "drain" => {
            let Some(amount) = integer(invocation, "amount") else {
                say(host, &usage(sub));
                return;
            };
            sewernet::drain(host, pos, block, amount);
        }
        _ => say(host, &usage(sub)),
    }
}

/// The plant fertilizer's own harness commands: its readout and the FE and bar setters that let
/// the in-game leg force exactly one attempt.
fn plantfert_command(
    host: &mut dyn ServerHost,
    invocation: &CommandInvocation,
    pos: [i32; 3],
    sub: &str,
) {
    match sub {
        "info" => {
            let line = plantnet::readout(host, pos);
            say(host, &line);
        }
        "energy" | "progress" => {
            let (argument, full, unit, key) = match sub {
                "energy" => ("amount", crate::plantfert::CAPACITY_FE, "FE", KEY_ENERGY),
                _ => (
                    "ticks",
                    crate::plantfert::MAX_PROGRESS,
                    "ticks of bar",
                    KEY_PROGRESS,
                ),
            };
            let Some(value) = integer(invocation, argument) else {
                say(host, &usage(sub));
                return;
            };
            let value = value.clamp(0, full);
            let changed = plantnet::set_int(host, pos, key, value);
            say(
                host,
                &if changed {
                    format!("Plant Fertilizer at {pos:?}: {value}/{full} {unit}.")
                } else {
                    format!("{pos:?} is not a plant fertilizer.")
                },
            );
        }
        _ => say(host, &usage(sub)),
    }
}

/// The plant sower's own harness commands: its readout and the FE and bar setters that let
/// the in-game leg force exactly one attempt.
fn plantsower_command(
    host: &mut dyn ServerHost,
    invocation: &CommandInvocation,
    pos: [i32; 3],
    sub: &str,
) {
    match sub {
        "info" => {
            let line = plantsowernet::readout(host, pos);
            say(host, &line);
        }
        "energy" | "progress" => {
            let (argument, full, unit, key) = match sub {
                "energy" => ("amount", crate::plantsower::CAPACITY_FE, "FE", KEY_ENERGY),
                _ => (
                    "ticks",
                    crate::plantsower::MAX_PROGRESS,
                    "ticks of bar",
                    KEY_PROGRESS,
                ),
            };
            let Some(value) = integer(invocation, argument) else {
                say(host, &usage(sub));
                return;
            };
            let value = value.clamp(0, full);
            let changed = plantsowernet::set_int(host, pos, key, value);
            say(
                host,
                &if changed {
                    format!("Plant Sower at {pos:?}: {value}/{full} {unit}.")
                } else {
                    format!("{pos:?} is not a plant sower.")
                },
            );
        }
        _ => say(host, &usage(sub)),
    }
}

/// The fluid placer's own harness commands: its readout, the FE and bar setters that force exactly
/// one attempt, and the `fluid` seed that fills its declared tank.
fn fluidplacer_command(
    host: &mut dyn ServerHost,
    invocation: &CommandInvocation,
    pos: [i32; 3],
    sub: &str,
) {
    match sub {
        "info" => {
            let line = fluidplacernet::readout(host, pos);
            say(host, &line);
        }
        "energy" | "progress" => {
            let (argument, full, unit, key) = match sub {
                "energy" => ("amount", crate::fluidplacer::CAPACITY_FE, "FE", KEY_ENERGY),
                _ => (
                    "ticks",
                    crate::fluidplacer::MAX_PROGRESS,
                    "ticks of bar",
                    KEY_PROGRESS,
                ),
            };
            let Some(value) = integer(invocation, argument) else {
                say(host, &usage(sub));
                return;
            };
            let value = value.clamp(0, full);
            let changed = fluidplacernet::set_int(host, pos, key, value);
            say(
                host,
                &if changed {
                    format!("Fluid Placer at {pos:?}: {value}/{full} {unit}.")
                } else {
                    format!("{pos:?} is not a fluid placer.")
                },
            );
        }
        "fluid" => {
            let Some(fluid) = string(invocation, "fluid") else {
                say(host, &usage(sub));
                return;
            };
            let Some(amount) = integer(invocation, "amount") else {
                say(host, &usage(sub));
                return;
            };
            fluidplacernet::set_fluid(host, pos, &qualify_fluid(fluid), amount);
        }
        _ => say(host, &usage(sub)),
    }
}

/// The block placer's own harness commands: its readout and the FE and bar setters that force
/// exactly one attempt. It needs no tank seed — this machine carries blocks, not fluid.
fn blockplacer_command(
    host: &mut dyn ServerHost,
    invocation: &CommandInvocation,
    pos: [i32; 3],
    sub: &str,
) {
    match sub {
        "info" => {
            let line = blockplacernet::readout(host, pos);
            say(host, &line);
        }
        "energy" | "progress" => {
            let (argument, full, unit, key) = match sub {
                "energy" => ("amount", crate::blockplacer::CAPACITY_FE, "FE", KEY_ENERGY),
                _ => (
                    "ticks",
                    crate::blockplacer::MAX_PROGRESS,
                    "ticks of bar",
                    KEY_PROGRESS,
                ),
            };
            let Some(value) = integer(invocation, argument) else {
                say(host, &usage(sub));
                return;
            };
            let value = value.clamp(0, full);
            let changed = blockplacernet::set_int(host, pos, key, value);
            say(
                host,
                &if changed {
                    format!("Block Placer at {pos:?}: {value}/{full} {unit}.")
                } else {
                    format!("{pos:?} is not a block placer.")
                },
            );
        }
        _ => say(host, &usage(sub)),
    }
}

/// The block breaker's own harness commands: its readout and the FE and bar setters that force
/// exactly one attempt. It needs no fluid seed — this machine carries blocks, not fluid.
fn blockbreaker_command(
    host: &mut dyn ServerHost,
    invocation: &CommandInvocation,
    pos: [i32; 3],
    sub: &str,
) {
    match sub {
        "info" => {
            let line = blockbreakernet::readout(host, pos);
            say(host, &line);
        }
        "energy" | "progress" => {
            let (argument, full, unit, key) = match sub {
                "energy" => ("amount", crate::blockbreaker::CAPACITY_FE, "FE", KEY_ENERGY),
                _ => (
                    "ticks",
                    crate::blockbreaker::MAX_PROGRESS,
                    "ticks of bar",
                    KEY_PROGRESS,
                ),
            };
            let Some(value) = integer(invocation, argument) else {
                say(host, &usage(sub));
                return;
            };
            let value = value.clamp(0, full);
            let changed = blockbreakernet::set_int(host, pos, key, value);
            say(
                host,
                &if changed {
                    format!("Block Breaker at {pos:?}: {value}/{full} {unit}.")
                } else {
                    format!("{pos:?} is not a block breaker.")
                },
            );
        }
        _ => say(host, &usage(sub)),
    }
}

/// The fluid collector's own harness commands: its readout and the FE and bar setters that force
/// exactly one attempt. It needs no tank seed — this machine fills its own tank from the source.
fn fluidcollector_command(
    host: &mut dyn ServerHost,
    invocation: &CommandInvocation,
    pos: [i32; 3],
    sub: &str,
) {
    match sub {
        "info" => {
            let line = fluidcollectornet::readout(host, pos);
            say(host, &line);
        }
        "energy" | "progress" => {
            let (argument, full, unit, key) = match sub {
                "energy" => (
                    "amount",
                    crate::fluidcollector::CAPACITY_FE,
                    "FE",
                    KEY_ENERGY,
                ),
                _ => (
                    "ticks",
                    crate::fluidcollector::MAX_PROGRESS,
                    "ticks of bar",
                    KEY_PROGRESS,
                ),
            };
            let Some(value) = integer(invocation, argument) else {
                say(host, &usage(sub));
                return;
            };
            let value = value.clamp(0, full);
            let changed = fluidcollectornet::set_int(host, pos, key, value);
            say(
                host,
                &if changed {
                    format!("Fluid Collector at {pos:?}: {value}/{full} {unit}.")
                } else {
                    format!("{pos:?} is not a fluid collector.")
                },
            );
        }
        _ => say(host, &usage(sub)),
    }
}

/// The fluid sieving machine's own harness commands: its readout, the FE and bar setters that
/// force exactly one completion, and the tank seed (a mod fluid has no capability insert here).
fn fluidsieving_command(
    host: &mut dyn ServerHost,
    invocation: &CommandInvocation,
    pos: [i32; 3],
    sub: &str,
) {
    match sub {
        "info" => {
            let line = fluidsievingnet::readout(host, pos);
            say(host, &line);
        }
        "energy" | "progress" => {
            let (argument, full, unit, key) = match sub {
                "energy" => ("amount", crate::fluidsieving::CAPACITY_FE, "FE", KEY_ENERGY),
                _ => (
                    "ticks",
                    crate::fluidsieving::MAX_PROGRESS,
                    "ticks of bar",
                    KEY_PROGRESS,
                ),
            };
            let Some(value) = integer(invocation, argument) else {
                say(host, &usage(sub));
                return;
            };
            let value = value.clamp(0, full);
            let changed = fluidsievingnet::set_int(host, pos, key, value);
            say(
                host,
                &if changed {
                    format!("Fluid Sieving Machine at {pos:?}: {value}/{full} {unit}.")
                } else {
                    format!("{pos:?} is not a fluid sieving machine.")
                },
            );
        }
        "fluid" => {
            let (Some(fluid), Some(amount)) =
                (string(invocation, "fluid"), integer(invocation, "amount"))
            else {
                say(host, &usage(sub));
                return;
            };
            fluidsievingnet::set_fluid(host, pos, &qualify_fluid(fluid), amount);
        }
        _ => say(host, &usage(sub)),
    }
}

/// The washing factory's own harness commands: its readout, the FE and bar setters that force
/// exactly one completion, and the `meat` tank seed.
fn washing_command(
    host: &mut dyn ServerHost,
    invocation: &CommandInvocation,
    pos: [i32; 3],
    sub: &str,
) {
    match sub {
        "info" => {
            let line = washingnet::readout(host, pos);
            say(host, &line);
        }
        "energy" | "progress" => {
            let (argument, full, unit, key) = match sub {
                "energy" => ("amount", crate::washing::CAPACITY_FE, "FE", KEY_ENERGY),
                _ => (
                    "ticks",
                    crate::washing::MAX_PROGRESS,
                    "ticks of bar",
                    KEY_PROGRESS,
                ),
            };
            let Some(value) = integer(invocation, argument) else {
                say(host, &usage(sub));
                return;
            };
            let value = value.clamp(0, full);
            let changed = washingnet::set_int(host, pos, key, value);
            say(
                host,
                &if changed {
                    format!("Washing Factory at {pos:?}: {value}/{full} {unit}.")
                } else {
                    format!("{pos:?} is not a washing factory.")
                },
            );
        }
        "fluid" => {
            let (Some(fluid), Some(amount)) =
                (string(invocation, "fluid"), integer(invocation, "amount"))
            else {
                say(host, &usage(sub));
                return;
            };
            washingnet::set_fluid(host, pos, &qualify_fluid(fluid), amount);
        }
        _ => say(host, &usage(sub)),
    }
}

/// The resourceful furnace's harness commands: its readout, the FE and bar setters, the essence
/// tank seed and the capability drain.
fn resourceful_command(
    host: &mut dyn ServerHost,
    invocation: &CommandInvocation,
    pos: [i32; 3],
    sub: &str,
) {
    match sub {
        "info" => {
            let line = resourcefulnet::readout(host, pos);
            say(host, &line);
        }
        "energy" | "progress" => {
            let (argument, full, unit, key) = match sub {
                "energy" => ("amount", crate::resourceful::CAPACITY_FE, "FE", KEY_ENERGY),
                _ => (
                    "ticks",
                    crate::resourceful::MAX_PROGRESS,
                    "ticks of bar",
                    KEY_PROGRESS,
                ),
            };
            let Some(value) = integer(invocation, argument) else {
                say(host, &usage(sub));
                return;
            };
            let value = value.clamp(0, full);
            let changed = resourcefulnet::set_int(host, pos, key, value);
            say(
                host,
                &if changed {
                    format!("Resourceful Furnace at {pos:?}: {value}/{full} {unit}.")
                } else {
                    format!("{pos:?} is not a resourceful furnace.")
                },
            );
        }
        "fluid" => {
            let (Some(fluid), Some(amount)) =
                (string(invocation, "fluid"), integer(invocation, "amount"))
            else {
                say(host, &usage(sub));
                return;
            };
            resourcefulnet::set_fluid(host, pos, &qualify_fluid(fluid), amount);
        }
        "drain" => {
            let amount = integer(invocation, "amount").unwrap_or(0).max(0);
            resourcefulnet::drain(host, pos, amount);
        }
        _ => say(host, &usage(sub)),
    }
}

/// The sludge refiner's harness commands (slice 55): its readout, FE/bar setters, tank seed and
/// the pin for its next tag draw. Upstream has no commands; these expose what its GUI would.
fn sludge_command(
    host: &mut dyn ServerHost,
    invocation: &CommandInvocation,
    pos: [i32; 3],
    sub: &str,
) {
    match sub {
        "info" => {
            let line = sludgenet::readout(host, pos);
            say(host, &line);
        }
        "energy" | "progress" => {
            let (argument, full, unit, key) = match sub {
                "energy" => ("amount", crate::sludge::CAPACITY_FE, "FE", KEY_ENERGY),
                _ => (
                    "ticks",
                    crate::sludge::MAX_PROGRESS,
                    "ticks of bar",
                    KEY_PROGRESS,
                ),
            };
            let Some(value) = integer(invocation, argument) else {
                say(host, &usage(sub));
                return;
            };
            let value = value.clamp(0, full);
            let changed = sludgenet::set_int(host, pos, key, value);
            say(
                host,
                &if changed {
                    format!("Sludge Refiner at {pos:?}: {value}/{full} {unit}.")
                } else {
                    format!("{pos:?} is not a sludge refiner.")
                },
            );
        }
        "sludge" => {
            let Some(amount) = integer(invocation, "amount") else {
                say(host, &usage(sub));
                return;
            };
            sludgenet::set_fluid(host, pos, amount);
        }
        "pick" => {
            let Some(index) = integer(invocation, "index") else {
                say(host, &usage(sub));
                return;
            };
            let index = usize::try_from(index.max(0)).unwrap_or(usize::MAX);
            sludgenet::pin_pick(host.dimension(), pos, index);
            say(
                host,
                &format!(
                    "Sludge Refiner at {pos:?}: the next tag draw is pinned to index {index}."
                ),
            );
        }
        _ => say(host, &usage(sub)),
    }
}

/// The fermentation station's harness commands (`fermentationnet`'s readout, FE/bar setters and
/// input/catalyst tank seed). Upstream has no commands; these are the numbers its GUI would show.
fn fermentation_command(
    host: &mut dyn ServerHost,
    invocation: &CommandInvocation,
    pos: [i32; 3],
    sub: &str,
) {
    match sub {
        "info" => {
            let line = fermentationnet::readout(host, pos);
            say(host, &line);
        }
        "energy" | "progress" => {
            let (argument, full, unit, key) = match sub {
                "energy" => ("amount", crate::fermentation::CAPACITY_FE, "FE", KEY_ENERGY),
                _ => ("ticks", i32::MAX, "ticks of bar", KEY_PROGRESS),
            };
            let Some(value) = integer(invocation, argument) else {
                say(host, &usage(sub));
                return;
            };
            let value = value.clamp(0, full);
            let changed = fermentationnet::set_int(host, pos, key, value);
            say(
                host,
                &if changed {
                    format!("Fermentation Station at {pos:?}: {value}/{full} {unit}.")
                } else {
                    format!("{pos:?} is not a fermentation station.")
                },
            );
        }
        "fluid" => {
            let (Some(fluid), Some(amount)) =
                (string(invocation, "fluid"), integer(invocation, "amount"))
            else {
                say(host, &usage(sub));
                return;
            };
            fermentationnet::set_fluid(host, pos, &qualify_fluid(fluid), amount);
        }
        _ => say(host, &usage(sub)),
    }
}

/// The magma mycelial generator's harness commands (`magmanet`'s readout, FE/bar setters and
/// lava seed). Upstream has no commands; these are the numbers its GUI would show.
fn magma_command(
    host: &mut dyn ServerHost,
    invocation: &CommandInvocation,
    pos: [i32; 3],
    sub: &str,
) {
    match sub {
        "info" => {
            let line = magmanet::readout(host, pos);
            say(host, &line);
        }
        "energy" | "progress" => {
            let (argument, full, unit, key) = match sub {
                "energy" => ("amount", crate::magma::CAPACITY_FE, "FE", KEY_ENERGY),
                _ => ("ticks", i32::MAX, "ticks of bar", KEY_PROGRESS),
            };
            let Some(value) = integer(invocation, argument) else {
                say(host, &usage(sub));
                return;
            };
            let value = value.clamp(0, full);
            let changed = magmanet::set_int(host, pos, key, value);
            say(
                host,
                &if changed {
                    format!("Magma Generator at {pos:?}: {value}/{full} {unit}.")
                } else {
                    format!("{pos:?} is not a magma generator.")
                },
            );
        }
        "fluid" => {
            let (Some(fluid), Some(amount)) =
                (string(invocation, "fluid"), integer(invocation, "amount"))
            else {
                say(host, &usage(sub));
                return;
            };
            magmanet::set_fluid(host, pos, &qualify_fluid(fluid), amount);
        }
        _ => say(host, &usage(sub)),
    }
}

/// The furnace mycelial generator's harness commands (`furnacenet`'s readout and FE/bar setters).
/// Upstream has no commands; these are the numbers its GUI would show.
fn furnace_command(
    host: &mut dyn ServerHost,
    invocation: &CommandInvocation,
    pos: [i32; 3],
    sub: &str,
) {
    match sub {
        "info" => {
            let line = furnacenet::readout(host, pos);
            say(host, &line);
        }
        "energy" | "progress" => {
            let (argument, full, unit, key) = match sub {
                "energy" => ("amount", crate::furnace::CAPACITY_FE, "FE", KEY_ENERGY),
                _ => ("ticks", i32::MAX, "ticks of bar", KEY_PROGRESS),
            };
            let Some(value) = integer(invocation, argument) else {
                say(host, &usage(sub));
                return;
            };
            let value = value.clamp(0, full);
            let changed = furnacenet::set_int(host, pos, key, value);
            say(
                host,
                &if changed {
                    format!("Furnace Generator at {pos:?}: {value}/{full} {unit}.")
                } else {
                    format!("{pos:?} is not a furnace generator.")
                },
            );
        }
        _ => say(host, &usage(sub)),
    }
}

/// The Pitiful Generator's harness commands (`pitifulnet`'s readout and FE/bar setters).
/// Upstream has no commands; these are the numbers its GUI would show.
fn pitiful_command(
    host: &mut dyn ServerHost,
    invocation: &CommandInvocation,
    pos: [i32; 3],
    sub: &str,
) {
    match sub {
        "info" => {
            let line = pitifulnet::readout(host, pos);
            say(host, &line);
        }
        "energy" | "progress" => {
            let (argument, full, unit, key) = match sub {
                "energy" => ("amount", crate::pitiful::CAPACITY_FE, "FE", KEY_ENERGY),
                _ => ("ticks", i32::MAX, "ticks of bar", KEY_PROGRESS),
            };
            let Some(value) = integer(invocation, argument) else {
                say(host, &usage(sub));
                return;
            };
            let value = value.clamp(0, full);
            let changed = pitifulnet::set_int(host, pos, key, value);
            say(
                host,
                &if changed {
                    format!("Pitiful Generator at {pos:?}: {value}/{full} {unit}.")
                } else {
                    format!("{pos:?} is not a pitiful generator.")
                },
            );
        }
        _ => say(host, &usage(sub)),
    }
}

/// The ender mycelial generator's harness commands (`endernet`'s readout and FE/bar setters).
/// Upstream has no commands; these are the numbers its GUI would show.
fn ender_command(
    host: &mut dyn ServerHost,
    invocation: &CommandInvocation,
    pos: [i32; 3],
    sub: &str,
) {
    match sub {
        "info" => {
            let line = endernet::readout(host, pos);
            say(host, &line);
        }
        "energy" | "progress" => {
            let (argument, full, unit, key) = match sub {
                "energy" => ("amount", crate::ender::CAPACITY_FE, "FE", KEY_ENERGY),
                _ => ("ticks", i32::MAX, "ticks of bar", KEY_PROGRESS),
            };
            let Some(value) = integer(invocation, argument) else {
                say(host, &usage(sub));
                return;
            };
            let value = value.clamp(0, full);
            let changed = endernet::set_int(host, pos, key, value);
            say(
                host,
                &if changed {
                    format!("Ender Generator at {pos:?}: {value}/{full} {unit}.")
                } else {
                    format!("{pos:?} is not an ender generator.")
                },
            );
        }
        _ => say(host, &usage(sub)),
    }
}

/// The explosive mycelial generator's harness commands (`explosivenet`'s readout and FE/bar setters).
/// Upstream has no commands; these are the numbers its GUI would show.
fn explosive_command(
    host: &mut dyn ServerHost,
    invocation: &CommandInvocation,
    pos: [i32; 3],
    sub: &str,
) {
    match sub {
        "info" => {
            let line = explosivenet::readout(host, pos);
            say(host, &line);
        }
        "energy" | "progress" => {
            let (argument, full, unit, key) = match sub {
                "energy" => ("amount", crate::explosive::CAPACITY_FE, "FE", KEY_ENERGY),
                _ => ("ticks", i32::MAX, "ticks of bar", KEY_PROGRESS),
            };
            let Some(value) = integer(invocation, argument) else {
                say(host, &usage(sub));
                return;
            };
            let value = value.clamp(0, full);
            let changed = explosivenet::set_int(host, pos, key, value);
            say(
                host,
                &if changed {
                    format!("Explosive Generator at {pos:?}: {value}/{full} {unit}.")
                } else {
                    format!("{pos:?} is not an explosive generator.")
                },
            );
        }
        "roll" => {
            let Some(value) = decimal(invocation, "value") else {
                say(host, &usage(sub));
                return;
            };
            // The harness pins the generator's next due `onTick` roll: a value
            // below 0.5 takes the exploding branch, 0.5 and above spares.
            let explode = value < 0.5;
            explosivenet::pin_roll(host.dimension(), pos, explode);
            say(
                host,
                &format!(
                    "Explosive Generator at {pos:?}: the next due explosion roll is pinned to {}.",
                    if explode { "explode" } else { "no explosion" }
                ),
            );
        }
        _ => say(host, &usage(sub)),
    }
}

/// The frosty mycelial generator's harness commands (`frostynet`'s readout and FE/bar setters).
/// Upstream has no commands; these are the numbers its GUI would show.
fn frosty_command(
    host: &mut dyn ServerHost,
    invocation: &CommandInvocation,
    pos: [i32; 3],
    sub: &str,
) {
    match sub {
        "info" => {
            let line = frostynet::readout(host, pos);
            say(host, &line);
        }
        "energy" | "progress" => {
            let (argument, full, unit, key) = match sub {
                "energy" => ("amount", crate::frosty::CAPACITY_FE, "FE", KEY_ENERGY),
                _ => ("ticks", i32::MAX, "ticks of bar", KEY_PROGRESS),
            };
            let Some(value) = integer(invocation, argument) else {
                say(host, &usage(sub));
                return;
            };
            let value = value.clamp(0, full);
            let changed = frostynet::set_int(host, pos, key, value);
            say(
                host,
                &if changed {
                    format!("Frosty Generator at {pos:?}: {value}/{full} {unit}.")
                } else {
                    format!("{pos:?} is not a frosty generator.")
                },
            );
        }
        _ => say(host, &usage(sub)),
    }
}

/// The halitosis mycelial generator's harness commands (`halitosisnet`'s readout and FE/bar setters).
/// Upstream has no commands; these are the numbers its GUI would show.
fn halitosis_command(
    host: &mut dyn ServerHost,
    invocation: &CommandInvocation,
    pos: [i32; 3],
    sub: &str,
) {
    match sub {
        "info" => {
            let line = halitosisnet::readout(host, pos);
            say(host, &line);
        }
        "energy" | "progress" => {
            let (argument, full, unit, key) = match sub {
                "energy" => ("amount", crate::halitosis::CAPACITY_FE, "FE", KEY_ENERGY),
                _ => ("ticks", i32::MAX, "ticks of bar", KEY_PROGRESS),
            };
            let Some(value) = integer(invocation, argument) else {
                say(host, &usage(sub));
                return;
            };
            let value = value.clamp(0, full);
            let changed = halitosisnet::set_int(host, pos, key, value);
            say(
                host,
                &if changed {
                    format!("Halitosis Generator at {pos:?}: {value}/{full} {unit}.")
                } else {
                    format!("{pos:?} is not a halitosis generator.")
                },
            );
        }
        _ => say(host, &usage(sub)),
    }
}

/// The pink mycelial generator's harness commands (`pinknet`'s readout and FE/bar setters).
/// Upstream has no commands; these are the numbers its GUI would show.
fn pink_command(
    host: &mut dyn ServerHost,
    invocation: &CommandInvocation,
    pos: [i32; 3],
    sub: &str,
) {
    match sub {
        "info" => {
            let line = pinknet::readout(host, pos);
            say(host, &line);
        }
        "energy" | "progress" => {
            let (argument, full, unit, key) = match sub {
                "energy" => ("amount", crate::pink::CAPACITY_FE, "FE", KEY_ENERGY),
                _ => ("ticks", i32::MAX, "ticks of bar", KEY_PROGRESS),
            };
            let Some(value) = integer(invocation, argument) else {
                say(host, &usage(sub));
                return;
            };
            let value = value.clamp(0, full);
            let changed = pinknet::set_int(host, pos, key, value);
            say(
                host,
                &if changed {
                    format!("Pink Generator at {pos:?}: {value}/{full} {unit}.")
                } else {
                    format!("{pos:?} is not a pink generator.")
                },
            );
        }
        _ => say(host, &usage(sub)),
    }
}

/// The netherstar mycelial generator's harness commands (`netherstarnet`'s readout and FE/bar
/// setters). Upstream has no commands; these are the numbers its GUI would show.
fn netherstar_command(
    host: &mut dyn ServerHost,
    invocation: &CommandInvocation,
    pos: [i32; 3],
    sub: &str,
) {
    match sub {
        "info" => {
            let line = netherstarnet::readout(host, pos);
            say(host, &line);
        }
        "energy" | "progress" => {
            let (argument, full, unit, key) = match sub {
                "energy" => ("amount", crate::netherstar::CAPACITY_FE, "FE", KEY_ENERGY),
                _ => ("ticks", i32::MAX, "ticks of bar", KEY_PROGRESS),
            };
            let Some(value) = integer(invocation, argument) else {
                say(host, &usage(sub));
                return;
            };
            let value = value.clamp(0, full);
            let changed = netherstarnet::set_int(host, pos, key, value);
            say(
                host,
                &if changed {
                    format!("Netherstar Generator at {pos:?}: {value}/{full} {unit}.")
                } else {
                    format!("{pos:?} is not a netherstar generator.")
                },
            );
        }
        _ => say(host, &usage(sub)),
    }
}

/// The death mycelial generator's harness commands (`deathnet`'s readout and FE/bar
/// setters). Upstream has no commands; these are the numbers its GUI would show.
fn death_command(
    host: &mut dyn ServerHost,
    invocation: &CommandInvocation,
    pos: [i32; 3],
    sub: &str,
) {
    match sub {
        "info" => {
            let line = deathnet::readout(host, pos);
            say(host, &line);
        }
        "energy" | "progress" => {
            let (argument, full, unit, key) = match sub {
                "energy" => ("amount", crate::death::CAPACITY_FE, "FE", KEY_ENERGY),
                _ => ("ticks", i32::MAX, "ticks of bar", KEY_PROGRESS),
            };
            let Some(value) = integer(invocation, argument) else {
                say(host, &usage(sub));
                return;
            };
            let value = value.clamp(0, full);
            let changed = deathnet::set_int(host, pos, key, value);
            say(
                host,
                &if changed {
                    format!("Death Generator at {pos:?}: {value}/{full} {unit}.")
                } else {
                    format!("{pos:?} is not a death generator.")
                },
            );
        }
        _ => say(host, &usage(sub)),
    }
}

/// The rocket mycelial generator's harness commands (`fireworknet`'s readout and FE/bar
/// setters). Upstream has no commands; these are the numbers its GUI would show.
fn firework_command(
    host: &mut dyn ServerHost,
    invocation: &CommandInvocation,
    pos: [i32; 3],
    sub: &str,
) {
    match sub {
        "info" => {
            let line = fireworknet::readout(host, pos);
            say(host, &line);
        }
        "energy" | "progress" => {
            let (argument, full, unit, key) = match sub {
                "energy" => ("amount", crate::firework::CAPACITY_FE, "FE", KEY_ENERGY),
                _ => ("ticks", i32::MAX, "ticks of bar", KEY_PROGRESS),
            };
            let Some(value) = integer(invocation, argument) else {
                say(host, &usage(sub));
                return;
            };
            let value = value.clamp(0, full);
            let changed = fireworknet::set_int(host, pos, key, value);
            say(
                host,
                &if changed {
                    format!("Rocket Generator at {pos:?}: {value}/{full} {unit}.")
                } else {
                    format!("{pos:?} is not a rocket generator.")
                },
            );
        }
        _ => say(host, &usage(sub)),
    }
}

/// The crimed mycelial generator's harness commands (`crimednet`'s readout and FE/bar
/// setters). Upstream has no commands; these are the numbers its GUI would show.
fn crimed_command(
    host: &mut dyn ServerHost,
    invocation: &CommandInvocation,
    pos: [i32; 3],
    sub: &str,
) {
    match sub {
        "info" => {
            let line = crimednet::readout(host, pos);
            say(host, &line);
        }
        "energy" | "progress" => {
            let (argument, full, unit, key) = match sub {
                "energy" => ("amount", crate::crimed::CAPACITY_FE, "FE", KEY_ENERGY),
                _ => ("ticks", i32::MAX, "ticks of bar", KEY_PROGRESS),
            };
            let Some(value) = integer(invocation, argument) else {
                say(host, &usage(sub));
                return;
            };
            let value = value.clamp(0, full);
            let changed = crimednet::set_int(host, pos, key, value);
            say(
                host,
                &if changed {
                    format!("Crimed Generator at {pos:?}: {value}/{full} {unit}.")
                } else {
                    format!("{pos:?} is not a crimed generator.")
                },
            );
        }
        _ => say(host, &usage(sub)),
    }
}

/// The meatallurgic mycelial generator's harness commands (`meatallurgicnet`'s readout and
/// FE/bar/fluid setters). Upstream has no commands; these are the numbers its GUI would show.
fn meatallurgic_command(
    host: &mut dyn ServerHost,
    invocation: &CommandInvocation,
    pos: [i32; 3],
    sub: &str,
) {
    match sub {
        "info" => {
            let line = meatallurgicnet::readout(host, pos);
            say(host, &line);
        }
        "energy" | "progress" => {
            let (argument, full, unit, key) = match sub {
                "energy" => ("amount", crate::meatallurgic::CAPACITY_FE, "FE", KEY_ENERGY),
                _ => ("ticks", i32::MAX, "ticks of bar", KEY_PROGRESS),
            };
            let Some(value) = integer(invocation, argument) else {
                say(host, &usage(sub));
                return;
            };
            let value = value.clamp(0, full);
            let changed = meatallurgicnet::set_int(host, pos, key, value);
            say(
                host,
                &if changed {
                    format!("Meatallurgic Generator at {pos:?}: {value}/{full} {unit}.")
                } else {
                    format!("{pos:?} is not a meatallurgic generator.")
                },
            );
        }
        "fluid" => {
            let (Some(fluid), Some(amount)) =
                (string(invocation, "fluid"), integer(invocation, "amount"))
            else {
                say(host, &usage(sub));
                return;
            };
            meatallurgicnet::set_fluid(host, pos, &qualify_fluid(fluid), amount);
        }
        _ => say(host, &usage(sub)),
    }
}

/// The culinary mycelial generator's harness commands (`culinarynet`'s readout and
/// FE/bar setters). Upstream has no commands; these are the numbers its GUI would show.
fn culinary_command(
    host: &mut dyn ServerHost,
    invocation: &CommandInvocation,
    pos: [i32; 3],
    sub: &str,
) {
    match sub {
        "info" => {
            let line = culinarynet::readout(host, pos);
            say(host, &line);
        }
        "energy" | "progress" => {
            let (argument, full, unit, key) = match sub {
                "energy" => ("amount", crate::culinary::CAPACITY_FE, "FE", KEY_ENERGY),
                _ => ("ticks", i32::MAX, "ticks of bar", KEY_PROGRESS),
            };
            let Some(value) = integer(invocation, argument) else {
                say(host, &usage(sub));
                return;
            };
            let value = value.clamp(0, full);
            let changed = culinarynet::set_int(host, pos, key, value);
            say(
                host,
                &if changed {
                    format!("Culinary Generator at {pos:?}: {value}/{full} {unit}.")
                } else {
                    format!("{pos:?} is not a culinary generator.")
                },
            );
        }
        _ => say(host, &usage(sub)),
    }
}

/// The potion mycelial generator's harness commands (`potionnet`'s readout and
/// FE/bar setters). Upstream has no commands; these are the numbers its GUI would show.
fn potion_command(
    host: &mut dyn ServerHost,
    invocation: &CommandInvocation,
    pos: [i32; 3],
    sub: &str,
) {
    match sub {
        "info" => {
            let line = potionnet::readout(host, pos);
            say(host, &line);
        }
        "energy" | "progress" => {
            let (argument, full, unit, key) = match sub {
                "energy" => ("amount", crate::potion::CAPACITY_FE, "FE", KEY_ENERGY),
                _ => ("ticks", i32::MAX, "ticks of bar", KEY_PROGRESS),
            };
            let Some(value) = integer(invocation, argument) else {
                say(host, &usage(sub));
                return;
            };
            let value = value.clamp(0, full);
            let changed = potionnet::set_int(host, pos, key, value);
            say(
                host,
                &if changed {
                    format!("Potion Generator at {pos:?}: {value}/{full} {unit}.")
                } else {
                    format!("{pos:?} is not a potion generator.")
                },
            );
        }
        _ => say(host, &usage(sub)),
    }
}

/// The disenchantment mycelial generator's harness commands (`disenchantnet`'s readout and
/// FE/bar setters). Upstream has no commands; these are the numbers its GUI would show.
fn disenchant_command(
    host: &mut dyn ServerHost,
    invocation: &CommandInvocation,
    pos: [i32; 3],
    sub: &str,
) {
    match sub {
        "info" => {
            let line = disenchantnet::readout(host, pos);
            say(host, &line);
        }
        "energy" | "progress" => {
            let (argument, full, unit, key) = match sub {
                "energy" => ("amount", crate::disenchant::CAPACITY_FE, "FE", KEY_ENERGY),
                _ => ("ticks", i32::MAX, "ticks of bar", KEY_PROGRESS),
            };
            let Some(value) = integer(invocation, argument) else {
                say(host, &usage(sub));
                return;
            };
            let value = value.clamp(0, full);
            let changed = disenchantnet::set_int(host, pos, key, value);
            say(
                host,
                &if changed {
                    format!("Disenchantment Generator at {pos:?}: {value}/{full} {unit}.")
                } else {
                    format!("{pos:?} is not a disenchantment generator.")
                },
            );
        }
        _ => say(host, &usage(sub)),
    }
}

/// The Mycelial Reactor's harness commands (`reactornet`'s readout and FE/bar setters).
/// Upstream has no commands; these are the numbers its GUI would show.
fn reactor_command(
    host: &mut dyn ServerHost,
    invocation: &CommandInvocation,
    pos: [i32; 3],
    sub: &str,
) {
    match sub {
        "info" => {
            let line = reactornet::readout(host, pos);
            say(host, &line);
        }
        "energy" | "progress" => {
            let (argument, full, unit, key) = match sub {
                "energy" => ("amount", crate::reactor::CAPACITY_FE, "FE", KEY_ENERGY),
                _ => ("ticks", i32::MAX, "ticks of bar", KEY_PROGRESS),
            };
            let Some(value) = integer(invocation, argument) else {
                say(host, &usage(sub));
                return;
            };
            let value = value.clamp(0, full);
            let changed = reactornet::set_int(host, pos, key, value);
            say(
                host,
                &if changed {
                    format!("Mycelial Reactor at {pos:?}: {value}/{full} {unit}.")
                } else {
                    format!("{pos:?} is not a mycelial reactor.")
                },
            );
        }
        _ => say(host, &usage(sub)),
    }
}

/// The BioReactor's harness commands (`bioreactornet`'s readout, FE/bar setters and the two
/// tank seeds). Upstream has no commands; these are the numbers its GUI would show.
fn bioreactor_command(
    host: &mut dyn ServerHost,
    invocation: &CommandInvocation,
    pos: [i32; 3],
    sub: &str,
) {
    match sub {
        "info" => {
            let line = bioreactornet::readout(host, pos);
            say(host, &line);
        }
        "energy" | "progress" => {
            let (argument, full, unit, key) = match sub {
                "energy" => ("amount", crate::bioreactor::CAPACITY_FE, "FE", "energy"),
                _ => (
                    "ticks",
                    crate::bioreactor::MAX_PROGRESS,
                    "ticks of bar",
                    "progress",
                ),
            };
            let Some(value) = integer(invocation, argument) else {
                say(host, &usage(sub));
                return;
            };
            let value = value.clamp(0, full);
            let changed = bioreactornet::set_int(host, pos, key, value);
            say(
                host,
                &if changed {
                    format!("Bio Reactor at {pos:?}: {value}/{full} {unit}.")
                } else {
                    format!("{pos:?} is not a bio reactor.")
                },
            );
        }
        "water" | "biofuel" => {
            let Some(amount) = integer(invocation, "amount") else {
                say(host, &usage(sub));
                return;
            };
            bioreactornet::set_tank(host, pos, sub, amount);
        }
        _ => say(host, &usage(sub)),
    }
}

/// The Biofuel Generator's harness commands (`biofuelnet`'s readout, FE/bar setters and the
/// tank seed). Upstream has no commands; these are the numbers its GUI would show.
fn biofuel_command(
    host: &mut dyn ServerHost,
    invocation: &CommandInvocation,
    pos: [i32; 3],
    sub: &str,
) {
    match sub {
        "info" => {
            let line = biofuelnet::readout(host, pos);
            say(host, &line);
        }
        "energy" | "progress" => {
            let (argument, full, unit, key) = match sub {
                "energy" => ("amount", crate::biofuel::CAPACITY_FE, "FE", "energy"),
                _ => (
                    "ticks",
                    crate::biofuel::MAX_PROGRESS,
                    "ticks of bar",
                    "progress",
                ),
            };
            let Some(value) = integer(invocation, argument) else {
                say(host, &usage(sub));
                return;
            };
            let value = value.clamp(0, full);
            let changed = biofuelnet::set_int(host, pos, key, value);
            say(
                host,
                &if changed {
                    format!("Biofuel Generator at {pos:?}: {value}/{full} {unit}.")
                } else {
                    format!("{pos:?} is not a biofuel generator.")
                },
            );
        }
        "biofuel" => {
            let Some(amount) = integer(invocation, "amount") else {
                say(host, &usage(sub));
                return;
            };
            biofuelnet::set_tank(host, pos, amount);
        }
        _ => say(host, &usage(sub)),
    }
}
/// the in-game leg force exactly one attempt.
fn plantgather_command(
    host: &mut dyn ServerHost,
    invocation: &CommandInvocation,
    pos: [i32; 3],
    sub: &str,
) {
    match sub {
        "info" => {
            let line = plantgathernet::readout(host, pos);
            say(host, &line);
        }
        "energy" | "progress" => {
            let (argument, full, unit, key) = match sub {
                "energy" => ("amount", crate::plantgather::CAPACITY_FE, "FE", KEY_ENERGY),
                _ => (
                    "ticks",
                    crate::plantgather::MAX_PROGRESS,
                    "ticks of bar",
                    KEY_PROGRESS,
                ),
            };
            let Some(value) = integer(invocation, argument) else {
                say(host, &usage(sub));
                return;
            };
            let value = value.clamp(0, full);
            let changed = plantgathernet::set_int(host, pos, key, value);
            say(
                host,
                &if changed {
                    format!("Plant Gatherer at {pos:?}: {value}/{full} {unit}.")
                } else {
                    format!("{pos:?} is not a plant gatherer.")
                },
            );
        }
        _ => say(host, &usage(sub)),
    }
}

fn rancher_command(
    host: &mut dyn ServerHost,
    invocation: &CommandInvocation,
    pos: [i32; 3],
    sub: &str,
) {
    match sub {
        "info" => {
            let line = animalrancher::readout(host, pos);
            say(host, &line);
        }
        "energy" | "progress" | "milk" => {
            let (argument, full, unit, key) = match sub {
                "energy" => ("amount", crate::rancher::CAPACITY_FE, "FE", KEY_ENERGY),
                "progress" => (
                    "ticks",
                    crate::rancher::MAX_PROGRESS,
                    "ticks of bar",
                    KEY_PROGRESS,
                ),
                _ => ("amount", crate::rancher::TANK_MB, "mB of milk", "milk"),
            };
            let Some(value) = integer(invocation, argument) else {
                say(host, &usage(sub));
                return;
            };
            let value = value.clamp(0, full);
            let changed = if sub == "milk" {
                animalrancher::set_milk(host, pos, value)
            } else {
                animalrancher::set_int(host, pos, key, value)
            };
            say(
                host,
                &if changed {
                    format!("Animal Rancher at {pos:?}: {value}/{full} {unit}.")
                } else {
                    format!("{pos:?} is not an animal rancher.")
                },
            );
        }
        "drain" => {
            let Some(amount) = integer(invocation, "amount") else {
                say(host, &usage(sub));
                return;
            };
            animalrancher::drain(host, pos, amount);
        }
        "draws" => {
            let (Some(wool), Some(dye)) = (integer(invocation, "wool"), integer(invocation, "dye"))
            else {
                say(host, &usage(sub));
                return;
            };
            let draws = crate::rancher::Draws {
                wool: wool.clamp(0, crate::rancher::WOOL_EXTRA - 1),
                dye: dye != 0,
            };
            animalrancher::pin_draws(host.dimension(), pos, draws);
            say(
                host,
                &format!(
                    "Animal Rancher at {pos:?}: the next attempt draws wool {} and dye {}.",
                    draws.wool, draws.dye as u8
                ),
            );
        }
        _ => say(host, &usage(sub)),
    }
}

/// `/industrialforegoing` on the animal baby separator: the readout, the buffer and bar setters,
/// and the `movingAdults` mode toggle (0 babies, 1 adults).
fn separator_command(
    host: &mut dyn ServerHost,
    invocation: &CommandInvocation,
    pos: [i32; 3],
    sub: &str,
) {
    match sub {
        "info" => {
            let line = separatornet::readout(host, pos);
            say(host, &line);
        }
        "energy" | "progress" => {
            let (argument, full, unit, key) = match sub {
                "energy" => ("amount", separator::CAPACITY_FE, "FE", "energy"),
                _ => ("ticks", separator::MAX_PROGRESS, "ticks of bar", "progress"),
            };
            let Some(value) = integer(invocation, argument) else {
                say(host, &usage(sub));
                return;
            };
            let value = value.clamp(0, full);
            let changed = separatornet::set_int(host, pos, key, value);
            say(
                host,
                &if changed {
                    format!("Animal Baby Separator at {pos:?}: {value}/{full} {unit}.")
                } else {
                    format!("{pos:?} is not an animal baby separator.")
                },
            );
        }
        "mode" => {
            let Some(adults) = integer(invocation, "adults") else {
                say(host, &usage(sub));
                return;
            };
            let adults = adults != 0;
            let changed = separatornet::set_mode(host, pos, adults);
            let moving = separator::Mode::from_saved(adults).label();
            say(
                host,
                &if changed {
                    format!("Animal Baby Separator at {pos:?}: moving {moving}.")
                } else {
                    format!("{pos:?} is not an animal baby separator.")
                },
            );
        }
        _ => say(host, &usage(sub)),
    }
}

/// `/industrialforegoing` on the animal feeder: the readout and the buffer and bar setters.
fn feeder_command(
    host: &mut dyn ServerHost,
    invocation: &CommandInvocation,
    pos: [i32; 3],
    sub: &str,
) {
    match sub {
        "info" => {
            let line = feedernet::readout(host, pos);
            say(host, &line);
        }
        "energy" | "progress" => {
            let (argument, full, unit, key) = match sub {
                "energy" => ("amount", feeder::CAPACITY_FE, "FE", "energy"),
                _ => ("ticks", feeder::MAX_PROGRESS, "ticks of bar", "progress"),
            };
            let Some(value) = integer(invocation, argument) else {
                say(host, &usage(sub));
                return;
            };
            let value = value.clamp(0, full);
            let changed = feedernet::set_int(host, pos, key, value);
            say(
                host,
                &if changed {
                    format!("Animal Feeder at {pos:?}: {value}/{full} {unit}.")
                } else {
                    format!("{pos:?} is not an animal feeder.")
                },
            );
        }
        _ => say(host, &usage(sub)),
    }
}

/// The machine's state, as `/industrialforegoing info` prints it.
fn readout(host: &mut dyn ServerHost, pos: [i32; 3]) -> String {
    let Some(level) = host.level(host.dimension()) else {
        return format!("{pos:?} is not a water condensator.");
    };
    let Some(entity) = our_entity(host, pos, BLOCK) else {
        return format!("{pos:?} is not a water condensator.");
    };
    let Some(data) = entity.data(host) else {
        return format!("{pos:?} is not a mod block entity.");
    };
    let energy = read_int(&data, KEY_ENERGY).clamp(0, CAPACITY_FE);
    let water = read_tank(&data).clamp(0, TANK_CAPACITY_MB);
    let progress = read_progress(&data).unwrap_or(MAX_PROGRESS);
    let augments = read_augments(&data);
    let sources = water_sources(host, pos);
    let facing = level
        .block_property(host, pos, SUBFACING)
        .unwrap_or_else(|| "unknown".to_owned());
    let time = level.game_time(host).unwrap_or(0);
    format!(
        "Water Condensator at {pos:?}: {energy}/{CAPACITY_FE} FE, water {water}/{TANK_CAPACITY_MB} mB, sources {sources}, progress {progress}/{}, augments speed {} efficiency {:.2}, facing {facing}, t={time}",
        augments.bar_max(),
        augments.speed,
        augments.efficiency,
    )
}

// ---------------------------------------------------------------------------
// Saved-compound reads and writes
// ---------------------------------------------------------------------------

fn read_int(nbt: &Compound, key: &str) -> i32 {
    match nbt.get(&key.into()) {
        Some(Tag::Int(value)) => *value,
        _ => 0,
    }
}

fn write_int(nbt: &mut Compound, key: &str, value: i32) {
    nbt.insert(key.into(), Tag::Int(value));
}

/// A machine saved before this slice (or just placed) has no bar yet: full, as
/// `ProgressBarComponent` starts it.
fn read_progress(nbt: &Compound) -> Option<i32> {
    match nbt.get(&KEY_PROGRESS.into()) {
        Some(Tag::Int(value)) => Some(*value),
        _ => None,
    }
}

// ---------------------------------------------------------------------------
// The augment slots (slice 3)
// ---------------------------------------------------------------------------

/// The machine's two augment slots, the `titanium:augments` component each
/// item carried; an empty compound (or a missing entry) is an empty slot.
fn augment_slots(nbt: &Compound) -> [Option<Compound>; AUGMENT_SLOTS] {
    let mut slots = [const { None }; AUGMENT_SLOTS];
    let Some(Tag::List(entries)) = nbt.get(&KEY_AUGMENTS.into()) else {
        return slots;
    };
    for (slot, entry) in slots.iter_mut().zip(entries) {
        if let Tag::Compound(component) = entry
            && !component.is_empty()
        {
            *slot = Some(component.clone());
        }
    }
    slots
}

/// Write both slots back, keeping the positions: an empty slot is an empty
/// compound, so slot 1 does not move to slot 0.
fn write_augment_slots(nbt: &mut Compound, slots: &[Option<Compound>; AUGMENT_SLOTS]) {
    let entries = slots
        .iter()
        .map(|slot| Tag::Compound(slot.clone().unwrap_or_default()))
        .collect();
    nbt.insert(KEY_AUGMENTS.into(), Tag::List(entries));
}

/// The augments in force, decoded from the saved slots.
pub(crate) fn read_augments(nbt: &Compound) -> Augments {
    Augments::from_slots(augment_slots(nbt).map(|slot| slot.as_ref().and_then(decode_augment)))
}

/// Whether a machine's saved compound holds a seated augment in either slot.
pub(crate) fn has_seated_augment(nbt: &Compound) -> bool {
    augment_slots(nbt).iter().any(Option::is_some)
}

/// The saved augment slots, for a carried payload that is an allowlist: the key is this package's
/// own, so it travels with the machine's item and nowhere else.
pub(crate) fn carried_augment_slots(nbt: &Compound) -> Option<Tag> {
    match nbt.get(&KEY_AUGMENTS.into()) {
        Some(Tag::List(entries)) => Some(Tag::List(entries.clone())),
        _ => None,
    }
}

/// The augment an item's `titanium:augments` component names, speed first as
/// `canAcceptAugment` asks; `None` for a component this machine does not read.
pub(crate) fn decode_augment(component: &Compound) -> Option<Augment> {
    AugmentType::ALL.into_iter().find_map(|kind| {
        let value = number(component, kind.name())?;
        Some(Augment { kind, value })
    })
}

/// A component value as the float Titanium stores: a data pack's JSON number
/// reaches it as a `Double`, a `/give`'s SNBT as a `Float`, a hand-written one
/// as an `Int`.
fn number(nbt: &Compound, key: &str) -> Option<f32> {
    match nbt.get(&key.into())? {
        Tag::Float(bits) => Some(f32::from_bits(*bits)),
        Tag::Double(bits) => Some(f64::from_bits(*bits) as f32),
        Tag::Int(value) => Some(*value as f32),
        _ => None,
    }
}

/// The `titanium:augments` component a clicked stack carries: its own override
/// when it has one, else the item's declared default (`AugmentWrapper`'s
/// `stack.getOrDefault(ATTACHMENT, …)` reads the effective component).
pub(crate) fn augment_component(host: &dyn Host, stack: &ItemStack) -> Option<Compound> {
    let patch = stack.components().map(|components| components.as_nbt());
    if let Some(Tag::Compound(component)) =
        patch.and_then(|patch| patch.get(&AUGMENT_COMPONENT.into()))
    {
        return Some(component.clone());
    }
    match host.item_default_component(stack.item(), AUGMENT_COMPONENT) {
        Some(Tag::Compound(component)) => Some(component),
        _ => None,
    }
}

/// Queue augment seatings for the level's next `level_tick_post`.
pub(crate) fn queue_seatings(seatings: Vec<Seating>) {
    if let Ok(mut queued) = SEATING.lock() {
        queued.extend(seatings);
    }
}

/// Take every queued seating.
fn take_seatings() -> Vec<Seating> {
    SEATING
        .lock()
        .map(|mut queued| std::mem::take(&mut *queued))
        .unwrap_or_default()
}

/// Queue one generator's neighbour push for its level's next `level_tick_post`.
pub(crate) fn queue_energy_push(dimension: &'static str, pos: [i32; 3], limit: i32) {
    queue_pushes(vec![Push {
        dimension,
        pos,
        limit,
    }]);
}

/// Put pushes back for a later level's tick.
fn queue_pushes(pushes: Vec<Push>) {
    if let Ok(mut queued) = PUSH.lock() {
        queued.extend(pushes);
    }
}

/// Take every queued push.
fn take_pushes() -> Vec<Push> {
    PUSH.lock()
        .map(|mut queued| std::mem::take(&mut *queued))
        .unwrap_or_default()
}

/// Serve one generator's six neighbours, in `Direction`'s order, as Titanium's
/// `GeneratorTile.serverTick` does: each neighbour that answers an energy capability takes up to
/// the generator's extract limit, and the generator loses exactly what it took. One transaction
/// per side, with both handles re-read inside it.
fn push_energy(host: &mut dyn ServerHost, level: LevelRef, push: Push) {
    for side in Direction::ALL {
        let step = side.normal();
        let neighbour = [
            push.pos[0] + step[0],
            push.pos[1] + step[1],
            push.pos[2] + step[2],
        ];
        let _ = host.transaction(|host, tx| -> Result<u32, ()> {
            let Some(from) = level.capability(&mut *host, &ENERGY, push.pos, Some(side)) else {
                return Ok(0);
            };
            let Some(to) = level.capability(&mut *host, &ENERGY, neighbour, Some(side.opposite()))
            else {
                return Ok(0);
            };
            let room = i32::try_from(
                to.capacity(&mut *host)
                    .saturating_sub(to.amount(&mut *host)),
            )
            .unwrap_or(i32::MAX);
            let buffer = i32::try_from(from.amount(&mut *host)).unwrap_or(i32::MAX);
            let want = generator::side_move(buffer, push.limit, room);
            let Ok(want) = u32::try_from(want) else {
                return Ok(0);
            };
            Ok(move_energy(&mut *host, &from, &to, want, tx).unwrap_or(0))
        });
    }
}

/// Seat one queued augment: the first empty slot of the machine at `pos` takes
/// the component, then one comes out of the hand that clicked. A second augment
/// of a type the machine already has is refused (`canAcceptAugment`), and
/// nothing is taken from the hand.
fn seat_augment(host: &mut dyn ServerHost, level: mod_api::LevelRef, seat: &Seating) {
    let Some(entity) = host.block_entity(level, seat.pos) else {
        return;
    };
    // Either machine of this package: both take augments in two slots.
    if !is_our_entity_kind(&*host, entity) {
        return;
    }
    let Some(saved) = entity.data(&*host) else {
        return;
    };
    let mut slots = augment_slots(&saved);
    if slots
        .iter()
        .flatten()
        .filter_map(decode_augment)
        .any(|seated| seated.kind == seat.kind)
    {
        return;
    }
    let Some(index) = slots.iter().position(Option::is_none) else {
        return;
    };
    slots[index] = Some(seat.component.clone());
    let mut patch = Compound::new();
    write_augment_slots(&mut patch, &slots);
    if entity.merge_data(host, patch).unwrap_or(false) {
        shrink_held(host, seat);
    }
}

/// Take one augment out of the hand that clicked: the selected hotbar slot for
/// the main hand, the off hand's own slot for the other.
fn shrink_held(host: &mut dyn ServerHost, seat: &Seating) {
    let Some(player) = host.player(seat.player) else {
        return;
    };
    let slot = match seat.hand {
        Hand::Main => player.selected_slot(&*host).map(|slot| slot as u32),
        Hand::Off => Some(40),
    };
    let Some(slot) = slot else {
        return;
    };
    let rest = seat.stack.clone().shrink(1);
    let _ = player.set_inventory_slot(host, slot, rest);
}

/// Whether `entity` is one of this package's machines: all four take augments in two slots.
fn is_our_entity_kind(host: &dyn Host, entity: BlockEntityRef) -> bool {
    let Some(kind) = entity.kind(host) else {
        return false;
    };
    MACHINE_KIND.get() == Some(&kind)
        || dissolution::kind() == Some(kind)
        || fluidchain::kind_of(entity, host)
        || laserdrill::kind_of(entity, host)
        || fluidbase::kind_of(entity, host)
        || mobslaughter::kind_of(entity, host)
        || mobcrusher::kind_of(entity, host)
        || mobduplicator::kind_of(entity, host)
        || animalrancher::kind_of(entity, host)
        || separatornet::kind_of(entity, host)
        || feedernet::kind_of(entity, host)
        || sewernet::kind_of(entity, host)
        || plantnet::kind_of(entity, host)
        || plantgathernet::kind_of(entity, host)
        || plantsowernet::kind_of(entity, host)
        || fluidplacernet::kind_of(entity, host)
        || blockplacernet::kind_of(entity, host)
        || blockbreakernet::kind_of(entity, host)
        || fluidcollectornet::kind_of(entity, host)
        || fluidsievingnet::kind_of(entity, host)
}

/// The tank's amount, in the declaration's shape: one entry per tank under `fluids`.
fn read_tank(nbt: &Compound) -> i32 {
    let Some(Tag::List(entries)) = nbt.get(&"fluids".into()) else {
        return 0;
    };
    let Some(Tag::Compound(entry)) = entries.first() else {
        return 0;
    };
    match entry.get(&"Fluid".into()) {
        Some(Tag::String(fluid)) if fluid.to_string_lossy() == WATER => {}
        _ => return 0,
    }
    match entry.get(&"Amount".into()) {
        Some(Tag::Int(amount)) => *amount,
        _ => 0,
    }
}

// ---------------------------------------------------------------------------
// The machine on its own item (slice 2)
// ---------------------------------------------------------------------------

/// The block entity type's registry id, which `minecraft:block_entity_data` tags its payload with
/// (vanilla's `TypedEntityData` only loads data whose `id` names the block entity it is placed as).
const BLOCK_ENTITY_TYPE_ID: &str = "industrialforegoing:water_condensator";
/// The vanilla component that moves a block entity's saved data on its item
/// (`BlockEntity.applyComponentsFromItemStack`).
const BLOCK_ENTITY_DATA: &str = "minecraft:block_entity_data";

/// Whether the machine holds anything worth carrying on its item: FE, water or a bar part way
/// through. An empty machine's item stays plain, so nothing has to be clamped back on placing it.
fn has_contents(saved: &Compound) -> bool {
    let machine = Condensator::from_saved(
        read_int(saved, KEY_ENERGY),
        read_tank(saved),
        read_progress(saved),
    );
    machine.energy > 0
        || machine.water_mb > 0
        || machine.progress != MAX_PROGRESS
        || augment_slots(saved).iter().any(Option::is_some)
}

/// The `minecraft:block_entity_data` payload a broken machine's item carries: the block entity's
/// own saved compound, tagged with `type_id` (vanilla's `TypedEntityData` only loads data whose
/// `id` names the block entity it is placed as).
pub(crate) fn carried_patch(type_id: &str, saved: &Compound) -> Compound {
    let mut payload = saved.clone();
    payload.insert("id".into(), Tag::String(type_id.into()));
    let mut patch = Compound::new();
    patch.insert(BLOCK_ENTITY_DATA.into(), Tag::Compound(payload));
    patch
}

/// The corrections a placed machine needs when the item it came from carried values outside the
/// three capacities (`/give` with a hand-written component, or a save from another version).
/// `None` when the saved compound is already within range.
fn clamp_patch(saved: &Compound) -> Option<Compound> {
    let energy = read_int(saved, KEY_ENERGY);
    let water = read_tank(saved);
    let progress = read_progress(saved).unwrap_or(MAX_PROGRESS);
    let machine = Condensator::from_saved(energy, water, Some(progress));
    let mut patch = Compound::new();
    let mut changed = false;
    if machine.energy != energy {
        write_int(&mut patch, KEY_ENERGY, machine.energy);
        changed = true;
    }
    if machine.water_mb != water {
        write_tank(&mut patch, machine.water_mb);
        changed = true;
    }
    if machine.progress != progress {
        write_int(&mut patch, KEY_PROGRESS, machine.progress);
        changed = true;
    }
    changed.then_some(patch)
}

/// Write the tank back in the same shape (one tank).
fn write_tank(nbt: &mut Compound, mb: i32) {
    let mut entry = Compound::new();
    entry.insert(
        "Fluid".into(),
        Tag::String(if mb > 0 { WATER } else { "minecraft:empty" }.into()),
    );
    entry.insert("Amount".into(), Tag::Int(mb.clamp(0, TANK_CAPACITY_MB)));
    nbt.insert("fluids".into(), Tag::List(vec![Tag::Compound(entry)]));
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The port's own `register`, run **once** for the whole test binary through the SDK's
    /// registration path. It is what mints this package's `ItemKey`s — the type has no public
    /// constructor, and a unit test that needs an `ItemStack` reads them from the module statics
    /// after this call — and its `Result` is the engine's own verdict.
    pub(crate) fn register_once() -> &'static Result<(), Vec<String>> {
        static RESULT: std::sync::OnceLock<Result<(), Vec<String>>> = std::sync::OnceLock::new();
        RESULT.get_or_init(|| {
            let category = |_: &str| false;
            let position = |_: &str| None;
            let schema = mod_api::__private::RuleSchema {
                category: &category,
                position: &position,
                rule_count: 0,
            };
            let mods = vec![mod_api::ModEntry::new("industrialforegoing", Box::new(Mod))];
            mod_api::__private::install_parts(&mods, &schema, |_: &mod_api::DimensionSettings| {
                false
            })
        })
    }

    /// The engine refuses a package that attaches one Part type to one block twice, and
    /// [`mod_api::Registrar::block_entity_part`] already puts the block half of a block-entity part
    /// on every block of its declared type (`expand_block_entity_parts`). This runs the port's own
    /// `register` through the SDK's registration path, so the assertion is the engine's own verdict:
    /// with the redundant `block_part` call it answered `Mod parts refused: … Machine is attached to
    /// industrialforegoing:water_condensator twice`.
    #[test]
    fn the_engine_accepts_every_part_of_this_package() {
        let refused = register_once();
        assert!(
            refused.is_ok(),
            "the engine refuses this package: {refused:?}"
        );
    }

    /// Two of this package's own item keys, for the rules that take an `ItemStack`.
    pub(crate) fn two_item_keys() -> (mod_api::ItemKey, mod_api::ItemKey) {
        let _ = register_once();
        (
            mobcrusher::item().expect("the crusher's item key"),
            fluidbase::item().expect("the fluid base's item key"),
        )
    }

    #[test]
    fn a_placer_turns_the_machine_toward_itself() {
        assert_eq!(facing_for_yaw(0.0), "north");
        assert_eq!(facing_for_yaw(90.0), "east");
        assert_eq!(facing_for_yaw(180.0), "south");
        assert_eq!(facing_for_yaw(270.0), "west");
        // West of the block, looking east: a placer at 270° or -90° is the same quarter.
        assert_eq!(facing_for_yaw(-90.0), "west");
        assert_eq!(facing_for_yaw(360.0), "north");
        // Inside a quarter, the nearer of the two values wins.
        assert_eq!(facing_for_yaw(44.0), "north");
        assert_eq!(facing_for_yaw(46.0), "east");
    }

    #[test]
    fn the_tank_round_trips_through_the_saved_compound() {
        let mut nbt = Compound::new();
        assert_eq!(read_tank(&nbt), 0);
        write_tank(&mut nbt, 1234);
        assert_eq!(read_tank(&nbt), 1234);
        write_tank(&mut nbt, 0);
        assert_eq!(read_tank(&nbt), 0);
    }

    #[test]
    fn a_tank_holding_another_fluid_reads_empty() {
        let mut entry = Compound::new();
        entry.insert("Fluid".into(), Tag::String("minecraft:lava".into()));
        entry.insert("Amount".into(), Tag::Int(500));
        let mut nbt = Compound::new();
        nbt.insert("fluids".into(), Tag::List(vec![Tag::Compound(entry)]));
        assert_eq!(read_tank(&nbt), 0);
    }

    #[test]
    fn the_tank_never_saves_more_than_it_holds() {
        let mut nbt = Compound::new();
        write_tank(&mut nbt, TANK_CAPACITY_MB + 5);
        assert_eq!(read_tank(&nbt), TANK_CAPACITY_MB);
    }

    /// The family rule of slice 2: a broken machine's item carries the machine, and placing it
    /// puts those numbers back. The payload is vanilla's `minecraft:block_entity_data` because
    /// the pin loads that component into the new block entity before the block is placed.
    #[test]
    fn the_machine_s_item_carries_its_saved_state() {
        let mut nbt = Compound::new();
        write_int(&mut nbt, KEY_ENERGY, 7_000);
        write_tank(&mut nbt, 5_000);
        write_int(&mut nbt, KEY_PROGRESS, 40);
        assert!(
            has_contents(&nbt),
            "a machine holding FE, water and a part-done bar has something to carry"
        );
        let patch = carried_patch(BLOCK_ENTITY_TYPE_ID, &nbt);
        let Some(Tag::Compound(payload)) = patch.get(&BLOCK_ENTITY_DATA.into()) else {
            panic!("the patch has no {BLOCK_ENTITY_DATA}");
        };
        assert_eq!(
            payload.get(&"id".into()),
            Some(&Tag::String(BLOCK_ENTITY_TYPE_ID.into())),
            "vanilla's TypedEntityData needs the block entity type id"
        );
        let machine = Condensator::from_saved(
            read_int(payload, KEY_ENERGY),
            read_tank(payload),
            read_progress(payload),
        );
        assert_eq!(
            (machine.energy, machine.water_mb, machine.progress),
            (7_000, 5_000, 40),
            "the machine's own saved numbers travel unchanged"
        );
    }

    #[test]
    fn an_empty_machine_has_nothing_to_carry() {
        let mut nbt = Compound::new();
        write_int(&mut nbt, KEY_ENERGY, 0);
        write_tank(&mut nbt, 0);
        write_int(&mut nbt, KEY_PROGRESS, MAX_PROGRESS);
        assert!(!has_contents(&nbt), "an empty machine's item stays plain");
    }

    /// A `/give` (or an older save) can carry anything: placing it must clamp to the three
    /// capacities, as upstream's `EnergyStorageComponent`/`FluidTank.setFluid` do on load.
    #[test]
    fn a_placed_machine_clamps_what_its_item_carried() {
        let mut too_much = Compound::new();
        write_int(&mut too_much, KEY_ENERGY, 50_000);
        // A hand-written amount, not `write_tank`: that one clamps as it saves.
        let mut entry = Compound::new();
        entry.insert("Fluid".into(), Tag::String(WATER.into()));
        entry.insert("Amount".into(), Tag::Int(999_999));
        too_much.insert("fluids".into(), Tag::List(vec![Tag::Compound(entry)]));
        write_int(&mut too_much, KEY_PROGRESS, 500);
        let patch = clamp_patch(&too_much).expect("an out-of-range machine is corrected");
        assert_eq!(read_int(&patch, KEY_ENERGY), CAPACITY_FE);
        assert_eq!(read_tank(&patch), TANK_CAPACITY_MB);
        assert_eq!(read_progress(&patch), Some(MAX_PROGRESS));

        let mut fine = Compound::new();
        write_int(&mut fine, KEY_ENERGY, 4_000);
        write_tank(&mut fine, 1_000);
        write_int(&mut fine, KEY_PROGRESS, 25);
        assert!(
            clamp_patch(&fine).is_none(),
            "a machine within capacity is left exactly as it was"
        );
    }

    // -----------------------------------------------------------------------
    // The augment slots (slice 3)
    // -----------------------------------------------------------------------

    /// A `titanium:augments` component: Titanium's `Map<String, Float>`, which
    /// a data pack's JSON reaches as a double and a `/give`'s SNBT as a float.
    fn component(kind: &str, value: Tag) -> Compound {
        let mut map = Compound::new();
        map.insert(kind.into(), value);
        map
    }

    #[test]
    fn an_augment_component_decodes_speed_before_efficiency() {
        assert_eq!(
            decode_augment(&component("Speed", Tag::Float(4.0f32.to_bits()))),
            Some(Augment {
                kind: AugmentType::Speed,
                value: 4.0
            })
        );
        let both = {
            let mut map = component("Efficiency", Tag::Double(0.8f64.to_bits()));
            map.insert("Speed".into(), Tag::Float(3.0f32.to_bits()));
            map
        };
        assert_eq!(
            decode_augment(&both).map(|augment| augment.kind),
            Some(AugmentType::Speed),
            "canAcceptAugment asks Speed first"
        );
        assert_eq!(
            decode_augment(&component("Efficiency", Tag::Double(0.8f64.to_bits()))),
            Some(Augment {
                kind: AugmentType::Efficiency,
                value: 0.8
            }),
            "a data pack's JSON number is a Double"
        );
        assert_eq!(
            decode_augment(&component("Speed", Tag::Int(3))),
            Some(Augment {
                kind: AugmentType::Speed,
                value: 3.0
            })
        );
        assert_eq!(
            decode_augment(&component("Processing", Tag::Float(3.0f32.to_bits()))),
            None
        );
        assert_eq!(decode_augment(&Compound::new()), None);
    }

    #[test]
    fn a_seated_augment_round_trips_through_the_saved_compound() {
        let speed_four = component("Speed", Tag::Float(4.0f32.to_bits()));
        let mut nbt = Compound::new();
        assert_eq!(augment_slots(&nbt), [None, None]);
        write_augment_slots(&mut nbt, &[Some(speed_four.clone()), None]);
        assert_eq!(augment_slots(&nbt), [Some(speed_four), None]);
        assert_eq!(read_augments(&nbt).speed, 4);
    }

    #[test]
    fn the_two_slots_keep_their_positions() {
        let efficiency = component("Efficiency", Tag::Double(0.8f64.to_bits()));
        let mut nbt = Compound::new();
        write_augment_slots(&mut nbt, &[None, Some(efficiency.clone())]);
        let slots = augment_slots(&nbt);
        assert_eq!(slots[0], None, "the first slot stays empty");
        assert_eq!(slots[1], Some(efficiency));
        let augments = read_augments(&nbt);
        assert_eq!(augments.efficiency, 0.8);
        assert_eq!(augments.speed, 1, "no speed augment is the base rate");
    }

    #[test]
    fn an_empty_machine_with_only_an_augment_has_something_to_carry() {
        let mut nbt = Compound::new();
        assert!(!has_contents(&nbt), "a fresh machine carries nothing");
        write_augment_slots(
            &mut nbt,
            &[Some(component("Speed", Tag::Float(3.0f32.to_bits()))), None],
        );
        assert!(
            has_contents(&nbt),
            "a machine holding an augment has something to carry"
        );
    }
}

/// The slice-4 census: the `ModuleCore` items and blocks this package ships, checked as **files**.
///
/// The slice is data, so its rules are the shape of the package: every id upstream's `ModuleCore`
/// registers for this set is declared once, has a model whose texture exists and a name, carries the
/// tag the pack's add-ons bind to, and is named by a recipe whose every ingredient resolves to
/// something this package (or vanilla) actually has. A recipe that names an absent tag is exactly the
/// defect 26.3 answers by dropping the whole recipe (slice 2's `#c:plastics` list), so that rule is
/// pinned here rather than discovered in a world.
#[cfg(test)]
mod content {
    use std::path::PathBuf;

    /// The 16 dye colours, in `DyeColor`'s order — the order of the jar's `laser_lens<0-15>`
    /// textures and of `ModuleCore.LASER_LENS`.
    const COLOURS: [&str; 16] = [
        "white",
        "orange",
        "magenta",
        "light_blue",
        "yellow",
        "lime",
        "pink",
        "gray",
        "light_gray",
        "cyan",
        "purple",
        "blue",
        "brown",
        "green",
        "red",
        "black",
    ];

    /// The four `MachineFrameBlock`s (`ModuleCore.PITY` … `SUPREME`).
    const FRAMES: [&str; 4] = [
        "machine_frame_pity",
        "machine_frame_simple",
        "machine_frame_advanced",
        "machine_frame_supreme",
    ];

    /// The plain items `ModuleCore` registers for this set: the three gears, the plastic and
    /// (slice 6) the dry rubber.
    const PLAIN_ITEMS: [&str; 5] = [
        "iron_gear",
        "gold_gear",
        "diamond_gear",
        "plastic",
        "dryrubber",
    ];

    /// The mob slaughter factory and the pink slime set (slice 9).
    const SLAUGHTER: [&str; 1] = ["mob_slaughter_factory"];
    const PINK_ITEMS: [&str; 2] = ["pink_slime", "pink_slime_ingot"];
    const PINK_BLOCK: &str = "pink_slime_block";

    /// The latex chain's two machines (slice 6).
    const LATEX: [&str; 2] = ["fluid_extractor", "latex_processing_unit"];

    /// The laser drill and its ore base (slice 7).
    const LASER: [&str; 2] = ["laser_drill", "ore_laser_base"];

    /// The fluid laser base (slice 8).
    const FLUID_LASER: [&str; 1] = ["fluid_laser_base"];

    /// The animal rancher (slice 13), the animal baby separator (slice 56) and the animal feeder
    /// (slice 58).
    const ANIMAL: [&str; 3] = ["animal_rancher", "animal_baby_separator", "animal_feeder"];

    /// The sewage chain's two machines (slice 15).
    const SEWAGE_BLOCKS: [&str; 2] = ["sewer", "sewage_composter"];
    const PLANT_BLOCKS: [&str; 3] = ["plant_fertilizer", "plant_gatherer", "plant_sower"];

    /// The port root, which is also the package root.
    fn root() -> PathBuf {
        PathBuf::from(env!("CARGO_MANIFEST_DIR"))
    }

    /// A file of the package, by its path inside it.
    fn read(path: &str) -> String {
        let full = root().join(path);
        std::fs::read_to_string(&full).unwrap_or_else(|error| panic!("{}: {error}", full.display()))
    }

    /// Whether the package holds `path`.
    fn has(path: &str) -> bool {
        root().join(path).is_file()
    }

    /// The `industrialforegoing:<path>` of an id, as the files are named.
    fn path_of(id: &str) -> &str {
        id.strip_prefix("industrialforegoing:").unwrap_or(id)
    }

    /// Every `"…"` string of a JSON file, in order; enough to walk a carried recipe's ids without a
    /// JSON parser in the crate (the SDK's `serde_json` is not this crate's dependency).
    fn strings(json: &str) -> Vec<String> {
        let mut out = Vec::new();
        let mut chars = json.chars();
        while let Some(c) = chars.next() {
            if c != '"' {
                continue;
            }
            let mut current = String::new();
            while let Some(c) = chars.next() {
                match c {
                    '\\' => {
                        if let Some(escaped) = chars.next() {
                            current.push(escaped);
                        }
                    }
                    '"' => break,
                    other => current.push(other),
                }
            }
            out.push(current);
        }
        out
    }

    /// The recipe files the package carries (`data/industrialforegoing/recipe/**`).
    fn recipes() -> Vec<PathBuf> {
        fn walk(dir: &std::path::Path, out: &mut Vec<PathBuf>) {
            let Ok(entries) = std::fs::read_dir(dir) else {
                return;
            };
            for entry in entries.flatten() {
                let path = entry.path();
                if path.is_dir() {
                    walk(&path, out);
                } else if path.extension().is_some_and(|ext| ext == "json") {
                    out.push(path);
                }
            }
        }
        let mut out = Vec::new();
        walk(&root().join("data/industrialforegoing/recipe"), &mut out);
        out.sort();
        out
    }

    /// Every id the package declares as an item or a block item.
    fn declared_ids() -> Vec<String> {
        let mut out = Vec::new();
        for kind in ["item", "block"] {
            let dir = root().join(format!("data/industrialforegoing/horizon/{kind}"));
            let Ok(entries) = std::fs::read_dir(&dir) else {
                continue;
            };
            for entry in entries.flatten() {
                let path = entry.path();
                let Some(stem) = path.file_stem().and_then(|s| s.to_str()) else {
                    continue;
                };
                out.push(format!("industrialforegoing:{stem}"));
            }
        }
        out.sort();
        out
    }

    #[test]
    fn every_module_core_id_of_this_slice_is_declared_once() {
        for frame in FRAMES {
            assert!(
                has(&format!(
                    "data/industrialforegoing/horizon/block/{frame}.json"
                )),
                "{frame} is a block upstream registers and this package does not declare"
            );
        }
        for item in PLAIN_ITEMS {
            assert!(
                has(&format!(
                    "data/industrialforegoing/horizon/item/{item}.json"
                )),
                "{item} is an item upstream registers and this package does not declare"
            );
        }
        for colour in COLOURS {
            let lens = format!("{colour}_laser_lens");
            assert!(
                has(&format!(
                    "data/industrialforegoing/horizon/item/{lens}.json"
                )),
                "{lens} is one of the 16 LaserLensItems upstream registers"
            );
        }
        let ids = declared_ids();
        let mut expected: Vec<String> = FRAMES
            .iter()
            .map(|id| format!("industrialforegoing:{id}"))
            .collect();
        expected.extend(PLAIN_ITEMS.map(|id| format!("industrialforegoing:{id}")));
        expected.extend(COLOURS.map(|colour| format!("industrialforegoing:{colour}_laser_lens")));
        // The earlier slices' ids stay declared beside this slice's, and slice 5's block.
        expected.extend(
            [
                "water_condensator",
                "dissolution_chamber",
                "fluid_extractor",
                "latex_processing_unit",
                "laser_drill",
                "ore_laser_base",
                "fluid_laser_base",
                "mob_slaughter_factory",
                "mob_crusher",
                "mob_duplicator",
                "mob_imprisonment_tool",
                "animal_rancher",
                "animal_baby_separator",
                "animal_feeder",
                "pink_slime",
                "pink_slime_ingot",
                "pink_slime_block",
                "speed_addon_tier_1",
                "speed_addon_tier_2",
                "efficiency_addon_tier_1",
                "efficiency_addon_tier_2",
                "sewer",
                "sewage_composter",
                "fertilizer",
                "plant_fertilizer",
                "plant_gatherer",
                "plant_sower",
                "fluid_placer",
                "block_placer",
                "block_breaker",
                "fluid_collector",
                "fluid_sieving_machine",
                "washing_factory",
                "fermentation_station",
                "mycelial_magma",
                "mycelial_furnace",
                "mycelial_ender",
                "mycelial_explosive",
                "mycelial_frosty",
                "mycelial_halitosis",
                "mycelial_pink",
                "mycelial_netherstar",
                "mycelial_death",
                "mycelial_rocket",
                "mycelial_crimed",
                "mycelial_meatallurgic",
                "mycelial_culinary",
                "mycelial_potion",
                "mycelial_disenchantment",
                "mycelial_reactor",
                "bioreactor",
                "biofuel_generator",
                "pitiful_generator",
                "resourceful_furnace",
                "sludge_refiner",
            ]
            .map(|id| format!("industrialforegoing:{id}")),
        );
        expected.sort();
        assert_eq!(
            ids, expected,
            "the package declares the four frames, the three gears, plastic, the 16 lenses and \
             the earlier slices' ids, and nothing else"
        );
    }

    #[test]
    fn every_declared_item_has_a_model_and_a_26_3_definition() {
        for id in declared_ids() {
            let path = path_of(&id).to_owned();
            assert!(
                has(&format!("assets/industrialforegoing/items/{path}.json")),
                "{id} has no 26.3 item definition (assets/industrialforegoing/items/{path}.json)"
            );
            let model = format!("assets/industrialforegoing/models/item/{path}.json");
            let text = read(&model);
            for layer in strings(&text)
                .iter()
                .filter(|s| s.starts_with("industrialforegoing:item/"))
            {
                let texture = layer.trim_start_matches("industrialforegoing:item/");
                assert!(
                    has(&format!(
                        "assets/industrialforegoing/textures/item/{texture}.png"
                    )),
                    "{model} names the texture {layer}, which this package does not carry"
                );
            }
        }
        for block in FRAMES
            .iter()
            .copied()
            .chain(LASER.iter().copied())
            .chain(SLAUGHTER.iter().copied())
            .chain(ANIMAL.iter().copied())
            .chain(SEWAGE_BLOCKS.iter().copied())
            .chain(PLANT_BLOCKS.iter().copied())
            .chain(std::iter::once(PINK_BLOCK))
        {
            assert!(
                has(&format!(
                    "assets/industrialforegoing/blockstates/{block}.json"
                )),
                "{block} has no blockstate"
            );
            let model = format!("assets/industrialforegoing/models/block/{block}.json");
            let text = read(&model);
            for texture in strings(&text)
                .iter()
                .filter(|s| s.starts_with("industrialforegoing:block/"))
            {
                let file = texture.trim_start_matches("industrialforegoing:block/");
                if has(&format!(
                    "assets/industrialforegoing/models/block/{file}.json"
                )) {
                    // A model's `parent`, not a texture (the two lasers inherit
                    // `base_block`, whose own textures this check reads).
                    continue;
                }
                assert!(
                    has(&format!(
                        "assets/industrialforegoing/textures/block/{file}.png"
                    )),
                    "{model} names the texture {texture}, which this package does not carry"
                );
            }
        }
    }

    #[test]
    fn every_declared_id_has_a_name() {
        let lang = read("assets/industrialforegoing/lang/en_us.json");
        let names = strings(&lang);
        for block in FRAMES
            .iter()
            .copied()
            .chain(LATEX.iter().copied())
            .chain(LASER.iter().copied())
            .chain(SLAUGHTER.iter().copied())
            .chain(ANIMAL.iter().copied())
            .chain(SEWAGE_BLOCKS.iter().copied())
            .chain(PLANT_BLOCKS.iter().copied())
            .chain(std::iter::once(PINK_BLOCK))
        {
            let key = format!("block.industrialforegoing.{block}");
            assert!(
                names.contains(&key),
                "{key} has no English name, so the game shows the raw key"
            );
        }
        let mut items: Vec<String> = PLAIN_ITEMS.iter().map(|item| (*item).to_owned()).collect();
        items.extend(COLOURS.map(|colour| format!("{colour}_laser_lens")));
        items.extend(PINK_ITEMS.map(str::to_owned));
        for item in items {
            let key = format!("item.industrialforegoing.{item}");
            assert!(
                names.contains(&key),
                "{key} has no English name, so the game shows the raw key"
            );
        }
    }

    #[test]
    fn the_tags_name_the_shipped_items() {
        // The tags the pack's add-ons bind to: `mifa` reads `c:gears/*`, `industrialforegoingsouls`
        // reads `c:plastics`, `c:gears/diamond` and `machine_frame/advanced` (HANDOVER §9g).
        for (tag, value) in [
            (
                "data/c/tags/item/gears/iron.json",
                "industrialforegoing:iron_gear",
            ),
            (
                "data/c/tags/item/gears/gold.json",
                "industrialforegoing:gold_gear",
            ),
            (
                "data/c/tags/item/gears/diamond.json",
                "industrialforegoing:diamond_gear",
            ),
            (
                "data/c/tags/item/plastics.json",
                "industrialforegoing:plastic",
            ),
        ] {
            let text = read(tag);
            assert!(
                text.contains(value),
                "{tag} does not name {value}, so the tag is empty at load"
            );
        }
        for tier in ["pity", "simple", "advanced", "supreme"] {
            for kind in ["block", "item"] {
                let tag = format!("data/industrialforegoing/tags/{kind}/machine_frame/{tier}.json");
                let value = format!("industrialforegoing:machine_frame_{tier}");
                assert!(read(&tag).contains(&value), "{tag} does not name {value}");
            }
        }
        // The umbrella `c:gears` names the three gears themselves (the jar's file lists the items,
        // not the sub-tags), which is how a pack asks for "any gear".
        let gears = read("data/c/tags/item/gears.json");
        for gear in ["iron_gear", "gold_gear", "diamond_gear"] {
            assert!(
                gears.contains(&format!("industrialforegoing:{gear}")),
                "c:gears does not name industrialforegoing:{gear}"
            );
        }
    }

    #[test]
    fn the_condensator_recipe_names_the_three_tags_again() {
        // Slice 2 replaced these tags with vanilla stand-ins because the items did not exist; this
        // slice ships them, so the recipe is the jar's again — one tag per ingredient (a list naming
        // a tag is the shape 26.3 drops).
        let recipe = read("data/industrialforegoing/recipe/water_condensator.json");
        for tag in [
            "#c:plastics",
            "#c:gears/iron",
            "#industrialforegoing:machine_frame/pity",
        ] {
            assert!(
                recipe.contains(tag),
                "the condensator recipe no longer names {tag}"
            );
        }
        for stand_in in ["minecraft:slime_ball", "minecraft:iron_block"] {
            assert!(
                !recipe.contains(stand_in),
                "the condensator recipe still uses the stand-in {stand_in}"
            );
        }
    }

    #[test]
    fn every_carried_recipe_names_an_ingredient_that_exists() {
        let declared = declared_ids();
        let all = recipes();
        assert!(
            all.len() >= 20,
            "the slice carries 21 recipes (pity frame, 3 gears, the condensator, 16 recolours), found {}",
            all.len()
        );
        for recipe in all {
            let text = std::fs::read_to_string(&recipe)
                .unwrap_or_else(|error| panic!("{}: {error}", recipe.display()));
            for id in strings(&text) {
                if let Some(tag) = id.strip_prefix('#') {
                    let (namespace, path) = tag.split_once(':').unwrap_or_else(|| {
                        panic!("{}: {tag} is not a namespaced tag", recipe.display())
                    });
                    // `minecraft:`'s tags are the base data's; every other namespace's are either
                    // this package's or the convention ones, and 26.3 ships no `c:` item tag at all.
                    if namespace == "minecraft" {
                        continue;
                    }
                    let file = format!("data/{namespace}/tags/item/{path}.json");
                    assert!(
                        has(&file),
                        "{} names the tag {tag}, which this package does not declare ({file})",
                        recipe.display()
                    );
                    assert!(
                        !strings(&read(&file)).is_empty(),
                        "{file} is empty, so {tag} resolves to nothing"
                    );
                } else if id.starts_with("industrialforegoing:")
                    && ![
                        // Slice 5's fluids: declared fluid keys, not items.
                        "industrialforegoing:latex",
                        "industrialforegoing:pink_slime",
                        "industrialforegoing:ether_gas",
                        // Slice 7's recipe type: a `type` field, not an item.
                        "industrialforegoing:laser_drill_ore",
                        // Slice 8's recipe type and the fluid its files name.
                        "industrialforegoing:laser_drill_fluid",
                    ]
                    .contains(&id.as_str())
                    && !id.contains('/')
                {
                    assert!(
                        declared.contains(&id),
                        "{} names {id}, which this package does not declare",
                        recipe.display()
                    );
                }
            }
        }
    }

    /// Slice 5: the dissolution chamber and its own recipe type, as **files**. Every chamber
    /// recipe names its type, a shipped output, an `input` cell vocabulary that resolves (26.3's
    /// string form: an item id or a `#tag`) and this port's own fluid. The JSON-level pass is
    /// `tools/verify_content.py`; this pins the same families on the tree without a parser.
    #[test]
    fn the_chamber_and_its_own_recipes_are_carried() {
        for name in [
            "data/industrialforegoing/horizon/block/dissolution_chamber.json",
            "assets/industrialforegoing/blockstates/dissolution_chamber.json",
            "assets/industrialforegoing/models/block/dissolution_chamber.json",
            "assets/industrialforegoing/models/item/dissolution_chamber.json",
            "assets/industrialforegoing/items/dissolution_chamber.json",
            "data/industrialforegoing/loot_table/blocks/dissolution_chamber.json",
            "data/industrialforegoing/recipe/dissolution_chamber.json",
        ] {
            assert!(has(name), "slice 5 ships {name}");
        }
        let lang = read("assets/industrialforegoing/lang/en_us.json");
        assert!(lang.contains("block.industrialforegoing.dissolution_chamber"));
        assert!(
            read("data/minecraft/tags/block/mineable/pickaxe.json")
                .contains("industrialforegoing:dissolution_chamber")
        );

        let declared = declared_ids();
        let fluids = [
            "industrialforegoing:latex",
            "industrialforegoing:pink_slime",
            "industrialforegoing:ether_gas",
        ];
        let chamber: Vec<_> = recipes()
            .into_iter()
            .filter(|path| {
                path.parent()
                    .is_some_and(|dir| dir.ends_with("dissolution_chamber"))
            })
            .collect();
        assert!(
            chamber.len() >= 23,
            "the chamber carries 23 recipes, found {}",
            chamber.len()
        );
        for recipe in &chamber {
            let text = std::fs::read_to_string(recipe).unwrap_or_default();
            let values = strings(&text);
            assert!(
                values.contains(&"industrialforegoing:dissolution_chamber".to_owned()),
                "{} is not a dissolution-chamber recipe",
                recipe.display()
            );
            assert!(
                values.contains(&"inputFluid".to_owned()),
                "{} names no input fluid",
                recipe.display()
            );
            assert!(
                values.iter().any(|fluid| fluids.contains(&fluid.as_str())),
                "{} names no fluid this port declares",
                recipe.display()
            );
            // The product: the `output` object's `id` value (the `output` key, then the
            // object's own keys sorted — `components`, `count`, `id` — so the `id` key).
            let output = values
                .iter()
                .position(|value| value == "output")
                .and_then(|index| {
                    values[index..]
                        .iter()
                        .position(|value| value == "id")
                        .and_then(|id| values.get(index + id + 1))
                        .cloned()
                })
                .unwrap_or_default();
            assert!(
                declared.contains(&output),
                "{} makes {output}, which this package does not declare",
                recipe.display()
            );
            for value in &values {
                // A tag is `#ns:path` in a shaped key, or the bare `ns:path` a
                // `{"tag": …}` ingredient carries: resolve it through its file.
                let tag = value.strip_prefix('#').or_else(|| {
                    let (namespace, path) = value.split_once(':')?;
                    has(&format!("data/{namespace}/tags/item/{path}.json"))
                        .then_some(value.as_str())
                });
                if let Some(tag) = tag {
                    let (namespace, path) = tag.split_once(':').unwrap_or((tag, ""));
                    let file = format!("data/{namespace}/tags/item/{path}.json");
                    assert!(
                        has(&file) && !strings(&read(&file)).is_empty(),
                        "{} names the tag {tag}, which resolves to nothing ({file})",
                        recipe.display()
                    );
                } else if value.starts_with("industrialforegoing:")
                    && !fluids.contains(&value.as_str())
                {
                    assert!(
                        declared.contains(value),
                        "{} names {value}, which this package does not declare",
                        recipe.display()
                    );
                }
            }
        }
    }

    /// The ten ore recipes' unlock advancements must load: the two raw-material ones carried a
    /// `neoforge:tag_empty` gate 26.3 does not know, and the game logged the files out.
    #[test]
    fn the_ore_advancements_carry_no_unknown_condition() {
        let mut count = 0;
        let dir = root().join("data/industrialforegoing/advancement/laser_drill_ore");
        fn walk(dir: &std::path::Path, count: &mut usize) {
            let Ok(entries) = std::fs::read_dir(dir) else {
                return;
            };
            for entry in entries.flatten() {
                let path = entry.path();
                if path.is_dir() {
                    walk(&path, count);
                } else if path.extension().is_some_and(|ext| ext == "json") {
                    let text = std::fs::read_to_string(&path).unwrap_or_default();
                    assert!(
                        !text.contains("neoforge:"),
                        "{} still carries a NeoForge condition 26.3 does not know",
                        path.display()
                    );
                    *count += 1;
                }
            }
        }
        walk(&dir, &mut count);
        assert_eq!(
            count, 10,
            "the ten ore recipes' unlock advancements are carried"
        );
    }

    /// Slice 7: the laser drill and its ore base, their own recipe type and the ten recipes,
    /// as **files**. Every ore recipe names the type, an output that resolves (a vanilla ore
    /// or a `c:` tag this package declares), a catalyst this package ships, and a rarity with
    /// a depth band.
    #[test]
    fn the_laser_drill_and_its_ore_recipes_are_carried() {
        for name in [
            "data/industrialforegoing/horizon/block/laser_drill.json",
            "data/industrialforegoing/horizon/block/ore_laser_base.json",
            "assets/industrialforegoing/blockstates/laser_drill.json",
            "assets/industrialforegoing/blockstates/ore_laser_base.json",
            "assets/industrialforegoing/models/block/laser_drill.json",
            "assets/industrialforegoing/models/item/laser_drill.json",
            "assets/industrialforegoing/items/laser_drill.json",
            "assets/industrialforegoing/models/block/ore_laser_base.json",
            "assets/industrialforegoing/models/item/ore_laser_base.json",
            "assets/industrialforegoing/items/ore_laser_base.json",
            "data/industrialforegoing/loot_table/blocks/laser_drill.json",
            "data/industrialforegoing/loot_table/blocks/ore_laser_base.json",
            "data/industrialforegoing/recipe/laser_drill.json",
            "data/industrialforegoing/recipe/ore_laser_base.json",
            "data/c/tags/item/ores/iron.json",
            "data/c/tags/item/dusts/redstone.json",
            "data/c/tags/item/raw_materials/iron.json",
            "data/c/tags/item/raw_materials/gold.json",
        ] {
            assert!(has(name), "slice 7 ships {name}");
        }
        let drill = read("data/industrialforegoing/horizon/block/laser_drill.json");
        for value in ["north", "south", "east", "west", "up", "down"] {
            assert!(drill.contains(value), "the drill's facing lacks {value}");
        }
        assert!(
            read("data/industrialforegoing/recipe/laser_drill.json")
                .contains("#industrialforegoing:machine_frame/simple")
        );
        assert!(
            read("data/industrialforegoing/recipe/ore_laser_base.json").contains("#c:ores/iron")
        );
        let pickaxe = read("data/minecraft/tags/block/mineable/pickaxe.json");
        for id in LASER {
            assert!(
                pickaxe.contains(&format!("industrialforegoing:{id}")),
                "{id} has requires_tool but no mineable/pickaxe entry"
            );
            // The jar's pool condition is `{"condition": …}`, which the engine reads as an
            // empty kind and the block never drops; the package's shape names a `type`.
            let loot = read(&format!(
                "data/industrialforegoing/loot_table/blocks/{id}.json"
            ));
            assert!(
                loot.contains("\"type\": \"minecraft:survives_explosion\""),
                "{id}'s loot table does not use 26.3's condition shape, so it would drop nothing"
            );
        }

        let declared = declared_ids();
        let ore: Vec<_> = recipes()
            .into_iter()
            .filter(|path| path.to_string_lossy().contains("/recipe/laser_drill_ore/"))
            .collect();
        assert_eq!(
            ore.len(),
            10,
            "the jar's ten ore recipes name outputs this package or vanilla has"
        );
        for recipe in &ore {
            let text = std::fs::read_to_string(recipe).unwrap_or_default();
            let values = strings(&text);
            assert!(
                values.contains(&"industrialforegoing:laser_drill_ore".to_owned()),
                "{} is not a laser_drill_ore recipe",
                recipe.display()
            );
            assert!(
                !text.contains("neoforge:"),
                "{} still carries a NeoForge condition 26.3 does not know",
                recipe.display()
            );
            assert!(
                values.iter().any(|value| value == "depth_min"),
                "{} has no depth band",
                recipe.display()
            );
            assert!(
                values.iter().any(|value| value == "weight"),
                "{} has no weight",
                recipe.display()
            );
            for value in &values {
                if value.starts_with("industrialforegoing:")
                    && !value.contains('/')
                    && value != "industrialforegoing:laser_drill_ore"
                {
                    assert!(
                        declared.contains(value),
                        "{} names {value}, which this package does not declare",
                        recipe.display()
                    );
                }
            }
            // The output: either a vanilla `item`, or a `tag` this package declares.
            if let Some(index) = values.iter().position(|value| value == "tag") {
                let tag = &values[index + 1];
                let (namespace, path) = tag.split_once(':').unwrap_or((tag, ""));
                let file = format!("data/{namespace}/tags/item/{path}.json");
                assert!(
                    has(&file) && !strings(&read(&file)).is_empty(),
                    "{} yields the tag {tag}, which resolves to nothing ({file})",
                    recipe.display()
                );
            }
        }
    }

    /// Slice 8: the fluid laser base, its own recipe type and the jar's three fluid recipes,
    /// as **files**. The base is declared, named, modelled, has a 26.3 loot table and a shaped
    /// recipe that names the package's tags; the three files name the type, a catalyst, a
    /// rarity with a depth band, and (ether) the jar's wither gate.
    #[test]
    fn the_fluid_laser_base_and_its_fluid_recipes_are_carried() {
        for name in [
            "data/industrialforegoing/horizon/block/fluid_laser_base.json",
            "assets/industrialforegoing/blockstates/fluid_laser_base.json",
            "assets/industrialforegoing/models/block/fluid_laser_base.json",
            "assets/industrialforegoing/models/item/fluid_laser_base.json",
            "assets/industrialforegoing/items/fluid_laser_base.json",
            "assets/industrialforegoing/textures/block/fluid_laser_base_side.png",
            "data/industrialforegoing/loot_table/blocks/fluid_laser_base.json",
            "data/industrialforegoing/recipe/fluid_laser_base.json",
            "data/industrialforegoing/advancement/recipes/misc/fluid_laser_base.json",
        ] {
            assert!(has(name), "slice 8 ships {name}");
        }
        let lang = read("assets/industrialforegoing/lang/en_us.json");
        assert!(lang.contains("block.industrialforegoing.fluid_laser_base"));
        let shaped = read("data/industrialforegoing/recipe/fluid_laser_base.json");
        for value in [
            "#industrialforegoing:machine_frame/advanced",
            "#c:plastics",
            "#c:gears/diamond",
        ] {
            assert!(
                shaped.contains(value),
                "the fluid base recipe lacks {value}"
            );
        }
        let pickaxe = read("data/minecraft/tags/block/mineable/pickaxe.json");
        for id in FLUID_LASER {
            assert!(
                pickaxe.contains(&format!("industrialforegoing:{id}")),
                "{id} has requires_tool but no mineable/pickaxe entry"
            );
            let loot = read(&format!(
                "data/industrialforegoing/loot_table/blocks/{id}.json"
            ));
            assert!(
                loot.contains("\"type\": \"minecraft:survives_explosion\""),
                "{id}'s loot table does not use 26.3's condition shape"
            );
        }

        let fluids: Vec<_> = recipes()
            .into_iter()
            .filter(|path| {
                path.to_string_lossy()
                    .contains("/recipe/laser_drill_fluid/")
            })
            .collect();
        assert_eq!(
            fluids.len(),
            3,
            "the jar's lava, oil and ether files are carried"
        );
        let mut outputs = Vec::new();
        for recipe in &fluids {
            let text = std::fs::read_to_string(recipe).unwrap_or_default();
            let values = strings(&text);
            assert!(
                values.contains(&"industrialforegoing:laser_drill_fluid".to_owned()),
                "{} is not a laser_drill_fluid recipe",
                recipe.display()
            );
            assert!(
                !text.contains("neoforge:"),
                "{} still carries a NeoForge condition 26.3 does not know",
                recipe.display()
            );
            assert!(
                values.iter().any(|value| value == "catalyst"),
                "{} has no catalyst",
                recipe.display()
            );
            assert!(
                values.iter().any(|value| value == "depth_min")
                    && values.iter().any(|value| value == "weight"),
                "{} has no depth band or weight",
                recipe.display()
            );
            let output = values
                .iter()
                .position(|value| value == "fluid")
                .and_then(|index| values.get(index + 1))
                .cloned()
                .unwrap_or_default();
            outputs.push(output);
        }
        outputs.sort();
        assert_eq!(
            outputs,
            vec![
                "industrialforegoing:ether_gas",
                "minecraft:lava",
                "pneumaticcraft:oil",
            ],
            "the three files name the jar's own output fluids"
        );
        let ether = read("data/industrialforegoing/recipe/laser_drill_fluid/ether.json");
        assert!(
            ether.contains("minecraft:wither"),
            "the ether recipe's entity gate is the wither the jar names"
        );
        let lava = read("data/industrialforegoing/recipe/laser_drill_fluid/lava.json");
        assert!(
            lava.contains("minecraft:the_nether") && lava.contains("\"depth_min\": 5"),
            "the lava recipe is the Nether's 5..20 band"
        );
        for name in ["ether.json", "lava.json"] {
            let advancement =
                format!("data/industrialforegoing/advancement/laser_drill_fluid/{name}");
            assert!(
                has(&advancement),
                "the {name} unlock advancement is carried"
            );
            assert!(
                !read(&advancement).contains("neoforge:"),
                "{advancement} still carries a NeoForge condition"
            );
        }
    }

    /// Slice 9: the mob slaughter factory and the pink slime set, as **files**. The machine is
    /// declared on the iron-block template with `subfacing`, has a 26.3 loot table and a shaped
    /// recipe naming the package's tags; the pink slime block is the jar's slime block; and the
    /// chamber's one `outputFluid` recipe — the jar's `pink_slime_ball` — is carried.
    #[test]
    fn the_mob_slaughter_factory_and_the_pink_slime_set_are_carried() {
        for name in [
            "data/industrialforegoing/horizon/block/mob_slaughter_factory.json",
            "assets/industrialforegoing/blockstates/mob_slaughter_factory.json",
            "assets/industrialforegoing/models/block/mob_slaughter_factory.json",
            "assets/industrialforegoing/models/item/mob_slaughter_factory.json",
            "assets/industrialforegoing/items/mob_slaughter_factory.json",
            "assets/industrialforegoing/textures/block/mob_slaughter_factory_back.png",
            "assets/industrialforegoing/textures/block/mob_slaughter_factory_side.png",
            "data/industrialforegoing/loot_table/blocks/mob_slaughter_factory.json",
            "data/industrialforegoing/recipe/mob_slaughter_factory.json",
            "data/industrialforegoing/horizon/block/pink_slime_block.json",
            "assets/industrialforegoing/blockstates/pink_slime_block.json",
            "assets/industrialforegoing/models/block/pink_slime_block.json",
            "assets/industrialforegoing/models/item/pink_slime_block.json",
            "assets/industrialforegoing/items/pink_slime_block.json",
            "assets/industrialforegoing/textures/block/pink_slime_block.png",
            "data/industrialforegoing/loot_table/blocks/pink_slime_block.json",
            "data/industrialforegoing/recipe/pink_slime_block.json",
            "data/industrialforegoing/recipe/pink_slime.json",
            "data/industrialforegoing/recipe/dissolution_chamber/pink_slime_ball.json",
            "data/industrialforegoing/recipe/dissolution_chamber/pink_slime_ingot.json",
            "data/c/tags/item/ingots/pink_slime.json",
            "data/c/tags/block/storage_blocks/pink_slime.json",
            "data/industrialforegoing/horizon/creative_tab/ag_hus.json",
        ] {
            assert!(has(name), "slice 9 ships {name}");
        }
        for item in PINK_ITEMS {
            for name in [
                format!("assets/industrialforegoing/items/{item}.json"),
                format!("assets/industrialforegoing/models/item/{item}.json"),
                format!("assets/industrialforegoing/textures/item/{item}.png"),
                format!("data/industrialforegoing/horizon/item/{item}.json"),
            ] {
                assert!(has(&name), "slice 9 ships {name}");
            }
        }
        // The machine: the iron-block template, Titanium's `FOUR_WAY` state and a 26.3 loot table.
        let declaration = read("data/industrialforegoing/horizon/block/mob_slaughter_factory.json");
        for value in ["minecraft:iron_block", "subfacing", "north"] {
            assert!(
                declaration.contains(value),
                "the factory's declaration lacks {value}"
            );
        }
        let loot = read("data/industrialforegoing/loot_table/blocks/mob_slaughter_factory.json");
        assert!(
            loot.contains("\"type\": \"minecraft:survives_explosion\""),
            "the factory's loot table does not use 26.3's condition shape, so it would drop nothing"
        );
        // Its shaped recipe (`PDP/SMS/ARA`) names the package's own tags.
        let recipe = read("data/industrialforegoing/recipe/mob_slaughter_factory.json");
        for tag in [
            "#c:plastics",
            "#c:gears/gold",
            "#industrialforegoing:machine_frame/pity",
        ] {
            assert!(
                recipe.contains(tag),
                "the factory's recipe does not name {tag}"
            );
        }
        assert!(
            recipe.contains("\"industrialforegoing:mob_slaughter_factory\""),
            "the factory's recipe does not result in the machine"
        );
        // The pink slime block is the jar's `SlimeBlock`: slime template, 0.8 friction.
        let slime = read("data/industrialforegoing/horizon/block/pink_slime_block.json");
        for value in ["minecraft:slime_block", "\"friction\": 0.8"] {
            assert!(slime.contains(value), "the pink slime block lacks {value}");
        }
        let nine = read("data/industrialforegoing/recipe/pink_slime.json");
        assert!(
            nine.contains("crafting_shapeless") && nine.contains("\"count\": 9"),
            "nine pink slime come out of one pink slime block"
        );
        // The tags: `c:ingots/pink_slime` and `c:block/storage_blocks/pink_slime`.
        assert!(
            read("data/c/tags/item/ingots/pink_slime.json")
                .contains("industrialforegoing:pink_slime_ingot")
        );
        assert!(
            read("data/c/tags/block/storage_blocks/pink_slime.json")
                .contains("industrialforegoing:pink_slime_block")
        );
        // The pickaxe entries.
        let pickaxe = read("data/minecraft/tags/block/mineable/pickaxe.json");
        for id in SLAUGHTER.iter().copied().chain(std::iter::once(PINK_BLOCK)) {
            assert!(
                pickaxe.contains(&format!("industrialforegoing:{id}")),
                "{id} has requires_tool but no mineable/pickaxe entry"
            );
        }
        // The chamber's only `outputFluid` recipe: 300 mB of pink slime in, 150 mB of water out.
        let ball = read("data/industrialforegoing/recipe/dissolution_chamber/pink_slime_ball.json");
        for value in [
            "\"outputFluid\"",
            "minecraft:water",
            "\"amount\": 150",
            "\"amount\": 300",
            "industrialforegoing:pink_slime",
            "\"processingTime\": 200",
        ] {
            assert!(
                ball.contains(value),
                "the pink slime ball recipe lacks {value}"
            );
        }
        // The item group upstream puts the machine in.
        assert!(
            read("data/industrialforegoing/horizon/creative_tab/ag_hus.json")
                .contains("industrialforegoing:mob_slaughter_factory"),
            "the ag_hus item group does not list the factory"
        );
    }

    #[test]
    fn every_frame_drops_itself_and_is_pickaxe_mineable() {
        for frame in FRAMES {
            let loot = format!("data/industrialforegoing/loot_table/blocks/{frame}.json");
            assert!(
                read(&loot).contains(&format!("industrialforegoing:{frame}")),
                "{loot} does not drop {frame}"
            );
        }
        let pickaxe = read("data/minecraft/tags/block/mineable/pickaxe.json");
        for frame in FRAMES {
            assert!(
                pickaxe.contains(&format!("industrialforegoing:{frame}")),
                "a block with requires_tool and no mineable/pickaxe entry drops nothing: {frame}"
            );
        }
    }

    /// Slice 13's machine: the four-way block, its jar recipe, the loot, the tab and the model.
    #[test]
    fn the_animal_rancher_is_carried() {
        let id = "industrialforegoing:animal_rancher";
        let declaration = read("data/industrialforegoing/horizon/block/animal_rancher.json");
        assert!(
            declaration.contains("\"subfacing\""),
            "RotationType.FOUR_WAY is a subfacing property the declaration does not carry"
        );
        for facing in ["north", "south", "east", "west"] {
            assert!(
                declaration.contains(facing),
                "the declaration has no {facing} subfacing value"
            );
            let blockstate = read("assets/industrialforegoing/blockstates/animal_rancher.json");
            assert!(
                blockstate.contains(&format!("subfacing={facing}")),
                "the jar's blockstate selects on subfacing={facing}"
            );
        }
        assert!(
            declaration.contains("minecraft:iron_block"),
            "the block is Properties.ofFullCopy(IRON_BLOCK)"
        );
        let loot = read("data/industrialforegoing/loot_table/blocks/animal_rancher.json");
        assert!(
            loot.contains("minecraft:survives_explosion") && loot.contains(id),
            "the loot table is not in 26.3's condition shape, so the machine drops nothing"
        );
        let recipe = read("data/industrialforegoing/recipe/animal_rancher.json");
        assert!(
            recipe.contains("[\n    \"PPP\",\n    \"SBS\",\n    \"GMG\"\n  ]"),
            "the recipe is not the jar's PPP/SBS/GMG"
        );
        for ingredient in [
            "#c:plastics",
            "minecraft:shears",
            "minecraft:bucket",
            "#c:gears/gold",
            "#industrialforegoing:machine_frame/pity",
        ] {
            assert!(
                recipe.contains(ingredient),
                "the rancher recipe does not name {ingredient}"
            );
        }
        assert!(
            read("data/minecraft/tags/block/mineable/pickaxe.json").contains(id),
            "the rancher has requires_tool but no mineable/pickaxe entry"
        );
        let tab = read("data/industrialforegoing/horizon/creative_tab/ag_hus.json");
        assert!(
            tab.contains(id),
            "the Agriculture & Husbandry tab does not list the rancher"
        );
        let model = read("assets/industrialforegoing/models/block/animal_rancher.json");
        for texture in [
            "industrialforegoing:block/animal_resource_harvester_back",
            "industrialforegoing:block/animal_resource_harvester_side",
        ] {
            assert!(
                model.contains(texture),
                "the block model does not name {texture}"
            );
            let file = texture.trim_start_matches("industrialforegoing:block/");
            assert!(
                has(&format!(
                    "assets/industrialforegoing/textures/block/{file}.png"
                )),
                "{texture} has no texture file"
            );
        }
    }

    /// The animal baby separator (slice 56): its carried shape, recipe, tags and textures.
    #[test]
    fn the_animal_baby_separator_is_carried() {
        let id = "industrialforegoing:animal_baby_separator";
        let declaration = read("data/industrialforegoing/horizon/block/animal_baby_separator.json");
        assert!(
            declaration.contains("minecraft:iron_block") && declaration.contains("\"subfacing\""),
            "the separator is not the jar's IRON_BLOCK template with four subfacing values"
        );
        for facing in ["north", "south", "east", "west"] {
            assert!(
                read("assets/industrialforegoing/blockstates/animal_baby_separator.json")
                    .contains(&format!("subfacing={facing}")),
                "the separator blockstate has no subfacing={facing}"
            );
        }
        let loot = read("data/industrialforegoing/loot_table/blocks/animal_baby_separator.json");
        assert!(
            loot.contains("minecraft:survives_explosion") && loot.contains(id),
            "the loot table is not in 26.3's condition shape, so the machine drops nothing"
        );
        let recipe = read("data/industrialforegoing/recipe/animal_baby_separator.json");
        assert!(
            recipe.contains("[\n    \"PAP\",\n    \"CMC\",\n    \"DGD\"\n  ]"),
            "the recipe is not the jar's PAP/CMC/DGD"
        );
        for ingredient in [
            "#c:plastics",
            "minecraft:golden_carrot",
            "minecraft:wheat",
            "#c:gears/gold",
            "#c:dyes/purple",
            "#industrialforegoing:machine_frame/pity",
        ] {
            assert!(
                recipe.contains(ingredient),
                "the separator recipe does not name {ingredient}"
            );
        }
        assert!(
            read("data/minecraft/tags/block/mineable/pickaxe.json").contains(id),
            "the separator has requires_tool but no mineable/pickaxe entry"
        );
        let tab = read("data/industrialforegoing/horizon/creative_tab/ag_hus.json");
        assert!(
            tab.contains(id),
            "the Agriculture & Husbandry tab does not list the separator"
        );
        let model = read("assets/industrialforegoing/models/block/animal_baby_separator.json");
        for texture in [
            "industrialforegoing:block/animal_independence_selector_front_back",
            "industrialforegoing:block/animal_independence_selector_side",
        ] {
            assert!(
                model.contains(texture),
                "the block model does not name {texture}"
            );
            let file = texture.trim_start_matches("industrialforegoing:block/");
            assert!(
                has(&format!(
                    "assets/industrialforegoing/textures/block/{file}.png"
                )),
                "{texture} has no texture file"
            );
        }
    }

    /// The animal feeder (slice 58): its carried shape, recipe, tags and textures.
    #[test]
    fn the_animal_feeder_is_carried() {
        let id = "industrialforegoing:animal_feeder";
        let declaration = read("data/industrialforegoing/horizon/block/animal_feeder.json");
        assert!(
            declaration.contains("minecraft:iron_block") && declaration.contains("\"subfacing\""),
            "the feeder is not the jar's IRON_BLOCK template with four subfacing values"
        );
        for facing in ["north", "south", "east", "west"] {
            assert!(
                read("assets/industrialforegoing/blockstates/animal_feeder.json")
                    .contains(&format!("subfacing={facing}")),
                "the feeder blockstate has no subfacing={facing}"
            );
        }
        let loot = read("data/industrialforegoing/loot_table/blocks/animal_feeder.json");
        assert!(
            loot.contains("minecraft:survives_explosion") && loot.contains(id),
            "the loot table is not in 26.3's condition shape, so the machine drops nothing"
        );
        let recipe = read("data/industrialforegoing/recipe/animal_feeder.json");
        assert!(
            recipe.contains("[\n    \"PAP\",\n    \"CMC\",\n    \"DGD\"\n  ]"),
            "the recipe is not the jar's PAP/CMC/DGD"
        );
        for ingredient in [
            "#c:plastics",
            "minecraft:golden_apple",
            "minecraft:golden_carrot",
            "#c:gears/iron",
            "#c:dyes/purple",
            "#industrialforegoing:machine_frame/pity",
        ] {
            assert!(
                recipe.contains(ingredient),
                "the feeder recipe does not name {ingredient}"
            );
        }
        assert!(
            read("data/minecraft/tags/block/mineable/pickaxe.json").contains(id),
            "the feeder has requires_tool but no mineable/pickaxe entry"
        );
        let tab = read("data/industrialforegoing/horizon/creative_tab/ag_hus.json");
        assert!(
            tab.contains(id),
            "the Agriculture & Husbandry tab does not list the feeder"
        );
        let model = read("assets/industrialforegoing/models/block/animal_feeder.json");
        for texture in [
            "industrialforegoing:block/animal_stock_increaser_front_back",
            "industrialforegoing:block/animal_stock_increaser_side",
        ] {
            assert!(
                model.contains(texture),
                "the block model does not name {texture}"
            );
            let file = texture.trim_start_matches("industrialforegoing:block/");
            assert!(
                has(&format!(
                    "assets/industrialforegoing/textures/block/{file}.png"
                )),
                "{texture} has no texture file"
            );
        }
    }

    /// The sewage chain (slice 15): both machines' carried shape, the fertilizer item, the tag and
    /// the two recipes — pinned here so a missing file fails a unit test, not just an in-game leg.
    #[test]
    fn the_sewage_chain_is_carried() {
        for id in ["sewer", "sewage_composter"] {
            let declaration = read(&format!("data/industrialforegoing/horizon/block/{id}.json"));
            assert!(
                declaration.contains("minecraft:iron_block")
                    && declaration.contains("subfacing")
                    && declaration.contains("north")
                    && declaration.contains("west"),
                "{id} is not the jar's IRON_BLOCK template with four subfacing values"
            );
            for facing in ["north", "south", "east", "west"] {
                assert!(
                    read(&format!("assets/industrialforegoing/blockstates/{id}.json"))
                        .contains(&format!("subfacing={facing}")),
                    "{id}'s blockstate has no subfacing={facing}"
                );
            }
            assert!(
                read(&format!(
                    "data/industrialforegoing/loot_table/blocks/{id}.json"
                ))
                .contains(&format!("industrialforegoing:{id}")),
                "{id}'s loot table does not drop it"
            );
            let recipe = read(&format!("data/industrialforegoing/recipe/{id}.json"));
            for ingredient in ["#c:plastics", "#industrialforegoing:machine_frame/pity"] {
                assert!(
                    recipe.contains(ingredient),
                    "{id}'s recipe does not name {ingredient}"
                );
            }
            assert!(
                read("data/minecraft/tags/block/mineable/pickaxe.json")
                    .contains(&format!("industrialforegoing:{id}")),
                "{id} has requires_tool but no pickaxe entry"
            );
        }
        assert!(
            read("data/industrialforegoing/recipe/sewage_composter.json")
                .contains("minecraft:furnace"),
            "the composter's recipe is not the jar's PFP/DMD/BGB"
        );
        assert!(has(
            "assets/industrialforegoing/textures/item/fertilizer.png"
        ));
        assert!(has("data/industrialforegoing/horizon/item/fertilizer.json"));
        let tag = read("data/c/tags/item/fertilizers.json");
        assert!(
            tag.contains("industrialforegoing:fertilizer") && tag.contains("minecraft:bone_meal"),
            "the c:fertilizers tag is not the jar's"
        );
        let tab = read("data/industrialforegoing/horizon/creative_tab/ag_hus.json");
        for id in ["sewer", "sewage_composter", "fertilizer"] {
            assert!(tab.contains(&format!("industrialforegoing:{id}")));
        }
    }

    /// The plant fertilizer (slice 16): its carried jar shape, its IRON_BLOCK/FOUR_WAY
    /// declaration and the recipe whose three tags this package now actually ships.
    #[test]
    fn the_plant_fertilizer_is_carried() {
        let id = "plant_fertilizer";
        let declaration = read(&format!("data/industrialforegoing/horizon/block/{id}.json"));
        assert!(
            declaration.contains("minecraft:iron_block") && declaration.contains("subfacing"),
            "{id} is not the jar's IRON_BLOCK template with four subfacing values"
        );
        for facing in ["north", "south", "east", "west"] {
            assert!(
                read(&format!("assets/industrialforegoing/blockstates/{id}.json"))
                    .contains(&format!("subfacing={facing}")),
                "{id}'s blockstate has no subfacing={facing}"
            );
        }
        for texture in ["side", "back"] {
            assert!(
                has(&format!(
                    "assets/industrialforegoing/textures/block/{id}_{texture}.png"
                )),
                "{id}'s {texture} texture is missing"
            );
        }
        assert!(
            read(&format!(
                "data/industrialforegoing/loot_table/blocks/{id}.json"
            ))
            .contains(&format!("industrialforegoing:{id}")),
            "{id}'s loot table does not drop it"
        );
        let recipe = read(&format!("data/industrialforegoing/recipe/{id}.json"));
        for ingredient in [
            "#c:plastics",
            "#c:gears/iron",
            "#industrialforegoing:machine_frame/simple",
            "minecraft:glass_bottle",
            "minecraft:leather",
            "minecraft:redstone",
        ] {
            assert!(
                recipe.contains(ingredient),
                "{id}'s recipe lacks {ingredient}"
            );
        }
        assert!(
            read("data/minecraft/tags/block/mineable/pickaxe.json")
                .contains(&format!("industrialforegoing:{id}")),
            "{id} has requires_tool but no pickaxe entry"
        );
        assert!(
            read("data/industrialforegoing/horizon/creative_tab/ag_hus.json")
                .contains(&format!("industrialforegoing:{id}")),
            "{id} is not in the Agriculture & Husbandry tab"
        );
        assert!(
            read("assets/industrialforegoing/lang/en_us.json")
                .contains("\"block.industrialforegoing.plant_fertilizer\": \"Plant Fertilizer\""),
            "the jar's Plant Fertilizer name is missing"
        );
    }

    /// The plant gatherer (slice 17): its carried jar shape, its IRON_BLOCK/FOUR_WAY declaration,
    /// the crop-recollector textures its model names and the recipe whose three tags ship here.
    #[test]
    fn the_plant_gatherer_is_carried() {
        let id = "plant_gatherer";
        let declaration = read(&format!("data/industrialforegoing/horizon/block/{id}.json"));
        assert!(
            declaration.contains("minecraft:iron_block") && declaration.contains("subfacing"),
            "{id} is not the jar's IRON_BLOCK template with four subfacing values"
        );
        for facing in ["north", "south", "east", "west"] {
            assert!(
                read(&format!("assets/industrialforegoing/blockstates/{id}.json"))
                    .contains(&format!("subfacing={facing}")),
                "{id}'s blockstate has no subfacing={facing}"
            );
        }
        let model = read(&format!(
            "assets/industrialforegoing/models/block/{id}.json"
        ));
        for texture in ["crop_recolector_back", "crop_recolector_side"] {
            assert!(
                model.contains(texture)
                    && has(&format!(
                        "assets/industrialforegoing/textures/block/{texture}.png"
                    )),
                "{id}'s model does not name a carried {texture} texture"
            );
        }
        assert!(
            read(&format!(
                "data/industrialforegoing/loot_table/blocks/{id}.json"
            ))
            .contains(&format!("industrialforegoing:{id}")),
            "{id}'s loot table does not drop it"
        );
        let recipe = read(&format!("data/industrialforegoing/recipe/{id}.json"));
        for ingredient in [
            "#c:plastics",
            "#c:gears/gold",
            "#industrialforegoing:machine_frame/pity",
            "minecraft:iron_axe",
            "minecraft:iron_hoe",
            "minecraft:redstone",
        ] {
            assert!(
                recipe.contains(ingredient),
                "{id}'s recipe lacks {ingredient}"
            );
        }
        assert!(
            !recipe.contains("neoforge:conditions"),
            "26.3 refuses the recipe's neoforge:item_exists condition"
        );
        assert!(
            read("data/minecraft/tags/block/mineable/pickaxe.json")
                .contains(&format!("industrialforegoing:{id}")),
            "{id} has requires_tool but no pickaxe entry"
        );
        assert!(
            read("data/industrialforegoing/horizon/creative_tab/ag_hus.json")
                .contains(&format!("industrialforegoing:{id}")),
            "{id} is not in the Agriculture & Husbandry tab"
        );
        assert!(
            read("assets/industrialforegoing/lang/en_us.json")
                .contains("\"block.industrialforegoing.plant_gatherer\": \"Plant Gatherer\""),
            "the jar's Plant Gatherer name is missing"
        );
    }

    /// The plant sower (slice 18): its carried jar shape, its IRON_BLOCK/FOUR_WAY declaration,
    /// the two `plant_sower` textures its model names and the recipe whose three tags ship here.
    #[test]
    fn the_plant_sower_is_carried() {
        let id = "plant_sower";
        let declaration = read(&format!("data/industrialforegoing/horizon/block/{id}.json"));
        assert!(
            declaration.contains("minecraft:iron_block") && declaration.contains("subfacing"),
            "{id} is not the jar's IRON_BLOCK template with four subfacing values"
        );
        for facing in ["north", "south", "east", "west"] {
            assert!(
                read(&format!("assets/industrialforegoing/blockstates/{id}.json"))
                    .contains(&format!("subfacing={facing}")),
                "{id}'s blockstate has no subfacing={facing}"
            );
        }
        let model = read(&format!(
            "assets/industrialforegoing/models/block/{id}.json"
        ));
        for texture in ["plant_sower_side", "plant_sower_top"] {
            assert!(
                model.contains(texture)
                    && has(&format!(
                        "assets/industrialforegoing/textures/block/{texture}.png"
                    )),
                "{id}'s model does not name a carried {texture} texture"
            );
        }
        assert!(
            read(&format!(
                "data/industrialforegoing/loot_table/blocks/{id}.json"
            ))
            .contains(&format!("industrialforegoing:{id}")),
            "{id}'s loot table does not drop it"
        );
        let recipe = read(&format!("data/industrialforegoing/recipe/{id}.json"));
        for ingredient in [
            "#c:plastics",
            "#c:gears/iron",
            "#industrialforegoing:machine_frame/pity",
            "minecraft:flower_pot",
            "minecraft:piston",
            "minecraft:redstone",
        ] {
            assert!(
                recipe.contains(ingredient),
                "{id}'s recipe lacks {ingredient}"
            );
        }
        assert!(
            !recipe.contains("neoforge:conditions"),
            "26.3 refuses the recipe's neoforge:item_exists condition"
        );
        assert!(
            read("data/minecraft/tags/block/mineable/pickaxe.json")
                .contains(&format!("industrialforegoing:{id}")),
            "{id} has requires_tool but no pickaxe entry"
        );
        assert!(
            read("data/industrialforegoing/horizon/creative_tab/ag_hus.json")
                .contains(&format!("industrialforegoing:{id}")),
            "{id} is not in the Agriculture & Husbandry tab"
        );
        assert!(
            read("assets/industrialforegoing/lang/en_us.json")
                .contains("\"block.industrialforegoing.plant_sower\": \"Plant Sower\""),
            "the jar's Plant Sower name is missing"
        );
    }

    /// The fluid placer (slice 19): its carried jar shape, its IRON_BLOCK/SIX_WAY declaration,
    /// the two `fluid_placer` textures its model names and the recipe whose three tags ship here.
    #[test]
    fn the_fluid_placer_is_carried() {
        let id = "fluid_placer";
        let declaration = read(&format!("data/industrialforegoing/horizon/block/{id}.json"));
        assert!(
            declaration.contains("minecraft:iron_block") && declaration.contains("\"facing\""),
            "{id} is not the jar's IRON_BLOCK template with six facing values"
        );
        for facing in ["north", "south", "east", "west", "up", "down"] {
            assert!(
                read(&format!("assets/industrialforegoing/blockstates/{id}.json"))
                    .contains(&format!("facing={facing}")),
                "{id}'s blockstate has no facing={facing}"
            );
        }
        let model = read(&format!(
            "assets/industrialforegoing/models/block/{id}.json"
        ));
        for texture in ["fluid_placer_front", "fluid_placer_side"] {
            assert!(
                model.contains(texture)
                    && has(&format!(
                        "assets/industrialforegoing/textures/block/{texture}.png"
                    )),
                "{id}'s model does not name a carried {texture} texture"
            );
        }
        assert!(
            read(&format!(
                "data/industrialforegoing/loot_table/blocks/{id}.json"
            ))
            .contains(&format!("industrialforegoing:{id}")),
            "{id}'s loot table does not drop it"
        );
        let recipe = read(&format!("data/industrialforegoing/recipe/{id}.json"));
        for ingredient in [
            "#c:plastics",
            "#c:gears/iron",
            "#industrialforegoing:machine_frame/pity",
            "minecraft:water_bucket",
            "minecraft:redstone",
        ] {
            assert!(
                recipe.contains(ingredient),
                "{id}'s recipe lacks {ingredient}"
            );
        }
        assert!(
            !recipe.contains("neoforge:conditions"),
            "26.3 refuses the recipe's neoforge:item_exists condition"
        );
        assert!(
            read("data/minecraft/tags/block/mineable/pickaxe.json")
                .contains(&format!("industrialforegoing:{id}")),
            "{id} has requires_tool but no pickaxe entry"
        );
        assert!(
            read("data/industrialforegoing/horizon/creative_tab/resource_production.json")
                .contains(&format!("industrialforegoing:{id}")),
            "{id} is not in the Resource Production tab"
        );
        assert!(
            read("assets/industrialforegoing/lang/en_us.json")
                .contains("\"block.industrialforegoing.fluid_placer\": \"Fluid Placer\""),
            "the jar's Fluid Placer name is missing"
        );
    }

    /// The block placer (slice 20): its carried jar shape, its IRON_BLOCK/SIX_WAY declaration,
    /// the two textures its model names (and the back's carried animation meta) and the recipe
    /// whose PDP/DMD/PRP grid uses a dropper instead of the sibling's water buckets.
    #[test]
    fn the_block_placer_is_carried() {
        let id = "block_placer";
        let declaration = read(&format!("data/industrialforegoing/horizon/block/{id}.json"));
        assert!(
            declaration.contains("minecraft:iron_block") && declaration.contains("\"facing\""),
            "{id} is not the jar's IRON_BLOCK template with six facing values"
        );
        for facing in ["north", "south", "east", "west", "up", "down"] {
            assert!(
                read(&format!("assets/industrialforegoing/blockstates/{id}.json"))
                    .contains(&format!("facing={facing}")),
                "{id}'s blockstate has no facing={facing}"
            );
        }
        let model = read(&format!(
            "assets/industrialforegoing/models/block/{id}.json"
        ));
        for texture in ["block_placer_back", "block_placer_side"] {
            assert!(
                model.contains(texture)
                    && has(&format!(
                        "assets/industrialforegoing/textures/block/{texture}.png"
                    )),
                "{id}'s model does not name a carried {texture} texture"
            );
        }
        assert!(
            has("assets/industrialforegoing/textures/block/block_placer_back.png.mcmeta"),
            "the jar's back-texture animation meta was not carried"
        );
        assert!(
            read(&format!(
                "data/industrialforegoing/loot_table/blocks/{id}.json"
            ))
            .contains(&format!("industrialforegoing:{id}")),
            "{id}'s loot table does not drop it"
        );
        let recipe = read(&format!("data/industrialforegoing/recipe/{id}.json"));
        for ingredient in [
            "#c:plastics",
            "minecraft:dropper",
            "#industrialforegoing:machine_frame/pity",
            "minecraft:redstone",
        ] {
            assert!(
                recipe.contains(ingredient),
                "{id}'s recipe lacks {ingredient}"
            );
        }
        assert!(
            !recipe.contains("neoforge:conditions"),
            "26.3 refuses the recipe's neoforge:item_exists condition"
        );
        assert!(
            read("data/minecraft/tags/block/mineable/pickaxe.json")
                .contains(&format!("industrialforegoing:{id}")),
            "{id} has requires_tool but no pickaxe entry"
        );
        assert!(
            read("data/industrialforegoing/horizon/creative_tab/resource_production.json")
                .contains(&format!("industrialforegoing:{id}")),
            "{id} is not in the Resource Production tab"
        );
        assert!(
            read("assets/industrialforegoing/lang/en_us.json")
                .contains("\"block.industrialforegoing.block_placer\": \"Block Placer\""),
            "the jar's Block Placer name is missing"
        );
    }

    /// The block breaker (slice 21): its carried jar shape, its IRON_BLOCK/SIX_WAY declaration,
    /// the two `block_destroyer_*` textures its model names (and the back's animation meta), and the
    /// recipe whose PGP/IMD/SRS grid uses the gold and iron gears and the two mining tools.
    #[test]
    fn the_block_breaker_is_carried() {
        let id = "block_breaker";
        let declaration = read(&format!("data/industrialforegoing/horizon/block/{id}.json"));
        assert!(
            declaration.contains("minecraft:iron_block") && declaration.contains("\"facing\""),
            "{id} is not the jar's IRON_BLOCK template with six facing values"
        );
        for facing in ["north", "south", "east", "west", "up", "down"] {
            assert!(
                read(&format!("assets/industrialforegoing/blockstates/{id}.json"))
                    .contains(&format!("facing={facing}")),
                "{id}'s blockstate has no facing={facing}"
            );
        }
        let model = read(&format!(
            "assets/industrialforegoing/models/block/{id}.json"
        ));
        for texture in ["block_destroyer_back", "block_destroyer_side"] {
            assert!(
                model.contains(texture)
                    && has(&format!(
                        "assets/industrialforegoing/textures/block/{texture}.png"
                    )),
                "{id}'s model does not name a carried {texture} texture"
            );
        }
        assert!(
            has("assets/industrialforegoing/textures/block/block_destroyer_back.png.mcmeta"),
            "the jar's back-texture animation meta was not carried"
        );
        assert!(
            read(&format!(
                "data/industrialforegoing/loot_table/blocks/{id}.json"
            ))
            .contains(&format!("industrialforegoing:{id}")),
            "{id}'s loot table does not drop it"
        );
        let recipe = read(&format!("data/industrialforegoing/recipe/{id}.json"));
        for ingredient in [
            "#c:plastics",
            "#c:gears/gold",
            "#c:gears/iron",
            "minecraft:iron_pickaxe",
            "minecraft:iron_shovel",
            "#industrialforegoing:machine_frame/pity",
            "minecraft:redstone",
        ] {
            assert!(
                recipe.contains(ingredient),
                "{id}'s recipe lacks {ingredient}"
            );
        }
        assert!(
            !recipe.contains("neoforge:conditions"),
            "26.3 refuses the recipe's neoforge:item_exists condition"
        );
        assert!(
            read("data/minecraft/tags/block/mineable/pickaxe.json")
                .contains(&format!("industrialforegoing:{id}")),
            "{id} has requires_tool but no pickaxe entry"
        );
        assert!(
            read("data/industrialforegoing/horizon/creative_tab/resource_production.json")
                .contains(&format!("industrialforegoing:{id}")),
            "{id} is not in the Resource Production tab"
        );
        assert!(
            read("assets/industrialforegoing/lang/en_us.json")
                .contains("\"block.industrialforegoing.block_breaker\": \"Block Breaker\""),
            "the jar's Block Breaker name is missing"
        );
    }

    /// The fluid collector (slice 22): its carried jar shape, its IRON_BLOCK/SIX_WAY declaration,
    /// the two `fluid_collector_*` textures its model names, and the recipe whose PBP/BMB/SRS grid
    /// uses plastic, buckets, the pity frame, redstone and the iron-gear tag.
    #[test]
    fn the_fluid_collector_is_carried() {
        let id = "fluid_collector";
        let declaration = read(&format!("data/industrialforegoing/horizon/block/{id}.json"));
        assert!(
            declaration.contains("minecraft:iron_block") && declaration.contains("\"facing\""),
            "{id} is not the jar's IRON_BLOCK template with six facing values"
        );
        for facing in ["north", "south", "east", "west", "up", "down"] {
            assert!(
                read(&format!("assets/industrialforegoing/blockstates/{id}.json"))
                    .contains(&format!("facing={facing}")),
                "{id}'s blockstate has no facing={facing}"
            );
        }
        let model = read(&format!(
            "assets/industrialforegoing/models/block/{id}.json"
        ));
        for texture in ["fluid_collector_front", "fluid_collector_side"] {
            assert!(
                model.contains(texture)
                    && has(&format!(
                        "assets/industrialforegoing/textures/block/{texture}.png"
                    )),
                "{id}'s model does not name a carried {texture} texture"
            );
        }
        assert!(
            read(&format!(
                "data/industrialforegoing/loot_table/blocks/{id}.json"
            ))
            .contains(&format!("industrialforegoing:{id}")),
            "{id}'s loot table does not drop it"
        );
        let recipe = read(&format!("data/industrialforegoing/recipe/{id}.json"));
        for ingredient in [
            "#c:plastics",
            "#c:gears/iron",
            "minecraft:bucket",
            "#industrialforegoing:machine_frame/pity",
            "minecraft:redstone",
        ] {
            assert!(
                recipe.contains(ingredient),
                "{id}'s recipe lacks {ingredient}"
            );
        }
        assert!(
            !recipe.contains("neoforge:conditions"),
            "26.3 refuses the recipe's neoforge:item_exists condition"
        );
        assert!(
            read("data/minecraft/tags/block/mineable/pickaxe.json")
                .contains(&format!("industrialforegoing:{id}")),
            "{id} has requires_tool but no pickaxe entry"
        );
        assert!(
            read("data/industrialforegoing/horizon/creative_tab/resource_production.json")
                .contains(&format!("industrialforegoing:{id}")),
            "{id} is not in the Resource Production tab"
        );
        assert!(
            read("assets/industrialforegoing/lang/en_us.json")
                .contains("\"block.industrialforegoing.fluid_collector\": \"Fluid Collector\""),
            "the jar's Fluid Collector name is missing"
        );
    }

    /// The fluid sieving machine (slice 23): its carried jar shape, its IRON_BLOCK/SIX_WAY
    /// declaration, the `ore_sieve` texture its model names, and the jar's `pcp/ggg/aba` recipe.
    #[test]
    fn the_fluid_sieving_machine_is_carried() {
        let id = "fluid_sieving_machine";
        let declaration = read(&format!("data/industrialforegoing/horizon/block/{id}.json"));
        assert!(
            declaration.contains("minecraft:iron_block") && declaration.contains("\"subfacing\""),
            "{id} is not the jar's IRON_BLOCK template with four subfacing values"
        );
        for facing in ["north", "south", "east", "west"] {
            assert!(
                read(&format!("assets/industrialforegoing/blockstates/{id}.json"))
                    .contains(&format!("subfacing={facing}")),
                "{id}'s blockstate has no subfacing={facing}"
            );
        }
        let model = read(&format!(
            "assets/industrialforegoing/models/block/{id}.json"
        ));
        assert!(
            model.contains("ore_sieve")
                && has("assets/industrialforegoing/textures/block/ore_sieve.png"),
            "{id}'s model does not name a carried ore_sieve texture"
        );
        let recipe = read(&format!("data/industrialforegoing/recipe/{id}.json"));
        for ingredient in [
            "#c:plastics",
            "industrialforegoing:pink_slime",
            "minecraft:iron_bars",
            "#industrialforegoing:machine_frame/advanced",
            "#c:gears/gold",
        ] {
            assert!(
                recipe.contains(ingredient),
                "{id}'s recipe lacks {ingredient}"
            );
        }
        assert!(
            !recipe.contains("neoforge:conditions"),
            "26.3 refuses the recipe's neoforge:item_exists condition"
        );
        assert!(
            read("data/minecraft/tags/block/mineable/pickaxe.json")
                .contains(&format!("industrialforegoing:{id}")),
            "{id} has requires_tool but no pickaxe entry"
        );
        assert!(
            read("data/industrialforegoing/horizon/creative_tab/resource_production.json")
                .contains(&format!("industrialforegoing:{id}")),
            "{id} is not in the Resource Production tab"
        );
        assert!(
            read("assets/industrialforegoing/lang/en_us.json").contains(
                "\"block.industrialforegoing.fluid_sieving_machine\": \"Fluid Sieving Machine\""
            ),
            "the jar's Fluid Sieving Machine name is missing"
        );
    }

    #[test]
    fn the_washing_factory_is_carried() {
        let id = "washing_factory";
        let declaration = read(&format!("data/industrialforegoing/horizon/block/{id}.json"));
        assert!(
            declaration.contains("minecraft:iron_block") && declaration.contains("\"subfacing\""),
            "{id} is not the jar's IRON_BLOCK template with four subfacing values"
        );
        for facing in ["north", "south", "east", "west"] {
            assert!(
                read(&format!("assets/industrialforegoing/blockstates/{id}.json"))
                    .contains(&format!("subfacing={facing}")),
                "{id}'s blockstate has no subfacing={facing}"
            );
        }
        let model = read(&format!(
            "assets/industrialforegoing/models/block/{id}.json"
        ));
        assert!(
            model.contains("ore_washer")
                && has("assets/industrialforegoing/textures/block/ore_washer.png"),
            "{id}'s model does not name a carried ore_washer texture"
        );
        // The jar's recipe names `industrialforegoing:meat_feeder`, which this package does not
        // declare; carrying it would be a dead, unloadable file (measured in slice 2).
        assert!(
            !has(&format!("data/industrialforegoing/recipe/{id}.json")),
            "the washing recipe needs an undeclared ingredient and must not be carried"
        );
        assert!(
            read("data/minecraft/tags/block/mineable/pickaxe.json")
                .contains(&format!("industrialforegoing:{id}")),
            "{id} has requires_tool but no pickaxe entry"
        );
        assert!(
            read("data/industrialforegoing/horizon/creative_tab/resource_production.json")
                .contains(&format!("industrialforegoing:{id}")),
            "{id} is not in the Resource Production tab"
        );
        assert!(
            read("assets/industrialforegoing/lang/en_us.json")
                .contains("\"block.industrialforegoing.washing_factory\": \"Washing Factory\""),
            "the jar's Washing Factory name is missing"
        );
    }

    #[test]
    fn the_fermentation_station_is_carried() {
        let id = "fermentation_station";
        let declaration = read(&format!("data/industrialforegoing/horizon/block/{id}.json"));
        assert!(
            declaration.contains("minecraft:iron_block") && declaration.contains("\"subfacing\""),
            "{id} is not the jar's IRON_BLOCK template with four subfacing values"
        );
        for facing in ["north", "south", "east", "west"] {
            assert!(
                read(&format!("assets/industrialforegoing/blockstates/{id}.json"))
                    .contains(&format!("subfacing={facing}")),
                "{id}'s blockstate has no subfacing={facing}"
            );
        }
        let model = read(&format!(
            "assets/industrialforegoing/models/block/{id}.json"
        ));
        assert!(
            model.contains("ore_fermenter")
                && has("assets/industrialforegoing/textures/block/ore_fermenter.png"),
            "{id}'s model does not name a carried ore_fermenter texture"
        );
        let recipe = read(&format!("data/industrialforegoing/recipe/{id}.json"));
        for ingredient in [
            "#industrialforegoing:machine_frame/simple",
            "#c:gears/gold",
            "#c:plastics",
            "#minecraft:logs",
        ] {
            assert!(
                recipe.contains(ingredient),
                "{id}'s recipe lacks {ingredient}"
            );
        }
        assert!(
            !recipe.contains("neoforge:conditions"),
            "26.3 refuses the recipe's neoforge:item_exists condition"
        );
        assert!(
            read("data/minecraft/tags/block/mineable/pickaxe.json")
                .contains(&format!("industrialforegoing:{id}")),
            "{id} has requires_tool but no pickaxe entry"
        );
        assert!(
            read("data/industrialforegoing/horizon/creative_tab/resource_production.json")
                .contains(&format!("industrialforegoing:{id}")),
            "{id} is not in the Resource Production tab"
        );
        assert!(
            read("assets/industrialforegoing/lang/en_us.json").contains(
                "\"block.industrialforegoing.fermentation_station\": \"Fermentation Station\""
            ),
            "the jar's Fermentation Station name is missing"
        );
    }

    #[test]
    fn the_magma_generator_is_carried() {
        let id = "mycelial_magma";
        let declaration = read(&format!("data/industrialforegoing/horizon/block/{id}.json"));
        assert!(
            declaration.contains("minecraft:iron_block") && declaration.contains("\"subfacing\""),
            "{id} is not the jar's IRON_BLOCK template with four subfacing values"
        );
        for facing in ["north", "south", "east", "west"] {
            assert!(
                read(&format!("assets/industrialforegoing/blockstates/{id}.json"))
                    .contains(&format!("subfacing={facing}")),
                "{id}'s blockstate has no subfacing={facing}"
            );
        }
        let model = read(&format!(
            "assets/industrialforegoing/models/block/{id}.json"
        ));
        assert!(
            model.contains("mycelial_generator")
                && model.contains("generator_front_magmatic")
                && has(
                    "assets/industrialforegoing/textures/block/generators/generator_front_magmatic.png"
                )
                && has(
                    "assets/industrialforegoing/textures/block/generators/generator_side_magmatic.png"
                )
                && has("assets/industrialforegoing/textures/block/generators/generator_side.png"),
            "{id}'s model chain does not name carried generator textures"
        );
        let recipe = read(&format!("data/industrialforegoing/recipe/{id}.json"));
        for ingredient in [
            "#c:storage_blocks/redstone",
            "#industrialforegoing:machine_frame/advanced",
            "minecraft:lava_bucket",
            "minecraft:redstone",
        ] {
            assert!(
                recipe.contains(ingredient),
                "{id}'s recipe lacks {ingredient}"
            );
        }
        assert!(
            recipe.contains("\"BBB\"") && recipe.contains("\"BCB\"") && recipe.contains("\"RMR\""),
            "{id}'s recipe is not the jar's BBB/BCB/RMR"
        );
        assert!(
            !recipe.contains("neoforge:conditions"),
            "26.3 refuses the recipe's neoforge:item_exists condition"
        );
        assert!(
            read("data/minecraft/tags/block/mineable/pickaxe.json")
                .contains(&format!("industrialforegoing:{id}")),
            "{id} has requires_tool but no pickaxe entry"
        );
        assert!(
            read("data/industrialforegoing/horizon/creative_tab/resource_production.json")
                .contains(&format!("industrialforegoing:{id}")),
            "{id} is not in the Resource Production tab"
        );
        assert!(
            read("assets/industrialforegoing/lang/en_us.json").contains(
                "\"block.industrialforegoing.mycelial_magma\": \"Magma Mycelial Generator\""
            ),
            "the jar's Magma Mycelial Generator name is missing"
        );
    }

    #[test]
    fn the_furnace_generator_is_carried() {
        let id = "mycelial_furnace";
        let declaration = read(&format!("data/industrialforegoing/horizon/block/{id}.json"));
        assert!(
            declaration.contains("minecraft:iron_block") && declaration.contains("\"subfacing\""),
            "{id} is not the jar's IRON_BLOCK template with four subfacing values"
        );
        for facing in ["north", "south", "east", "west"] {
            assert!(
                read(&format!("assets/industrialforegoing/blockstates/{id}.json"))
                    .contains(&format!("subfacing={facing}")),
                "{id}'s blockstate has no subfacing={facing}"
            );
        }
        let model = read(&format!(
            "assets/industrialforegoing/models/block/{id}.json"
        ));
        assert!(
            model.contains("mycelial_generator")
                && model.contains("generator_front_furnace")
                && has(
                    "assets/industrialforegoing/textures/block/generators/generator_front_furnace.png"
                )
                && has(
                    "assets/industrialforegoing/textures/block/generators/generator_side_furnace.png"
                )
                && has("assets/industrialforegoing/textures/block/generators/generator_side.png"),
            "{id}'s model chain does not name carried generator textures"
        );
        let recipe = read(&format!("data/industrialforegoing/recipe/{id}.json"));
        for ingredient in [
            "#c:storage_blocks/coal",
            "#industrialforegoing:machine_frame/simple",
            "minecraft:furnace",
            "minecraft:redstone",
        ] {
            assert!(
                recipe.contains(ingredient),
                "{id}'s recipe lacks {ingredient}"
            );
        }
        assert!(
            recipe.contains("\"BBB\"") && recipe.contains("\"BCB\"") && recipe.contains("\"RMR\""),
            "{id}'s recipe is not the jar's BBB/BCB/RMR"
        );
        assert!(
            !recipe.contains("neoforge:conditions"),
            "26.3 refuses the recipe's neoforge:item_exists condition"
        );
        assert!(
            read("data/minecraft/tags/block/mineable/pickaxe.json")
                .contains(&format!("industrialforegoing:{id}")),
            "{id} has requires_tool but no pickaxe entry"
        );
        assert!(
            read("data/industrialforegoing/horizon/creative_tab/resource_production.json")
                .contains(&format!("industrialforegoing:{id}")),
            "{id} is not in the Resource Production tab"
        );
        assert!(
            read("assets/industrialforegoing/lang/en_us.json").contains(
                "\"block.industrialforegoing.mycelial_furnace\": \"Furnace Mycelial Generator\""
            ),
            "the jar's Furnace Mycelial Generator name is missing"
        );
    }

    #[test]
    fn the_ender_generator_is_carried() {
        let id = "mycelial_ender";
        let declaration = read(&format!("data/industrialforegoing/horizon/block/{id}.json"));
        assert!(
            declaration.contains("minecraft:iron_block") && declaration.contains("\"subfacing\""),
            "{id} is not the jar's IRON_BLOCK template with four subfacing values"
        );
        for facing in ["north", "south", "east", "west"] {
            assert!(
                read(&format!("assets/industrialforegoing/blockstates/{id}.json"))
                    .contains(&format!("subfacing={facing}")),
                "{id}'s blockstate has no subfacing={facing}"
            );
        }
        let model = read(&format!(
            "assets/industrialforegoing/models/block/{id}.json"
        ));
        assert!(
            model.contains("mycelial_generator")
                && model.contains("generator_front_ender")
                && has(
                    "assets/industrialforegoing/textures/block/generators/generator_front_ender.png"
                )
                && has(
                    "assets/industrialforegoing/textures/block/generators/generator_side_ender.png"
                )
                && has("assets/industrialforegoing/textures/block/generators/generator_side.png"),
            "{id}'s model chain does not name carried generator textures"
        );
        let recipe = read(&format!("data/industrialforegoing/recipe/{id}.json"));
        for ingredient in [
            "minecraft:ender_pearl",
            "minecraft:ender_eye",
            "#industrialforegoing:machine_frame/advanced",
            "minecraft:redstone",
        ] {
            assert!(
                recipe.contains(ingredient),
                "{id}'s recipe lacks {ingredient}"
            );
        }
        assert!(
            recipe.contains("\"BBB\"") && recipe.contains("\"BCB\"") && recipe.contains("\"RMR\""),
            "{id}'s recipe is not the jar's BBB/BCB/RMR"
        );
        assert!(
            !recipe.contains("neoforge:conditions"),
            "26.3 refuses the recipe's neoforge:item_exists condition"
        );
        assert!(
            read("data/minecraft/tags/block/mineable/pickaxe.json")
                .contains(&format!("industrialforegoing:{id}")),
            "{id} has requires_tool but no pickaxe entry"
        );
        assert!(
            read("data/industrialforegoing/horizon/creative_tab/resource_production.json")
                .contains(&format!("industrialforegoing:{id}")),
            "{id} is not in the Resource Production tab"
        );
        assert!(
            read("assets/industrialforegoing/lang/en_us.json").contains(
                "\"block.industrialforegoing.mycelial_ender\": \"Ender Mycelial Generator\""
            ),
            "the jar's Ender Mycelial Generator name is missing"
        );
    }

    #[test]
    fn the_explosive_generator_is_carried() {
        let id = "mycelial_explosive";
        let declaration = read(&format!("data/industrialforegoing/horizon/block/{id}.json"));
        assert!(
            declaration.contains("minecraft:iron_block") && declaration.contains("\"subfacing\""),
            "{id} is not the jar's IRON_BLOCK template with four subfacing values"
        );
        for facing in ["north", "south", "east", "west"] {
            assert!(
                read(&format!("assets/industrialforegoing/blockstates/{id}.json"))
                    .contains(&format!("subfacing={facing}")),
                "{id}'s blockstate has no subfacing={facing}"
            );
        }
        let model = read(&format!(
            "assets/industrialforegoing/models/block/{id}.json"
        ));
        assert!(
            model.contains("mycelial_generator")
                && model.contains("generator_front_explosive")
                && has(
                    "assets/industrialforegoing/textures/block/generators/generator_front_explosive.png"
                )
                && has(
                    "assets/industrialforegoing/textures/block/generators/generator_side_explosive.png"
                )
                && has("assets/industrialforegoing/textures/block/generators/generator_side.png"),
            "{id}'s model chain does not name carried generator textures"
        );
        let recipe = read(&format!("data/industrialforegoing/recipe/{id}.json"));
        for ingredient in [
            "minecraft:tnt",
            "minecraft:redstone_torch",
            "#industrialforegoing:machine_frame/advanced",
            "minecraft:redstone",
        ] {
            assert!(
                recipe.contains(ingredient),
                "{id}'s recipe lacks {ingredient}"
            );
        }
        assert!(
            recipe.contains("\"BBB\"") && recipe.contains("\"BCB\"") && recipe.contains("\"RMR\""),
            "{id}'s recipe is not the jar's BBB/BCB/RMR"
        );
        assert!(
            !recipe.contains("neoforge:conditions"),
            "26.3 refuses the recipe's neoforge:item_exists condition"
        );
        assert!(
            read("data/minecraft/tags/block/mineable/pickaxe.json")
                .contains(&format!("industrialforegoing:{id}")),
            "{id} has requires_tool but no pickaxe entry"
        );
        assert!(
            read("data/industrialforegoing/horizon/creative_tab/resource_production.json")
                .contains(&format!("industrialforegoing:{id}")),
            "{id} is not in the Resource Production tab"
        );
        assert!(
            read("assets/industrialforegoing/lang/en_us.json").contains(
                "\"block.industrialforegoing.mycelial_explosive\": \"Explosive Mycelial Generator\""
            ),
            "the jar's Explosive Mycelial Generator name is missing"
        );
    }

    #[test]
    fn the_frosty_generator_is_carried() {
        let id = "mycelial_frosty";
        let declaration = read(&format!("data/industrialforegoing/horizon/block/{id}.json"));
        assert!(
            declaration.contains("minecraft:iron_block") && declaration.contains("\"subfacing\""),
            "{id} is not the jar's IRON_BLOCK template with four subfacing values"
        );
        for facing in ["north", "south", "east", "west"] {
            assert!(
                read(&format!("assets/industrialforegoing/blockstates/{id}.json"))
                    .contains(&format!("subfacing={facing}")),
                "{id}'s blockstate has no subfacing={facing}"
            );
        }
        let model = read(&format!(
            "assets/industrialforegoing/models/block/{id}.json"
        ));
        assert!(
            model.contains("mycelial_generator")
                && model.contains("generator_front_frosty")
                && has(
                    "assets/industrialforegoing/textures/block/generators/generator_front_frosty.png"
                )
                && has(
                    "assets/industrialforegoing/textures/block/generators/generator_side_frosty.png"
                )
                && has("assets/industrialforegoing/textures/block/generators/generator_side.png"),
            "{id}'s model chain does not name carried generator textures"
        );
        let recipe = read(&format!("data/industrialforegoing/recipe/{id}.json"));
        for ingredient in [
            "minecraft:snowball",
            "minecraft:ice",
            "#industrialforegoing:machine_frame/simple",
            "minecraft:redstone",
        ] {
            assert!(
                recipe.contains(ingredient),
                "{id}'s recipe lacks {ingredient}"
            );
        }
        assert!(
            recipe.contains("\"BBB\"") && recipe.contains("\"BCB\"") && recipe.contains("\"RMR\""),
            "{id}'s recipe is not the jar's BBB/BCB/RMR"
        );
        assert!(
            !recipe.contains("neoforge:conditions"),
            "26.3 refuses the recipe's neoforge:item_exists condition"
        );
        assert!(
            read("data/minecraft/tags/block/mineable/pickaxe.json")
                .contains(&format!("industrialforegoing:{id}")),
            "{id} has requires_tool but no pickaxe entry"
        );
        assert!(
            read("data/industrialforegoing/horizon/creative_tab/resource_production.json")
                .contains(&format!("industrialforegoing:{id}")),
            "{id} is not in the Resource Production tab"
        );
        assert!(
            read("assets/industrialforegoing/lang/en_us.json").contains(
                "\"block.industrialforegoing.mycelial_frosty\": \"Frosty Mycelial Generator\""
            ),
            "the jar's Frosty Mycelial Generator name is missing"
        );
    }

    #[test]
    fn the_halitosis_generator_is_carried() {
        let id = "mycelial_halitosis";
        let declaration = read(&format!("data/industrialforegoing/horizon/block/{id}.json"));
        assert!(
            declaration.contains("minecraft:iron_block") && declaration.contains("\"subfacing\""),
            "{id} is not the jar's IRON_BLOCK template with four subfacing values"
        );
        for facing in ["north", "south", "east", "west"] {
            assert!(
                read(&format!("assets/industrialforegoing/blockstates/{id}.json"))
                    .contains(&format!("subfacing={facing}")),
                "{id}'s blockstate has no subfacing={facing}"
            );
        }
        let model = read(&format!(
            "assets/industrialforegoing/models/block/{id}.json"
        ));
        assert!(
            model.contains("mycelial_generator")
                && model.contains("generator_front_halitosis")
                && has(
                    "assets/industrialforegoing/textures/block/generators/generator_front_halitosis.png"
                )
                && has(
                    "assets/industrialforegoing/textures/block/generators/generator_side_halitosis.png"
                )
                && has("assets/industrialforegoing/textures/block/generators/generator_side.png"),
            "{id}'s model chain does not name carried generator textures"
        );
        let recipe = read(&format!("data/industrialforegoing/recipe/{id}.json"));
        for ingredient in [
            "minecraft:purpur_block",
            "minecraft:end_rod",
            "#industrialforegoing:machine_frame/supreme",
            "minecraft:redstone",
        ] {
            assert!(
                recipe.contains(ingredient),
                "{id}'s recipe lacks {ingredient}"
            );
        }
        assert!(
            recipe.contains("\"BBB\"") && recipe.contains("\"BCB\"") && recipe.contains("\"RMR\""),
            "{id}'s recipe is not the jar's BBB/BCB/RMR"
        );
        assert!(
            !recipe.contains("neoforge:conditions"),
            "26.3 refuses the recipe's neoforge:item_exists condition"
        );
        assert!(
            read("data/minecraft/tags/block/mineable/pickaxe.json")
                .contains(&format!("industrialforegoing:{id}")),
            "{id} has requires_tool but no pickaxe entry"
        );
        assert!(
            read("data/industrialforegoing/horizon/creative_tab/resource_production.json")
                .contains(&format!("industrialforegoing:{id}")),
            "{id} is not in the Resource Production tab"
        );
        assert!(
            read("assets/industrialforegoing/lang/en_us.json").contains(
                "\"block.industrialforegoing.mycelial_halitosis\": \"Halitosis Mycelial Generator\""
            ),
            "the jar's Halitosis Mycelial Generator name is missing"
        );
    }

    #[test]
    fn the_pink_generator_is_carried() {
        let id = "mycelial_pink";
        let declaration = read(&format!("data/industrialforegoing/horizon/block/{id}.json"));
        assert!(
            declaration.contains("minecraft:iron_block") && declaration.contains("\"subfacing\""),
            "{id} is not the jar's IRON_BLOCK template with four subfacing values"
        );
        for facing in ["north", "south", "east", "west"] {
            assert!(
                read(&format!("assets/industrialforegoing/blockstates/{id}.json"))
                    .contains(&format!("subfacing={facing}")),
                "{id}'s blockstate has no subfacing={facing}"
            );
        }
        let model = read(&format!(
            "assets/industrialforegoing/models/block/{id}.json"
        ));
        assert!(
            model.contains("mycelial_generator")
                && model.contains("generator_front_pink")
                && has(
                    "assets/industrialforegoing/textures/block/generators/generator_front_pink.png"
                )
                && has(
                    "assets/industrialforegoing/textures/block/generators/generator_side_pink.png"
                )
                && has("assets/industrialforegoing/textures/block/generators/generator_side.png"),
            "{id}'s model chain does not name carried generator textures"
        );
        let recipe = read(&format!("data/industrialforegoing/recipe/{id}.json"));
        for ingredient in [
            "minecraft:pink_dye",
            "minecraft:pink_wool",
            "#industrialforegoing:machine_frame/simple",
            "minecraft:redstone",
        ] {
            assert!(
                recipe.contains(ingredient),
                "{id}'s recipe lacks {ingredient}"
            );
        }
        assert!(
            recipe.contains("\"BBB\"") && recipe.contains("\"BCB\"") && recipe.contains("\"RMR\""),
            "{id}'s recipe is not the jar's BBB/BCB/RMR"
        );
        assert!(
            !recipe.contains("neoforge:conditions"),
            "26.3 refuses the recipe's neoforge:item_exists condition"
        );
        assert!(
            read("data/minecraft/tags/block/mineable/pickaxe.json")
                .contains(&format!("industrialforegoing:{id}")),
            "{id} has requires_tool but no pickaxe entry"
        );
        assert!(
            read("data/industrialforegoing/horizon/creative_tab/resource_production.json")
                .contains(&format!("industrialforegoing:{id}")),
            "{id} is not in the Resource Production tab"
        );
        assert!(
            read("assets/industrialforegoing/lang/en_us.json").contains(
                "\"block.industrialforegoing.mycelial_pink\": \"Pink Mycelial Generator\""
            ),
            "the jar's Pink Mycelial Generator name is missing"
        );
    }

    #[test]
    fn the_netherstar_generator_is_carried() {
        let id = "mycelial_netherstar";
        let declaration = read(&format!("data/industrialforegoing/horizon/block/{id}.json"));
        assert!(
            declaration.contains("minecraft:iron_block") && declaration.contains("\"subfacing\""),
            "{id} is not the jar's IRON_BLOCK template with four subfacing values"
        );
        for facing in ["north", "south", "east", "west"] {
            assert!(
                read(&format!("assets/industrialforegoing/blockstates/{id}.json"))
                    .contains(&format!("subfacing={facing}")),
                "{id}'s blockstate has no subfacing={facing}"
            );
        }
        let model = read(&format!(
            "assets/industrialforegoing/models/block/{id}.json"
        ));
        assert!(
            model.contains("mycelial_generator")
                && model.contains("generator_front_netherstar")
                && has(
                    "assets/industrialforegoing/textures/block/generators/generator_front_netherstar.png"
                )
                && has(
                    "assets/industrialforegoing/textures/block/generators/generator_side_netherstar.png"
                )
                && has("assets/industrialforegoing/textures/block/generators/generator_side.png"),
            "{id}'s model chain does not name carried generator textures"
        );
        let recipe = read(&format!("data/industrialforegoing/recipe/{id}.json"));
        for ingredient in [
            "minecraft:wither_skeleton_skull",
            "minecraft:nether_star",
            "#industrialforegoing:machine_frame/supreme",
            "minecraft:redstone",
        ] {
            assert!(
                recipe.contains(ingredient),
                "{id}'s recipe lacks {ingredient}"
            );
        }
        assert!(
            recipe.contains("\"BBB\"") && recipe.contains("\"BCB\"") && recipe.contains("\"RMR\""),
            "{id}'s recipe is not the jar's BBB/BCB/RMR"
        );
        assert!(
            !recipe.contains("neoforge:conditions"),
            "26.3 refuses the recipe's neoforge:item_exists condition"
        );
        assert!(
            read("data/minecraft/tags/block/mineable/pickaxe.json")
                .contains(&format!("industrialforegoing:{id}")),
            "{id} has requires_tool but no pickaxe entry"
        );
        assert!(
            read("data/industrialforegoing/horizon/creative_tab/resource_production.json")
                .contains(&format!("industrialforegoing:{id}")),
            "{id} is not in the Resource Production tab"
        );
        assert!(
            read("assets/industrialforegoing/lang/en_us.json").contains(
                "\"block.industrialforegoing.mycelial_netherstar\": \"Netherstar Mycelial Generator\""
            ),
            "the jar's Netherstar Mycelial Generator name is missing"
        );
    }

    #[test]
    fn the_death_generator_is_carried() {
        let id = "mycelial_death";
        let declaration = read(&format!("data/industrialforegoing/horizon/block/{id}.json"));
        assert!(
            declaration.contains("minecraft:iron_block") && declaration.contains("\"subfacing\""),
            "{id} is not the jar's IRON_BLOCK template with four subfacing values"
        );
        for facing in ["north", "south", "east", "west"] {
            assert!(
                read(&format!("assets/industrialforegoing/blockstates/{id}.json"))
                    .contains(&format!("subfacing={facing}")),
                "{id}'s blockstate has no subfacing={facing}"
            );
        }
        let model = read(&format!(
            "assets/industrialforegoing/models/block/{id}.json"
        ));
        assert!(
            model.contains("mycelial_generator")
                && model.contains("generator_front_death")
                && has(
                    "assets/industrialforegoing/textures/block/generators/generator_front_death.png"
                )
                && has(
                    "assets/industrialforegoing/textures/block/generators/generator_side_death.png"
                )
                && has("assets/industrialforegoing/textures/block/generators/generator_side.png"),
            "{id}'s model chain does not name carried generator textures"
        );
        let recipe = read(&format!("data/industrialforegoing/recipe/{id}.json"));
        for ingredient in [
            "minecraft:rotten_flesh",
            "minecraft:bone",
            "#industrialforegoing:machine_frame/advanced",
            "minecraft:redstone",
        ] {
            assert!(
                recipe.contains(ingredient),
                "{id}'s recipe lacks {ingredient}"
            );
        }
        assert!(
            recipe.contains("\"BBB\"") && recipe.contains("\"BCB\"") && recipe.contains("\"RMR\""),
            "{id}'s recipe is not the jar's BBB/BCB/RMR"
        );
        assert!(
            !recipe.contains("neoforge:conditions"),
            "26.3 refuses the recipe's neoforge:item_exists condition"
        );
        assert!(
            read("data/minecraft/tags/block/mineable/pickaxe.json")
                .contains(&format!("industrialforegoing:{id}")),
            "{id} has requires_tool but no pickaxe entry"
        );
        assert!(
            read("data/industrialforegoing/horizon/creative_tab/resource_production.json")
                .contains(&format!("industrialforegoing:{id}")),
            "{id} is not in the Resource Production tab"
        );
        assert!(
            read("assets/industrialforegoing/lang/en_us.json").contains(
                "\"block.industrialforegoing.mycelial_death\": \"Death Mycelial Generator\""
            ),
            "the jar's Death Mycelial Generator name is missing"
        );
    }

    #[test]
    fn the_rocket_generator_is_carried() {
        let id = "mycelial_rocket";
        let declaration = read(&format!("data/industrialforegoing/horizon/block/{id}.json"));
        assert!(
            declaration.contains("minecraft:iron_block") && declaration.contains("\"subfacing\""),
            "{id} is not the jar's IRON_BLOCK template with four subfacing values"
        );
        for facing in ["north", "south", "east", "west"] {
            assert!(
                read(&format!("assets/industrialforegoing/blockstates/{id}.json"))
                    .contains(&format!("subfacing={facing}")),
                "{id}'s blockstate has no subfacing={facing}"
            );
        }
        let model = read(&format!(
            "assets/industrialforegoing/models/block/{id}.json"
        ));
        assert!(
            model.contains("mycelial_generator")
                && model.contains("generator_front_rocket")
                && has(
                    "assets/industrialforegoing/textures/block/generators/generator_front_rocket.png"
                )
                && has(
                    "assets/industrialforegoing/textures/block/generators/generator_side_rocket.png"
                )
                && has("assets/industrialforegoing/textures/block/generators/generator_side.png"),
            "{id}'s model chain does not name carried generator textures"
        );
        let recipe = read(&format!("data/industrialforegoing/recipe/{id}.json"));
        for ingredient in [
            "minecraft:gunpowder",
            "minecraft:paper",
            "#industrialforegoing:machine_frame/advanced",
            "minecraft:redstone",
        ] {
            assert!(
                recipe.contains(ingredient),
                "{id}'s recipe lacks {ingredient}"
            );
        }
        assert!(
            recipe.contains("\"BBB\"") && recipe.contains("\"BCB\"") && recipe.contains("\"RMR\""),
            "{id}'s recipe is not the jar's BBB/BCB/RMR"
        );
        assert!(
            !recipe.contains("neoforge:conditions"),
            "26.3 refuses the recipe's neoforge:item_exists condition"
        );
        assert!(
            read("data/minecraft/tags/block/mineable/pickaxe.json")
                .contains(&format!("industrialforegoing:{id}")),
            "{id} has requires_tool but no pickaxe entry"
        );
        assert!(
            read("data/industrialforegoing/horizon/creative_tab/resource_production.json")
                .contains(&format!("industrialforegoing:{id}")),
            "{id} is not in the Resource Production tab"
        );
        assert!(
            read("assets/industrialforegoing/lang/en_us.json").contains(
                "\"block.industrialforegoing.mycelial_rocket\": \"Rocket Mycelial Generator\""
            ),
            "the jar's Rocket Mycelial Generator name is missing"
        );
    }

    #[test]
    fn the_crimed_generator_is_carried() {
        let id = "mycelial_crimed";
        let declaration = read(&format!("data/industrialforegoing/horizon/block/{id}.json"));
        assert!(
            declaration.contains("minecraft:iron_block") && declaration.contains("\"subfacing\""),
            "{id} is not the jar's IRON_BLOCK template with four subfacing values"
        );
        for facing in ["north", "south", "east", "west"] {
            assert!(
                read(&format!("assets/industrialforegoing/blockstates/{id}.json"))
                    .contains(&format!("subfacing={facing}")),
                "{id}'s blockstate has no subfacing={facing}"
            );
        }
        let model = read(&format!(
            "assets/industrialforegoing/models/block/{id}.json"
        ));
        assert!(
            model.contains("mycelial_generator")
                && model.contains("generator_front_crimed")
                && has(
                    "assets/industrialforegoing/textures/block/generators/generator_front_crimed.png"
                )
                && has(
                    "assets/industrialforegoing/textures/block/generators/generator_side_crimed.png"
                )
                && has("assets/industrialforegoing/textures/block/generators/generator_side.png"),
            "{id}'s model chain does not name carried generator textures"
        );
        let recipe = read(&format!("data/industrialforegoing/recipe/{id}.json"));
        for ingredient in [
            "minecraft:nether_wart_block",
            "minecraft:crimson_fungus",
            "#industrialforegoing:machine_frame/advanced",
            "minecraft:redstone",
        ] {
            assert!(
                recipe.contains(ingredient),
                "{id}'s recipe lacks {ingredient}"
            );
        }
        assert!(
            recipe.contains("\"BBB\"") && recipe.contains("\"BCB\"") && recipe.contains("\"RMR\""),
            "{id}'s recipe is not the jar's BBB/BCB/RMR"
        );
        assert!(
            !recipe.contains("neoforge:conditions"),
            "26.3 refuses the recipe's neoforge:item_exists condition"
        );
        assert!(
            read("data/minecraft/tags/block/mineable/pickaxe.json")
                .contains(&format!("industrialforegoing:{id}")),
            "{id} has requires_tool but no pickaxe entry"
        );
        assert!(
            read("data/industrialforegoing/horizon/creative_tab/resource_production.json")
                .contains(&format!("industrialforegoing:{id}")),
            "{id} is not in the Resource Production tab"
        );
        assert!(
            read("assets/industrialforegoing/lang/en_us.json").contains(
                "\"block.industrialforegoing.mycelial_crimed\": \"Crimed Mycelial Generator\""
            ),
            "the jar's Crimed Mycelial Generator name is missing"
        );
    }

    #[test]
    fn the_meatallurgic_generator_is_carried() {
        let id = "mycelial_meatallurgic";
        let declaration = read(&format!("data/industrialforegoing/horizon/block/{id}.json"));
        assert!(
            declaration.contains("minecraft:iron_block") && declaration.contains("\"subfacing\""),
            "{id} is not the jar's IRON_BLOCK template with four subfacing values"
        );
        for facing in ["north", "south", "east", "west"] {
            assert!(
                read(&format!("assets/industrialforegoing/blockstates/{id}.json"))
                    .contains(&format!("subfacing={facing}")),
                "{id}'s blockstate has no subfacing={facing}"
            );
        }
        let model = read(&format!(
            "assets/industrialforegoing/models/block/{id}.json"
        ));
        assert!(
            model.contains("mycelial_generator")
                && model.contains("generator_front_meatallurgic")
                && has(
                    "assets/industrialforegoing/textures/block/generators/generator_front_meatallurgic.png"
                )
                && has(
                    "assets/industrialforegoing/textures/block/generators/generator_side_meatallurgic.png"
                )
                && has("assets/industrialforegoing/textures/block/generators/generator_side.png"),
            "{id}'s model chain does not name carried generator textures"
        );
        assert!(
            read("data/minecraft/tags/block/mineable/pickaxe.json")
                .contains(&format!("industrialforegoing:{id}")),
            "{id} has requires_tool but no pickaxe entry"
        );
        assert!(
            read("data/industrialforegoing/horizon/creative_tab/resource_production.json")
                .contains(&format!("industrialforegoing:{id}")),
            "{id} is not in the Resource Production tab"
        );
        assert!(
            read("assets/industrialforegoing/lang/en_us.json").contains(
                "\"block.industrialforegoing.mycelial_meatallurgic\": \"Meatallurgic Mycelial Generator\""
            ),
            "the jar's Meatallurgic Mycelial Generator name is missing"
        );
        // The slot predicate's tag: this package declares the parent c:ingots the
        // meatallurgic slot reads (26.3 ships no c tags), with the vanilla ingots.
        let ingots = read("data/c/tags/item/ingots.json");
        for ingot in [
            "minecraft:iron_ingot",
            "minecraft:gold_ingot",
            "minecraft:copper_ingot",
            "minecraft:netherite_ingot",
        ] {
            assert!(ingots.contains(ingot), "c:ingots lacks {ingot}");
        }
    }

    #[test]
    fn the_culinary_generator_is_carried() {
        let id = "mycelial_culinary";
        let declaration = read(&format!("data/industrialforegoing/horizon/block/{id}.json"));
        assert!(
            declaration.contains("minecraft:iron_block") && declaration.contains("\"subfacing\""),
            "{id} is not the jar's IRON_BLOCK template with four subfacing values"
        );
        for facing in ["north", "south", "east", "west"] {
            assert!(
                read(&format!("assets/industrialforegoing/blockstates/{id}.json"))
                    .contains(&format!("subfacing={facing}")),
                "{id}'s blockstate has no subfacing={facing}"
            );
        }
        let model = read(&format!(
            "assets/industrialforegoing/models/block/{id}.json"
        ));
        assert!(
            model.contains("mycelial_generator")
                && model.contains("generator_front_culinary")
                && has(
                    "assets/industrialforegoing/textures/block/generators/generator_front_culinary.png"
                )
                && has(
                    "assets/industrialforegoing/textures/block/generators/generator_side_culinary.png"
                )
                && has("assets/industrialforegoing/textures/block/generators/generator_side.png"),
            "{id}'s model chain does not name carried generator textures"
        );
        assert!(
            read("data/minecraft/tags/block/mineable/pickaxe.json")
                .contains(&format!("industrialforegoing:{id}")),
            "{id} has requires_tool but no pickaxe entry"
        );
        assert!(
            read("data/industrialforegoing/horizon/creative_tab/resource_production.json")
                .contains(&format!("industrialforegoing:{id}")),
            "{id} is not in the Resource Production tab"
        );
        assert!(
            read("assets/industrialforegoing/lang/en_us.json").contains(
                "\"block.industrialforegoing.mycelial_culinary\": \"Culinary Mycelial Generator\""
            ),
            "the jar's Culinary Mycelial Generator name is missing"
        );
        // The shaped recipe's outer ring: this package declares the parent c:crops
        // tag the recipe reads (26.3 ships no c tags), with the vanilla field crops.
        let crops = read("data/c/tags/item/crops.json");
        for crop in [
            "minecraft:wheat",
            "minecraft:carrot",
            "minecraft:potato",
            "minecraft:beetroot",
        ] {
            assert!(crops.contains(crop), "c:crops lacks {crop}");
        }
        let recipe = read(&format!("data/industrialforegoing/recipe/{id}.json"));
        assert!(
            recipe.contains("#c:crops")
                && recipe.contains("minecraft:cooked_beef")
                && recipe.contains("machine_frame/simple"),
            "{id}'s recipe does not name the artefact's BBB/BCB/RMR ingredients"
        );
    }

    #[test]
    fn the_potion_generator_is_carried() {
        let id = "mycelial_potion";
        let declaration = read(&format!("data/industrialforegoing/horizon/block/{id}.json"));
        assert!(
            declaration.contains("minecraft:iron_block") && declaration.contains("\"subfacing\""),
            "{id} is not the jar's IRON_BLOCK template with four subfacing values"
        );
        for facing in ["north", "south", "east", "west"] {
            assert!(
                read(&format!("assets/industrialforegoing/blockstates/{id}.json"))
                    .contains(&format!("subfacing={facing}")),
                "{id}'s blockstate has no subfacing={facing}"
            );
        }
        let model = read(&format!(
            "assets/industrialforegoing/models/block/{id}.json"
        ));
        assert!(
            model.contains("mycelial_generator")
                && model.contains("generator_front_potion")
                && has(
                    "assets/industrialforegoing/textures/block/generators/generator_front_potion.png"
                )
                && has(
                    "assets/industrialforegoing/textures/block/generators/generator_side_potion.png"
                )
                && has("assets/industrialforegoing/textures/block/generators/generator_side.png"),
            "{id}'s model chain does not name carried generator textures"
        );
        assert!(
            read("data/minecraft/tags/block/mineable/pickaxe.json")
                .contains(&format!("industrialforegoing:{id}")),
            "{id} has requires_tool but no pickaxe entry"
        );
        assert!(
            read("data/industrialforegoing/horizon/creative_tab/resource_production.json")
                .contains(&format!("industrialforegoing:{id}")),
            "{id} is not in the Resource Production tab"
        );
        assert!(
            read("assets/industrialforegoing/lang/en_us.json").contains(
                "\"block.industrialforegoing.mycelial_potion\": \"Potion Mycelial Generator\""
            ),
            "the jar's Potion Mycelial Generator name is missing"
        );
        let recipe = read(&format!("data/industrialforegoing/recipe/{id}.json"));
        assert!(
            recipe.contains("minecraft:nether_wart")
                && recipe.contains("minecraft:brewing_stand")
                && recipe.contains("machine_frame/advanced"),
            "{id}'s recipe does not name the artefact's BBB/BCB/RMR ingredients"
        );
    }

    #[test]
    fn the_disenchantment_generator_is_carried() {
        let id = "mycelial_disenchantment";
        let declaration = read(&format!("data/industrialforegoing/horizon/block/{id}.json"));
        assert!(
            declaration.contains("minecraft:iron_block") && declaration.contains("\"subfacing\""),
            "{id} is not the jar's IRON_BLOCK template with four subfacing values"
        );
        for facing in ["north", "south", "east", "west"] {
            assert!(
                read(&format!("assets/industrialforegoing/blockstates/{id}.json"))
                    .contains(&format!("subfacing={facing}")),
                "{id}'s blockstate has no subfacing={facing}"
            );
        }
        let model = read(&format!(
            "assets/industrialforegoing/models/block/{id}.json"
        ));
        assert!(
            model.contains("mycelial_generator")
                && model.contains("generator_front_disenchantment")
                && has(
                    "assets/industrialforegoing/textures/block/generators/generator_front_disenchantment.png"
                )
                && has(
                    "assets/industrialforegoing/textures/block/generators/generator_side_disenchantment.png"
                )
                && has("assets/industrialforegoing/textures/block/generators/generator_side.png"),
            "{id}'s model chain does not name carried generator textures"
        );
        assert!(
            read("data/minecraft/tags/block/mineable/pickaxe.json")
                .contains(&format!("industrialforegoing:{id}")),
            "{id} has requires_tool but no pickaxe entry"
        );
        assert!(
            read("data/industrialforegoing/horizon/creative_tab/resource_production.json")
                .contains(&format!("industrialforegoing:{id}")),
            "{id} is not in the Resource Production tab"
        );
        assert!(
            read("assets/industrialforegoing/lang/en_us.json").contains(
                "\"block.industrialforegoing.mycelial_disenchantment\": \"Disenchantment Mycelial Generator\""
            ),
            "the jar's Disenchantment Mycelial Generator name is missing"
        );
        let recipe = read(&format!("data/industrialforegoing/recipe/{id}.json"));
        assert!(
            recipe.contains("minecraft:book")
                && recipe.contains("minecraft:grindstone")
                && recipe.contains("machine_frame/advanced"),
            "{id}'s recipe does not name the artefact's BBB/BCB/RMR ingredients"
        );
    }

    #[test]
    fn the_mycelial_reactor_is_carried() {
        let id = "mycelial_reactor";
        let declaration = read(&format!("data/industrialforegoing/horizon/block/{id}.json"));
        assert!(
            declaration.contains("minecraft:iron_block") && declaration.contains("\"subfacing\""),
            "{id} is not the jar's IRON_BLOCK template with four subfacing values"
        );
        for facing in ["north", "south", "east", "west"] {
            assert!(
                read(&format!("assets/industrialforegoing/blockstates/{id}.json"))
                    .contains(&format!("subfacing={facing}")),
                "{id}'s blockstate has no subfacing={facing}"
            );
        }
        let model = read(&format!(
            "assets/industrialforegoing/models/block/{id}.json"
        ));
        assert!(
            model.contains("base_block")
                && model.contains("reactor_front_mycelial")
                && model.contains("reactor_side_mycelial")
                && model.contains("reactor_top_mycelial"),
            "{id}'s model does not name the jar's reactor textures"
        );
        for texture in [
            "reactor_front_mycelial",
            "reactor_side_mycelial",
            "reactor_top_mycelial",
        ] {
            assert!(
                has(&format!(
                    "assets/industrialforegoing/textures/block/{texture}.png"
                )),
                "{id}'s {texture} texture is missing"
            );
        }
        let loot = read(&format!(
            "data/industrialforegoing/loot_table/blocks/{id}.json"
        ));
        assert!(loot.contains("industrialforegoing:mycelial_reactor"));
        let recipe =
            read("data/industrialforegoing/recipe/dissolution_chamber/mycelial_reactor.json");
        for ingredient in [
            "#c:plastics",
            "#industrialforegoing:machine_frame/supreme",
            "#c:gears/diamond",
            "minecraft:netherite_ingot",
            "minecraft:nether_star",
            "industrialforegoing:ether_gas",
        ] {
            assert!(
                recipe.contains(ingredient),
                "{id}'s recipe lacks {ingredient}"
            );
        }
        assert!(
            !recipe.contains("neoforge:conditions"),
            "26.3 refuses the recipe's neoforge:item_exists condition"
        );
        assert!(
            read("data/minecraft/tags/block/mineable/pickaxe.json")
                .contains("industrialforegoing:mycelial_reactor"),
            "{id} has requires_tool but no pickaxe entry"
        );
        assert!(
            read("data/industrialforegoing/horizon/creative_tab/resource_production.json")
                .contains("industrialforegoing:mycelial_reactor"),
            "{id} is not in the Resource Production tab"
        );
        assert!(
            read("assets/industrialforegoing/lang/en_us.json")
                .contains("\"block.industrialforegoing.mycelial_reactor\": \"Mycelial Reactor\""),
            "the jar's Mycelial Reactor name is missing"
        );
        assert!(has(&format!("assets/industrialforegoing/items/{id}.json")));
        assert!(has(&format!(
            "assets/industrialforegoing/models/item/{id}.json"
        )));
    }

    #[test]
    fn the_bio_reactor_is_carried() {
        let id = "bioreactor";
        let declaration = read(&format!("data/industrialforegoing/horizon/block/{id}.json"));
        assert!(
            declaration.contains("minecraft:iron_block") && declaration.contains("\"subfacing\""),
            "{id} is not the jar's IRON_BLOCK template with four subfacing values"
        );
        for facing in ["north", "south", "east", "west"] {
            assert!(
                read(&format!("assets/industrialforegoing/blockstates/{id}.json"))
                    .contains(&format!("subfacing={facing}")),
                "{id}'s blockstate has no subfacing={facing}"
            );
        }
        let model = read(&format!(
            "assets/industrialforegoing/models/block/{id}.json"
        ));
        assert!(
            model.contains("bioreactor_top") && model.contains("bioreactor_side"),
            "{id}'s model does not name the jar's two textures"
        );
        for texture in ["bioreactor_top", "bioreactor_side"] {
            assert!(
                has(&format!(
                    "assets/industrialforegoing/textures/block/{texture}.png"
                )),
                "{id}'s {texture} texture is missing"
            );
        }
        let loot = read(&format!(
            "data/industrialforegoing/loot_table/blocks/{id}.json"
        ));
        assert!(loot.contains("industrialforegoing:bioreactor"));
        let recipe = read("data/industrialforegoing/recipe/bioreactor.json");
        for ingredient in [
            "#c:plastics",
            "#c:gears/diamond",
            "#c:slimeballs",
            "minecraft:brick",
            "#industrialforegoing:machine_frame/pity",
            "minecraft:sugar",
        ] {
            assert!(
                recipe.contains(ingredient),
                "{id}'s recipe lacks {ingredient}"
            );
        }
        assert!(
            !recipe.contains("neoforge:conditions"),
            "26.3 refuses the recipe's neoforge:item_exists condition"
        );
        assert!(
            read("data/minecraft/tags/block/mineable/pickaxe.json")
                .contains("industrialforegoing:bioreactor"),
            "{id} has requires_tool but no pickaxe entry"
        );
        assert!(
            read("data/industrialforegoing/horizon/creative_tab/resource_production.json")
                .contains("industrialforegoing:bioreactor"),
            "{id} is not in the Resource Production tab"
        );
        assert!(
            read("assets/industrialforegoing/lang/en_us.json")
                .contains("\"block.industrialforegoing.bioreactor\": \"Bioreactor\""),
            "the jar's Bioreactor name is missing"
        );
        assert!(has(&format!("assets/industrialforegoing/items/{id}.json")));
        assert!(has(&format!(
            "assets/industrialforegoing/models/item/{id}.json"
        )));
        assert!(
            read("data/industrialforegoing/tags/item/bioreactor.json")
                .contains("minecraft:sweet_berries"),
            "the input tag does not carry the jar's sweet berries"
        );
    }

    #[test]
    fn the_biofuel_generator_is_carried() {
        let id = "biofuel_generator";
        let declaration = read(&format!("data/industrialforegoing/horizon/block/{id}.json"));
        assert!(
            declaration.contains("minecraft:iron_block") && declaration.contains("\"subfacing\""),
            "{id} is not the jar's IRON_BLOCK template with four subfacing values"
        );
        for facing in ["north", "south", "east", "west"] {
            assert!(
                read(&format!("assets/industrialforegoing/blockstates/{id}.json"))
                    .contains(&format!("subfacing={facing}")),
                "{id}'s blockstate has no subfacing={facing}"
            );
        }
        let model = read(&format!(
            "assets/industrialforegoing/models/block/{id}.json"
        ));
        assert!(
            model.contains("biofuel_generator_top") && model.contains("biofuel_generator_side"),
            "{id}'s model does not name the jar's two textures"
        );
        for texture in ["biofuel_generator_top", "biofuel_generator_side"] {
            assert!(
                has(&format!(
                    "assets/industrialforegoing/textures/block/{texture}.png"
                )),
                "{id}'s {texture} texture is missing"
            );
        }
        let loot = read(&format!(
            "data/industrialforegoing/loot_table/blocks/{id}.json"
        ));
        assert!(loot.contains("industrialforegoing:biofuel_generator"));
        let recipe = read("data/industrialforegoing/recipe/biofuel_generator.json");
        for ingredient in [
            "#c:plastics",
            "minecraft:furnace",
            "minecraft:piston",
            "#c:gears/gold",
            "#industrialforegoing:machine_frame/pity",
        ] {
            assert!(
                recipe.contains(ingredient),
                "{id}'s recipe lacks {ingredient}"
            );
        }
        assert!(
            !recipe.contains("neoforge:conditions"),
            "26.3 refuses the recipe's neoforge:item_exists condition"
        );
        assert!(
            read("data/minecraft/tags/block/mineable/pickaxe.json")
                .contains("industrialforegoing:biofuel_generator"),
            "{id} has requires_tool but no pickaxe entry"
        );
        assert!(
            read("data/industrialforegoing/horizon/creative_tab/resource_production.json")
                .contains("industrialforegoing:biofuel_generator"),
            "{id} is not in the Resource Production tab"
        );
        assert!(
            read("assets/industrialforegoing/lang/en_us.json")
                .contains("\"block.industrialforegoing.biofuel_generator\": \"Biofuel Generator\""),
            "the jar's Biofuel Generator name is missing"
        );
        assert!(has(&format!("assets/industrialforegoing/items/{id}.json")));
        assert!(has(&format!(
            "assets/industrialforegoing/models/item/{id}.json"
        )));
    }

    #[test]
    fn the_pitiful_generator_is_carried() {
        let id = "pitiful_generator";
        let declaration = read(&format!("data/industrialforegoing/horizon/block/{id}.json"));
        assert!(
            declaration.contains("minecraft:cobblestone") && declaration.contains("\"subfacing\""),
            "{id} is not the jar's COBBLESTONE template with four subfacing values"
        );
        for facing in ["north", "south", "east", "west"] {
            assert!(
                read(&format!("assets/industrialforegoing/blockstates/{id}.json"))
                    .contains(&format!("subfacing={facing}")),
                "{id}'s blockstate has no subfacing={facing}"
            );
        }
        let model = read(&format!(
            "assets/industrialforegoing/models/block/{id}.json"
        ));
        assert!(
            model.contains("pitiful_fuel_generator_front")
                && model.contains("side_pity")
                && model.contains("top_pity")
                && model.contains("bottom_pity"),
            "{id}'s model does not name the jar's four textures"
        );
        for texture in [
            "pitiful_fuel_generator_front",
            "base/side_pity",
            "base/top_pity",
            "base/bottom_pity",
        ] {
            assert!(
                has(&format!(
                    "assets/industrialforegoing/textures/block/{texture}.png"
                )),
                "{id}'s {texture} texture is missing"
            );
        }
        let loot = read(&format!(
            "data/industrialforegoing/loot_table/blocks/{id}.json"
        ));
        assert!(loot.contains("industrialforegoing:pitiful_generator"));
        let recipe = read("data/industrialforegoing/recipe/pitiful_generator.json");
        for ingredient in [
            "minecraft:cobblestone",
            "#c:ingots/gold",
            "minecraft:iron_bars",
            "#industrialforegoing:machine_frame/pity",
            "minecraft:furnace",
        ] {
            assert!(
                recipe.contains(ingredient),
                "{id}'s recipe lacks {ingredient}"
            );
        }
        assert!(
            !recipe.contains("neoforge:conditions"),
            "26.3 refuses the recipe's neoforge:item_exists condition"
        );
        assert!(
            read("data/minecraft/tags/block/mineable/pickaxe.json")
                .contains("industrialforegoing:pitiful_generator"),
            "{id} has requires_tool but no pickaxe entry"
        );
        assert!(
            read("data/industrialforegoing/horizon/creative_tab/resource_production.json")
                .contains("industrialforegoing:pitiful_generator"),
            "{id} is not in the Resource Production tab"
        );
        assert!(
            read("assets/industrialforegoing/lang/en_us.json")
                .contains("\"block.industrialforegoing.pitiful_generator\": \"Pitiful Generator\""),
            "the jar's Pitiful Generator name is missing"
        );
        assert!(has(&format!("assets/industrialforegoing/items/{id}.json")));
        assert!(has(&format!(
            "assets/industrialforegoing/models/item/{id}.json"
        )));
    }

    #[test]
    fn the_resourceful_furnace_is_carried() {
        let id = "resourceful_furnace";
        let declaration = read(&format!("data/industrialforegoing/horizon/block/{id}.json"));
        assert!(
            declaration.contains("minecraft:iron_block") && declaration.contains("\"subfacing\""),
            "{id} is not the jar's IRON_BLOCK template with four subfacing values"
        );
        for facing in ["north", "south", "east", "west"] {
            assert!(
                read(&format!("assets/industrialforegoing/blockstates/{id}.json"))
                    .contains(&format!("subfacing={facing}")),
                "{id}'s blockstate has no subfacing={facing}"
            );
        }
        let model = read(&format!(
            "assets/industrialforegoing/models/block/{id}.json"
        ));
        assert!(
            model.contains("resourceful_furnace_front")
                && has("assets/industrialforegoing/textures/block/resourceful_furnace_front.png"),
            "{id}'s model does not name a carried front texture"
        );
        let loot = read(&format!(
            "data/industrialforegoing/loot_table/blocks/{id}.json"
        ));
        assert!(loot.contains("industrialforegoing:resourceful_furnace"));
        let recipe = read("data/industrialforegoing/recipe/resourceful_furnace.json");
        for ingredient in [
            "#c:plastics",
            "minecraft:bucket",
            "minecraft:furnace",
            "#industrialforegoing:machine_frame/pity",
            "#c:gears/gold",
        ] {
            assert!(
                recipe.contains(ingredient),
                "{id}'s recipe lacks {ingredient}"
            );
        }
        assert!(
            !recipe.contains("neoforge:conditions"),
            "26.3 refuses the recipe's neoforge:item_exists condition"
        );
        assert!(
            read("data/minecraft/tags/block/mineable/pickaxe.json")
                .contains("industrialforegoing:resourceful_furnace"),
            "{id} has requires_tool but no pickaxe entry"
        );
        assert!(
            read("data/industrialforegoing/horizon/creative_tab/resource_production.json")
                .contains("industrialforegoing:resourceful_furnace"),
            "{id} is not in the Resource Production tab"
        );
        let lang = read("assets/industrialforegoing/lang/en_us.json");
        let name = "\"block.industrialforegoing.resourceful_furnace\": \"Resourceful Furnace\"";
        let named = lang.contains(name);
        assert!(named, "the jar's Resourceful Furnace name is missing");
        assert!(has(&format!("assets/industrialforegoing/items/{id}.json")));
        assert!(has(&format!(
            "assets/industrialforegoing/models/item/{id}.json"
        )));
    }

    #[test]
    fn the_sludge_refiner_is_carried() {
        let id = "sludge_refiner";
        let declaration = read(&format!("data/industrialforegoing/horizon/block/{id}.json"));
        assert!(
            declaration.contains("minecraft:iron_block") && declaration.contains("\"subfacing\""),
            "{id} is not the jar's IRON_BLOCK template with four subfacing values"
        );
        for facing in ["north", "south", "east", "west"] {
            assert!(
                read(&format!("assets/industrialforegoing/blockstates/{id}.json"))
                    .contains(&format!("subfacing={facing}")),
                "{id}'s blockstate has no subfacing={facing}"
            );
        }
        let model = read(&format!(
            "assets/industrialforegoing/models/block/{id}.json"
        ));
        assert!(
            model.contains("sludge_refiner_side")
                && model.contains("sludge_refiner_top")
                && has("assets/industrialforegoing/textures/block/sludge_refiner_side.png")
                && has("assets/industrialforegoing/textures/block/sludge_refiner_top.png"),
            "{id}'s model does not name a carried texture"
        );
        let loot = read(&format!(
            "data/industrialforegoing/loot_table/blocks/{id}.json"
        ));
        assert!(loot.contains("industrialforegoing:sludge_refiner"));
        let recipe = read("data/industrialforegoing/recipe/sludge_refiner.json");
        for ingredient in [
            "#c:plastics",
            "minecraft:bucket",
            "minecraft:furnace",
            "#industrialforegoing:machine_frame/pity",
            "#c:gears/gold",
            "#c:gears/iron",
        ] {
            assert!(
                recipe.contains(ingredient),
                "{id}'s recipe lacks {ingredient}"
            );
        }
        assert!(
            !recipe.contains("neoforge:conditions"),
            "26.3 refuses the recipe's neoforge:item_exists condition"
        );
        assert!(
            read("data/minecraft/tags/block/mineable/pickaxe.json")
                .contains("industrialforegoing:sludge_refiner"),
            "{id} has requires_tool but no pickaxe entry"
        );
        assert!(
            read("data/industrialforegoing/horizon/creative_tab/resource_production.json")
                .contains("industrialforegoing:sludge_refiner"),
            "{id} is not in the Resource Production tab"
        );
        // The completion's pool: the jar's own tag, in its own order.
        let pool = read("data/industrialforegoing/tags/item/sludge.json");
        for member in [
            "minecraft:dirt",
            "minecraft:clay",
            "minecraft:gravel",
            "minecraft:sand",
            "minecraft:red_sand",
            "minecraft:soul_sand",
        ] {
            assert!(pool.contains(member), "the sludge tag lacks {member}");
        }
        let lang = read("assets/industrialforegoing/lang/en_us.json");
        let name = "\"block.industrialforegoing.sludge_refiner\": \"Sludge Refiner\"";
        assert!(
            lang.contains(name),
            "the jar's Sludge Refiner name is missing"
        );
        assert!(has(&format!("assets/industrialforegoing/items/{id}.json")));
        assert!(has(&format!(
            "assets/industrialforegoing/models/item/{id}.json"
        )));
    }
}
