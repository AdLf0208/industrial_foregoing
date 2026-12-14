# Industrial Foregoing — port notes (slice 24: the Washing Factory)

Ported from **Industrial Foregoing 1.21-3.6.39**
(`industrialforegoing-1.21-3.6.39.jar`, SHA-1
`a653f5c2b56f51c82d008b473f2b89aeff5747fd` = the pack record, SHA-256
`abeb644675398e7729eb5f3637e1dfbe080e0dbdfcced1b19bd4ab595ccdd4bb`) for
Minecraft Java 1.21.1 / NeoForge. **MIT → licence rank 0**; local-only until
publishing is approved (ARCHITECTURE.md §8).

**Format: the SDK package (2026-11-18).** This port was migrated from the retired
`.hnmod` container to the flat `.hmod` the mod-API merge (#16941) introduced. Since slice 2 it
builds at nightly **`0a875da91dbb0fdcb7ba8c42c11341aa229af51a`** with mixins
**`e59da9094f0c2fdda6c627fe9eff22dec6a906f0`** (0.2.0 and 0.2.1 built at `0b14f8a`; the repin is
additive for this port — no source change, the three breaking hooks are unused), and
`src/runtime.rs` is the retired `runtime.rs` byte for byte (`7b377432…41b4d`). See
[`## Migration to the SDK format`](#migration-to-the-sdk-format) for the recipe, the hook
mapping and the traps; everything below it that names `mixins/`, `horizon-mixin.toml`, an
injection or `support.rs` describes the **retired** port and is kept as history.

Status: **ported-partial** — slice 1 (the Water Condensator: its block, FE
buffer, water tank, the one condensation rule and its placement rotation) is verified in game,
slice 2 (0.2.2, 2026-11-21) adds the machine's **contents surviving a break** and makes its
**carried recipe actually craft**, slice 3 (0.2.3, 2026-11-21) adds the **`titanium:augments`
component and the speed/efficiency arithmetic** the parent's machines read, and slice 4 (0.2.4,
2026-11-21) ships the **`ModuleCore` item and block set** — the four machine frames, the three gears,
plastic and the 16 laser lenses, with the tags the pack's add-ons bind to and the condensator's recipe
naming them again. The current pin is nightly **`0a875da91dbb0fdcb7ba8c42c11341aa229af51a`** + mixins
**`e59da9094f0c2fdda6c627fe9eff22dec6a906f0`**. **0.2.0 — the version merged in the registry —
could not load at all**: it attached `Machine` as both the block's Part and the block entity
type's Part, which the engine refuses ("`industrialforegoing::Machine is attached to
industrialforegoing:water_condensator twice`"), and it had no in-game run to catch that. 0.2.1
removes the redundant `block_part` call (see [The doubled Part](#the-doubled-part-021-2026-11-20));
0.2.2 carries that repair **and never shipped before**; 0.2.3 is the same machine plus its
augment slots; 0.2.4 adds the Core set beside it. See [Slice 2](#slice-2--contents-survive-the-break--the-recipe-crafts-022-2026-11-21),
[Slice 3](#slice-3--the-augment-family-023-2026-11-21) and [Slice 4](#slice-4--the-modulecore-item-and-block-set-024-2026-11-21).
slice 7 (0.2.7, 2026-11-22) adds the **laser drill and its ore base** with their own
`industrialforegoing:laser_drill_ore` recipe type and ten of the jar's ore recipes — the parent
surface `industrialforegoingsouls` is blocked on — so the family list is the rest of the mod. slice 6
(0.2.6, 2026-11-22) adds the **latex chain** — the Fluid Extractor and the Latex
Processing Unit with the extractor's own recipe type and its nine log recipes, `dryrubber` and the
`smelting dryrubber -> plastic` recipe — so `plastic` finally has a source and the fluids slice 5
declared are produced by a machine. slice 8 (0.2.8, 2026-11-22) adds the **fluid laser base** and its
own `industrialforegoing:laser_drill_fluid` recipe type — the tank machine the same drill charges —
so `industrialforegoing:ether_gas` has a source and only `:pink_slime` remains sourceless. slice 9
(0.2.9, 2026-11-23) adds the **mob slaughter factory** and the **pink slime set**: `:pink_slime` now
has its source, the pink slime item/ingot/block ship with their recipes and tags, and the dissolution
chamber finally runs an `outputFluid` recipe in game (the jar's only one, `pink_slime_ball`). slice 10
(0.2.10, 2026-11-23) is the **Nether leg** for the fluid type's **lava** recipe — evidence-only, with
no packed file changed but the version string — and closes deviation 37 for the dimension and depth
arms. slice 12 (0.2.11, 2026-11-23) adds the **Mob Duplicator and the Mob Imprisonment Tool**: the
first consumer of `industrialforegoing:essence`, a 62-tick bar, a 50,000 FE buffer, an 8,000 mB
fill-only tank, a one-slot tool input and `Host::summon`; the tool captures/releases a mob and is the
parent item a future add-on can bind to. slice 14 (0.2.13, 2026-11-23) is the **review round two repair** — four accepted blockers (container `Items` in the carried payload, the crusher's reward merge and its world-return, the server work of the two mob machines and the laser's gate order, and the upstream copyright line) with no new content. slice 13 (0.2.12, 2026-11-23) is the **Animal Rancher**, the
first of the animal machines: a 100-tick bar, a 10,000 FE buffer at 400 FE an operation, an 8,000 mB
milk tank, a 15-slot output container and a **single-block** working area — a sheep's wool, a cow's or
goat's milk and a squid's dye. slice 15 (0.2.14, 2026-11-24) is the **sewage chain**: the Sewer
(50 mB of `industrialforegoing:sewage` per animal in the block above, 10 FE × (animals + 1), an
8,000 mB drain-only tank) and the Sewage Composter (1,000 mB → one `industrialforegoing:fertilizer`
in 12 output slots over 100 ticks at 40 FE a tick), which also finally declares the sewage fluid so
the capability can read it. slice 16 (0.2.15, 2026-11-24) is the **Plant Fertilizer**: an 18-slot
input for the fertilizer slice 15 now makes, a 10,000 FE buffer and a 50-tick bar that bonemeals the
single block behind it for 1,000 FE and one item, resting 12 ticks while the crop can still grow and
25 when it is finished. slice 18 (0.2.17, 2026-11-24) is the **Plant Sower**: a 9-slot input, a
10,000 FE buffer and a 40-tick bar that plants a seed in the cell two blocks above on the farmland
one above for 1,000 FE (an 8-tick cooldown), spends the artefact's 20 FE on a powered miss and
nothing on an uncharged buffer; the brief's "behind"/"FE untouched" wording was superseded by the
artefact's `TOP_UP` area and `WorkAction(0.4, 20)`. slice 19 (0.2.18, 2026-11-24) is the
**Fluid Placer**: a six-way machine with a fill-only 16,000 mB tank and a 10,000 FE buffer that
writes one bucket into the cell opposite its facing for 1,000 FE and 1,000 mB on a 100-tick bar;
the artefact's two stale config comments (400 FE, 8,000 mB) are rejected in favour of its fields.
slice 20 (0.2.19, 2026-11-24) is the **Block Placer**, the fluid placer's sibling: a six-way machine
with an **18-slot input container** (the tile's `3 * 6` field, not the Next-slice prose's 9), a
10,000 FE buffer and a 100-tick bar that places the first block item into the cell opposite its
facing for the artefact's 1,000 FE (its "400FE" comment is stale), consuming one; an empty input,
an occupied cell or an uncharged buffer spends nothing. slice 21 (0.2.20, 2026-11-25) is the
**Block Breaker**, the placer's sibling: a six-way machine with an **18-slot output container** (the
tile's `3 * 6` field), a 10,000 FE buffer and a 100-tick bar that breaks the block in the cell
opposite its facing into that container for the artefact's 1,000 FE (its "400FE" comment is stale
too), while an empty cell or an uncharged buffer spends nothing. slice 22 (0.2.21, 2026-11-25) is
the **Fluid Collector**, the pair's fluid counterpart: a six-way machine with a drain-only 16,000 mB
tank and a 10,000 FE buffer that clears the source fluid in the cell opposite its facing and forces
one bucket of it into the tank for exactly 1,000 FE on a 100-tick bar, while a source-less cell, a
full tank or an uncharged buffer spends nothing. slice 23 (0.2.22, 2026-11-25) is the
**Fluid Sieving Machine**: a four-way machine with a fill-only 8,000 mB tank of
`industrialforegoing:fermented_ore_meat`, four sand slots, a one-slot output and a 10,000 FE buffer
whose bar **rises** to 100 at 40 FE a tick, draining 100 mB and inserting the artefact's declared
dust per completed operation; an empty tank, no sand, a full output or an uncharged buffer leaves
everything untouched. slice 24 (0.2.23, 2026-11-25) is the **Washing Factory**: a four-way machine
with a fill-only 8,000 mB tank of `industrialforegoing:meat`, a drain-only 8,000 mB tank of
`industrialforegoing:raw_ore_meat`, a one-slot raw-material input and a 10,000 FE buffer whose bar
rises to 100 at 60 FE a tick, draining 100 mB of meat, consuming one raw material and inserting
100 mB of raw ore meat per operation; an empty slot leaves everything untouched. The gap list at
the end is the rest of the mod.

**Why this mod now:** it is the rank-0 `content`/`machines` core mod
`precheck-mod.py industrialforegoing` offers (`DISPATCHABLE`, jar licence MIT,
rank 0, no unported content dependency, no worldgen); its declared library
`titanium` is a `library` row mapped to Horizon APIs/gaps, which does not block
the port (ARCHITECTURE.md §8, "Libraries are mapped, not ported").
`ports/_shared/queue/brief-industrialforegoing.md` is the brief.

## Class + tier and the approach

- **Class:** `content`; **tier:** `machines` (`ports/ledger.csv`,
  `ports/_shared/source-map/atm10-sources.csv`).
- **Approach** (`horizon/docs/modpacks.md`): a **machines** shape — a block
  entity with a server tick, a declared FE capability, a declared fluid tank and
  a menu/screen where the machine has one — plus the carried block assets/lang/
  data. Here the machine has no item slots and its GUI is Titanium's bars, so
  the numbers are exposed through commands instead of a screen (gap 1).
- **Carry-over vs agent port:** the blockstate, both block models (the
  condensator's and its `base_block` parent), the item model, five textures, the
  lang strings, the loot table, the recipe and the advancement are carried from
  the jar (`tools/assemble_content.py`, decisions in [`CONTENT.md`](CONTENT.md));
  the block entity, the FE buffer, the tank, the rule, the tick, the placement
  rotation and the commands are the agent port.

## What the slice does

- **The block.** `industrialforegoing:water_condensator` on the
  **`minecraft:iron_block`** template (upstream's
  `Properties.ofFullCopy(Blocks.IRON_BLOCK)`: hardness 5.0, blast resistance
  6.0, correct tool for drops, iron sounds), with the **`subfacing`** state
  property Titanium's `RotationType.FOUR_WAY` uses — the jar's own four-variant
  blockstate selects on it unchanged.
- **Placement rotation.** `state_for_placement` (API 76) sets `subfacing` from
  the placer's yaw, the face turning toward the placer (the e2e asserts `west`
  for a placer standing west of the block).
- **The buffer.** 10,000 FE (`WaterCondensatorConfig.maxStoredPower`), declared
  through `block_entity_energy` (API 142, `Capabilities.Energy.BLOCK`): any side
  may fill or drain it, up to the capacity a call, as Titanium's
  `EnergyStorageComponent(10000, 10, 20)` (the `10`/`20` are GUI pixels; its
  maxIO is the capacity). The amount is the int `energy` in the block entity's
  compound.
- **The tank.** 16,000 mB (`maxWaterTankSize`), water only, **drain-only**
  (`Action.DRAIN`): every face reaches it, no face may fill it, the machine
  fills it itself. Declared with `block_entity_fluids` (API 54); the contents
  live in the block entity's `fluids` list in the pin's shape, so
  `native_fluid_extract` drains it like any other tank.
- **The rule** (pure, `runtime.rs`): the bar starts full at 100, counts down one
  a tick, and at zero one attempt runs:
  - fewer than **2** water source blocks on the six sides: nothing, cooldown
    100 ticks, no FE;
  - 2 or more and at least **1,000 FE**: `sources × 100` mB, 1,000 FE spent,
    cooldown 10 ticks;
  - 2 or more and under 1,000 FE: `sources × 50` mB, nothing spent, cooldown 50
    ticks.
  The cooldown is `floor(100 × workAmount)`, exactly what Titanium's
  `ProgressBarComponent` sets from `WorkAction(0.1 | 0.5 | 1, energy)`.
- **Tank capacity.** A full (or nearly full) tank clamps the water but the
  operation still spends its 1,000 FE, as upstream's `fillForced` clamps and
  the tick still extracts.
- **A water source** is the still, non-falling water block state (vanilla's
  `FluidState.isSource` for water): the block registry's default
  `minecraft:water` state. Flowing water and a waterlogged block's water do not
  count.
- **Harness controls.** `/industrialforegoing info <pos>`,
  `/industrialforegoing energy|water|progress <pos> <amount>`,
  `/industrialforegoing drain <pos> <amount>` — upstream has no commands of its
  own (its GUI is the only control); precedent `/powah info|set`,
  `/charginggadgets energy`.
- **The augment slots (slice 3).** Two slots in the block entity's compound (`augments`), each the
  `titanium:augments` component an item carried. Right-clicking the machine with an addon seats one
  (after the level ticks, never mid-tick) and takes it from the hand; a second of the same type is
  refused. `Speed` sets how far the bar falls a tick and `Efficiency` scales its length
  (`floor(100 * efficiency)`), which is what the next cooldown is taken from — Titanium's
  `IndustrialWorkingTile`, not a new mechanic. `/industrialforegoing info` prints both and the bar's
  current maximum.

## Hooks — the retired `.hnmod` plan (history; the mapping is in §Migration)

The eight stamped hook points and the raw `content_root` target below are what the `.hnmod`
port injected. None of them exists in a package: the current shape is one `impl Hooks` and one
Part, and the table in §Migration names where each one went.

| Hook (API) | Helper | What it did |
|---|---|---|
| `block_entity` (15) | `block_entity.rs` | the machine's block entity |
| `block_entity_ticks` (15) | `block_entity_ticks.rs` | ticks on the server |
| `block_entity_energy` (142) | `block_entity_energy.rs` | the 10,000 FE buffer |
| `block_entity_fluids` (54) | `block_entity_fluids.rs` | the 16,000 mB drain-only tank |
| `block_entity_tick` (17) | `block_entity_tick.rs` | the bar, the attempt, the sources |
| `state_for_placement` (76) | `state_for_placement.rs` | `subfacing` toward the placer |
| `register_commands` (8) | `register_commands.rs` | the five harness commands |
| `perform_command` (8) | `perform_command.rs` | their bodies |
| `content_root` (raw target) | `embedded_content.rs` | writes the bundle's own content out and loads it |

9 injections (8 named hook points + one raw `content_root` target), 2 modules,
**0 unstamped**.

## Pin facts that shaped this slice (the retired `1d63e0a5` pin; the SDK's are in §Migration)

1. **Block-to-block FE exists but is not needed**: the buffer is read and written
   as the BE's own `energy` int, and the API-142 handler moves FE in and out; no
   neighbour walk (`native_move_energy`) is involved, so this slice does not
   exercise ARCHITECTURE §3's network gap. In the SDK the same two facts hold: the
   amount is the compound's `energy` int, and `Registrar::block_energy` is the
   whole capability.
2. **Fluid tanks are real at this pin** (API 54): the `fluids` list in the BE
   compound is the tank, and `native_fluid_extract` drains it — the e2e proves
   it with a 400 mB drain, so the tank is a capability, not a private counter.
3. **A BE that writes its own NBT inside `block_entity_tick`** kept the write at
   the retired pin — the write was on the injected `&mut ModBlockEntity` and the
   chunk was marked modified, the same pattern `auroral` and `charginggadgets`
   verified. The SDK replaces the mechanism with a checked write-back (see
   §Migration, "The two risk areas"): `Changed`, the default, keeps the edits and
   dirties the chunk.
4. **`workAmount` is the cooldown, not the progress**: Titanium's decreasing bar
   sets `progress = floor(max × workAmount)` after the attempt, which is why a
   powered operation repeats after 10 ticks and an idle one after 100.

## Content — retired `content/` manifest, carried folder now at the root

`assets/` and `data/` are generated from the jar by
[`tools/assemble_content.py`](tools/assemble_content.py); [`CONTENT.md`](CONTENT.md)
lists every carried and every written file and why. 18 files: the blockstate
(4 `subfacing` variants), the condensator and `base_block` models, the item
model, 26.3's item definition, five textures, the three lang strings, the loot
table and recipe (upgraded to 26.3), the advancement, the block/tab
declarations and the pickaxe tag. Since the migration they are part of the one
flat `industrialforegoing.hmod` (no content-only manifest, no second archive).

## Embedded content (AE2 pattern) — retired with the container

The registry used to take **one file per project**, so the `.hnmod` carried its own `.hmod` and
wrote it out at start. A flat `.hmod` holds `src/`, `assets/` and `data/` at once, so this whole
mechanism is gone: no `data/industrialforegoing-content.hmod`, no `content_root` injection, no
`.horizon-cache` copy. The old bundle and its embedded archive are kept for the record in
`../_shared/evidence/industrialforegoing/retired-hnmod-0.1.0/`.

## Migration to the SDK format

*Written 2026-11-18. Horizon's mod-API merge (#16941, launcher ≥ 0.2.70, PR #17992) retired
`.hnmod`; the registry closed every `.hnmod` submission that day with one reason, and the
container no longer loads. The port is now the flat SDK package: nightly
**`0b14f8acfd97fa2c750e42795249dcc981178ca4`**, mixins
**`e59da9094f0c2fdda6c627fe9eff22dec6a906f0`**, launcher 0.2.78, `cargo-horizon-mod` from
`horizon-rust/horizon@main`. Followed `ports/imfast/notes.md §Migration to the SDK format`,
the first migration; where this port differs (it has content, a Part, capabilities and
commands), the difference is in the traps.*

### Files created

| Path | What it is |
|---|---|
| `horizon-mod.toml` | the only manifest and the only identity; `[native]` carries the two 40-hex pins |
| `Cargo.toml` | one crate; its only dependency is `horizon-mod-api` from `.horizon/sdk/` |
| `src/lib.rs` | the one `#[mod_api::horizon_mod] impl Hooks`, the `Machine` Part, the block entity type, the energy/fluid declarations and the commands |
| `src/runtime.rs` | `cp` of the retired `mixins/industrialforegoing/runtime.rs`; `cmp` clean, `7b377432…41b4d` in the port **and** in the package. Its doc comments still name the retired `native_block_entity_energy` hook — byte-identity was the requirement, so they stay and the mapping below is the current truth |
| `.gitignore` | `/target`, `/.horizon`, `/Cargo.lock` (a packed lock changes the artifact — trap 8) |
| `LICENSE`, `LICENSE-NOTICE.md` | the licence files travel inside the package (they were the review repair on PR #600) |
| `assets/industrialforegoing/`, `data/industrialforegoing/`, `data/minecraft/tags/` | the carried content, moved from `content/` to the package root |

### Files deleted, and where the evidence went

All of it is in [`../_shared/evidence/industrialforegoing/retired-hnmod-0.1.0/`](../_shared/evidence/industrialforegoing/retired-hnmod-0.1.0/).

| Deleted | Why |
|---|---|
| `mixins/industrialforegoing/` (`horizon-mixin.toml`, `runtime.rs`, `support.rs`, the nine per-hook helpers) | the plan/injection schema is retired; `runtime.rs` moved to `src/`, `support.rs` became `src/lib.rs` |
| `industrialforegoing.hnmod` | unloadable on launcher ≥ 0.2.70 |
| `compatibility.json` | `[native]` in the manifest is the pin now |
| `rust-toolchain.toml` | the pinned Horizon commit decides the toolchain |
| `content/` (its `horizon-mod.toml`, the old `industrialforegoing.hmod`, `content/target/`) | `assets/`+`data/` moved to the root; one manifest, one archive |
| `tools/horizon.py`, `tools/package.py`, `tools/package.sh`, `tools/build_hmod.sh`, `tools/hmod-load.sh`, `tools/ladder-remote.sh`, `tools/test_stage.py`, `tools/test_template.py`, `tools/audit/` | staging, `.hnmod` packaging and the plan audits belong to the retired tool |
| `Cargo.lock` (untracked) | no registry dependency of the mod's own |

**Kept:** `tools/assemble_content.py` (the jar → `assets`/`data` carry), `tools/e2e.sh` (the
scenario; see *The e2e* below), `notes.md`, `FINDINGS.md`, `CONTENT.md`, `README.md`.

### Manifest mapping

| Old | New |
|---|---|
| `horizon-mixin.toml` `[mod] id` | `horizon-mod.toml` `id` (also the resource namespace) |
| `[mod] version = "0.1.0"` | `version = "0.2.0"` — a resubmission is always a new version |
| `[mod] priority = 100` | gone; a hook's order is `#[listener(priority = …)]`, and this port has no ordering need |
| `[compatibility] horizon_revision = 1d63e0a5…` | `[native] horizon = 0b14f8ac…` |
| mixins `5a64af93…` (schema 6) | `[native] mixins = e59da909…` (the mixins pin moved with the merge) |
| the content mod's own `horizon-mod.toml` (`api 0.2`, `side both`, `registries`) | merged into the one manifest, `[native]` added; `api = "0.2"`, `side = "both"` and `capabilities = ["registries"]` unchanged |
| `game.rs` SHA-256 in `compatibility.json` | no field for it; the pin is the commit, and `cargo horizon-mod check` verifies the package against that build's `surface.json` |
| `horizon-native.json` | gone (the manifest is the only one) |

### Hook → host/event, exactly

| Retired call | Replaced by | Where the number comes from |
|---|---|---|
| `block_entity` hook, returning `Some((BLOCK, Compound::new()))` | **no hook**: `Registrar::block_entity_type("water_condensator").blocks(&["water_condensator"]).build()` — a declared type starts with an empty compound | — |
| `block_entity_ticks` hook, `ticks = true` | `BlockEntityPart::block_entity_ticks(&self, host: &dyn Host, event: &mut BlockEntityTicksEvent)` → `event.ticks = true` | — |
| `block_entity_energy` hook, `Some(ModEnergyBuffer { … })` | `Registrar::block_energy(&BlockKey, ModEnergyBuffer)` at registration | `runtime::CAPACITY_FE` |
| `block_entity_fluids` hook, `Some(ModFluidTanks { … })` | `Registrar::block_fluids(&BlockKey, ModFluidTanks)` at registration | `runtime::TANK_CAPACITY_MB` |
| `block_entity_tick` hook: `game: &mut Game`, `pos`, `&mut ModBlockEntity` | `BlockEntityPart::block_entity_tick(&self, host: &mut dyn ServerHost, event: &mut BlockEntityTickEvent)`; `event.pos`, `event.entity` is a `ModBlockEntityView` whose `.nbt` reads and writes through `DerefMut` | `runtime::Condensator::tick` |
| `game.world.block(p)` / `game.pack.assets.registry.default_state("minecraft:water")` | `host.level(host.dimension()) -> LevelRef`; `host.block_state_id("minecraft:water")`; `level.block_state(host, p)` | `runtime` is untouched; this is the source count |
| `game.world.modified.insert((cx, cz))` (`setChanged`) | the view's checked write-back: the default `Changed` reply keeps the edits and dirties the chunk, so there is no `setChanged` call | — |
| `state_for_placement` hook, `answer: &mut Option<Option<BlockStateId>>` | `BlockPart::state_for_placement(&self, level: &dyn LevelHost, event: &mut StateForPlacementEvent) -> Option<Option<BlockState>>`, `level.state_with_property(event.state, "subfacing", value)` | `facing_for_yaw(event.context.yaw)` (moved from `support.rs`, now tested) |
| `register_commands` hook, `&mut Vec<NativeCommand>` | `Hooks::register_commands(&self, host, event: &mut RegisterCommandsEvent)`; `Command::new(usage)` / `Command::op(usage, 2)` | — |
| `perform_command` hook, `game`, `player`, `command: &str`, `ran: &mut bool` | `Hooks::run_mod_command(&self, host, event: &mut RunModCommandEvent) -> Flow`; `event.command` is a typed `CommandInvocation` (`literals`, `argument("pos") -> BlockPos`, `argument("amount") -> Integer`), so nothing splits a line | — |
| `game.native_feedback(Text::literal(…))` | `host.commands().feedback(Text::literal(…))` | — |
| `game.native_with_mod_block_entity(pos, f)` | `level.block_entity(host, pos) -> BlockEntityRef`, then `entity.data(host)` to read and `entity.merge_data(host, patch)` to write (the `/data merge block` path) | — |
| `game.native_fluid_extract(dim, pos, face, n)` | `host.transaction(..)` + `level.capability(host, &FLUIDS, pos, Some(Direction::Up))` + `ResourceHandler::extract(host, tx, 0, &resource, n)` | — |
| `game.native_block_property(pos, "subfacing")` | `level.block_property(host, pos, "subfacing")` | — |
| `game.world.game_time` | `level.game_time(host)` | — |
| the `content_root` injection (AE2 pattern) | **deleted**; the flat package loads its own `assets/`+`data/` | — |

**The two risk areas, and what happened to them.**

- **Machine ticks.** The tick body is the same `Condensator::from_saved → tick → write back`
  sequence; what changed is where it reads and writes. The campaign's API-gap table (§3,
  "Block-entity writes inside a tick are reverted") warned that a block entity writing its own NBT
  inside `block_entity_tick` loses the write, while this port's own 0.1.0 run recorded the bar
  moving every tick — the record disagreed with itself. The SDK settles it: the Part reply is a
  **checked write-back** — `Changed` (the default, set before every Part runs) keeps the payload and
  dirties the chunk, `Unchanged` discards that Part's own edits — so the port writes and does not
  compensate. The read of the six neighbours and the write to the compound are the same calls the
  0.1.0 e2e measured, in the same order.
- **Recipe matching.** The recipe is data, not code: `data/industrialforegoing/recipe/water_condensator.json`
  travelled unchanged. The migration did not touch `assets/` or `data/` at all — the packed
  folders are **byte-identical to the retired package's**
  (`diff -r` over both trees: no difference; `assets` tree hash `7f5b75a5…f9da`, `data` tree
  hash `24491602…2411`), and `cargo horizon-mod build` validates the content as it packs it
  (it refuses a file outside the mod's namespaces and vanilla/convention `c` tags, which is how
  the first scaffold attempt failed in `/tmp`). So the carried recipe, loot table and blockstate
  behave exactly as the in-game run recorded below measured them.

### Build and check (the ladder for an SDK package)

`build-slot.sh` still speaks the retired tool and does not cd into `--port`, so every step is a
lease around a shell that cds:

```sh
cd ports/industrialforegoing
CARGO_INCREMENTAL=0 cargo test                                  # 22 passed (18 runtime + 4 glue)
cargo fmt --check                                               # NOT --all: that checks the SDK (trap 11)
cargo clippy --all-targets -- -D warnings
rm -f Cargo.lock && cargo horizon-mod build                     # -> target/horizon-mod/industrialforegoing.hmod
cp target/horizon-mod/industrialforegoing.hmod ./industrialforegoing.hmod
cargo horizon-mod check industrialforegoing.hmod                # exit 0
cargo horizon-mod check industrialforegoing.hmod --uses
cargo horizon-mod fits industrialforegoing.hmod --build nightly # "0b14f8a made for", exit 0
sha256sum industrialforegoing.hmod
```

Measured (evidence in `ports/_shared/evidence/industrialforegoing/`): **22 passed**, 0 failed;
clippy 0 warnings; `fmt --check` clean; package **28,979 B**, sha256
`c10182f32584e6522b274855f6c8331793421237112d87acf804a4fb17752ed7` (a second build of the
same sources produced the same bytes), **25 entries** — the 0.2.0 figures; 0.2.1 is
**30,694 B**, sha256 `4cc91337a2d92c023aad9d2bcfd9a83ef1c37c284bf1b33b8bbaeafebeaa1b55`, same 25
entries (see [The doubled Part](#the-doubled-part-021-2026-11-20))
(`horizon-mod.toml`, `Cargo.toml`, `LICENSE`, `LICENSE-NOTICE.md`, `README.md`, `src/lib.rs`,
`src/runtime.rs`, `uses.json`, the 17 carried content files); `check`
`industrialforegoing 0.2.0 (native-mod, format native-1/0b14f8a/e59da90, for 26.3)`, exit 0;
`fits` exit 0. `uses.json` is 272 entries; the ones that matter are
`hook:block_entity_tick`/`.pos`/`.entity`, `hook:state_for_placement`/`.state`/`.context`,
`hook:register_commands`/`.commands`, `hook:run_mod_command`/`.command`,
`method:BlockEntityPart::block_entity_tick`, `method:BlockPart::state_for_placement`,
`method:DefaultCapabilitiesRegistrar::block_energy`/`block_fluids`,
`method:HostTransaction::transaction`, `method:ResourceHandler::extract`,
`method:prelude::ServicesServerHost::commands`, `capability:horizon:fluids`,
`capability:registries`, `macro:horizon_mod`, `macro:horizon_part`.

### Traps, all hit in this migration

1. **`build-slot.sh` does not cd into `--port`, and forwarded this port to a path that does not
   exist on the far box** (`cd: /home/deepseek/atm10/industrialforegoing: No such file or
   directory`). Pass `-- bash -c 'cd ports/industrialforegoing && …'` and set `BUILD_LOCAL=1`.
2. **`JavaString` is not exported at `mod_api`'s root**, and it implements `From<&str>` only
   (`From<String>` is not implemented): write `"energy".into()` and `Tag::String("minecraft:water".into())`,
   never `.to_owned().into()`.
3. **`ModFluidTanks` is `#[non_exhaustive]`**, so the retired struct literal does not compile:
   `ModFluidTanks::default()`, then assign `tanks`/`faces`/`outputs`. `ModEnergyBuffer` is not
   non-exhaustive and its literal still works.
4. **`block_entity_ticks` is a `BlockEntityPart` method, not a `BlockPart` one**, and a Part needs
   `#[mod_api::horizon_part]` on each impl (it generates the hidden `block_subscribed` /
   `block_entity_subscribed`). One struct may carry both impls, and it is attached **once**, to the
   block entity type: `r.block_entity_part(&kind, Machine)`. `expand_block_entity_parts` then puts
   its `BlockPart` half on every block of the type, which is what reaches `state_for_placement` and
   `block_entity_ticks`. Attaching it with `r.block_part(block, Machine)` **as well** — which this
   note originally recommended — attaches the type twice and the engine refuses the whole package
   at load. That is exactly what 0.2.0 shipped; see [The doubled Part](#the-doubled-part-021-2026-11-20).
5. **The host has no level/block-entity reads.** They are generated on the handles:
   `level.block_state(host, pos)`, `level.block`, `level.block_property`, `level.game_time`,
   `entity.data(host)`, `entity.merge_data(host, patch)`, `FluidKey::id(host)`. The `host.level_*`
   / `host.fluid_key_id` / `host.block_entity_merge_data` names in the backend traits do not exist
   on `dyn ServerHost`.
6. **The e2e could not be re-run at migration time** (no `horizon-launcher` here then). **Superseded
   2026-11-20:** the launcher pipeline exists, `ports/tools/launcher-game.sh` builds a game at
   `0b14f8a` with this package, and the leg is green — see
   [The doubled Part](#the-doubled-part-021-2026-11-20).
7. **`host.transaction` takes a `Result` closure** and needs `HostTransaction` in scope; a bare
   `String` return does not compile.
8. **`Cargo.lock` is packed and changes the hash.** Any `cargo test`/`clippy` writes one;
   `rm -f Cargo.lock` immediately before `cargo horizon-mod build`, and keep it gitignored.
9. **`FluidIdentity` is `#[non_exhaustive]`**: the `drain` readout needs a wildcard arm.
10. **Two mutable borrows of the host in one expression** (`say(host, &readout(host, pos))`)
    do not compile: bind the line first.
11. **`cargo fmt --all --check` reports the fetched SDK's files** (it is a path dependency); use
    `cargo fmt --check`.
12. **The packer validates content while it packs.** A scaffold with `assets/demo/` failed with
    `assets/demo/x.json: a mod adds files in its own namespaces …` — which is also the cheapest
    content check this campaign has, and it passed for this port's 17 files.

### The e2e, and what stands as evidence

**Re-run and green (2026-11-20).** `tools/e2e.sh` no longer carries the retired container's legs:
one flat `.hmod` has no `--dev-mod content` and no `.horizon-cache`, so the `EMBEDDED`/`CONTROL`
pair retired with `.hnmod`, and the script now launches the launcher-built game with no dev mod and
reads `CTL`/`GAME`/`RES`/`SOCK` from `launcher-game.sh env`. The control leg is the same script on
`GAME=$CONTROL_GAME` — the same Nightly, unmodified — and it fails at the first assertion (the
machine item does not register). The 0.1.0 transcript below stays as the record of the same rules
at the retired pin.

## The doubled Part (0.2.1) (2026-11-20)

**0.2.0 could not load, and it is the version the registry merged.** `Hooks::register` attached
`Machine` twice — `r.block_part(block, Machine)` and `r.block_entity_part(&kind, Machine)` — and
the engine refuses a Part type attached to one block twice:

```
Horizon: Mod parts refused:
industrialforegoing::Machine is attached to industrialforegoing:water_condensator twice, by industrialforegoing and industrialforegoing
```

`expand_block_entity_parts` (`horizon-mod-api/src/parts/block_entities.rs`) already inserts the
`BlockPart` half of every block-entity part on every block of its declared type, so the
`block_part` call was the second attachment. 0.2.0 had **no in-game leg at all**
(`ports/_shared/evidence/industrialforegoing-e2e/` was empty), which is why nothing caught it —
`check`, `fits`, clippy and the unit tests cannot see a refused part.

The fix deletes that one call; nothing else changed. `src/runtime.rs` and the content are
untouched, and the block half — `block_entity_ticks` and the placement rotation — still arrives
through `block_entity_part`, which the in-game run proves.

| step | command | result |
|---|---|---|
| failing test first | `cargo test --offline` | **22 passed, 1 failed** — `tests::the_engine_accepts_every_part_of_this_package` printed the engine's own verdict: `Err(["industrialforegoing::Machine is attached to industrialforegoing:water_condensator twice, by industrialforegoing and industrialforegoing"])` (`evidence/industrialforegoing/registration-red.log`) |
| tests | `cargo test --offline` | **23 passed**, 0 failed (18 runtime + 4 glue + the registration test) (`sdk-test.log`) |
| lints | `cargo clippy --all-targets --offline -- -D warnings` | exit 0, **0 warnings** (`sdk-clippy.log`) |
| format | `cargo fmt --check` | exit 0 |
| build 1 + 2 | `rm -f Cargo.lock && cargo horizon-mod build`, two runs `cmp` | **byte-identical**, no `Cargo.lock` |
| package | `unzip -l industrialforegoing.hmod` | **30,694 B**, SHA-256 `4cc91337a2d92c023aad9d2bcfd9a83ef1c37c284bf1b33b8bbaeafebeaa1b55`, **25 entries** |
| package check | `cargo horizon-mod check industrialforegoing.hmod` | `industrialforegoing 0.2.1 (native-mod, format native-1/0b14f8a/e59da90, for 26.3)`, exit 0 (`sdk-check.log`) |
| fits | `cargo horizon-mod fits industrialforegoing.hmod --build 0b14f8a` | exit 0, *"0b14f8a made for"* (`sdk-fits.log`) |
| gate | `python3 ports/tools/verify-sdk-package.py industrialforegoing` | **1/1** |
| before (0.2.0) | the same sources with the one `block_part` call restored, launcher-built and launched | **game refuses the package**: `industrialforegoing::Machine is attached to industrialforegoing:water_condensator twice, by industrialforegoing and industrialforegoing`, `LAUNCH-EXIT:3` (`evidence/industrialforegoing-e2e/e2e-launcher-before.log`) |
| in-game (modded) | `launcher-game.sh build industrialforegoing`, then the leg in a slot | **`PASS` + `EXIT:0`** (`evidence/industrialforegoing-e2e/e2e-launcher.log`) |
| control | same script, `GAME=$CONTROL_GAME` (same Nightly, no package) | `Unknown item 'industrialforegoing:water_condensator'` → **`EXIT:1`** (`…-control.log`) |
| selftest | `SELFTEST=1` (flips B's 200 mB to 201) | `FAIL: the water is 200, expected 201` → **`EXIT:1`** (`…-selftest.log`) |
| log gate | `check-e2e-logs.py industrialforegoing-e2e --strict` | `logs=4 ok=4` |

The registration test is the SDK's own path, not a copy of its rule: it builds a `RuleSchema`, puts
this crate's `Mod` in a `ModEntry` and calls `mod_api::__private::install_parts`, which is what the
game calls at startup. It is the one test that installs parts (that state is process-wide).

The in-game run's phase A is what proves the behaviour the deleted call was believed to provide:
`Water Condensator at [202, 101, 0]: … facing west` — `BlockPart::state_for_placement`, dispatched
through `table.block_value`, reached through the block half `block_entity_part` installs. The rest
of the run re-proves the rule set (B–J) unchanged.

**Not published from here** (the brief owns no registry entry): the merged 0.2.0 is live-broken, so
the registry needs a 0.2.1 PR carrying this artifact, and the entry's `version`/`sha256` must move
with it.

### The changelog for the resubmission

> Supersedes #600, closed because Horizon retired `.hnmod` (#17992). Changes: flat SDK package
> with `api = "0.2"` and `[native]` pinned to `0b14f8a` / mixins `e59da90`; the eight injected
> hooks and the embedded-content `content_root` injection are now one typed
> `impl mod_api::Hooks` plus one `#[mod_api::horizon_part]` Part — the block entity type and the
> FE/fluid declarations are registration calls, the tick reads `BlockEntityTickEvent` and the
> `LevelRef` host reads, the placement rotation is `BlockPart::state_for_placement`, and the
> commands are `register_commands`/`run_mod_command` over typed arguments; the content
> (`assets/`, `data/`) travels in the same file, so the AE2 embedded-content trick is gone;
> `runtime.rs` and its 18 tests are unchanged, byte for byte, and the content is byte-identical
> to 0.1.0's.

## Slice 2 — contents survive the break + the recipe crafts (0.2.2, 2026-11-21)

**The load repair ships here.** 0.2.1 fixed the doubled Part but its PR was closed, so the
registry's live 0.2.0 still installs a mod the engine refuses. 0.2.2 carries the same one-line
repair (no `block_part` call; `block_entity_part` alone installs both halves) and was proven at
the campaign pin, not only at `0b14f8a`:

| step | command | result |
|---|---|---|
| before (0.2.0 registration, rebuilt at `0a875da`) | launcher `native-build` of a copy with `r.block_part(block, Machine);` restored, then `ctl launch` | **refused at load**: `Horizon: Mod parts refused:` / `industrialforegoing::Machine is attached to industrialforegoing:water_condensator twice, by industrialforegoing and industrialforegoing`, `LAUNCH-EXIT:3` (`evidence/industrialforegoing/load-before-0a875da.log`) |
| after (this package) | the same launch with 0.2.2 | `REFUSED-LINES:0`; `give … water_condensator` → `Gave 1 [Water Condensator]`; the block `setblock` reads back `industrialforegoing:water_condensator`; `Horizon: content from 1 mod(s)`; `EXIT:0` (`evidence/industrialforegoing/load-after-0a875da.log`) |
| control | the same Nightly with no package | `Unknown item 'industrialforegoing:water_condensator'` → `EXIT:1` (`e2e-launcher-control.log`) |

**The slice: gap 5 — "Breaking the machine loses its FE and water".** The gap was written when
the pin had no route for a mod block's drop; the 2026-11-21 ruling in `ARCHITECTURE.md` §3 closes
that (first proven by `rftoolsutility` 0.2.1): `Hooks::block_drops` writes the block entity's saved
compound onto the dropped stack as vanilla `minecraft:block_entity_data` tagged with the type id,
and placement merges it into the new block entity before the block is placed.

- `Hooks::block_drops` answers only for this block, reads the removal-held saved compound
  (`level.block_entity_data`), and leaves an **empty** machine's item plain (`has_contents`).
- The payload is the machine's own compound (`energy`, `fluids`, `progress`) plus
  `id = "industrialforegoing:water_condensator"`, which is what vanilla's `TypedEntityData`
  requires.
- `MachineItem` (`ItemPart::on_block_placed_by`) clamps what the item carried to the three
  capacities (`clamp_patch`), so a hand-written `/give … minecraft:block_entity_data` cannot put
  50,000 FE in a 10,000 FE buffer.
- The numbers stay in `runtime.rs`; the new helpers in `src/lib.rs` only build/read the compound.

**TDD, in order.** The three new glue tests were written first against `todo!()` bodies:
`the_machine_s_item_carries_its_saved_state`, `an_empty_machine_has_nothing_to_carry`,
`a_placed_machine_clamps_what_its_item_carried` — **23 passed, 3 failed**, each
`panicked at src/lib.rs: not yet implemented` (`evidence/industrialforegoing/sdk-test-red.log`).
Then the glue, then **26 passed, 0 failed** (`sdk-test.log`).

**The carried recipe was dead data, and the game said so.** The package's recipe used the
"one tag or a vanilla fallback" list shape for `#c:plastics`, `#c:gears/iron` and
`#industrialforegoing:machine_frame/pity`. The 26.3 loader rejects that shape, and the log named
the file and every offending ingredient:

```
[load-items/ERROR]: recipes: invalid ingredient (unresolved tag or malformed input): ["#c:plastics","minecraft:slime_ball"]
[load-items/ERROR]: recipes: invalid ingredient (unresolved tag or malformed input): ["#industrialforegoing:machine_frame/pity","minecraft:iron_block"]
[load-items/ERROR]: recipes: invalid ingredient (unresolved tag or malformed input): ["#c:gears/iron","minecraft:iron_block"]
[horizon-advancements/ERROR]: data/industrialforegoing/advancement/recipes/misc/water_condensator.json: unknown load conditions [neoforge:item_exists]; file left out
```

So the machine was **uncraftable** and the recipe's advancement was dropped — the previous
wave's "fallback list" repair did not survive `26.3`. Fixed under the upstream-defect rule:

- `data/industrialforegoing/recipe/water_condensator.json`: the three list ingredients are the
  vanilla fallback alone (`minecraft:slime_ball`, `minecraft:iron_block`, `minecraft:iron_block`).
  The tags have no items in a standalone package, and a list that names them is invalid, so the
  fallback is the only shape that both loads and crafts.
- `data/industrialforegoing/advancement/recipes/misc/water_condensator.json`: the unknown
  `neoforge:conditions` gate is dropped (the item exists whenever this package does) and the
  `has_item` criterion names `minecraft:slime_ball` instead of the absent `#c:plastics`.

A user notices: the Water Condensator is craftable from the recipe in a plain crafting table, and
the recipe's advancement unlocks.

**In game (the same `tools/e2e.sh`, phases K and L added).**

```
== K: the carried recipe crafts the machine from the tags' vanilla fallbacks ==
  crosshair -> {"block": {"block": "minecraft:crafting_table", ...}, "kind": "block"}
  interact -> {..., "ok": true, "screen": "inventory"}
  the declared grid -> {"count": 1, "item": "industrialforegoing:water_condensator", "slot": 200}
  glowstone instead of redstone -> null
recipe PASS: the declared grid crafts one industrialforegoing:water_condensator and consumes every ingredient
== L: a broken machine's item carries its FE and water, and placing it restores them ==
  Water Condensator at [202, 101, 0]: 7000/10000 FE, water 5000/16000 mB, sources 0, progress 96/100, facing west, t=643
  break: {"block":"minecraft:air","drops":{"industrialforegoing:water_condensator":1},"picked_up":{"industrialforegoing:water_condensator":1},"items_left_on_ground":0}
  the broken machine came back with 7000/10000 FE and 5000/16000 mB
PASS: … the carried recipe crafts one machine from its declared ingredients and consumes them, while a wrong grid stays empty; and a machine broken with 7,000 FE and 5,000 mB comes back with exactly those numbers on the item it dropped
EXIT:0
```

**Fail-capable, three ways.** (1) The same scenario against the **previous package** (0.2.1 at
this pin, identical content, no `block_drops`) fails exactly at the new assertion:
`FAIL: the buffer the item carried is 0, expected 7000` → `EXIT:1`
(`e2e-before-slice.log`). (2) `SELFTEST=1` flips phase B's 200 mB to 201 → `EXIT:1`
(`e2e-launcher-selftest.log`). (3) `SELFTEST=contents` flips phase L's 5,000 mB to 5,001 →
`FAIL: the restored tank is 5000, expected 5001` → `EXIT:1`
(`e2e-launcher-selftest-contents.log`). Phase K carries its own control: the same grid with
glowstone instead of redstone leaves the result empty.

**Harness facts learned here** (recorded so the next slice does not pay them again): a screen or
`click-slot` needs the **offscreen** renderer (the old headless leg left the yaw untouched, which
is why the facing assertion passed without the offscreen renderer; the scenario now also waits a
tick after `look-at-block`, because the rotation reaches the server a tick later); the drop has to
be broken **in survival with a pickaxe** (a creative break drops nothing, and the iron-block
template needs a tool); the item has to be stood on to be picked up; and water near the machine
must be cleared in a shell before each attempt, because flow from an earlier leg keeps reaching
the faces.

**The package.**

| | |
|---|---|
| version | `0.2.2` |
| pin | `native-mod`, format `native-1/0a875da…/e59da90…`, for 26.3 |
| size | **34,096 B**, 25 entries, no packed `Cargo.lock` |
| SHA-256 | `2672a80085cb0a258239408750b625fbee497f760693e473d823c0b947404826` (two clean-lock builds `cmp`-identical) |
| `check` | `industrialforegoing 0.2.2 (native-mod, …)`, exit 0 |
| `fits` | `0a875da  made for`, `0b14f8a  fits`, both exit 0 |
| runtime | `src/runtime.rs` packed = tree, `7b377432…41b4d` |

### Coverage (families this package ships)

| family | state |
|---|---|
| the block and its item | `tested` — phase A places it from the item and reads it back; the control game refuses the id |
| placement rotation (`subfacing`) | `tested` — phase A: `facing west` for a placer west of it |
| the condensation rule (sources, power, cooldowns) | `tested` — phases B–H (2/1/0/3/6 sources, powered/unpowered, tank clamp) |
| the FE buffer (capability) | `tested` — phases B/H/J read and spend it; `/industrialforegoing energy` writes it |
| the water tank (fluid capability) | `tested` — phase I drains 400 mB through `FLUIDS` |
| placement of the drop's contents (`block_drops` + `block_entity_data`) | `tested` — phase L (before/after differential) |
| the carried recipe | `tested` — phase K crafts it and consumes the ingredients; a wrong grid is empty |
| the carried advancement | `not ported` (data) — repaired and loaded, but no criterion is exercised in game |
| GUI screen / tooltip | `not ported` — gap 1 (no menu; the readout is the command) |
| redstone control modes | `not ported` — gap 2 |
| augments | `tested` — slice 3, phases M–Q below |
| comparator output, config file | `not ported` — gaps 7, 8 |
| the other ~71 blocks and their recipes | `not ported` — gap 9 (they are other slices) |

### The changelog for the 0.2.2 resubmission

> Supersedes the closed 0.2.1 PR (which superseded #600). **The load repair ships here:** 0.2.0,
> the version in the registry, attaches `industrialforegoing::Machine` to
> `industrialforegoing:water_condensator` twice and the engine refuses the whole package at load;
> this version attaches the Part once (`block_entity_part`), and the refusal and the working load
> are both reproduced at the campaign pin `0a875da`. New: a machine broken with FE and water in it
> drops an item carrying them as vanilla `minecraft:block_entity_data`, and placing it restores
> them (clamped to the buffer and tank capacities), proven in game with a before/after
> differential. Fixed: the carried recipe used a tag-or-item list shape the 26.3 loader rejects,
> so the machine could not be crafted; the three ingredients are their vanilla fallbacks and the
> recipe now crafts and consumes them in game, and the carried advancement's unknown
> `neoforge:item_exists` condition is dropped. `runtime.rs` is unchanged, byte for byte.

## Slice 3 — the augment family (0.2.3, 2026-11-21)

**The slice: gap 3 — "No augments. Speed, efficiency and processing augments are Titanium
components; none is ported, so every machine runs at the base rate."** It is the surface two
add-ons of this campaign are blocked on, measured rather than assumed: `mifa` resolved 29 of its
61 external symbols as missing and the blocking one is `titanium:augments` plus the machine that
reads it (`evidence/mifa/parent-references.log`), and `industrialforegoingsouls` references the
parent seven times with none resolved. The port now registers the component and reads it, so an
item that carries it is no longer inert.

Upstream, read at `Buuz135/Industrial-Foregoing` `ce2852db` and Titanium `e53e869`:

- `AugmentWrapper` stores a `Map<String, Float>` under **`titanium:augments`**; `AugmentTypes`
  names the keys `Speed` and `Efficiency`.
- `AddonItem.useOn`: right-click a `MachineTile` with an augment → the first empty slot of its
  two-slot augment inventory takes one and the hand gives one up (`CONSUME_PARTIAL`);
  `IndustrialMachineTile.canAcceptAugment` refuses a second augment of the same type.
- `IndustrialWorkingTile`: every tick sets the bar's `progressIncrease` from the speed value, and
  after a completed operation sets `maxProgress = floor(100 * efficiency)` and rests the bar at
  `maxProgress * workAmount`. So **speed divides the cooldown** (the bar falls faster) and
  **efficiency shortens the bar** at the same 1,000 FE a operation — the same energy per
  operation, a higher rate.
- The parent's own items are `speed_addon_tier_1/2` (`Speed` 2.0 / 3.0) and
  `efficiency_addon_tier_1/2` (`Efficiency` 0.9 / 0.8).

What this package does with them:

| piece | where | what |
|---|---|---|
| component registration | `Hooks::component_types` (`src/lib.rs`) | declares `titanium:augments` before content loads, so this package's `horizon/item/` files may set it |
| the two slots | `augments` list in the block entity's compound | two compounds, each an item's `titanium:augments` value; an empty compound is an empty slot, and the positions never move |
| seating | `BlockPart::use_item_on` → queued, applied in `Hooks::level_tick_post` | the click queues the seat; the tick's end merges the slot into the block entity and takes one from the hand (`Hand::Main` = the selected hotbar slot, `Hand::Off` = 40). A block-entity write made *during* a tick is overwritten by that entity's own write-back (HANDOVER §9d.10), which is why it lands here and not in the item hook |
| the arithmetic | `src/runtime.rs` | `AugmentType`/`Augment`/`Augments`, `Augments::bar_max()` (`floor(100 * efficiency)` in float, as Java's `(int) Math.floor`), `Attempt::cooldown_in(bar_max)`, `Condensator::tick_with_augments`; `tick` is the same call with `Augments::NONE` |
| the readout | `/industrialforegoing info` | `progress <p>/<bar max>` and `augments speed <n> efficiency <0.00>` |
| the items | `data/industrialforegoing/horizon/item/` | the parent's four addon items with their declared `titanium:augments` default and `max_stack_size` 16, and their own carried textures/models |

**TDD, in order.** The nine runtime tests and four glue tests were written first against `todo!()`
bodies: **16 passed, 23 failed**, every failure `not yet implemented` — the arithmetic
(`a_speed_augment_falls_four_a_tick`, `a_speed_augment_finishes_the_bar_in_twenty_five_ticks`,
`an_efficiency_augment_changes_the_bar_maximum_after_a_work`,
`the_efficiency_multiplier_floors_like_java_float_math`,
`the_speed_value_truncates_toward_zero_like_a_java_cast`,
`the_augment_path_with_no_augment_is_the_base_rate`) and the saved shape
(`an_augment_component_decodes_speed_before_efficiency`,
`a_seated_augment_round_trips_through_the_saved_compound`, `the_two_slots_keep_their_positions`,
`an_empty_machine_with_only_an_augment_has_something_to_carry`). Green: **39 passed, 0 failed**
(`evidence/industrialforegoing/sdk-test-red-slice3.log`, `sdk-test-slice3.log` = `sdk-test.log`).

**In game** (launcher build at the pin, `evidence/industrialforegoing-e2e/e2e-launcher-slice3.log`),
phases M–Q, quoted:

```
== M: with no augment the bar falls exactly one a tick ==
  Water Condensator at [202, 101, 0]: 0/10000 FE, water 5000/16000 mB, sources 0, progress 81/100, augments speed 1 efficiency 1.00, facing west, t=1129
  Water Condensator at [202, 101, 0]: 0/10000 FE, water 5000/16000 mB, sources 0, progress 98/100, augments speed 1 efficiency 1.00, facing west, t=1150
  Water Condensator at [202, 101, 0]: 0/10000 FE, water 5000/16000 mB, sources 0, progress 88/100, augments speed 1 efficiency 1.00, facing west, t=1160
  empty slot: progress 98 -> 88 over 10 ticks
== N: an efficiency addon shortens the bar to 80 and the cooldown to 8 ==
  Water Condensator at [202, 101, 0]: 0/10000 FE, water 5000/16000 mB, sources 0, progress 44/80, augments speed 1 efficiency 0.80, facing west, t=1204
  Water Condensator at [202, 101, 0]: 4000/10000 FE, water 400/16000 mB, sources 2, progress 7/80, augments speed 1 efficiency 0.80, facing west, t=1246
  efficiency 0.80: +400 mB for 1000 FE, bar 7/80
== O: a seated speed addon makes the bar fall four a tick (100 -> 60 in 10) ==
  Water Condensator at [202, 101, 0]: 0/10000 FE, water 800/16000 mB, sources 0, progress 4/80, augments speed 4 efficiency 0.80, facing west, t=1315
  Water Condensator at [202, 101, 0]: 0/10000 FE, water 800/16000 mB, sources 0, progress 84/80, augments speed 4 efficiency 0.80, facing west, t=1335
  Water Condensator at [202, 101, 0]: 0/10000 FE, water 800/16000 mB, sources 0, progress 52/80, augments speed 4 efficiency 0.80, facing west, t=1343
  speed 4: progress 84 -> 52 over 8 ticks
== P: a second speed addon is refused and stays in the hand ==
  Water Condensator at [202, 101, 0]: 0/10000 FE, water 800/16000 mB, sources 0, progress 44/80, augments speed 4 efficiency 0.80, facing west, t=1385
== Q: the augments travel on the machine's item ==
  Water Condensator at [202, 101, 0]: 0/10000 FE, water 800/16000 mB, sources 0, progress 72/80, augments speed 4 efficiency 0.80, facing west, t=1523
  the broken machine came back with speed 4 and efficiency 0.80
PASS: … a machine broken with 7,000 FE and 5,000 mB comes back with exactly those numbers on the item it dropped; a seated speed augment of 4 makes the bar fall four a tick where an empty slot falls one, a second speed augment is refused and stays in the hand, an efficiency augment of 0.8 shortens the bar to 80 with an 8-tick cooldown at the same 1,000 FE, and both augments travel on the machine's item
```

The rate is measured against the readout's own `t=` (`progress 84 -> 52 over 8 ticks` is exactly
`4 x 8`), so the chat round trip and the harness's waits cannot skew it, and the window is short
enough that a finished 80-tick bar cannot reset inside it (an earlier version used a 19–25 tick
window and read a reset as a negative rate). The run is fail-capable four ways: `SELFTEST=1` flips
phase B (`FAIL: the water is 200, expected 201`); `SELFTEST=augments` leaves phase B alone and
flips phase O's rate (`selftest: asserting a fall of 57` / `FAIL: speed 4 fell 56 over 14 ticks,
expected 57`), because a run that fails at B never reaches the augment legs; `SELFTEST=contents`
flips phase L; and the control leg (the same Nightly without the package) stops at the first
`give` (`FAIL: the machine item did not register`). All four are `EXIT:1`.

### Coverage (families this slice adds)

| family | coverage |
|---|---|
| the `titanium:augments` component registration | `tested` — the four items declare it and the e2e reads `speed 4` / `efficiency 0.80` off the machine after seating them |
| the two augment slots (saved shape, positions) | `tested` — `the_two_slots_keep_their_positions`, and phase Q breaks the machine and reads both back |
| seating an augment (`AddonItem.useOn`) | `tested` — phases N/O: the hand gives one up (`held … 0`), the slot takes it |
| one of each type (`canAcceptAugment`) | `tested` — phase P: a second speed addon is refused and stays held |
| the speed arithmetic | `tested` — phase O: `progress 84 -> 52 over 8 ticks`, four a tick, against phase M's one a tick |
| the efficiency arithmetic | `tested` — phase N: `progress …/80` and `+400 mB for 1000 FE`, cooldown 1..8 |
| the processing augment | `not ported` — a third type; its parent item is `processing_addon_*`, and this machine runs one operation a cycle, so it adds nothing here (gap 3b) |
| the addons' dissolution-chamber recipes | `blocked(industrialforegoing:dissolution_chamber)` — the machine is a later slice; the four items are `give`-only, and their recipes name that chamber |
| the GUI augment slots | `not ported` — gap 1 (no menu); the slots are seated by right-clicking the machine |

### Script regression found and fixed while doing this slice

`tools/assemble_content.py` regenerated `data/…/recipe/water_condensator.json` and the advancement
**from the jar**, which re-introduced the three absent tags slice 2 had replaced (`#c:plastics`,
`#c:gears/iron`, `#industrialforegoing:machine_frame/pity`) and the `neoforge:item_exists`
condition — the machine stopped crafting in game (`recipe PASS` → `the declared recipe did not
craft … None`). The repair now lives **in the script** (`upgrade_recipe`'s `fallbacks`,
`upgrade_advancement`), so a rerun reproduces slice 2's behaviour instead of undoing it; the
script also writes to the port root (`CONTENT = ROOT`) and no longer writes a content-only
manifest over the port's `horizon-mod.toml`.

### The changelog for the 0.2.3 update

> Supersedes the closed 0.2.2 PR of this entry (itself superseding 0.2.1/#600). **New: the
> augment family.** `titanium:augments` is registered through `component_types`, the Water
> Condensator has the parent's two augment slots in its saved compound, right-clicking it with an
> addon seats one (after the level ticks) and one of each type is allowed, and the speed and
> efficiency augments move the bar exactly as Titanium's `IndustrialWorkingTile` does — speed by
> its value a tick, efficiency by `floor(100 * efficiency)`. The parent's four addon items ship as
> `give`-only data with their component defaults and their own textures. Proven in game: an empty
> slot falls one a tick, a seated speed 4 falls four (84 → 52 over 8 ticks), an efficiency 0.8
> gives an 80-tick bar and an 8-tick cooldown at the same 1,000 FE, a second speed addon is refused
> and stays in the hand, and both augments travel on the broken machine's item. No `runtime.rs`
> rule of slices 1–2 changed: the base-rate path is the same call with no augment seated, and the
> 26 slice-1/2 tests pass unchanged.

## Slice 4 — the `ModuleCore` item and block set (0.2.4, 2026-11-21)

**The slice: gap 9** ("One machine only. The jar's other 71 blockstates … are outside the slice")
together with gap 6's own closing sentence ("When the frames/plastics are ported, the ingredients can
name the tags again — as **single** tags, not lists"). It is the surface **two stopped add-ons** name,
measured, not assumed (HANDOVER §9g): `mifa` is `blocked(industrialforegoing:dissolution_chamber)` and
resolved `c:gears/diamond`, `c:gears/gold` and `c:gears/iron` as **empty** tags plus
`industrialforegoing:{iron,gold,diamond}_gear` as **missing** items
(`evidence/mifa/parent-references.log`), and `industrialforegoingsouls` is
`blocked(missing-parent-item: industrialforegoing:blue_laser_lens)` and needs `#c:plastics`,
`#c:gears/diamond` and `industrialforegoing:machine_frame/advanced`
(`evidence/industrialforegoingsouls/BLOCKED-parent-surface.md`). This slice unblocks the **items**;
the chamber is the next one.

### What upstream registers (jar `industrialforegoing-1.21-3.6.39.jar`; source read at `ce2852db`)

| id | upstream | what the port ships |
|---|---|---|
| `machine_frame_pity/simple/advanced/supreme` | `ModuleCore.PITY`…`SUPREME`, `new MachineFrameBlock(Properties.ofFullCopy(IRON_BLOCK))` + a `MachineFrameItem` with a custom rarity; the blockstate's one variant is keyed `""` (no state property); loot `droppingSelf` | the block and its item, the iron-block template, the jar's blockstate/block model/item model and three textures each, the four `industrialforegoing:machine_frame/<tier>` **block and item** tags, one loot table each and the four entries in `minecraft:mineable/pickaxe` |
| `iron_gear` / `gold_gear` / `diamond_gear` | `ModuleCore.*_GEAR`, `RecipelessCustomItem("…", TAB_CORE)`; recipes are shaped 4-ingot rings | the items, the `c:gears` umbrella and `c:gears/{iron,gold,diamond}` tags with their items, the three recipes |
| `plastic` | `ModuleCore.PLASTIC`; its recipe is **`smelting dryrubber`** (the latex chain, out of this slice) | the item and the `c:plastics` tag. **No recipe**: its source is a machine this slice does not take, and a recipe naming an absent item is dropped whole |
| `<colour>_laser_lens` × 16 | `ModuleCore.LASER_LENS[DyeColor] = new LaserLensItem(colour)` — `Properties().stacksTo(1)`, name composed at runtime as "%s Laser Lens"; recipe `RecolorRecipe(any lens + that colour's dye)` | the 16 items (`max_stack_size` 1), their textures, models and resolved names, the port's `industrialforegoing:laser_lens` tag (the recipe's "any lens"), `c:dyes/<colour>` with the vanilla dye each, and all 16 recolour recipes |

**Artefact correction — there are 16 lenses, not 32.** The brief says "the 16 laser lenses plus their
16 inverted variants". `ModuleCore` registers **16** items, one per `DyeColor`, and the jar's
`models/item/laser_lens_inverted[0-15].json` + `textures/item/laser_lens[0-15]_inverted.png` are
**orphans**: `grep -rl laser_lens_inverted` over the jar's `assets/` and `data/` hits only the 18 lang
files — no item, blockstate, model or line of code names them (the lang key
`item.industrialforegoing.laser_lens_inverted` is unused). The port ships the 16 real items and does
**not** invent 16 ids for orphan art; the alternative would be 16 items upstream has no way to obtain
or use.

**Rarities.** Titanium's four frame rarities are **custom enum extensions** (`CustomRarity`: green,
aqua, light-purple, gold) with no 26.3 expression. The port maps the four tiers onto vanilla's four
rarity slots **in order** — pity `common`, simple `uncommon`, advanced `rare`, supreme `epic` — so the
tier order is visible and the colours differ (a user sees white/yellow/aqua/light-purple rather than
green/aqua/purple/gold). Recorded under "Deviations".

### Upstream defects fixed

1. **The recolour recipes name an ingredient as a list of 16 alternatives**
   (`[{"item":"…white_laser_lens"}, …]`, `laser_lens_<colour>_recolor.json`). 26.3 rejects that shape
   whole — the class measured on this port's own condensator recipe in slice 2
   (`invalid ingredient (unresolved tag or malformed input)`, HANDOVER §9d.11) — so all 16 recipes would
   have been dropped and no lens could ever change colour. The port declares
   `data/industrialforegoing/tags/item/laser_lens.json` with exactly those 16 items and the recipes name
   `#industrialforegoing:laser_lens`; a user notices that every recolour crafts, from any lens.
2. **`DyeColor.getTag()` is `c:dyes/<colour>`, and 26.3's base data ships no `c:` item tags at all**
   (`data/c/` is absent from the prepared resources; measured, HANDOVER §9g). The port declares the
   convention tags its carried recipes and this slice's frame recipe name — `c:dyes/<colour>` (one
   vanilla dye), `c:ingots/iron`, `c:storage_blocks/redstone`, `c:gears`, `c:gears/*`, `c:plastics` —
   with their vanilla or shipped values, so every recipe resolves standalone and a pack's own values
   merge in (tags merge across packs, `load_tag_lists`).
3. **The condensator's three stand-ins go back to the tags** (slice 2's repair, as gap 6 promised):
   `#c:plastics`, `#c:gears/iron`, `#industrialforegoing:machine_frame/pity` — single tags, never a
   list. A user notices the machine now costs an iron gear, two plastic and a pity frame instead of
   slime balls and iron blocks.

### TDD, in order

The slice's rules are the **shape of the package**, so the failing tests came first as
`#[cfg(test)] mod content` in `src/lib.rs` (seven tests: the 24 ids declared, each with a 26.3
definition and a model whose texture exists, each with an English name, the tags naming the items, the
condensator naming the three tags, every carried recipe's ingredients resolving, every frame's loot
table and pickaxe entry). They were written before `tools/assemble_content.py` could produce any of it:

```
---- content::the_condensator_recipe_names_the_three_tags_again stdout ----
the condensator recipe no longer names #c:plastics
---- content::every_module_core_id_of_this_slice_is_declared_once stdout ----
machine_frame_pity is a block upstream registers and this package does not declare
---- content::the_tags_name_the_shipped_items stdout ----
…/data/c/tags/item/gears/iron.json: No such file or directory (os error 2)
---- content::every_carried_recipe_names_an_ingredient_that_exists stdout ----
the slice carries 21 recipes (pity frame, 3 gears, the condensator, 16 recolours), found 1
test result: FAILED. 39 passed; 7 failed; 0 ignored; 0 measured; 0 filtered out
```

Then the generator, then **46 passed, 0 failed** (`sdk-test-red-slice4.log`, `sdk-test.log`).
`tools/verify_content.py` is the JSON-level pass over the same rules and reads the **delivered
`.hmod`** as well as the tree; its `--selftest` drops the `c:plastics` tag, drops a declaration and
restores slice 2's stand-ins, and all three are caught (`sdk-content-slice4.log`).

Two test iterations were honest corrections of my own assumptions, not of the artefacts: the jar's
`c:gears` lists the three **items** (not the three sub-tags), and `#minecraft:logs` is the base data's
tag, so the recipe check only demands a package tag outside `minecraft:`.

### In game (phases K, R, S, U; `evidence/industrialforegoing-e2e/e2e-launcher.log`)

```
== K: the carried recipes craft (the condensator from the tags, the frame, the gears) ==
the condensator from the tags (#c:plastics, #c:gears/iron, machine_frame/pity) -> {"count": 1, "item": "industrialforegoing:water_condensator", "slot": 200}
the control: slice 2's vanilla stand-ins leave the result empty -> null
the pity machine frame (WIW/IRI/WIW) -> {"count": 1, "item": "industrialforegoing:machine_frame_pity", "slot": 200}
the iron gear -> {"count": 1, "item": "industrialforegoing:iron_gear", "slot": 200}
the gold gear -> {"count": 1, "item": "industrialforegoing:gold_gear", "slot": 200}
the diamond gear -> {"count": 1, "item": "industrialforegoing:diamond_gear", "slot": 200}
crafted 5 shaped recipes, and the stand-in grid stayed empty
== R: every ModuleCore id of this slice registers and reads back ==
  the 24 Core ids read back: 24 items
  the four frames place and read back by id
  an unregistered item and block id are refused
== S: a machine frame breaks and drops itself ==
  break: {"block":"minecraft:air","drops":{"industrialforegoing:machine_frame_pity":1},"picked_up":{"industrialforegoing:machine_frame_pity":1},"items_left_on_ground":0}
== U: the 16 lens recolours craft from the lens tag and c:dyes, counts before and after ==
  white: industrialforegoing:black_laser_lens 1->0, minecraft:white_dye 1->0, industrialforegoing:white_laser_lens 0->1
  orange: industrialforegoing:white_laser_lens 1->0, minecraft:orange_dye 1->0, industrialforegoing:orange_laser_lens 0->1
  … (all 16 colours, each: the lens consumed, the dye consumed, the colour's lens gained)
crafted all 16 lens recolours and read the player's counts before and after each
```

The condensator's grid is `PBP/LML/GRG` with a real iron gear, plastic and a pity frame; after taking
the result every ingredient is gone and the grid holds nothing but the **empty bucket the water bucket
leaves behind** (vanilla's `craftRemainder` — the honest exception to "all nine cells empty", asserted
as exactly that). The control puts slice 2's stand-ins (`slime_ball`, `iron_block` ×3) into the same
grid and the result slot stays empty, which is the counterfactual the old package would have failed.

**Fail-capable, four ways**: the control leg (same Nightly, no package) stops at the first `give`
(`FAIL: the machine item did not register`) → `EXIT:1`; `SELFTEST=1` flips phase B
(`FAIL: the water is 200, expected 201`) → `EXIT:1`; `SELFTEST=contents` flips phase L; and the new
**`SELFTEST=core`** flips phase U's red-lens count (`FAIL: the red lens count after the craft is 1,
expected 2`) → `EXIT:1`. All four logs are in `evidence/industrialforegoing-e2e/` and
`check-e2e-logs.py industrialforegoing-e2e --strict` is 4/4.

**Harness facts this slice added**: `ctl open-inventory` opens the **creative** screen in creative
mode, which has no 2×2 grid — the recolour leg switches to survival first (the 2×2 is
`open-inventory`'s grid 100-103, result 200, and works in survival); a water bucket's
`craftRemainder` leaves an empty bucket in the grid, so a "the grid is empty" assertion must expect
it; and two ingredients of the same item in different cells must be **one** `give` and a right-click
per cell, because a single-cell ingredient given as a stack is placed whole.

**A dialect flag, not a defect.** `ports/tools/check_261_dialect.py` reports the four frames' loot
tables (and the condensator's) for `"bonus_rolls": 0.0` and `"rolls": 1.0` — the two shapes HANDOVER
§9d.13 marks as **unverified** ("no game has shown them to change behaviour; a flag is not a
defect"). They are the jar's own pool fields, the condensator has shipped them since 0.2.2, and this
slice's phase S proves the drop: `drops{"industrialforegoing:machine_frame_pity": 1}`.

### Coverage (families this slice adds)

| family | coverage |
|---|---|
| the four machine frames (block + item) | `tested` — phase R places each and reads it back by id; phase S breaks one in survival and reads `drops{machine_frame_pity: 1}` |
| the frames' loot tables | `tested` — phase S's drop is the loot table; a frame outside `mineable/pickaxe` would drop nothing |
| the three gears and plastic | `tested` — phase R gives and reads each back; phases K/… craft the gears; the condensator consumes both gears (tag) and plastic |
| the 16 lenses | `tested` — phase R gives and reads each back; phase U crafts all 16 recolours |
| `industrialforegoing:machine_frame/{pity,simple,advanced,supreme}` (block + item) | `tested` — the pity tag is the condensator's `M` ingredient (phase K); the other three are carried for the add-ons and asserted by `verify_content.py` (values resolve) |
| `c:gears`, `c:gears/{iron,gold,diamond}`, `c:plastics` | `tested` — phases K and U craft through `#c:gears/iron` and `#c:plastics`; the umbrella `c:gears` has no recipe consumer (asserted as data only) |
| `c:dyes/<colour>` (16) | `tested` — phase U crafts all 16 recolours through them |
| `c:ingots/iron`, `c:storage_blocks/redstone` | `tested` — phase K crafts the pity frame through both |
| `industrialforegoing:laser_lens` (the port's "any lens" tag) | `tested` — phase U feeds a **black** lens to the white recolour, so the tag is what matched |
| the `core` creative tab | `not asserted in game` (a tab is a client screen; the ids are asserted registered and named) |
| the 21 carried recipe advancements | `carried, not exercised` — the load check asserts the game logged no refused recipe/advancement file; no command exposes a criterion |
| the simple/advanced/supreme frames' recipes, the lenses' own recipes | `blocked(industrialforegoing:dissolution_chamber)` — the next slice; those three frames are `give`-only and the lenses are craftable from each other |
| `plastic`'s own recipe | `not ported` — `smelting dryrubber`, and dryrubber is the latex chain (a later slice) |

### The changelog for the 0.2.4 update

> Supersedes the closed 0.2.3 PR of this entry. **New: the `ModuleCore` item and block set.** The four
> machine frames (iron-block template, their own state-free blockstate, models, textures, loot tables
> and pickaxe entries), the iron/gold/diamond gears, plastic and the 16 coloured laser lenses are
> registered, named and given their real tags — `industrialforegoing:machine_frame/<tier>` (block and
> item), `c:gears`, `c:gears/*`, `c:plastics` — and this package now also declares the convention tags
> its recipes name (`c:dyes/<colour>`, `c:ingots/iron`, `c:storage_blocks/redstone`) because 26.3's base
> data ships none. The Water Condensator's carried recipe names `#c:plastics`, `#c:gears/iron` and
> `#industrialforegoing:machine_frame/pity` again instead of slice 2's stand-ins. Proven in game: 24 ids
> read back, the four frames placed and one broken for its drop, the condensator crafted **from the
> tags** with every ingredient consumed (and the stand-in grid empty), the pity frame and the three
> gears crafted, and all 16 lens recolours crafted with the player's counts read before and after. Fixed
> upstream defects: the recolour recipes' 16-alternative ingredient list (26.3 drops such a recipe
> whole) became the `industrialforegoing:laser_lens` tag. `runtime.rs` is unchanged, byte for byte; the
> dissolution chamber, the latex/plastic machines and the frames' own recipes are the next slice.


## Slice 5 — the dissolution chamber and its own recipe type (0.2.5, 2026-11-21)

**Chosen from the port's own gap list and from the campaign's blocker record.** Gap 9's closing
sentence ("Still outside the slice: … the **dissolution chamber**") and gap 17 ("Three machine frames
and 16 lenses are `give`-only … their recipes are dissolution-chamber recipes"), plus
[`HANDOVER.md`](../_shared/HANDOVER.md) §9g, where `mifa` is parked on
`blocked(industrialforegoing:dissolution_chamber)` and its 22 recipes name the parent's
`industrialforegoing:dissolution_chamber` type 21×. Tier **machines** (ledger): a block entity with an
item container, two fluid tanks, an FE buffer, a tick and commands — no renderer, no dimension work. The
three higher frames, all 16 lenses and the four addon items this package already ships had **no source**
in this port without it; after this slice 23 of the jar's chamber recipes are carried and crafted.

### Upstream (jar `industrialforegoing-1.21-3.6.39.jar`; source `Buuz135/Industrial-Foregoing`
### `ce2852db`; Titanium `e53e869` — read for behaviour, clones deleted)

| upstream | behaviour | what the port carries |
|---|---|---|
| `DissolutionChamberBlock` | `Properties.ofFullCopy(IRON_BLOCK)`, `RotationType.FOUR_WAY`, `IndustrialBlockItem` in `TAB_CORE` | block + item, `subfacing` (four values), iron-block template, `core` tab, pickaxe tag, loot |
| `DissolutionChamberTile` | 8 input slots (`stacksTo(1)`, input only), 3 output slots (output only), an 8,000 mB input tank and a 16,000 mB output tank, a 10,000 FE buffer, 90 FE a tick | a declared `ModContainer` (11 slots, inputs 0–7, outputs 8–10), two declared tanks, the buffer, the tick |
| `DissolutionChamberRecipe` (`MapCodec`) | `input` (0–8 `Ingredient`s), `inputFluid` (`SizedFluidIngredient`: fluid + mB), `processingTime`, `output` (`ItemStack.CODEC`), optional `outputFluid`; `matches` needs **exactly** the recipe's item set and the tank's fluid | decoded from the package's own files (`src/dissolution.rs`), matched in `src/chamber.rs` |
| `IndustrialProcessingTile` + Titanium `ProgressBarComponent` | the bar rises one a tick (the speed augment's value from the second tick, because Titanium sets `progressIncrease` in `onTickWork` *after* `setProgress`), 90 FE is taken a tick, at `maxProgress` the bar resets and `onFinish` runs; `maxProgress` is the recipe's `processingTime` scaled by `floor(processingTime × efficiency)` at `onStart`; a bar that cannot work resets to 0 and takes nothing | the same arithmetic in `src/chamber.rs`, reusing `runtime::Augments` |

Config (`DissolutionChamberConfig`): `maxProgress` 100 (fallback only — the chamber's bar length is the
recipe's), `powerPerTick` **90** (its own comment says 60; the value is 90 and is what the game uses),
`maxStoredPower` 10,000, input tank 8,000 mB, output tank 16,000 mB.

### The recipe type — measured, and where the brief's symbols point

The brief names `mod_api::CraftingRecipeKind` + `Registrar::register_crafting_recipe_serializer` and
says `pocketstorage` proved them. They exist and work, but they register a **3×3 crafting-grid** kind
(`register_crafting_recipe_serializer` calls `add_recipe_serializer(name, "minecraft:crafting", …)`):
a chamber recipe placed in a crafting table, not a machine's own type. The pin's machine route is API
36's pair, and it is the one the game accepts:

- `Registrar::register_recipe_type("industrialforegoing:dissolution_chamber")` **and**
  `Registrar::register_raw_recipe_serializer("dissolution_chamber", …)` (the read-only
  `RecipeSerializer` whose value is the file's JSON, published through `Host::recipes_of_type`).
- **Without the serializer the game refuses the file and crashes.** Measured on the first build in
  game, verbatim: `recipe data/industrialforegoing/recipe/dissolution_chamber/advanced_machine_frame.json,
  unregistered recipe serializer industrialforegoing:dissolution_chamber` → `Horizon crashed: …`. The
  first probe's log is in this report; the fix is the serializer above.
- With it, the machine's table reads back complete: `/industrialforegoing info` prints `recipes 23/23`
  (23 files carried, 23 decoded), and a grid of the jar's lens ingredients matches
  `industrialforegoing:dissolution_chamber/white_laser_lens`.

### The fluid gap — measured, and the route the brief named

`native_fluid_insert` refuses anything but `minecraft:water`/`minecraft:lava`
(`game/machines/native_fluids.rs`), and it is the only fill path the pin gives a mod block's tank. The
port therefore:

1. **declares** the three fluids its recipes name as fluid keys — `industrialforegoing:latex`,
   `:pink_slime`, `:ether_gas` (`Registrar::declare_fluid`) — so a tank can hold one and the readout
   resolves it;
2. **writes the entity's own `fluids` compound** (the pin's tank shape: one `{Fluid, Amount}` per
   tank) through `merge_data`, as `/data merge block` does, from `/industrialforegoing fluid <pos>
   <fluid> <amount>`;
3. proves it through the **declared capability**: `/industrialforegoing info` reports the input tank
   as the capability sees it (`capability industrialforegoing:latex 2000 mB`), not from its own
   counter. Phase Y asserts that string; with the fluid not declared or not in the compound it reads
   `empty`.

### TDD, in order

1. **Red** (`src/chamber.rs`, the rules as tests; `sdk-test-red-slice5.log`): `test result: FAILED. 60
   passed; 15 failed` — e.g. `chamber::tests::the_exact_item_set_matches … assertion failed:
   recipe_for(&recipes, &held, &latex()).is_some()` and `…the_hundred_tick_recipe…: assertion
   `left == right` failed: tick 1 of a 100-tick recipe still works`. (The first red, before any body
   existed, was `49 passed; 17 failed`; the log is the same set of tests with the three bodies put
   back at their pre-implementation state.)
2. **The rules** (`src/chamber.rs`, a second pure module — `runtime.rs` stays byte-identical, which
   `verify-sdk-package.py` checks): `Tank`, `Ingredient`, `ChamberRecipe`, `Machine` (energy, bar, two
   tanks, the bar's step), `recipe_index`/`recipe_for` (the exact-multiset match), `bar_length`
   (`floor(ticks × efficiency)`), `tick` (the bar's rise, 90 FE a tick, the reset, the completion with
   its product and fluids). 20 tests, incl. the 100-tick/9,000 FE run, the 111-tick buffer limit, the
   speed augment's one-tick-late start and a 0.8 efficiency bar of 240.
3. **The glue** (`src/dissolution.rs`): the declarations, the recipe table (decoded once per table
   identity — the file's own allocation — so a `/reload` rebuilds it and a tick does not cross into
   the game), the tick, the container/energy/fluid declarations, the block's contents on its item,
   and the readout/setters.
4. **In game**, phases X–AE (below), `PASS` + `EXIT:0`.

### In game (phases X–AE; `evidence/industrialforegoing-e2e/e2e-launcher.log`)

| phase | what it asserts | the value it read |
|---|---|---|
| X | the chamber places from its item, faces its placer, and the machine reads its own recipe table | `subfacing=west`; `recipes 23/23`; fresh: `0 FE`, `input empty 0/8000`, `recipe none` |
| Y | a **mod fluid** in the declared tank, reported back by the capability | `input industrialforegoing:latex 2000/8000 mB`, `capability industrialforegoing:latex 2000 mB` |
| Z | the white lens recipe, a full 100-tick operation | 100 ticks (the game's own `t`), `10000 → 1000 FE` (100 × 90), `2000 → 1750 mB` (250 drained), `white_laser_lens ×1`, every input slot consumed |
| AA | **the fluid gate**: the same grid with an empty tank | `recipe none`, `progress 0`, `0 FE` spent, no product; 250 mB of latex later it runs and spends 9,000 FE |
| AB | the output into a hopper and a barrel | the barrel holds the lenses, the chamber's output slots are empty |
| AC | the simple frame's whole 300-tick recipe | the rate `90 FE a tick` measured between two reads, the bar climbing without resetting, `machine_frame_simple ×1`, `1000 → 750 mB` |
| AD | **the `mifa` point**: `#c:plastics` + the crafted `#c:gears/diamond` + `machine_frame/advanced` | `machine_frame_advanced ×1` from a grid naming those three, `1000 → 500 mB` of pink slime |
| AE | a broken chamber's item carries its buffer and fluid | broken at 4,000 FE / 1,500 mB, placed back at 4,000 FE / 1,500 mB |

`SELFTEST=chamber` flips Z's product count to 2 (`FAIL: the product is
industrialforegoing:white_laser_lens x1, expected … x2`, `EXIT:1`); the control leg (same Nightly,
no package) still fails at its first assertion (`unknown item industrialforegoing:water_condensator`).
The three legs of the earlier slices (`SELFTEST=1`, `SELFTEST=core`) were re-run on 0.2.5 and still
fail at their own assertions.

### Coverage (families this slice adds)

| family | coverage |
|---|---|
| `industrialforegoing:dissolution_chamber` (block + item) | `tested` — phase X places it from its item, reads the state (`subfacing=west`) and the loot drops it in the e2e's break of AE |
| its block state, model, item definition, name, `core` tab entry | `tested` by name/model/state where the game exposes them (X, AE); the tab is data (asserted by `verify_content.py`) |
| its own recipe type (`industrialforegoing:dissolution_chamber`) | `tested` — `recipes 23/23` (data loaded) and two recipes matched and run (Z, AC, AD) |
| the 8 input slots, 3 output slots, and their automation | `tested` — items enter through the container (`/item replace block … container.N`, a server-side insert) and leave into a hopper (AB); the output slots also drop with the machine (AE's break) |
| the 8,000 mB input tank / 16,000 mB output tank as capabilities | `tested` — Y reads the fluid back through the declared capability; the output tank has no carried recipe that fills it (see gaps) |
| the 10,000 FE buffer, 90 FE a tick | `tested` — Z's 100 × 90 = 9,000 FE and AC's measured rate |
| the recipe `input`/`inputFluid`/`processingTime`/`output`/`outputFluid` fields | `tested` for the first four (Z, AC, AD); `outputFluid` is decoded but no carried recipe has one (asserted as data) |
| the speed and efficiency augments on the chamber | `ported, not exercised in game` — the base tile's two augment slots are seated through the same `use_item_on` path the condensator's phases M–Q prove; the chamber's own e2e asserts the empty slots (`augments speed 1 efficiency 1.00`) and the arithmetic is unit-tested (20 tests), but no phase seats one in this machine |
| the jar's other 26 chamber recipes (range/infinity addons, `mechanical_dirt`, `mycelial_reactor`, `pink_slime_*`, `processing_addon_*` tier 3+, `xp_bottles`) | `not carried` — each names an **output** this package does not ship (or, `xp_bottles`, a fluid literally called `None`) |
| the four addon items' own recipes (tiers 1 and 2) | `carried` — their ingredients all resolve; asserted by `verify_content.py` and crafted-by-type (Z) rather than one by one in game |
| a GUI screen, the lockable input bundle, redstone control | `not ported` — `machines` tier without a menu, as slice 1 (gaps 1–2) |

### Deviations and gaps this slice adds

19. ~~**The fluids have no source in this package.**~~ **Closed in 0.2.6 (slice 6) for
    `industrialforegoing:latex`**: the Fluid Extractor produces it, and phase AI drains 400 mB of it
    out of the declared tank. **`:ether_gas` is closed in 0.2.8 (slice 8)**: the fluid laser base's
    ether recipe fills its tank with it (phase BJ/BK). **`:pink_slime` is the only declared fluid
    with no source** — its machine is a later slice — and the fill path has not changed; the
    original note follows.
    **The fluids have no source in this package.** `industrialforegoing:latex`, `:pink_slime` and
    `:ether_gas` are declared fluid keys, and a tank holds them by writing its own `fluids` compound;
    nothing in the port produced them (the latex/plastic machines were a later slice), and
    `native_fluid_insert` refuses a mod fluid, so `/industrialforegoing fluid` is the only fill path.
    A pack with the latex chain ported writes the same compound. Recorded, not faked.
20. **The input slots have no per-slot limit.** `DissolutionChamberTile` builds its input inventory
    with `setSlotLimit(1)`; the pin's `ModContainer` declares slots, faces and policies, not a slot
    limit, so a hopper can pile a stack in one slot. A pile still matches an ingredient **once**
    (the matcher counts occupied slots, as upstream's `matches` counts `handlerItems`), so a pile
    blocks the recipe exactly as upstream's would — but upstream never accepts the pile.
21. **The output tank is inert with the carried recipes.** No recipe this package carries has an
    `outputFluid` (the jar's only one is `pink_slime_ball`, whose input item this slice does not
    ship); the tank, its declaration and the completion's fill path are exercised by the unit tests,
    not in game.
22. **The chamber's augments are seated but not exercised in the e2e.** The seating path is the
    condensator's (`use_item_on` → `level_tick_post`), and the arithmetic is unit-tested; no phase of
    X–AE sits an addon in the chamber, so its in-game augment behaviour is untested (the condensator's
    phases M–Q cover the component and the queue).

### The changelog for the 0.2.5 update

> Supersedes the closed 0.2.4 PR of this entry. **New: the Dissolution Chamber** — the machine the
> parent's own add-ons and every higher machine frame depend on. It carries its **own recipe type**
> (`industrialforegoing:dissolution_chamber`, declared with its read-only serializer) and 23 of the
> jar's recipes: the simple, advanced and supreme machine frames (previously `give`-only), the 16
> coloured laser lenses (previously craftable only from each other) and the four speed/efficiency
> addon items (previously `give`-only). Eight input slots, three output slots, an 8,000 mB input tank
> and a 16,000 mB output tank of this mod's own fluids (`industrialforegoing:latex`, `:pink_slime`,
> `:ether_gas` — declared fluid keys; the tank is filled by `/industrialforegoing fluid`, because the
> pin's fluid insert takes only water and lava), a 10,000 FE buffer at 90 FE a tick, and the base
> tile's two augment slots. Proven in game: the machine places and faces its placer, its table reads
> 23/23, a white lens costs exactly 100 ticks and 9,000 FE and 250 mB of latex, an empty tank runs
> nothing and 250 mB starts it, a hopper empties the output into a barrel, the simple frame runs its
> 300 ticks at exactly 90 FE a tick, the advanced frame is made from `#c:plastics`, the crafted
> `#c:gears/diamond` gear and the simple frame, and a broken chamber carries its FE and latex back on
> its item. `src/runtime.rs` is unchanged, byte for byte; a second pure module (`src/chamber.rs`)
> holds the chamber's rules. The latex/plastic machines, the remaining chamber recipes (their products
> are not in this package) and the GUI are the following slices.

## Slice 6 — the latex chain: `fluid_extractor` + `latex_processing_unit` (0.2.6, 2026-11-22)

**The slice: the port's own deviation 19** — *"the fluids have no source in this package …
nothing in the port produces them (the latex/plastic machines are a later slice), and
`native_fluid_insert` refuses a mod fluid, so `/industrialforegoing fluid` is the only fill path"* —
together with deviation 17's last sentence: *"`plastic` is still `give`-only: its recipe is
`smelting dryrubber`, and `dryrubber` is the latex chain."* It is the family the condensator's own
`#c:plastics` ingredient and every add-on recipe that names plastic wait on. Tier **machines**
(ledger): two block entities with a fluid tank each, an FE buffer, one item container, a server
tick and commands — no renderer, no dimension work, no entity AI.

### The fluid-move question, settled first

The brief asked whether `native_move_fluids` (API 55) moves a **mod** fluid between two block
entities. It does not, for two independent reasons, both measured:

1. **It is not on the package's surface.** `move_fluids` is a `.hnmod` **helper**
   (`horizon/native-hooks.json`, `helpers[].name = "move_fluids"`), not a hook, and it has no SDK
   counterpart: `ports/_shared/sdk/0a875da/surface.json` and the `horizon-mod-vocab` host areas
   have no `move_fluids`, no `fluid_tank_move` and no equivalent — the SDK's fluid writes are
   [`fluid_tank_insert`](FluidsEnergyBackendMut::fluid_tank_insert) and
   `fluid_tank_extract` per tank. A package cannot call it at all.
2. **Even engine-side it moves nothing.** `native_move_fluids` takes from the source and then fills
   the target through `native_fluid_insert`, whose first statement is
   `if fluid != "minecraft:water" && fluid != "minecraft:lava" { return amount; }`
   (`game/machines/native_fluids.rs:206`); what the target refuses goes straight back into the
   source, so the net move of `industrialforegoing:latex` is zero. The same gate is what the SDK
   documents for `fluid_tank_capacity` ("none … a fluid the tanks there don't take: other than
   water and lava") and for `fluid_tank_insert`.

Proven in game, in phase AK, through the declared capability itself (the same path
`native_fluid_insert` serves): `/industrialforegoing fill <unit> water 1000` →
`accepted 1000 mB of minecraft:water (tank 1 took 1000 mB)`, and
`/industrialforegoing fill <unit> latex 100` →
`accepted 0 mB of industrialforegoing:latex (the pin's fill takes water and lava only)`. So the
tanks are filled by the command path — `/industrialforegoing fluid`, which merges the block
entity's own `fluids` compound as `/data merge block` does — and the report says so instead of
implying a move.

### Upstream (jar `industrialforegoing-1.21-3.6.39.jar`; source `Buuz135/Industrial-Foregoing`
### `ce2852db`, read for behaviour, clone deleted)

| upstream | behaviour | what the port carries |
|---|---|---|
| `FluidExtractorBlock` | `Properties.ofFullCopy(STONE)`, `RotationType.FOUR_WAY`, `TAB_CORE` | block + item, `subfacing` (four values), stone template |
| `FluidExtractorTile` | `IndustrialAreaWorkingTile(RangeType.BEHIND)`: a 100-tick bar counting **down**, `WorkAction(0.4f, 500)` powered / `(1f, 0)` idle, a 1,000 mB latex tank (`Action.DRAIN`), a 10,000 FE buffer | the tick, the tank, the buffer, the parts |
| `FluidExtractorRecipe` (+ its own `ModuleCore.FLUID_EXTRACTOR_TYPE`/`_SERIALIZER`) | `input` (Ingredient), `result` (BlockState), `breakChance`, `output` (FluidStack), `defaultRecipe`; `findRecipe` takes a named recipe before the default one | the recipe type + read-only serializer (API 36, as the chamber's), the jar's nine files, the decode in `src/latex.rs` |
| `work()` | the block **behind** the machine; an empty or full machine is `(1f, 0)`; else `output.amount × (powered ? 3 : 1)`; a `breakChance` roll raises a per-**position** counter shared by every extractor; the **eighth** hit resets it, sets the block to `result` and adds `output.amount × (powered ? 200 : 1)` | the same, with the counter in a static map and the roll from the level's own random |
| `LatexProcessingUnitBlock` | `ofFullCopy(STONE)`, `FOUR_WAY`, `TAB_CORE` | block + item |
| `LatexProcessingUnitTile` | `IndustrialProcessingTile`: a bar **rising** to 100, 20 FE a tick, latex and water tanks of 16,000 mB, nine output slots, `onFinish` = −750 mB latex, −500 mB water, +1 `dryrubber` | the same arithmetic, the tanks, the container |
| `ModuleCore.DRY_RUBBER` | `RecipelessCustomItem("dryrubber", TAB_CORE)` | the item, its texture/model/definition, the `core` tab |
| `plastic`'s recipe | `smelting dryrubber`, 200 ticks, 0.3 xp | carried, and crafted in a furnace in game |

`FluidExtractorConfig`: `maxProgress` 100, `powerPerOperation` **500**, `maxStoredPower` 10,000,
`maxLatexTankSize` **1,000** (its comment says 8,000; the value is what the game uses).
`LatexProcessingUnitConfig`: `powerPerTick` 20, `maxStoredPower` 10,000, both tanks 16,000; the
tile's `AMOUNT_LATEX` is **750** and `AMOUNT_WATER` **500** (the jar's own patchouli text says 75
and 1,000 — the code is what runs, and the port follows the code).

### TDD, in order

1. **Red** (`src/latex.rs`, the rules as 17 tests with three bodies at `todo!()`;
   `evidence/industrialforegoing/sdk-test-red-slice6.log`): **78 passed, 17 failed**, every failure
   `panicked at src/latex.rs: not yet implemented` — `recipe_for`, the extractor's `tick` and the
   unit's `tick`.
2. **The rules** (`src/latex.rs`, a third pure module — `runtime.rs` stays byte-identical, which
   `verify-sdk-package.py` checks): `ExtractorRecipe` + `recipe_for` (a named recipe before the
   default one), `Extractor` (bar down from 100, 500 FE an operation, the 40/100 cooldown, the tank
   clamp, the hit counter, the burst), `Unit` (the 750/500 gate, 20 FE a tick, the 100-tick bar,
   `floor(100 × efficiency)` with an efficiency augment, the speed augment one tick late).
3. **The glue** (`src/fluidchain.rs`): both block entity types, their Parts (placement rotation, the
   tick, the augment seating slice 3 shares, the item that carries the contents), the extractor's
   recipe table (decoded once per table identity, as the chamber's), the readouts and the setters.
   Ten glue tests: the declarations, the block behind, the tank round trip and its clamp, the
   carried patch's `id`, the shared counter.
4. **In game**, phases AF–AM (below), `PASS` + `EXIT:0`.

### In game (`evidence/industrialforegoing-e2e/e2e-launcher.log`, phases AF–AM)

| phase | what it asserts | the value it read |
|---|---|---|
| AF | the extractor places, faces its placer, sees the log **behind** it, reads its own recipe table | `subfacing=west`, `log minecraft:oak_log`, `recipe industrialforegoing:fluid_extractor/oak`, `recipes 9/9`; one unpowered operation: `latex 2 mB`, `0 FE` |
| AG | a powered operation is exactly three times the recipe | `latex 8 mB` (2 + 6), `4500/10000 FE` (500 spent), bar resting at 36/100 |
| AH | **the counterfactual**: the same machine facing stone | `log minecraft:stone`, `recipe none`, the tank and the buffer unchanged |
| AI | the eighth hit consumes the log and bursts 200× | `hits 7` + a pinned roll 0 → `hits 0`, the log became `minecraft:stripped_oak_log`, `latex +406 mB` (6 + 400), and `/drain 400` answered `drained 400 mB of industrialforegoing:latex` |
| AJ | a roll **over** the break chance moves nothing | `roll 1.0` → `hits 7` kept, the log stays an oak log, the operation still gave its 6 mB |
| AK | the unit takes latex and water and makes dry rubber | latex 1,000 mB by `/fluid`, water 1,000 mB by `/fill` (the capability), `fill latex` accepted **0 mB**; 100 ticks later `latex 250`, `water 500`, `8000/10000 FE`, `output industrialforegoing:dryrubber x1` |
| AL | the chain closes: a hopper feeds a furnace and the rubber smelts into plastic | the furnace's output `industrialforegoing:plastic x1`, its input empty, the unit's output empty |
| AM | a broken unit carries its tank and buffer | broken at `1500 mB` latex / `400 mB` water / `4000 FE`, placed back with exactly those numbers |

**Fail-capable, six ways, all `EXIT:1`:** the control leg (the same Nightly without the package)
stops at its first `give` (`FAIL: the machine item did not register`); `SELFTEST=1` flips B
(`FAIL: the water is 200, expected 201`); `SELFTEST=contents` flips L (`FAIL: the restored tank is
5000, expected 5001`); `SELFTEST=core` flips U (`FAIL: the red lens count after the craft is 1,
expected 2`); `SELFTEST=chamber` flips Z; and **`SELFTEST=latex`** — this slice's own — flips AF
(`FAIL: the latex one unpowered operation gives is 3, expected 2`). Phases AH and AJ are in-run
counterfactuals: the same machine with stone behind it and with a roll over its break chance.
`check-e2e-logs.py industrialforegoing-e2e --strict` reads **7/7**.

**Harness facts this slice added** (each cost a run):

- `ctl messages N` can return an **earlier** readout of the same machine when the reply lands a
  tick or two late; the readout helper now reads the game's own `[CHAT]` log (`ctl logs`) and waits
  for a line whose `t=` differs from the previous read's.
- A helper that took only `$5` truncated `fluid … latex 1000` to `fluid … latex`, and the
  dispatcher answered `Unknown or incomplete command` — a harness bug that reads exactly like a
  registration bug.
- A block entity keeps working while the harness talks to it: every phase parks the bar at 100 and
  reads a **before** value, so a finished bar between two commands cannot spend a pinned roll.
- `merge_data` replaces a list, so writing one tank from an empty patch drops the other; the
  command path now seeds its patch with the entity's own `fluids`.
- A hopper under a machine eats its drop; the contents leg takes the hopper out first.

### Coverage (families this slice adds)

| family | coverage |
|---|---|
| the `fluid_extractor` block and item | `tested` — AF places it from its item, reads `subfacing=west` and the block id back |
| its `industrialforegoing:fluid_extractor` recipe type and the jar's nine recipes | `tested` — AF/AI/AJ: `recipes 9/9`, a named log recipe and the `default` fallback both matched and run in game |
| `output.amount × 3` powered / `× 1` free, 500 FE an operation, the 40/100-tick cooldown | `tested` — AF (2 mB, 0 FE) and AG (6 mB, 500 FE, bar 36) |
| the block **behind** it (`RangeType.BEHIND`) | `tested` — AH: stone gives `recipe none` and no latex; AF: the oak log east of a west-facing machine |
| the hit counter and the eighth-hit consumption (`breakChance` 0.01) | `tested` — AI (a pinned roll 0 consumes the log and bursts 400 mB) and AJ (a roll of 1.0 does not) |
| the 1,000 mB latex tank as a capability | `tested` — AI drains 400 mB of `industrialforegoing:latex` out of it |
| the `latex_processing_unit` block and item | `tested` — AK places it and reads both tanks empty |
| the 750 mB latex + 500 mB water → dryrubber operation | `tested` — AK: 100 ticks, `dryrubber x1`, latex 1,000 → 250, water 1,000 → 500, 2,000 FE |
| its two 16,000 mB tanks | `tested` — latex by the command path, water through the **declared capability** (`fill water 1000` accepted), both reported back by the capability |
| the nine output slots | `tested` — AK reads the product out of them; AL empties them through a hopper into a furnace |
| `industrialforegoing:dryrubber` | `tested` — AK makes it, AL smelts it, R gives and reads it back |
| the `smelting dryrubber -> plastic` recipe | `tested` — AL: a furnace turns it into `industrialforegoing:plastic x1` and consumes the rubber |
| the machines' items carrying their contents | `tested` — AM (the unit: latex, water, FE); the extractor carries its tank and bar by the same `block_drops` path |
| the augments on both machines | `ported, not exercised in game` — both seat through the same `use_item_on` path the condensator's phases M–Q prove, and the unit's arithmetic is unit-tested (the efficiency bar, the speed tick); no phase seats one in either machine |
| a GUI screen, redstone control, a comparator | `not ported` — gaps 1, 2, 7 |
| the jar's other machines (mycelial, conveyors, laser drills, the refinery, the sewage chain) | `not ported` — gap 9 |

### Deviations and gaps this slice adds

23. **The latex tank's fill face is closed on the unit.** Upstream's latex tank is fillable (with a
    latex validator); the pin's `ModFluidTanks` has no per-tank fluid filter and
    `native_fluid_insert` fills a mod block's tanks with any water/lava it is handed into *any*
    input tank holding that fluid or none — so a water fill could land in the latex tank. The
    latex tank therefore declares no fill face and the water tank is the only input: nothing can be
    inserted into the latex tank at this pin anyway, because a mod fluid has no insert path at all.
    `/industrialforegoing fluid` writes it, as slice 5's chamber's tank is written.
24. **The break roll is the level's own random, with a harness override.** `breakChance` is rolled
    against `level.random.nextDouble()` (`LevelRef::with_random`), exactly as upstream. Because an
    0.01 chance needs ~800 operations to consume one log (about half an hour of game time),
    `/industrialforegoing roll <pos> <0..1>` pins the next operation's roll, and
    `/industrialforegoing extraction <pos> <hits>` sets the shared counter — the only way the
    eighth-hit path can be asserted in a bounded run. Both are OP-level harness controls, like
    `energy`/`progress`.
25. **The hit counter is in memory, per position and dimension.** Upstream's
    `FluidExtractorTile.EXTRACTION` is a static map keyed by dimension type, chunk and position, and
    it is not saved either; the port keeps the same map, keyed by dimension id and position, and a
    restart resets it as upstream's does.
26. **The extractor keeps extracting from the stripped log.** After the eighth hit the block
    becomes a stripped log, which `#minecraft:logs` still names, so the `default` recipe answers it
    at 1 mB an operation — upstream's behaviour with the same data, and phase AI reads exactly that
    (`recipe industrialforegoing:fluid_extractor/default` after the strip). Not a defect: it is what
    the jar's own recipes do.


## Slice 7 — the laser drill and its own ore recipe type (0.2.7, 2026-11-22)

**The slice: gap 9's "the laser drills"** — the family the 0.2.6 report named as the next one, and
the surface `industrialforegoingsouls` is blocked on (`blocked(missing-parent-recipe-type:
industrialforegoing:laser_drill_ore)`, HANDOVER §9g/§9h). Its jar carries **one** `laser_drill_ore`
file (echo shard), and it ships no recipe type: ours is what it loads under. The jar's own
`recipe/laser_drill_ore/` holds 42 files; ten name an output this package or vanilla has (coal,
diamond, emerald, lapis, nether quartz, redstone, glowstone, ancient debris, raw iron, raw gold) and
the other 32 name other mods' ores. Tier **machines** (ledger): two block entities, one item
container, one FE buffer, one recipe type and commands — no renderer, no entities.

### Upstream (jar `industrialforegoing-1.21-3.6.39.jar`; source `Buuz135/Industrial-Foregoing`
### `ce2852db`, Titanium `e53e869`, read for behaviour, clones deleted)

| upstream | behaviour | what the port carries |
|---|---|---|
| `LaserDrillBlock` | `Properties.ofFullCopy(IRON_BLOCK)`, `RotationType.SIX_WAY`, `TAB_RESOURCE` | block + item, `facing` (six values), iron-block template |
| `LaserDrillTile` (`IndustrialAreaWorkingTile(BEHIND)`) | a 50-tick bar counting **down**; at zero `work()`; `WorkAction(1, 1000)` when a laser base is in the cube two blocks along the opposite of `facing` and the buffer holds 1,000 FE, else `WorkAction(1, 0)`; the speed augment falls the bar faster (from the second tick), the efficiency one shortens it | the tick, the target scan, the queued advance, the buffer |
| `OreLaserBaseBlock` | `ofFullCopy(IRON_BLOCK)`, no rotation, `TAB_RESOURCE` | block + item, state-free blockstate |
| `OreLaserBaseTile` | a 100-tick bar **rising**, advanced only by the drill; at the top `onWork()`: every recipe whose **first** matching rarity passes depth + biome-tag + dimension-type filters is a weighted candidate; weight = rarity weight + 8 per lens slot holding the catalyst; `WeightedRandom` picks one; one stack into the 15 output slots; six lens slots, every face mode `NONE`; **no** FE of its own | the bar, the filters, the weighted pick, the six + fifteen slots |
| `LaserDrillOreRecipe` (+ `ModuleCore.LASER_DRILL_TYPE`/`_SERIALIZER`) | `output` (`SizedIngredient`: item or `#tag` + count), `catalyst` (an `Ingredient`), `rarity[]` (`biome_filter`, `dimension_filter`, `depth_min/max`, `weight`), optional `entity_data` | the recipe type + read-only serializer (API 36, as the chamber's and the extractor's), the ten decoded rules |
| `LaserDrillRarity.getValidRarity` | the **first** rarity whose depth band contains `miningDepth`, whose dimension-type filter passes and whose biome-tag filter passes | `laser::Rarity::matches`, `OreRecipe::rarity_for` |
| configs | drill `maxProgress` 50, `powerPerOperation` 1000, `maxStoredPower` 10000; base `maxProgress` 100, `catalystModifier` 8 | the constants |

The book (`patchouli …/ore_laser_base.json`) says it: *"Each ore that can be produced has a weight
based in the biome the machine is placed in and the depth the machine is configured to mine in."*
The pin expresses all three filters — `LevelRef::dimension_type`, `LevelRef::biome_at`,
`LevelRef::biome_in_tag` — so the port implements the jar's rule, not a stand-in.

### The brief's "the ore the base sits on", resolved

The brief's assertion reads "the ore the base sits on"; the jar's rule is **biome + depth +
dimension**, and the base *never* reads the block under it. The pin can read the biome's tags, so the
faithful rule ships and the e2e's counterfactual is the **End's own biome** (no recipe valid), not
the support block: the base sits on the same stone floor in both legs. Recorded here instead of
quietly changing the mechanic.

### TDD, in order

1. **Red** (`src/laser.rs`, 14 rules as tests with `todo!()` bodies; `sdk-test-red-slice7.log`):
   `test result: FAILED. 106 passed; 14 failed`, every failure `not yet implemented`, e.g.
   `laser::tests::the_drill_bar_falls_one_a_tick_and_charges_the_base_at_zero … panicked at
   src/laser.rs:231:9: not yet implemented: true Augments { speed: 1, efficiency: 1.0 }`.
2. **The rules** (`src/laser.rs`, a fourth pure module — `runtime.rs` stays byte-identical, which
   `verify-sdk-package.py` checks): `Filter` (the jar's empty-whitelist rule), `Rarity`, `OreRecipe`,
   `candidates` (weights with the lens bonus), `pick` (the weighted draw), `Drill` (bar down, 1,000 FE
   a charge, speed one tick late, efficiency bar), `Base` (bar up, `floor(100 × efficiency)`).
3. **Glue red** (`src/laserdrill.rs`, 9 tests; `sdk-test-red-slice7-glue.log`): **122 passed, 9
   failed** — `not yet implemented` in the declarations and shapes, plus the engine registration test
   (the `todo!()` `declare` refused the package). Then the glue: declarations, the recipe table
   (decoded once per table identity), the six-way placement, the tick, the pending advance queue, the
   readouts, the setters, the carry/clamp. Green **131**.
4. **Content** (50 files) with `tools/assemble_laser.py` (`--check`), and `verify_content.py`'s two
   new families plus two selftest cases. Green **134**.

### In game, phases BA–BH (`evidence/industrialforegoing-e2e/e2e-launcher.log`)

| phase | what it asserts | the value it read |
|---|---|---|
| BA | the base and the drill are placed (the drill from its item while the placer looks down, `SIX_WAY`) and the drill's working area finds the base; the base reads its own table | `facing up`, `target [232, 101, 0]`, `recipes 10/10`, `depth 101`, `dimension minecraft:the_end`, `biome minecraft:the_end`, `recipe none` |
| BB | a mountain biome makes the emerald recipe the only match | `biome minecraft:jagged_peaks`, `recipe industrialforegoing:laser_drill_ore/emerald_ore`, `weight 1` |
| BC | a lime lens in a lens slot adds the catalyst modifier | `lens industrialforegoing:lime_laser_lens`, `weight 9`; back to `weight 1` after the lens is taken out |
| BD | one completed base bar, fed 10,000 FE: the recipe's ore and the charge | `output minecraft:emerald_ore x1`, `9000/10000 FE`, base `progress 0/100` |
| BE | **the counterfactual**: the same charge in the End's own biome | `recipe none`, the output unchanged, `8000/10000 FE` (the drill still pays) |
| BF | a second drill placed from its item while looking east | `facing west` |
| BG | **the add-on's own file and biome tag**, loaded as its package ships them | the pack `[file/if-souls-surface (world)]` enabled, `recipes 11/11`, then `biome minecraft:deep_dark`, `depth 0`, `recipe industrialforegoingsouls:laser_drill_ore/echo_shard`, and one operation yields `minecraft:echo_shard x1` |
| BH | a broken base drops itself and its slots; its item keeps the bar and the depth | `drops {ore_laser_base: 1, emerald_ore: 1, echo_shard: 1}`; placed back at `progress 40/100`, `depth 7`, `output empty` |

The transcript's own lines:

```
== BA: the ore base resolves no ore in the End's own biome, and the drill sees it ==
  Laser Drill at [232, 102, 0]: 0/10000 FE, progress 44/50, target [232, 101, 0], augments speed 1 efficiency 1.00, facing up, t=4079
  Ore Laser Base at [232, 101, 0]: progress 0/100, depth 101, biome minecraft:the_end, dimension minecraft:the_end, recipe none, weight 0, recipes 10/10, lens empty, output empty, augments speed 1 efficiency 1.00, t=4084
== BB: a mountain biome makes the emerald recipe the only match ==
  Ore Laser Base at [232, 101, 0]: progress 0/100, depth 101, biome minecraft:jagged_peaks, dimension minecraft:the_end, recipe industrialforegoing:laser_drill_ore/emerald_ore, weight 1, recipes 10/10, …
== BC: a lime lens in a lens slot adds the catalyst modifier ==
  … weight 9, recipes 10/10, lens industrialforegoing:lime_laser_lens, …
  weight 1 -> 9 with a lime lens, back to 1 after
== BD: one completed base bar makes the recipe's ore for the drill's 1,000 FE ==
  … 9000/10000 FE, progress 43/50, target [232, 101, 0], …
  … output minecraft:emerald_ore x1, …
  9000 FE left, minecraft:emerald_ore x1, bar 0/100
== BE: the counterfactual — the End's own biome, the same charge, nothing mined ==
  … 8000/10000 FE … recipe none … output minecraft:emerald_ore x1 …
== BF: a drill placed from its item while looking east faces west ==
  Laser Drill at [236, 101, 0]: 0/10000 FE, progress 42/50, target none, …, facing west, t=4208
== BG: the add-on's own laser_drill_ore recipe loads under this package's type ==
  There are 2 data pack(s) enabled: [vanilla (built-in)], [file/if-souls-surface (world)] / There are no more data packs available
  … recipe none, …, recipes 11/11, …
  … recipe industrialforegoingsouls:laser_drill_ore/echo_shard, weight 1, recipes 11/11, …
  … output minecraft:emerald_ore x1, minecraft:echo_shard x1, …
  11/11 recipes; the add-on's industrialforegoingsouls:laser_drill_ore/echo_shard ran: minecraft:echo_shard x1
== BH: a broken base drops itself and its slots, and its item keeps the bar ==
  break: {"block":"minecraft:air","drops":{"industrialforegoing:ore_laser_base":1,"minecraft:echo_shard":1,"minecraft:emerald_ore":1},"picked_up":{}}
  Ore Laser Base at [232, 101, 0]: progress 40/100, depth 7, …, output empty, …
```

**The add-on count: 1/1.** `industrialforegoingsouls` carries exactly one `laser_drill_ore` recipe
(echo shard); its file loads under this package's type (the table moves 10 → 11) and it **runs** when
its own biome tag says so — the surface its `blocked(missing-parent-recipe-type:
industrialforegoing:laser_drill_ore)` row named.

**Fail-capable, three ways, all `EXIT:1`:** the control leg (the same Nightly, no package) stops at
its first `give` (`FAIL: the machine item did not register`); `SELFTEST=1` flips phase B
(`FAIL: the water is 200, expected 201`); and **`SELFTEST=laser`** — this slice's own — flips BD's
charge (`FAIL: the drill's buffer after one charge (10,000 - 1,000 FE) is 9001, expected 9000`).
Phases BE (the End's own biome), BH (the drops) and the "recipe none" reads are in-run
counterfactuals. `check-e2e-logs.py industrialforegoing-e2e --strict` reads **8/8**.

### Upstream defects fixed

1. **The two machines' loot tables could never drop them.** The jar's pool is
   `"conditions": [{"condition": "minecraft:survives_explosion"}]`; the engine's condition parser
   reads a condition object's `type` (26.3's shape), so the object's kind is empty and the pool is
   skipped — measured: a base broken with two ores in it dropped the ores and **not itself**
   (probe, 2026-11-22). The package's other eight machines already use a pool-level
   `"condition": {"type": "minecraft:survives_explosion"}`, which the engine does not read (an
   unconditional self-drop); the two new tables are written in that shape, and phase BH asserts the
   drop. A user notices that an ore base or a laser drill can be picked up again.
2. **The jar's `output` is an ingredient object** (`{"item": …}` / `{"tag": …}`), and the pin's
   `Host::recipe_ingredient` reads an object only for a NeoForge kind. The decode flattens
   `item`/`tag` to a bare id / `#tag` before asking (one in-game run showed `recipes 0/10` with ten
   files kept — the diagnosis is the red→green of `the_ingredient_forms_the_recipe_files_use_are_all_read`).
   This is what makes a **foreign** pack's ore file (`catalyst: {"item": …}`, exactly as the jar
   writes it) load, which the add-on leg proves.

### Deviations and gaps this slice adds

27. **The ore is chosen by biome tags + depth + dimension, not by the support block** — the jar's own
    rule (the book above), expressed with the pin's `biome_at`/`biome_in_tag`/`dimension_type`. The
    brief's "the ore the base sits on" is read as the ore its place resolves; the counterfactual is
    the End's own biome.
28. **`entity_data` recipes are left out of the table.** `LaserDrillOreRecipe.entity_data` gates a
    recipe on nearby entities of a kind (the jar uses it for mob-derived ores); this machine slice
    does not port entity matching, so such a file is skipped and the readout counts it on the
    `files` side (`recipes n/m`). None of the ten or the add-on's one uses it.
29. **32 of the jar's 42 ore recipes are not carried**: their outputs are other mods' ores
    (cinnabar, sodalite, fluorite, bitumen, ruby, niter, peridot, sapphire, draconium, yellorite,
    sulfur, arcane) or raw-material tags of metals no package here ships. A pack with those mods
    provides its own files and this type loads them.
30. **A broken base's slots drop as items, not inside the machine.** The engine drops a mod
    container's slots itself (`preRemoveSideEffects` → `Containers.dropContents`, measured), so the
    item's `block_entity_data` **strips `Items`** — carrying both would duplicate the contents. The
    bar, the depth and the augments still travel on the item (phase BH).
31. **The base accepts only the Efficiency augment** (`OreLaserBaseTile.canAcceptAugment`); its bar
    is advanced by the drill, so Speed has nothing to move. The drill takes both. The engineering of
    the arithmetic is the shared `runtime::Augments`, and no phase seats one on either machine (the
    condensator's M–Q cover the component and the seat).
32. **`miningDepth` is set by `/industrialforegoing depth`** — upstream's GUI edit box. It starts at
    the base's own Y (and the `-100` sentinel resets it there), as `setChanged` does.
33. **No GUI screen or tooltip** (gap 1): the readouts are the commands, as for the other
    machines. No comparator, redstone modes or config file (gaps 2, 7, 8).
34. **The output choice prefers `minecraft:` first** (`TagConfig.ITEM_PREFERENCE` upstream; this
    package ships no `TagConfig`), then the file's own order. Only matters for a tag output with
    more than one item; the ten recipes' tags hold one item each.
35. **The two new loot tables carry the package's `bonus_rolls`/`rolls` spelling.**
    `check_261_dialect.py` flags `"bonus_rolls": 0.0` and `"rolls": 1.0` on them exactly as it flags
    the eight tables carried before this slice; HANDOVER §9d.13 records those two fields as
    **unverified** ("no game has shown them to change behaviour; a flag is not a defect"), and phase
    BH reads the drop, so the slice keeps the package's shape rather than mixing two dialects.
36. **The era's per-slot limit is not expressible** (`SidedInventoryComponent.setSlotLimit(1)`): as
    with the chamber (deviation 20), the harness writes slots directly and a hopper could pile a
    stack in one; the matcher counts occupied slots, as upstream's does.

### Harness facts this slice paid for

- **`ctl messages` can return an older readout; `ctl logs` is complete within a session but does
  not carry a session after a relaunch** (measured with markers: both a before- and an
  after-relaunch `/say` vanished from `ctl logs`, while `ctl messages` held only the new session's
  chat). The readout helper therefore takes the live window after a relaunch and the log before it.
- **`grep -m1` in a chat window reads the oldest line of the window**: the chamber's AC leg read a
  stale 1,000 mB tank. Every helper now takes the newest matching line and waits for a *new* one.
- **A one-cell `/fillbiome` does not move `LevelReader.getBiome`**: the biome zoom averages the
  four surrounding cells, so the whole 16×16×16 box is filled. A single cell reads back
  `minecraft:the_end`.
- **`/reload` discovers and enables a datapack added while the game runs, but not its biome tag**:
  the level's biome tag table is built at world load, so the add-on leg writes the pack and reopens
  the world (its recipe would load either way; its tag needs the reload of the registry).
- **`look-at-block` refuses beyond vanilla reach and the pitch threshold is 40 degrees**: a placer
  five blocks up and one east aims steeply enough to place a `SIX_WAY` block `facing up` while
  staying out of the block being placed (two runs were lost to a 40-degree aim and to landing on the
  base).
- **A readout is not a product**: BD reads the base's `info` and the container, and BH reads both
  the drop set and the placed machine.

### Coverage (families this slice adds)

| family | coverage |
|---|---|
| `ore_laser_base` (block + item) | `tested` — BA places it from its item and reads it back; BH breaks it and reads `drops{ore_laser_base: 1}` |
| `laser_drill` (block + item), `SIX_WAY` placement | `tested` — BA places it from its item while looking down (`facing up`, target found); BF places a second while looking east (`facing west`) |
| `industrialforegoing:laser_drill_ore` (recipe type + serializer) | `tested` — BA reads `recipes 10/10`; BG loads a foreign file of the type and reads `11/11` |
| the ten carried ore recipes | `tested` — BB/BD (emerald, matched and run); the content rules assert the other nine's outputs, catalysts and depth bands |
| the biome-tag / depth / dimension-type filters | `tested` — BA (`none` in the End), BB (`emerald` in a mountain biome), BE (back to the End, `none`), BG (`deep_dark` at depth 0) |
| the weighted pick | `unit-tested` (`the_weighted_pick_follows_the_total_weight`); with one valid recipe in game the pick is that recipe |
| the lens catalyst weight (+8 a slot) | `tested` — BC: `weight 1` → `9` with a lime lens, back to `1` |
| the six lens slots / fifteen output slots | `tested` — BC writes a lens through `container.0`; BD/BG read the product from `container.6`/`7`; the face modes are a unit test |
| the drill's 1,000 FE a charge, bar and target | `tested` — BD: `9000/10000 FE`, base bar 0; BE: the same charge with no recipe still pays (`8000`) |
| the base's 100-tick bar | `tested` — BD forces 99 and the charge completes it; the arithmetic is `laser::Base` |
| the machines' items carrying their bar/depth | `tested` — BH: `progress 40/100`, `depth 7` on the placed base; the slots dropped separately |
| the containers' contents on a break | `tested` — BH: the emerald and the echo shard drop as items (the engine's own contents drop) |
| the augments on either machine | `ported, not exercised in game` — the base refuses Speed (glue), the drill seats both through the shared `use_item_on`; no phase seats one |
| `entity_data` recipes | `not ported` — deviation 28, none of the carried files uses it |
| the `fluid_laser_base` and the laser-drill fluid recipes | `tested` — slice 8 (phases BI–BM): the tank machine under the same drill, the ether recipe at depth 101 and not 300, 10 mB a bar in the declared tank, the drain through the capability and the chamber's 135 mB premium recipe; the lava recipe is `carried, not exercised` and oil is data (deviation 37) |
| GUI screens, redstone modes, comparator, config | `not ported` — gaps 1, 2, 7, 8 |

### The changelog for the 0.2.7 update

> Supersedes the closed 0.2.6 PR of this entry. **New: the laser drill and its ore base**, with their
> own recipe type `industrialforegoing:laser_drill_ore` (declared with its read-only serializer —
> the id an add-on's own files load under; `industrialforegoingsouls` is blocked on it). The drill is
> a `SIX_WAY` machine with a 10,000 FE buffer, a 50-tick bar and one charge of 1,000 FE per advance
> of the base's bar; the ore base has a 100-tick bar, a `miningDepth` (its own Y until `/depth`
> changes it), six lens slots and fifteen output slots, and picks a weighted ore by the biome tags
> and dimension type at that depth, with +8 weight a matching lens slot. Ten of the jar's 42 ore
> recipes ship (the ones whose ores vanilla or this package has); the other 32 name other mods'
> ores. Proven in game: the drill placed above the base faces up and finds it, the table reads
> 10/10 and resolves `none` in the End's biome and emerald at weight 1 in a mountain one, a lime
> lens raises it to 9, one completed bar yields `emerald_ore x1` for exactly 1,000 FE (and nothing
> when the biome does not match, while the FE is still spent), and the add-on's own
> `echo_shard` recipe — installed as its package ships it — loads under this type (11/11) and runs
> (`echo_shard x1`). Fixed: both machines' loot tables used the jar's condition shape, which the
> engine reads as an empty kind, so a broken machine dropped its contents but not itself; they use
> the package's 26.3 shape and BH reads the self-drop. A broken base drops its slots as items (the
> engine's own contents drop) and its item carries the bar and the depth. `src/runtime.rs` is
> unchanged, byte for byte; `src/laser.rs` is a fourth pure module.

## Slice 8 — the fluid laser base and `industrialforegoing:laser_drill_fluid` (0.2.8, 2026-11-22)

**The slice: slice 7's own coverage row** — *"the `fluid_laser_base` and the laser-drill fluid
recipes — `not ported` — a later slice (a tank machine and its own fluid type)"* — together with gap
9's *"the other laser bases"* and deviation 19's remaining sentence: *"`:pink_slime` and `:ether_gas`
still have no source (their machines are later slices)"*. Tier **machines** (ledger): one block
entity, one fluid tank, one lens slot, one recipe type and commands — **no FE of its own**, no
renderer, no entity work. It closes `:ether_gas`'s source and leaves `:pink_slime` the only declared
fluid with none.

### Upstream (jar `industrialforegoing-1.21-3.6.39.jar`; source `Buuz135/Industrial-Foregoing`
### `ce2852db`, read for behaviour, clone deleted)

| upstream | behaviour | what the port carries |
|---|---|---|
| `FluidLaserBaseBlock` | `Properties.ofFullCopy(IRON_BLOCK)`, no rotation, `TAB_RESOURCE` | block + item, the state-free blockstate, the iron-block template, the `resource` tab, the pickaxe entry, its loot table |
| `FluidLaserBaseTile` (`IndustrialMachineTile`) | a **20-tick bar rising**, advanced **only by a laser drill** (the drill's `isValidTarget` is any `ILaserBase`); at the top `onWork()` takes the **first file-order** recipe whose catalyst sits in the lens slot, whose first valid rarity answers depth/biome/dimension and whose optional entity gate passes; `fillForced` adds `output.amount`; **no energy component** (`EnergyStorageComponent(0, 4, 10)`) | the bar, the first-match rule, the tank fill, the shared drill queue |
| `SidedFluidTankComponent("output", 32000, …, Action.DRAIN)` | every face drains, none fills, the machine fills itself | `ModFluidTanks` — 32,000 mB, drain-only, contents in the block entity's own `fluids` compound |
| `SidedInventoryComponent("lens", …, 1, 0)` | one catalyst slot, every face mode `NONE` | `ModContainer` — one slot, no face reaches it |
| `LaserDrillFluidRecipe` (+ `ModuleCore.LASER_DRILL_FLUID_TYPE`/`_SERIALIZER`) | `output` (sized fluid), `catalyst` (Ingredient), optional `entity_data`, `rarity[]` | the recipe type + read-only serializer (API 36, as the chamber's, the extractor's and the ore base's), the jar's three files, the decode in `src/fluidbase.rs` |
| `LaserDrillRarity.getValidRarity` | the **first** rarity whose depth band holds `miningDepth`, whose dimension-type filter passes and whose biome-tag filter passes | `fluidlaser::FluidRecipe::rarity_for`, reusing slice 7's `laser::Filter` |
| `entity_data` | a living entity of the named kind with health > **5** in the 3×3×3 box (one below to two above); its `data` must be a subset of the entity's NBT; the match takes **5** health | `EntityGate`, `data_matches`, `level.entities_in` + `host.living` + `entity.hurt(…, "minecraft:generic", 5.0, …)` |
| configs | `maxProgress` **20**, tank **32,000 mB**, entity minimum health 5, damage 5 | the constants (`the_constants_are_the_jars_own`) |

`FluidLaserBaseConfig`: the bar's 20 ticks and `catalystModifier` do **not** apply here — the fluid
base has no weighted pick (the ore base's weight is `laser`-side), so the jar's `catalystModifier` is
not in this machine's tick.

### The brief's assertion, corrected from the artefact

The brief asks for "a biome the **ether** recipe names" and a counterfactual that is "the End's own
biome". The jar's `laser_drill_fluid/ether.json` names **no biome**: its `biome_filter` whitelist and
blacklist are both empty (every biome), its depth band is the whole world (−64…256), and its gate is
`entity_data` on a nearby `minecraft:wither`. The two files that do name a place are **lava** (the
Nether, depth 5–20) and **oil** (ocean/desert, depth 20–60), and oil's output is
`pneumaticcraft:oil` — another mod's fluid key, which a standalone package cannot declare, so the
game keeps the file and this table counts it on the `files` side (`recipes 2/3`).

So the in-game leg is the **same box, same purple lens, same charge**, differing only in the thing
that decides: **no wither → `recipe none`, tank empty, the drill still pays 1,000 FE** (phase BI); a
wither → the ether recipe and 10 mB into the declared tank (BJ); and **the depth band** is the
differential inside BJ — with the wither present, `/depth 300` (outside 256) reads `recipe none` and
`/depth 101` reads the ether recipe, with no FE spent between the two reads. The biome half of the
rarity filter is exercised by slice 7's phases BA/BB/BE on the ore base, which shares
`laser::Filter`; no shipped fluid recipe has a biome whitelist that this package can produce
(deviations 37–38).

### TDD, in order

1. **Red** (`src/fluidlaser.rs`, `choice`, `Tank::fill`, `Base::advance` and `data_matches` back at
   `todo!()`; `sdk-test-red-slice8.log`): **142 passed, 6 failed**, each `not yet implemented` —
   e.g. `fluidlaser::tests::the_first_recipe_whose_catalyst_rarity_and_gate_pass_is_the_one_used …
   panicked at src/fluidlaser.rs:106:5: not yet implemented`, and
   `the_tank_adds_its_fluid_up_to_the_capacity … src/fluidlaser.rs:137:9`.
2. **The rules** (`src/fluidlaser.rs`, a **fifth** pure module — `runtime.rs` stays byte-identical,
   which `verify-sdk-package.py` checks): `EntityGate`, `FluidRecipe` (`catalyst_matches`,
   `rarity_for`), `choice` (file order, catalyst, first valid rarity, gate), `Tank` (32,000 mB, the
   same-fluid clamp), `Base` (20 ticks, `floor(20 × efficiency)`), `data_matches` (the `entity_data`
   subset). Eight tests.
3. **The glue** (`src/fluidbase.rs`): the declarations (block entity type, drain-only tank, lens
   slot, Part), the recipe table decoded once per table identity (as the chamber's and the
   extractor's), the drill's queued advance, `on_work` (the first match, the entity gate, the 5
   damage, `fillForced`), the saved compound, item carry/clamp, the readout and the setters. Five
   glue tests: `the_base_declares_one_lens_slot_reachable_from_no_face`,
   `the_tank_is_drain_only_and_thirty_two_thousand_mb`,
   `the_tank_round_trips_through_the_saved_compound`,
   `a_broken_base_carries_its_tank_and_not_its_lens`,
   `a_placed_base_clamps_what_its_item_carried`.
4. **`src/laserdrill.rs`** now targets **either** laser base (`isValidTarget` = any `ILaserBase`):
   the advance queue is shared, so one drill charges an ore base or a fluid base with the same
   1,000 FE a step.
5. **Content** (16 files) with `tools/assemble_fluidlaser.py` (`--check`), and
   `verify_content.py`'s new family (`the_fluid_laser_base_and_its_fluid_recipes_are_carried`) plus
   two selftest mutations.

Green: **148 passed, 0 failed** (`sdk-test.log`, `Compiling industrialforegoing v0.2.8`).

### In game, phases BI–BM (`evidence/industrialforegoing-e2e/e2e-launcher.log`)

| phase | what it asserts | the value it read |
|---|---|---|
| BI | the fluid base under its own drill, purple lens, depth 101, a charged bar, **no wither in the box** | `target [240, 101, 0]`; `tank empty 0/32000 mB`, `capability empty 0 mB`, `recipe none`, `recipes 2/3`; the drill `9000/10000 FE` (the charge still cost it 1,000) |
| BJ | a **NoAI wither in the box**, then the **depth band** as the differential, then one completed bar | at depth 300 `recipe none`; at depth 101 `recipe industrialforegoing:laser_drill_fluid/ether`; then `tank industrialforegoing:ether_gas 10/32000 mB`, `capability industrialforegoing:ether_gas 10 mB`, drill `8000/10000 FE` |
| BK | a second completed bar adds the same amount | `tank … 20/32000 mB`, drill `7000/10000 FE` |
| BL | the tank drains through the **declared capability** | `/drain 10` → tank 20 → 10, capability 10 |
| BM | the chamber runs the one carried recipe that names ether gas | `supreme_machine_frame`: 135 mB of `industrialforegoing:ether_gas` + the eight items → `machine_frame_supreme x1`, ether 0, items 0 |

The transcript's own lines:

```
== BI: the fluid base with no wither answers no recipe, and the charge still costs FE ==
  Laser Drill at [240, 102, 0]: 9000/10000 FE, progress 43/50, target [240, 101, 0], …, facing up, t=4693
  Fluid Laser Base at [240, 101, 0]: tank empty 0/32000 mB, capability empty 0 mB, progress 0/20, depth 101, biome minecraft:deep_dark, dimension minecraft:the_end, recipe none, recipes 2/3, lens industrialforegoing:purple_laser_lens, augments speed 1 efficiency 1.00, t=4704
  2/3 recipes, none without a wither, tank 0 mB, 9000 FE
== BJ: a wither in the box makes the ether recipe, and one bar fills the tank ==
  Fluid Laser Base at [240, 101, 0]: tank empty 0/32000 mB, …, depth 300, …, recipe none, recipes 2/3, …, t=4728
  Fluid Laser Base at [240, 101, 0]: tank empty 0/32000 mB, …, depth 101, …, recipe industrialforegoing:laser_drill_fluid/ether, recipes 2/3, …, t=4734
  depth 300: no recipe; depth 101: the ether recipe
  Laser Drill at [240, 102, 0]: 8000/10000 FE, progress 43/50, target [240, 101, 0], …, t=4750
  Fluid Laser Base at [240, 101, 0]: tank industrialforegoing:ether_gas 10/32000 mB, capability industrialforegoing:ether_gas 10 mB, progress 0/20, depth 101, …, recipe industrialforegoing:laser_drill_fluid/ether, recipes 2/3, lens industrialforegoing:purple_laser_lens, …, t=4755
  industrialforegoing:laser_drill_fluid/ether: 10 mB, capability 10 mB, 8000 FE
== BK: a second bar adds ten more mB to the same tank ==
  tank 20/32000 mB of industrialforegoing:ether_gas      (drill 7000/10000 FE)
== BL: the tank drains through the declared capability ==
  drained 10 mB; tank and capability both read 10 mB
== BM: the chamber runs the one carried recipe that names ether gas ==
  Dissolution Chamber at [220, 101, 0]: 3550/10000 FE, input industrialforegoing:ether_gas 135/8000 mB, …, recipe industrialforegoing:dissolution_chamber/supreme_machine_frame, items 8, recipes 23/23, capability industrialforegoing:ether_gas 135 mB, …, t=4850
  … input empty 0/8000 mB, progress 0/0, recipe none, items 0, …, t=4866
  135 mB of ether gas and eight items -> industrialforegoing:machine_frame_simple x1, machine_frame_advanced x1, machine_frame_supreme x1
EXIT:0
```

**Fail-capable, three ways, all `EXIT:1`:** the control leg (the same Nightly, no package) stops at
its first `give` (`FAIL: the machine item did not register`); `SELFTEST=1` flips phase B
(`FAIL: the water is 200, expected 201`); and **`SELFTEST=fluid`** — this slice's own — flips BJ's
ether count (`FAIL: the ether one bar yields is 11, expected 10`) after the whole scenario has run.
BI is the in-run counterfactual (the same machine and lens with no wither), and BJ's depth 300 read
is the second (the same box and wither, only `miningDepth` changed). All four logs end with their
own exit status; `check-e2e-logs.py industrialforegoing-e2e --strict` reads **9/9**.

### Coverage (families this slice adds)

| family | coverage |
|---|---|
| `fluid_laser_base` (block + item) | `tested` — BI places it from its item under a drill and reads it back; the item carries the tank on a break (`a_broken_base_carries_its_tank_and_not_its_lens`, clamped) |
| `industrialforegoing:laser_drill_fluid` (recipe type + serializer) | `tested` — BI reads `recipes 2/3` (three files kept, two decodable) and BJ resolves `…/ether`; the file-count side is asserted |
| the **ether** recipe (10 mB, purple lens, entity gate) | `tested` — BI (no wither, none) → BJ (wither, 10 mB) |
| the **lava** recipe (100 mB, orange lens, Nether 5–20) | `tested` in the Nether — slice 10, phases CJ/CK/CL: the End refuses it at depth 11, the Nether refuses it at depth 0 and runs it at 11 (100 mB, capability 100 mB, 1,000 FE) |
| the **oil** recipe (50 mB, black lens, ocean/desert 20–60) | `carried as data, not in the table` — `pneumaticcraft:oil` is another mod's fluid key; the game keeps the file, the decode leaves it out (`recipes 2/3`) |
| the depth band | `tested` — BJ: depth 300 → `none`, depth 101 → ether, the wither present in both |
| the biome filter | `ported, not exercised for this type` — the ether file names no biome; the shared `laser::Filter` is exercised by the ore base's BA/BB/BE |
| the entity gate (`entity_data`, health > 5, 5 damage) | `tested` — BJ/BK (a NoAI wither keeps the recipe valid over two bars); the health threshold and the damage are unit-tested |
| the 32,000 mB drain-only tank / declared capability | `tested` — BJ reads `10/32000 mB` and `capability … 10 mB`; BL drains 10 out through the capability; SC/`/fill` refusal is the pin's rule (deviation 38) |
| the one lens slot / no FE of its own | `tested` — BI writes the lens through `/item replace block … container.0`; BD/BJ show the drill pays and the base's `info` has no FE field |
| the shared drill (one drill, two base kinds) | `tested` — BI's drill targets `[240, 101, 0]` (a fluid base) where slice 7's phases targeted an ore base |
| the fill path (`/industrialforegoing fluid`) | `tested` — BM writes the chamber's 135 mB of `:ether_gas`; the fluid base's own tank is filled by the machine, not by a command |
| the augments on the fluid base | `ported, not exercised in game` — it seats through the shared `use_item_on`; `Base::advance` scales with efficiency (unit test), no phase seats one |
| a GUI screen, redstone modes, comparator, config | `not ported` — gaps 1, 2, 7, 8 |

### Deviations and gaps this slice adds

37. ~~**The fluid type's place filter is proven for depth, not for dimension or biome.**~~ **Closed for
    depth and dimension in 0.2.10 (slice 10).** The Nether leg (CJ/CK/CL) runs the lava recipe in
    its own dimension at depth 11, refuses it at depth 0 in the Nether and refuses it at depth 11 in
    the End; the only arm still unexercised *for this type* is the biome whitelist, which no
    standalone file of the type names (ether and lava both whitelist nothing). The shared
    `laser::Filter`'s biome arm stays exercised by the ore base (BA/BB/BE).
38. **The tank is filled by the machine only.** As with every tank at this pin, `native_fluid_insert`
    takes water and lava only, so a mod fluid cannot be inserted; the machine's own `fillForced` is
    the fill path and the tank is `Action.DRAIN` on every face, as upstream. `/industrialforegoing
    fluid` writes a *chamber* or *unit* tank for the e2e, never this one — BL proves the drain side
    through the declared capability.
39. **`oil` stays in the package as data.** Its file is the jar's own, the game loads it under this
    type (`3` files kept), and the decode leaves it out because this package declares no
    `pneumaticcraft:oil` key — a pack that ships PneumaticCraft gets its file decoded, since the
    decode asks the game's own fluid registry. The readout counts it on the `files` side.
40. **The `entity_data` gate damages the entity, and `NoAI` keeps it alive.** The match takes 5
    health per operation; the e2e's wither is `NoAI`/`Silent`/`PersistenceRequired` so it stays in
    the box for two bars. `data` is compared as a JSON subset of the entity's saved compound
    (numbers by value), which is what the jar's `entityData.data` does with an empty object.
41. **No weighted pick.** The jar's *ore* base weights candidates; the fluid base takes the first
    file-order match. The port implements the fluid rule and does not reuse the ore base's weights
    (`the_first_recipe_whose_catalyst_rarity_and_gate_pass_is_the_one_used`).

### The changelog for the 0.2.8 update

> Supersedes the closed 0.2.7 PR of this entry. **New: the Fluid Laser Base and its own recipe type**
> `industrialforegoing:laser_drill_fluid` (declared with its read-only serializer). It is the tank
> machine the same laser drill charges: no FE of its own, a 20-tick bar advanced only by the drill
> (which now targets either laser base), one lens slot, and a 32,000 mB drain-only tank reported
> through the declared fluid capability. At the top of the bar the first file-order recipe whose
> catalyst is in the lens slot, whose first valid rarity answers the biome tags, dimension type and
> mining depth, and whose optional nearby-entity gate passes fills the tank. The jar's three files
> ship — lava (the Nether, depth 5–20), a pack's oil (ocean/desert, 20–60; kept as data because its
> fluid key belongs to another mod) and this mod's **ether gas** (every biome and depth, gated on a
> nearby wither) — which gives `industrialforegoing:ether_gas` a source. Proven in game: with the
> drill charged above it and no wither the base answers no recipe and leaves the tank empty while
> the drill still pays 1,000 FE; with a wither in the box it resolves the ether recipe at depth 101
> and not at 300, one completed bar puts 10 mB into the tank the declared capability reports, a
> second bar adds ten more, the tank drains through that capability, and the dissolution chamber
> runs its one carried recipe naming ether gas (the supreme machine frame, 135 mB) to the product.
> `src/runtime.rs` is unchanged, byte for byte; `src/fluidlaser.rs` is a fifth pure module. Only
> `:pink_slime` is now a declared fluid with no source.

## Slice 9 — the mob slaughter factory and the pink slime set (0.2.9, 2026-11-23)

**The slice: the port's own deviation 19** — *"`:pink_slime` is the only declared fluid with no
source — its machine is a later slice"* — together with **deviation 21** — *"The output tank is inert
with the carried recipes. No recipe this package carries has an `outputFluid` (the jar's only one is
`pink_slime_ball`, whose input item this slice does not ship)"*. The machine is the **Mob Slaughter
Factory**: it kills a mob in the block behind it for 400 FE and fills a meat tank and a **pink slime
tank** from its health, so `:pink_slime` gets its source; shipping the `pink_slime` item makes the
jar's only `outputFluid` recipe carryable, which is the one carried exercise of the chamber's output
tank. Tier **machines** (ledger): one block entity, two fluid tanks, one FE buffer, a server tick and
an entity scan — no renderer, no dimension work, no new recipe type.

### Upstream (jar `industrial-foregoing-1.21-3.6.39.jar`; source `Buuz135/Industrial-Foregoing`
### `ce2852db`, clone deleted after the findings)

| upstream | behaviour | what the port carries |
|---|---|---|
| `SlaughterFactoryBlock` | `Properties.ofFullCopy(IRON_BLOCK)`, `RotationType.FOUR_WAY`, `TAB_AG_HUS` | block + item, `subfacing` (four values), the iron-block template, a new `ag_hus` item group, the pickaxe entry, a 26.3 loot table |
| `SlaughterFactoryTile extends IndustrialAreaWorkingTile(BEHIND, acceptsRangeUpgrades = true)` | a bar **counting down** from `maxProgress` 100; at zero `work()`: with ≥ 400 FE, the first alive, not permanently invulnerable **Mob** in `RangeManager(BEHIND).getBox().expandTowards(0, 2, 0)` is `remove(KILLED)`; the tanks gain `animal ? (int)health : (int)health*20` (meat) and `animal ? (int)(health*20) : (int)health` (pink slime); 400 FE is spent; `WorkAction(0.2f, 400)` → the bar rests at `floor(bar * 0.2)` | `src/slaughter.rs` (the rules) and `src/mobslaughter.rs` (the tick, the scan, the kill, the two tanks) |
| two `SidedFluidTankComponent`s (`"meat"`, `"pink_slime"`, 8,000 mB each, `Action.DRAIN`, one validator per fluid) | every face reads/drains, none fills; the machine fills them itself | `Registrar::block_fluids` with two drain-only tanks; the contents in the block entity's own `fluids` compound, meat first |
| `EnergyStorageComponent(maxStoredPower = 10,000, 10, 20)` | unlimited IO up to capacity | `ModEnergyBuffer`, the amount the compound's `energy` int |
| `ModuleCore.PINK_SLIME_ITEM`/`PINK_SLIME_INGOT`, `PINK_SLIME_BLOCK` (`new PinkSlimeBlock(… friction(0.8F).sound(SLIME_BLOCK).noOcclusion())`, a `SlimeBlock`) | two plain items and a bouncy block | the two items, the block on the `minecraft:slime_block` template with `friction 0.8`, their textures/models/definitions, the blockstate, the loot table and the jar's `c:ingots/pink_slime` / `c:block/storage_blocks/pink_slime` |
| `pink_slime_block` (3×3) and `pink_slime` (shapeless, 9) | the block packs and unpacks | both recipes, re-spelled for 26.3 |
| `dissolution_chamber/pink_slime_ball` | **300 mB pink slime + a glass pane → 1 pink slime + 150 mB `minecraft:water`**, 200 ticks | the recipe (`outputFluid`), the first carried one |
| `dissolution_chamber/pink_slime_ingot` | 1,000 mB pink slime + 2 iron + 2 gold → 1 ingot, 300 ticks | the recipe |

`SlaughterFactoryConfig`: `maxProgress` 100, `powerPerOperation` **400**, `maxStoredPower` 10,000,
`maxMeatTankSize` 8,000, `maxPinkSlimeTankSize` 8,000 — the values the game uses (the jar's
`FluidExtractorConfig` comments lied once; these are read from the code).

### The brief's assertion, corrected from the artefact (again)

The brief says the no-mob counterfactual leaves *"`tank empty`, FE still spent"*. The artefact says
otherwise: `work()` answers `WorkAction(1f, 0)` when there is no mob — `onFinishWork` then extracts
**0** FE — so the port asserts **FE unchanged** (phase CB). The in-game run reads it: 5,000 FE in,
5,000 FE out, tanks empty, the bar back near full. Recorded here instead of changing the mechanic.

### TDD, in order

1. **Red** (`src/slaughter.rs`'s eight rules and `src/mobslaughter.rs`'s nine glue tests with
   `yield_for`, `Factory::tick`, `Factory::rest`, `tanks`, `behind`, `animal_category`, `read_tanks`,
   `write_tanks`, `carried_patch` and `clamp_patch` at `todo!()`; `sdk-test-red-slice9.log`):
   **149 passed, 17 failed**, every failure `panicked at src/… not yet implemented` — e.g.
   `slaughter::tests::a_cow_gives_ten_meat_and_eighty_slime`,
   `slaughter::tests::a_villager_gives_twenty_slime_and_four_hundred_meat`,
   `mobslaughter::tests::the_factory_declares_two_eight_thousand_mb_tanks`.
2. **The rules** (`src/slaughter.rs`, a **sixth** pure module — `runtime.rs` stays byte-identical,
   which `verify-sdk-package.py` checks): `Victim`, `Yields`, `Factory` (the bar down, the 400 FE, the
   two tanks with their clamps, the rest at `floor(bar * 0.2)`, the speed augment one tick late and
   the efficiency bar) and `yields_for` — the jar's **two different casts**, both pinned with a
   fractional health: an animal's slime is `(int)(health * 20)` while a non-animal's meat is
   `(int)health * 20`, so 9.7 gives 194 and 19.7 gives 380.
3. **The glue** (`src/mobslaughter.rs`): the declarations (block entity type, buffer, two tanks, the
   Part, the item Part), the entity scan (`LevelRef::entities_in` + `Host::mob` for vanilla's `Mob`,
   `LivingRef::alive`/`health`, `EntityRef::permanently_invulnerable`), the kill
   (`EntityRef::remove(KILLED)` — vanilla's removal, no loot and no experience, as upstream), the two
   tanks in the saved compound, the item carry/clamp, the readout and the setters.
4. **Content** (39 files) with `tools/assemble_slaughter.py` (`--check`), and `verify_content.py`'s
   new family plus five selftest mutations.

Green: **166 passed, 0 failed** (`Compiling industrialforegoing v0.2.9`).

### In game (phases BN and CA–CI; `evidence/industrialforegoing-e2e/e2e-launcher.log`)

| phase | what it asserts | the value it read |
|---|---|---|
| BN | the chamber's **`outputFluid`** recipe: 300 mB of pink slime and a glass pane, 200 ticks | `recipe …/pink_slime_ball` → output slot `pink_slime x1`, **`output minecraft:water 150/16000 mB`**, the 300 mB consumed, the pane gone, `recipes 25/25` |
| CA | the factory places, faces its placer, and is empty | `facing west`, both tanks `empty 0/8000`, `0 FE`, `victims 0`, bar 97/100 |
| CB | **counterfactual: no mob** | 5,000 FE in, **5,000 FE out**, tanks empty, bar 94/100 (rested full) |
| CC | a NoAI **cow** in the box | `victims 1` → `meat 10/8000`, `pink slime 200/8000`, both capabilities report them, `4600 FE`, bar 13/100, `victims 0` |
| CD | **counterfactual: a mob but 0 FE** | `victims 1` before and after, tanks unchanged, 0 FE, bar 94/100 |
| CE | 5,000 FE then kills the **villager** (not an animal) | `meat 410/8000`, `pink slime 220/8000`, 4,600 FE; `/drain 100` → `drained 100 mB of industrialforegoing:meat and 100 mB of industrialforegoing:pink_slime`, tanks 310/120 |
| CG | the pink slime block | places and reads back; broken in survival it drops itself (`drops{pink_slime_block: 1}`) |
| CI | a broken factory's item | broken at 310 mB meat / 120 mB pink slime / 4,600 FE, placed back at exactly those |

The transcript's own lines:

```
== CC: a cow in the box is killed for 10 meat and 200 mB of pink slime ==
  Mob Slaughter Factory at [250, 101, 0]: 5000/10000 FE, tank empty 0/8000 mB, capability empty 0 mB, tank empty 0/8000 mB, capability empty 0 mB, progress 89/100, victims 1, facing west, augments speed 1 efficiency 1.00, t=5648
  Mob Slaughter Factory at [250, 101, 0]: 4600/10000 FE, tank industrialforegoing:meat 10/8000 mB, capability industrialforegoing:meat 10 mB, tank industrialforegoing:pink_slime 200/8000 mB, capability industrialforegoing:pink_slime 200 mB, progress 13/100, victims 0, facing west, augments speed 1 efficiency 1.00, t=5661
== CE: a villager is killed for 400 meat and 20 mB of pink slime, and both tanks drain ==
  Mob Slaughter Factory at [250, 101, 0]: 4600/10000 FE, tank industrialforegoing:meat 410/8000 mB, capability industrialforegoing:meat 410 mB, tank industrialforegoing:pink_slime 220/8000 mB, capability industrialforegoing:pink_slime 220 mB, progress 14/100, victims 0, facing west, augments speed 1 efficiency 1.00, t=5706
  Mob Slaughter Factory at [250, 101, 0]: drained 100 mB of industrialforegoing:meat and 100 mB of industrialforegoing:pink_slime.
== BN: the chamber's only outputFluid recipe — 300 mB of pink slime and a pane give 150 mB of water ==
  Dissolution Chamber at [220, 101, 0]: 1090/10000 FE, input empty 0/8000 mB, output minecraft:water 150/16000 mB, progress 0/0, recipe none, items 0, recipes 25/25, capability empty 0 mB, augments speed 1 efficiency 1.00, facing west, t=5531
  300 mB of pink slime and a pane -> industrialforegoing:pink_slime x1, output tank minecraft:water 150 mB
```

**Fail-capable, four ways, all `EXIT:1`:** the control leg (the same Nightly, no package) stops at
its first assertion (`FAIL: the machine item did not register`); `SELFTEST=1` flips phase B
(`FAIL: the water is 200, expected 201`); **`SELFTEST=slaughter`** — this slice's own — flips CC's
pink slime count (`FAIL: the pink slime a cow gives ((int)(health * 20)) is 201, expected 200`) after
the whole scenario has run; and CB/CD are in-run counterfactuals (no mob; a mob with no FE).
`check-e2e-logs.py industrialforegoing-e2e --strict` reads **10/10**.

### The chamber that stopped ticking (a measured platform quirk, not a port defect)

The first three runs of BN failed with the same read: `progress 0/200`, `9910/10000` FE unchanged
after 219 ticks — the chamber placed in phase AE and left after BM was **not advanced by its own
tick** any more, while its readout, its tank writes and its recipe match all still worked. Isolated
with probes against the same package in clean worlds (`evidence/industrialforegoing/probe-chamber-outputfluid.log`):
a `setblock` chamber, a chamber placed from its item, a chamber carrying `block_entity_data`, one
that has completed a recipe, one whose slots were cleared with `air` writes, one taken two chunks
away and back — **all of them run the recipe**, twice in a row, filling the output tank to 150 then
300 mB of water. So the port's path is sound and the stuck block entity is a property of that long
run's world, not reproducible from a clean one. BN therefore places its own chamber (the phase is
about the recipe, not about that block entity), and the open question — *why a mod block entity that
has been broken, re-placed and run once stops being ticked after forty phases of harness commands* —
is recorded for the next slice rather than guessed at.

While chasing it, the chamber's tick learned one thing worth keeping: a block entity whose slot view
holds fewer entries than the container declares is now **padded** (`items.resize(SLOTS, None)`)
instead of skipped, so a short view can never freeze a machine silently.

### Upstream defects fixed

1. **The jar's `minecraft:mineable/pickaxe` names ten fluid ids as if they were blocks**
   (`industrialforegoing:latex`, `:meat`, `:sewage`, `:essence`, `:sludge`, `:pink_slime`,
   `:biofuel`, `:ether_gas`, `:raw_ore_meat`, `:fermented_ore_meat`). A block tag that names a
   fluid can never resolve; the port's tag carries only the block ids it ships (this slice adds the
   factory and the pink slime block to the machines already there). The game reads the tag without
   dangling entries.

### Deviations and gaps this slice adds

42. **`entity instanceof Animal` has no pin expression.** The port reads the type's `MobCategory`
    and treats `CREATURE` and `AXOLOTLS` as vanilla's animals. The one vanilla mob that is a
    `CREATURE` but not an `Animal` is the **wandering trader** (an `AbstractVillager`), which the
    machine therefore treats as a non-animal: it would give 20 × its health in meat and its health
    in pink slime. Every common animal (cow, pig, sheep, chicken, horse, wolf, cat, turtle, frog,
    strider, bee, axolotl) is classified correctly; phase CC proves the animal arm and CE the
    non-animal one.
43. **The pink slime block does not bounce.** Upstream's `PinkSlimeBlock extends SlimeBlock`; a
    content block's declaration carries the template's *properties* (friction 0.8, the slime sound
    group, no occlusion, hardness 0) but not a Java class's `bounceUp`, and the pin's `BounceOn`/
    `IsSlimeBlock` hooks are a block Part this slice does not add. A user notices a slime block that
    looks and mines like the jar's and does not launch them.
44. **The jar's `c:fluid/pink_slime` tag is not carried.** The port declares the fluid key and its
    tanks read it, but 26.3's tag loader is the item/block one for mod content, and no carried
    recipe or add-on reads a fluid tag; a pack that asks for `#c:pink_slime` fluids would not find
    it. Recorded rather than carried blind.
45. **The pink slime ball's `outputFluid` names `minecraft:water`.** `native_fluid_insert` still
    takes water and lava only, so the *output* tank is the one tank a vanilla fluid legitimately
    reaches; the input tank is still written by `/industrialforegoing fluid`, since a mod fluid has
    no insert path (deviation 38). BN proves the fill side through the machine's own completion.
46. **The factory's `RangeType.BEHIND` working area has no range addon.** Upstream scales it with
    `RangeAddonItem.RANGE`; this package does not ship the range addons (they are the
    `industrialforegoing:range_addon_*` items of another family), so the area is the base box — the
    block behind the machine, two blocks up — exactly as with an empty range slot upstream.
47. **The two new loot tables carry the package's `bonus_rolls`/`rolls` spelling.**
    `ports/tools/check_261_dialect.py` flags `"bonus_rolls": 0.0` and `"rolls": 1.0` on the factory's
    and the pink slime block's tables exactly as it flags the ten carried before this slice;
    HANDOVER §9d.13 records those two fields as **unverified** ("no game has shown them to change
    behaviour; a flag is not a defect"), and phases CG and CI read both drops, so the slice keeps
    the package's shape rather than mixing two dialects.
48. **A broken factory carries its two tanks and its buffer, not its slots.** The engine drops a mod
    container's slots itself; the factory has no container, so its whole saved compound (energy,
    progress, `fluids`, augments) travels on the item and is clamped on placement (phase CI).

### Coverage (families this slice adds)

| family | coverage |
|---|---|
| `mob_slaughter_factory` (block + item) | `tested` — CA places it from its item and reads it back, `facing west`; CI breaks it and reads `drops{mob_slaughter_factory: 1}` |
| its 100-tick bar, 400 FE an operation, the 20-tick rest | `tested` — CC/CE read the bar at 13/14 of 100 after a kill, CB/CD at 94 after an idle attempt; the arithmetic is `slaughter::Factory::rest` |
| the working area (behind, two up) | `tested` — CC (`victims 1` for a mob behind a west-facing machine) and CD (none in front); `the_working_area_is_the_block_behind_the_machine` pins the four offsets |
| the Mob filter (vanilla `Mob`, alive, not permanently invulnerable) | `tested` — CC kills a cow, CD refuses one with no FE; the filter is `Host::mob` + `LivingRef::alive` + `permanently_invulnerable` |
| the kill (no loot, no experience) | `tested` — CC's cow leaves `victims 0` and no items; `EntityRef::remove(KILLED)` is vanilla's removal |
| the animal / non-animal yields | `tested` — CC (cow: 10 meat, 200 pink slime) and CE (villager: 400 meat, 20 pink slime), with the two casts unit-tested at fractional health |
| the meat tank and the pink slime tank (8,000 mB each, drain-only, capabilities) | `tested` — the readouts print each tank *and* the capability's answer; CE drains 100 mB out of both |
| the 8,000 mB clamps | `unit-tested` (`the_tanks_clamp_at_eight_thousand_mb_each`) |
| the factory's shaped recipe | `tested` — `tools/craft_recipe.py` crafts `PDP/SMS/ARA` from `#c:plastics`, `#c:gears/gold`, `machine_frame/pity`, two iron swords and two axes, asserts the result and that every ingredient is consumed |
| `pink_slime`, `pink_slime_ingot`, `pink_slime_block` | `tested` — the craft legs make the block from nine pink slime and give nine back; CG places and breaks the block; all three are also `give`-read back by the Core phase |
| `pink_slime_block`'s loot | `tested` — CG: `drops{pink_slime_block: 1}` |
| `c:ingots/pink_slime`, `c:block/storage_blocks/pink_slime` | `asserted as data` (`verify_content.py` reads their values; no carried recipe names them) |
| the chamber's `outputFluid` path | `tested` — BN: 150 mB of `minecraft:water` in the output tank after one 200-tick `pink_slime_ball` |
| `dissolution_chamber/pink_slime_ingot` | `carried, crafted by type` — its 1,000 mB and four ingots are asserted by `verify_content.py`; the chamber's rate is proven by BN and by slices 5–8 |
| the augments on the factory | `ported, not exercised in game` — it seats through the shared `use_item_on`; the speed/efficiency arithmetic is unit-tested (`a_speed_augment_falls_the_bar_faster`, `an_efficiency_augment_shortens_the_bar_and_the_rest`) |
| a GUI screen, redstone modes, comparator, config | `not ported` — gaps 1, 2, 7, 8 |
| the range addons, the mob crusher, the animal machines | `not ported` — gap 9's remaining families |

### The changelog for the 0.2.9 update

> Supersedes the closed 0.2.8 PR of this entry. **New: the Mob Slaughter Factory and the pink slime
> set.** The factory is the machine the port's own gap list said `:pink_slime` had no source for: a
> 100-tick bar counting down, a 10,000 FE buffer at 400 FE an operation, and a working area of the
> block behind it expanded two blocks up, where the first Mob — alive, not permanently invulnerable
> — is removed for its health: an animal gives its health in meat and twenty times that in pink
> slime, anything else the other way round, with the jar's two different integer casts reproduced
> exactly. Both tanks are 8,000 mB, drain-only, reported by the declared fluid capability, and both
> drain in game. `industrialforegoing:meat` is declared beside the other fluid keys. The pink slime
> item, its ingot and the pink slime block ship with their textures, models, recipes (nine slime to
> a block and back), their `c:ingots/pink_slime` and `c:block/storage_blocks/pink_slime` tags and
> the `ag_hus` item group, and the dissolution chamber's 25-recipe table now holds the jar's **only
> `outputFluid` recipe** — 300 mB of pink slime and a glass pane for one pink slime ball and 150 mB
> of water. Proven in game: the factory placed facing its placer is empty; a bar with no mob kills
> nothing and spends no FE (the jar's `WorkAction(1f, 0)`; the brief's "FE still spent" was wrong);
> a cow gives 10 mB of meat and 200 mB of pink slime for exactly 400 FE; the same box with no FE
> leaves a villager alive; 5,000 FE then kills it for 400 mB of meat and 20 mB of pink slime; both
> tanks drain through the capability; the factory's own shaped recipe crafts from the package's tags
> with every ingredient consumed; the pink slime block crafts from nine pink slime, gives nine back
> shapeless and drops itself; a broken factory's item carries both tanks and its buffer back; and the
> chamber's pink slime ball puts 150 mB of `minecraft:water` in its output tank. `src/runtime.rs` is
> unchanged, byte for byte; `src/slaughter.rs` is a sixth pure module. The chamber's tick now pads a
> short slot view instead of skipping the machine. The remaining families (the mob crusher, the
> animal machines, the generators, the conveyors, the GUI) are the next slices.

## Slice 10 — the Nether leg for the lava recipe (0.2.10, 2026-11-23)

**The slice: the port's own deviation 37** — *"The fluid type's place filter is proven for depth,
not for dimension or biome. … A Nether leg that runs lava (orange lens, y 5–20) is the honest way
to close it."* It is not a new family: the fluid laser base, its recipe type and the drill have
shipped since 0.2.8, and the lava file's `dimension_filter` (the Nether) and `depth 5..20` have been
carried data. What was missing was **the game exercising the dimension arm**: every earlier phase of
this type ran in the End, where the only standalone recipe is ether (whole world, gated on a wither).
Tier **machines**, unchanged: no renderer, no dimension work by the mod, no new recipe type — the
port reads the dimension the base stands in and the recipe file does the rest.

**This is an evidence-only slice (ruling 2026-11-21), and the record says so.** The package changes
only its version string (`horizon-mod.toml`, `Cargo.toml`); every other packed file is byte-identical
to 0.2.9, and the leg was **already green on the delivered 0.2.9 package** in this slice's first
probe — there is no product red to quote because the behaviour shipped in 0.2.8. What 0.2.10 adds is
the in-game proof and the harness repairs below, as the orchestrator's brief asked (it owns the
`Update` of the entry we already have, retaining PR #1665). The next behaviour slice starts from
this evidence.

### The assertion, exactly

In `minecraft:the_nether`, a fluid base at y=11 (inside the lava band) with its own drill at y=12,
an **orange** lens in its one slot, the bar forced and the drill charged:

| read | value |
|---|---|
| the base's dimension | `minecraft:the_nether` |
| the recipe table | `recipes 2/3` (three files kept, ether and lava decoded) |
| at `depth 0` | `recipe none`, tank `0/32000 mB`, capability 0 |
| at `depth 11` | `recipe industrialforegoing:laser_drill_fluid/lava` |
| one completed 20-tick bar | `tank minecraft:lava 100/32000 mB`, `capability minecraft:lava 100 mB` |
| the drill after the charge | `9000/10000 FE`, `target [200, 11, 0]` |

The **dimension arm** has its own differential (phase CJ): the *same* base at the *same* depth 11
with the *same* orange lens in the End answers `recipe none` — the only difference is the dimension.
The **depth arm** is phase CK: the same Nether box at depth 0 answers none and leaves the tank
empty. The positive arm is CL. Together they are the first in-game exercise of
`industrialforegoing:laser_drill_fluid/lava` and of `laser::Filter`'s dimension list.

The seed's biome at (200, 11, 0) is `minecraft:basalt_deltas`; the lava file's biome whitelist is
empty, so the biome arm is not part of this recipe (and is exercised for the shared filter by the
ore base's BA/BB/BE).

### In game, phases CJ–CL (`evidence/industrialforegoing-e2e/e2e-launcher.log`)

```
== CJ: the lava recipe's depth in the End answers no recipe (the dimension arm) ==
  Fluid Laser Base at [240, 101, 0]: tank industrialforegoing:ether_gas 10/32000 mB, capability industrialforegoing:ether_gas 10 mB, progress 7/20, depth 11, biome minecraft:deep_dark, dimension minecraft:the_end, recipe none, recipes 2/3, lens industrialforegoing:orange_laser_lens, augments speed 1 efficiency 1.00, t=5510
  depth 11 in minecraft:the_end: none (the lava file needs the Nether)
== CK: in the Nether at depth 0 the same base answers no recipe and leaves the tank empty ==
  Fluid Laser Base at [200, 11, 0]: tank empty 0/32000 mB, capability empty 0 mB, progress 0/20, depth 0, biome minecraft:basalt_deltas, dimension minecraft:the_nether, recipe none, recipes 2/3, lens industrialforegoing:orange_laser_lens, augments speed 1 efficiency 1.00, t=5627
  minecraft:the_nether depth 0: none, tank 0 mB
== CL: at depth 11 in the Nether one bar fills the tank with 100 mB of lava ==
  Fluid Laser Base at [200, 11, 0]: tank empty 0/32000 mB, capability empty 0 mB, progress 0/20, depth 11, biome minecraft:basalt_deltas, dimension minecraft:the_nether, recipe industrialforegoing:laser_drill_fluid/lava, recipes 2/3, lens industrialforegoing:orange_laser_lens, augments speed 1 efficiency 1.00, t=5633
  Laser Drill at [200, 12, 0]: 9000/10000 FE, progress 41/50, target [200, 11, 0], augments speed 1 efficiency 1.00, facing up, t=5649
  Fluid Laser Base at [200, 11, 0]: tank minecraft:lava 100/32000 mB, capability minecraft:lava 100 mB, progress 0/20, depth 11, biome minecraft:basalt_deltas, dimension minecraft:the_nether, recipe industrialforegoing:laser_drill_fluid/lava, recipes 2/3, lens industrialforegoing:orange_laser_lens, augments speed 1 efficiency 1.00, t=5653
  industrialforegoing:laser_drill_fluid/lava: tank minecraft:lava 100/32000 mB, capability 100 mB, 9000 FE
```

The other ten legs are re-run and green in their own way: the green leg `PASS` + `EXIT:0`, the
control leg `EXIT:1`, and each selftest at its own phase — base (`the water is 200, expected 201`),
contents (`the restored tank is 5000, expected 5001`), core (the red lens), chamber (the white lens
count), laser (the drill's 9,001 FE), latex (the 3 mB free operation), fluid (11 mB of ether),
slaughter (201 mB of pink slime) and the new **nether** (`the lava one bar yields is 101, expected
100`). `check-e2e-logs.py industrialforegoing-e2e --strict` reads **11/11**.

**Fail-capable, three ways.** `SELFTEST=nether` flips CL's 100 mB to 101 →
`FAIL: the lava one bar yields is 101, expected 100` → `EXIT:1`. The two counterfactuals are in the
same run (CJ's End read, CK's depth-0 read) and would fail if the filter ignored the dimension or the
depth. The control leg (the same Nightly, no package) still fails at its first `give`. A run of the
new phases against the **delivered 0.2.9 package** is green as well: the probe
(`evidence/industrialforegoing/probe-nether-lava.log`) is the record, and it is why this slice is
recorded as evidence-only rather than as a behaviour change.

### Harness facts learned here (recorded so the next slice does not pay them)

- **A Nether arena is available.** `execute in minecraft:the_nether run tp @s …` moves the player and
  the dimension generates (`OverworldGenerator::for_dimension("minecraft:the_nether")`), so the
  brief's `blocked(no-nether-arena)` did not apply. The arena is stone at y=10 and air above, the
  base at y=11, the drill at y=12.
- **The drill is placed two blocks above the base, not five.** A fresh arena's player falls; from
  five above the aim was out of reach and `look-at-block` refused (`NO AIM drill`, this slice's first
  probe).
- **A launch's readiness is the chat round trip, not `wait-ready`.** Under a loaded machine
  `wait-ready` returned while the client was still on "Loading terrain...", and `ctl chat` drops the
  line silently; phase A then failed with `no fresh /industrialforegoing info reply`. `launch()` now
  sends `/time query gametime` and waits for its reply with `ctl wait-for chat`, and every readout
  re-sends its command each attempt.
- **The game's `[CHAT]` log can stop growing while `ctl messages` still answers** (first measured on
  a reopened world in slice 7). `info()` now takes the newest line from **both** sources and requires
  its own `t=` to be past the previous read's, the way `laser_info`/`slaughter_info` already did.
- **A readout helper needs a real-time floor.** `ctl wait N` before the server ticks passes without
  N ticks having elapsed, so a 30-tick retry window can exhaust itself in milliseconds; the helpers
  now also `sleep`.
- **Nothing here explains the chamber-tick anomaly and this slice did not touch it.** Phase BN still
  places its own fresh chamber (the workaround recorded in slice 9) and ran the `pink_slime_ball`
  `outputFluid` recipe to 150 mB of water; the anomaly stays open as recorded.

### Coverage (families this slice closes)

| family | coverage |
|---|---|
| the **lava** recipe (100 mB, orange lens, the Nether, depth 5–20) | `tested` — CJ (same depth, End → none) and CK/CL (Nether, 0 → none, 11 → lava, one bar → 100 mB) |
| the **dimension filter** of the shared `laser::Filter` | `tested` — CJ: the only difference from CL is `minecraft:the_end` vs `minecraft:the_nether` |
| the **depth band**, inside the right dimension | `tested` — CK (0) vs CL (11), same base, lens and box |
| the 32,000 mB tank and declared capability with a **vanilla** fluid | `tested` — CL reads `minecraft:lava 100/32000 mB` and `capability minecraft:lava 100 mB`; the same drain path is BL's |
| the **oil** recipe (50 mB, ocean/desert 20–60) | `carried as data, not in the table` — `pneumaticcraft:oil` is another mod's fluid key (deviation 39, unchanged) |
| the biome arm of the filter | `ported, not exercised for this type` — the standalone files name no biome; the ore base's BA/BB/BE exercise the shared filter |

### Deviations and gaps this slice changes

37. ~~**The fluid type's place filter is proven for depth, not for dimension or biome.**~~ **Closed for
    depth and dimension (0.2.10).** The Nether leg (CJ/CK/CL) exercises both arms in game with the
    same base, lens and charge; the only remaining unexercised arm for *this* type is the biome
    whitelist, which no standalone file of the type names — ether's is empty, lava's is empty, and
    oil's names ocean/desert but its output is a foreign fluid key. The shared `laser::Filter`'s biome
    arm stays exercised by the ore base (BA/BB/BE).
38. **The tank is filled by the machine only** — unchanged, and now shown for `minecraft:lava` too: the
    pin's fill takes water and lava but the base's tank mode is `DRAIN`, so even lava arrives only
    through `fillForced`.
39. **`oil` stays in the package as data** — unchanged (`recipes 2/3` in the Nether as in the End).

### The package (0.2.10)

| | |
|---|---|
| version | `0.2.10` |
| pin | `native-mod`, format `native-1/0a875da…/e59da90…`, for 26.3 |
| size | **318,730 B**, 409 entries, no packed `Cargo.lock` |
| SHA-256 | `d69f820c312619d9c46f2011cb7a09dc36cb5fc497c3c35e3c3906047419f37f` (two clean-lock builds `cmp`-identical) |
| `check` | `industrialforegoing 0.2.10 (native-mod, format native-1/0a875da…/e59da90…, for 26.3)`, exit 0 |
| `fits` | `0a875da  made for`, `0b14f8a  fits`, both exit 0 |
| runtime | `src/runtime.rs` packed = tree, `83ae3b11…` |
| gate | `verify-sdk-package.py industrialforegoing` **1/1** (166 tests, 0 clippy warnings, skills) |
| difference from 0.2.9 | the version string in `horizon-mod.toml` and `Cargo.toml`; every other packed file unchanged |

### The changelog for the 0.2.10 update

> Updates the entry this campaign already has (retaining its open PR). **Evidence-only release:** the
> package is byte-identical to 0.2.9 apart from the version string; the behaviour below shipped in
> 0.2.8 and 0.2.9 and this version adds its in-game proof. The fluid laser base's `lava` recipe is
> now exercised in a real Nether: with the base at y=11, an orange lens in its slot and the drill
> charged, the recipe table reads 2 of its 3 files decodable and resolves
> `industrialforegoing:laser_drill_fluid/lava` at depth 11, and one completed bar puts 100 mB of
> `minecraft:lava` into the 32,000 mB tank the declared capability reports, for 1,000 FE — while the
> same base, lens and depth in the End answer no recipe (the recipe's dimension filter), and the same
> Nether box at depth 0 answers none and leaves the tank empty (its depth band). The port's own
> `tools/e2e.sh` also gained a chat-round-trip readiness gate for launches and dimension changes and
> a two-source readout helper; the existing ten in-game legs stay green (11/11 logs under
> `check-e2e-logs.py --strict`, with `SELFTEST=nether` as the new fail-capable leg).

## Slice 11 — the mob crusher and the essence fluid (0.2.10, 2026-11-23)

**The slice: the port's own gap 9** — slice 9's coverage row reads *"the range addons, the mob
crusher, the animal machines | `not ported` — gap 9's remaining families"* — and it gives
`industrialforegoing:essence` its first source, the same "declared with no source" shape
deviations 19 and 21 closed for `:pink_slime`. Tier **machines**: one block entity, one 10,000 FE
buffer, one 32,000 mB tank, one 18-slot output container, a server tick and an entity scan — no
renderer, no dimension work, no new recipe type.

### Upstream (jar `industrial-foregoing-1.21-3.6.39.jar`; source `Buuz135/Industrial-Foregoing`
### `ce2852db`, clone deleted after the findings)

| upstream | behaviour | what the port carries |
|---|---|---|
| `MobCrusherBlock` | `Properties.ofFullCopy(IRON_BLOCK)`, `RotationType.FOUR_WAY`, `TAB_AG_HUS` | block + item, `subfacing`, the iron-block template, the `ag_hus` tab, the pickaxe entry, a 26.3 loot table |
| `MobCrusherTile extends IndustrialAreaWorkingTile(BEHIND, acceptsRangeUpgrades = true)` | a bar **counting down** from 100; at zero `work()`: with ≥ 50 FE, the first `Mob` in `RangeManager(BEHIND).getBox().expandTowards(0, 2, 0)` that is alive, not `isInvulnerable()`, not `(Animal && isBaby())` and not a wither in its spawn invulnerability is killed; a type in `industrialforegoing:mob_crusher_instant_kill_blacklist` is hurt for 75 instead | `src/crusher.rs` (the rules) and `src/mobcrusher.rs` (the tick, the scan, the kill) |
| `instantKill` | the mob's loot table rolled with a **fake player**'s `LootContext` into the output inventory, the special drops collected, **`experience * 20`** mB of essence added, the mob removed `KILLED` | the pin's own `Host::fake_player` credited in an `EntityRef::hurt`, so the engine's death path rolls the loot and awards the experience; `living_drops` takes the drop list, `living_experience_drop` turns the points into essence |
| one `SidedFluidTankComponent("essence", 32000, …, Action.DRAIN)` keyed on `c:experience` | every face reads/drains, none fills | `Registrar::block_fluids`, one drain-only tank, the contents in the block entity's `fluids` compound |
| `SidedInventoryComponent("output", 6 * 3, 1)`, `setInputFilter((stack, slot) -> false)` | an 18-slot output-only inventory a hopper pulls from | `Registrar::block_container`, 18 slots, all outputs |
| `EnergyStorageComponent(maxStoredPower = 10,000, 10, 20)` | unlimited IO up to capacity | `ModEnergyBuffer`, the amount the compound's `energy` int |
| `mob_crusher` recipe `PSP/BMB/GRG` + its unlock | plastic, an iron sword, books, the advanced frame, gold gears, redstone | both files, re-spelled for 26.3 |

`MobCrusherConfig`: `maxProgress` 100, `powerPerOperation` **50**, `maxStoredPower` 10,000,
`tankSize` **32,000**, `attackDamage` **75** — read from the code, not its comments. The
`powerPerOperation` comment says *"Amount of Power Consumed per Tick - Default: [40FE]"* while the
value beside it is 50 and `WorkAction(0.1f, 50)` spends 50; the value wins, as the chamber's own
comment misled the same way (90 against a comment's 60).

### The brief's "per-health essence" corrected from the artefact

The brief asked for `+N` equal to *"the jar's per-health essence for that mob"*. **The jar has no
per-health rule.** `MobCrusherTile.instantKill()` fills the tank with `experience * 20` mB, where
`experience = entity.getExperienceReward(serviceLevel, fakePlayer)` — **20 mB per experience
point**. A cow's reward is `1 + random(3)` points (`Animal.getBaseExperienceReward`, the same
number the engine's `mobs::drops::base_experience` computes), so one cow adds **20, 40 or 60 mB**;
a `health * 20` rule would read 200. The e2e asserts the rule that exists: the tank gains exactly
`20 ×` the engine's own count, which the readout prints as `last xp N`, and `N` must be 1–3 for a
cow. Read from `MobCrusherTile.instantKill()` at `ce2852db` (the commit the jar's own build date
matches) and recorded here instead of implementing a rule the jar does not have.

### TDD, in order

1. **Red** (`src/crusher.rs`'s ten rule tests and `src/mobcrusher.rs`'s tank/container/declaration
   tests with `Crusher::tick`, `eligible`, `essence_for`, `tanks` and `container` at `todo!()`;
   `sdk-test-red-slice11.log`): **173 passed, 13 failed**, every failure
   `panicked at src/…: not yet implemented` — e.g.
   `crusher::tests::essence_is_twenty_mb_a_point`,
   `crusher::tests::one_kill_costs_fifty_fe_and_rests_the_bar_at_ten`,
   `mobcrusher::tests::the_crusher_declares_one_thirty_two_thousand_mb_tank`, and
   `tests::the_engine_accepts_every_part_of_this_package`.
2. **The rules** (`src/crusher.rs`, a **seventh** pure module — `runtime.rs` stays byte-identical,
   which `verify-sdk-package.py` checks): `Candidate`/`eligible` (the jar's four filters),
   `AttackPath`, `Crusher` (the bar down, the 50 FE, the rest at `floor(bar * 0.1)`, the
   32,000 mB clamp) and `essence_for(points) = points * 20`.
3. **The glue** (`src/mobcrusher.rs`): the declarations, the scan (`LevelRef::entities_in`,
   `Host::mob`, `LivingRef::alive`/`health`/`baby`, `EntityRef::permanently_invulnerable`,
   `Host::entity_type_in_tag` for the blacklist), the fake-player hit, the two harvest queues, the
   saved compound, the readout, the setters and the drain.
4. **The hooks** (`src/lib.rs`): `living_drops` takes the whole drop list of a death this machine
   caused into its output container and cancels the world drops; `living_experience_drop` queues
   `20 × points` for the tank and cancels the orbs. Both find their machine through the attempt
   record written before the hurt.
5. **Content** (13 files) with `tools/assemble_crusher.py` (`--check`), and `verify_content.py`'s
   new family plus three selftest mutations (a missing declaration, a wrong pattern, a wrong
   result).

Green: **186 passed, 0 failed** (`Compiling industrialforegoing v0.2.10`).

### In game, phases CM–CR (`evidence/industrialforegoing-e2e/e2e-launcher-slice11.log`)

| phase | what it asserts | the value it read |
|---|---|---|
| CM | the crusher places, faces its placer, and is empty | `block industrialforegoing:mob_crusher`, `facing west`, `0/10000 FE`, `tank empty 0/32000 mB`, capability `empty 0 mB`, `victims 0`, `output empty`, `last xp 0`, bar 97/100 |
| CN | **counterfactual: no mob** | 5,000 FE in, **5,000 FE out**, tank empty, `last xp 0`, bar 93/100 (rests full) |
| CO | a cow in the box | `victims 1` before; after: **4,950 FE**, `tank industrialforegoing:essence 20/32000 mB`, `capability … 20 mB`, `last xp 1` (**1 point → 20 mB**), `output 1x minecraft:leather, 2x minecraft:beef`, `victims 0`, bar 7/100; the arena floor held **no** beef or leather (the `living_drops` cancel) |
| CP | **counterfactual: a mob but 0 FE** | `victims 1` before and after (the cow is alive), tank still 20 mB, `0 FE`, bar 89/100 |
| CQ | a hopper under the machine | the barrel reads `minecraft:leather,minecraft:beef`; the crusher's `output` is `empty` — the 18-slot container is a real capability |
| CR | a broken crusher's item | broken at 4,550 FE / 40 mB / `last xp 2`; placed back at exactly those (the loot dropped beside it, as a vanilla container's slots do) |

The transcript's own lines:

```
== CM: the mob crusher places, faces its placer, and is empty ==
  Mob Crusher at [260, 101, 0]: 0/10000 FE, tank empty 0/32000 mB, capability empty 0 mB, progress 97/100, victims 0, output empty, last xp 0, facing west, augments speed 1 efficiency 1.00, t=7203
== CO: a cow in the box is killed for 20 mB a point of its experience ==
  Mob Crusher at [260, 101, 0]: 5000/10000 FE, tank empty 0/32000 mB, capability empty 0 mB, progress 86/100, victims 1, output empty, last xp 0, facing west, augments speed 1 efficiency 1.00, t=7247
  Mob Crusher at [260, 101, 0]: 4950/10000 FE, tank industrialforegoing:essence 20/32000 mB, capability industrialforegoing:essence 20 mB, progress 7/100, victims 0, output 1x minecraft:leather, 2x minecraft:beef, last xp 1, facing west, augments speed 1 efficiency 1.00, t=7259
  a cow: 1 experience -> 20 mB of industrialforegoing:essence, output 1x minecraft:leather, 2x minecraft:beef, 4950 FE
== CQ: a hopper under the crusher pulls its 18-slot output ==
  barrel through the hopper: minecraft:leather,minecraft:beef
== CR: a broken crusher's item carries its tank and buffer ==
  Mob Crusher at [260, 101, 0]: 4550/10000 FE, tank industrialforegoing:essence 40/32000 mB, capability industrialforegoing:essence 40 mB, progress 3/100, victims 0, output 1x minecraft:leather, 1x minecraft:beef, last xp 2, facing west, augments speed 1 efficiency 1.00, t=7504
  break: {"block":"minecraft:air","drops":{"industrialforegoing:mob_crusher":1,"minecraft:beef":1,"minecraft:leather":1},"picked_up":{}}
  the crusher came back with 40 mB of industrialforegoing:essence, 4550 FE and last xp 2
```

**Fail-capable, four ways, all `EXIT:1`:** the control leg (the same Nightly, no package) stops at
its first assertion (`FAIL: the machine item did not register`); **`SELFTEST=crusher`** — this
slice's own — flips CO's essence by one mB after the whole scenario has run
(`FAIL: the essence a cow gives (20 x 1 points) is 20, expected 21`); `SELFTEST=1` still flips
phase B (`FAIL: the water is 200, expected 201`); `SELFTEST=slaughter` still flips CC
(`FAIL: the pink slime a cow gives ((int)(health * 20)) is 201, expected 200`). CN, CP and CQ are
in-run counterfactuals (no mob; a mob with no FE; the world drops the machine took).
`check-e2e-logs.py industrialforegoing-e2e --strict` reads **16/16**.

One harness flake cost a run and is worth recording: the first `SELFTEST=slaughter` attempt died
in phase L with `the broken machine dropped no item: {}` — the break ran in creative, so nothing
dropped. The re-run reached its own assertion. Nothing in this slice touches that phase.

### Coverage (families this slice adds and closes)

| family | coverage |
|---|---|
| `mob_crusher` (block + item) | `tested` — CM places it from its item and reads it back, `facing west`; CR breaks it and reads `drops{mob_crusher: 1}` |
| its 100-tick bar, 50 FE an operation, the rest at 10 | `tested` — CO reads bar 7/100 and exactly 50 FE spent; CN/CP at 93/89 (idle attempts rest full); the arithmetic is `crusher::Crusher::rest` |
| the working area (behind, two up) | `tested` — CO (`victims 1` for a cow behind a west-facing machine); `the_working_area_is_the_block_behind_the_machine` pins the four offsets |
| the Mob filter (alive, not invulnerable, not a baby animal, not a spawning wither) | `unit-tested` (`a_cow_is_eligible_and_a_baby_or_an_invulnerable_mob_is_not`) and `tested` for the animal arm (CO); CP proves a refused attempt leaves the mob alive |
| the kill (a fake player's credit, the engine's loot table and experience) | `tested` — CO's `last xp 1` and the loot table's own beef/leather; the kill is `EntityRef::hurt` with `Host::fake_player` |
| the blacklist path (75 damage) | `ported, not exercised in game` — the tag ships and is read (`entity_type_in_tag`), but the End arena has no dragon; `attackDamage` is asserted as 75 |
| `industrialforegoing:essence` — the tank and its capability | `tested` — CO/CP/CR read `tank industrialforegoing:essence N/32000 mB` and `capability … N mB`; the tank is drain-only (no face fills it) |
| the jar's `c:experience` fluid tag on the tank's validator | `not carried` — the tank validates by this package's own `industrialforegoing:essence` key (the same call as deviation 44 for `c:fluid/pink_slime`: no carried recipe or add-on reads a fluid tag); the machine writes the tank itself, as deviation 38 describes |
| the 18-slot output container | `tested` — CO's loot is in `output`; CQ's hopper pulls it into a barrel; CR's break drops the slots and the item carries the rest |
| `living_drops` (the loot edit) | `tested` — CO: the beef and leather are in the machine and **none on the floor** (the differential) |
| `living_experience_drop` (the experience into essence) | `tested` — CO's `last xp N` and the tank's `20 × N`, with `SELFTEST=crusher` as the flip |
| the crusher's shaped recipe | `tested` — `tools/craft_recipe.py` crafts `PSP/BMB/GRG` from `#c:plastics`, `#c:gears/gold`, `machine_frame/advanced`, an iron sword, two books and redstone, asserting the result and that every ingredient is consumed |
| a GUI screen, redstone modes, comparator, config | `not ported` — gaps 1, 2, 7, 8 |
| the looting toggle ("consume essence for looting") | `not ported` — the jar's alternate mode (deviation 51) |
| the range addons | `not ported` — gap 46 |

### Deviations and gaps this slice adds

49. **The instant kill is a player-credited hurt, not `setHealth(0)` + removal.** Upstream rolls the
    loot table itself with a fake player and then sets the victim's health to 0; the port deals a
    lethal `minecraft:player_attack` hurt from the pin's own fake player (`Host::fake_player`), so
    the engine's death path rolls the same table with the same credit and awards the experience
    vanilla would. A user notices a death animation and a hurt sound where the jar is silent, and
    a mob with damage reduction may survive one attempt (it is hit again 10 ticks later).
50. **The wither's spawn invulnerability has no pin read.** `WitherBoss.getInvulnerableTicks()` is
    not exposed, so a wither in its first 220 ticks would be hurt (and refuse it) where upstream
    skips it. Every other enemy is unaffected.
51. **The looting toggle is not ported.** The jar's button swaps "Produce Essence" for "Consume
    Essence for Looting" (a random Looting level on each kill, no essence); the port ships the
    default produce-essence mode only, with no GUI to toggle it.
52. **No range addons.** As with the slaughter factory (gap 46): the working area is the base box,
    the block behind the machine expanded two blocks up.
53. **`industrialforegoing:essence` is a declared fluid key, with no bucket and no world block.**
    Upstream registers an `essence` fluid type, its bucket and its liquid block; the port declares
    the key (as it does for latex, meat and pink slime), so a tank can hold it and the readout
    resolves it, but there is no bucket item and no placeable fluid. No carried recipe of this
    package names it as an ingredient yet.
54. **A broken crusher's item carries its tank, buffer, bar and last kill's experience, not its
    output slots.** The output is a declared container, and the engine drops a container's slots
    beside the block (measured: CR's break drops the beef and leather, and the item still carries
    the tank and the buffer). Upstream's item handler would carry them inside the machine's own
    data; the difference is where a user finds the loot after breaking it.
55. **A full output container loses the remainder.** Upstream ignores
    `ItemHandlerHelper.insertItem`'s returned remainder too, so the stacks that do not fit vanish;
    the port does the same (the loot is taken before the check).

### The package (0.2.10)

| | |
|---|---|
| version | `0.2.10` |
| pin | `native-mod`, format `native-1/0a875da…/e59da90…`, for 26.3 |
| size | **339,359 B**, 421 entries, no packed `Cargo.lock` |
| SHA-256 | `c759203e51229549e63fb4b113c76950e661576d3053472fa5e69dc5e627f4d4` (two clean-lock builds `cmp`-identical) |
| `check` | `industrialforegoing 0.2.10 (native-mod, format …)`, exit 0 |
| `fits` | `0a875da  made for`, `0b14f8a  fits`, both exit 0 |
| runtime | `src/runtime.rs` packed = tree, `83ae3b11…` |
| launcher | `Compiling industrialforegoing (1 of 1)`, exported `version = "0.2.10"` |
| gate | `verify-sdk-package.py industrialforegoing` **1/1** |
| tests | 186 (was 166; +20: ten rules in `src/crusher.rs` and ten glue/declaration tests in `src/mobcrusher.rs`) |

### The changelog for the 0.2.10 update

> Updates the entry this campaign already has (retaining its open PR). **New: the Mob Crusher and
> the essence fluid.** A 100-tick bar counting down, a 10,000 FE buffer at 50 FE an operation, a
> 32,000 mB drain-only essence tank and an 18-slot output-only container; the machine kills the
> first eligible mob in the block behind it — alive, not invulnerable, not a baby animal — through
> a fake player's credit, so the loot table rolls with a player kill and the experience becomes
> essence at **20 mB a point** (a cow's 1–3 points give 20, 40 or 60 mB), and a type in the jar's
> `mob_crusher_instant_kill_blacklist` takes 75 damage instead. Its loot lands in the machine's own
> output rather than on the floor (a hopper pulls it out), and it ships with the jar's shaped
> recipe, loot table, blockstate, models and name, and `industrialforegoing:essence` is declared.
> Proven in game: placed facing its placer it is empty; an attempt with no mob spends nothing; a
> cow is killed for its own experience at 20 mB a point for exactly 50 FE, its loot in the
> output and none on the floor; the same box with no FE leaves the cow alive and adds nothing; a
> hopper under it empties the output into a barrel; and a broken crusher's item comes back with
> its essence, its buffer and its last kill's experience. `src/runtime.rs` is unchanged, byte for
> byte; `src/crusher.rs` is a seventh pure module. The remaining families (the mob duplicator, the
> animal machines, the generators, the conveyors, the GUI) are the next slices.

## Slice 12 — the Mob Duplicator and the Mob Imprisonment Tool (0.2.11, 2026-11-23)

**The slice: gap 9's remaining family** — slice 11's own closing line reads *"The remaining families
(the mob duplicator, the animal machines, the generators, the conveyors, the GUI) are the next
slices"* — and it is the crate's first **consumer** of `industrialforegoing:essence`: the crusher
made the fluid, the duplicator spends it. Tier **machines** (ledger): one block entity, a 50,000 FE
buffer, an 8,000 mB fill-only tank, a one-slot input container, a server tick, an entity scan and
`Host::summon`; no renderer, no dimension work, no recipe type.

### Upstream (jar `industrial-foregoing-1.21-3.6.39.jar`; source `Buuz135/Industrial-Foregoing`
### `ce2852db`, clone deleted after the findings)

`MobDuplicatorConfig` — the **values**, not the comments beside them (the comments are stale for
three of the five, exactly as the crusher's and the chamber's were):

| key | value | the comment beside it says |
|---|---:|---|
| `maxProgress` | **62** | 100 |
| `powerPerOperation` | **5,000** | 400 |
| `maxStoredPower` | **50,000** | 10,000 |
| `tankSize` | **8,000** | 8,000 |
| `essenceNeeded` | **12** per health point | 12 |
| `exactCopy` | false | — |

`MobDuplicatorTile extends IndustrialAreaWorkingTile(TOP_UP)`: a bar counting down from 62; the
working area is `AABB.move(0,2,0).expandTowards(0,1,0)` — the 1-wide, two-block column two blocks
above the machine — and **the block has no `subfacing`** (`MobDuplicatorBlock` does not override
`getRotationType()`, and its blockstate's only variant is `""`). At zero:

1. no tool, or `< 5,000 FE` → `WorkAction(1, 0)`: nothing, no FE;
2. empty tank → the same;
3. the tool's entity unreadable, or its type in `industrialforegoing:mob_duplicator_blacklist` →
   the same;
4. **more than 32** entities of that class in the area → the same;
5. `essenceNeeded = (int)(entity.getHealth() * 12)`, `canSpawn = tank / max(essenceNeeded, 1)`;
   `canSpawn == 0` → the same;
6. `spawnAmount = 1 + level.random.nextInt(min(canSpawn, 4))`; each successful spawn drains
   `essenceNeeded`; the attempt spends **5,000 FE** and rests the bar **full**.

`MobImprisonmentToolItem`: `stacksTo(1)`; a captured entity in the
`industrialforegoing:mob_imprisonment_tool` component as `{entity: "<type id>", …saveWithoutId()}`;
right-click an alive, non-player, non-boss, non-blacklisted entity to capture (`remove(DISCARDED)`);
right-click a block face to release it; the tooltip shows the mob and its health.

### What the port does

| piece | where | what |
|---|---|---|
| the rules | `src/duplicator.rs` (an eighth pure module) | the constants above, `Duplicator` (energy, bar, tank, `increase`), `Attempt` (health, nearby, draw), `Step::{Working, Idle, Spawn{count, essence_each}}`, `essence_for_health` (Java's int truncation), `spawn_count = 1 + min(draw, min(canSpawn,4)-1)`, the same augment arithmetic as the crusher |
| the machine | `src/mobduplicator.rs` | declarations, the tick, `working_area`, the nearby count (alive, same type id), the spawn position (the lowest clear block; no liquid), `Host::summon`, the readout and the saved compound |
| the tool | the same module | `ItemPart::item_interact_mob` captures, `use_on` releases, `tooltip` shows `Mob:`/`Health:`; the component is registered in `component_types` |
| the tank | `Registrar::block_fluids` | `Action.FILL`: `inputs = [0]`, `outputs = []`; the harness writes it with `/industrialforegoing essence` because the pin's fluid insert refuses a mod fluid (the chamber's route) |
| the container | `Registrar::block_container` | one input slot; the tick refuses a stack that is not the tool |
| the commands | `register_commands`/`run_mod_command` | `info`, `energy`, `progress`, `essence` |
| the drop | `Hooks::block_drops` | the item carries the saved `energy`/`fluids`/`progress`; `Items` is stripped, so the tool drops beside the block and never twice |

### TDD, in order

1. **Red** (`src/duplicator.rs` and `src/mobduplicator.rs` bodies at `todo!()`; the log is
   `evidence/industrialforegoing/sdk-test-red-slice12.log`): **192 passed, 14 failed**, every new
   failure `panicked at src/…: not yet implemented` — e.g.
   `duplicator::tests::one_spawn_costs_five_thousand_fe_and_rests_the_bar_full`,
   `duplicator::tests::more_than_thirty_two_of_the_same_class_refuses_without_fe`,
   `mobduplicator::tests::a_broken_duplicator_carries_its_buffer_tank_and_bar_but_not_its_slot`.
2. The rules, then the glue, then the content; green: **206 passed, 0 failed**
   (`sdk-test.log`), clippy 0, `fmt --check` clean.
3. Content: `tools/assemble_duplicator.py` (24 files, `--check` identical), the two shaped recipes
   in `tools/craft_recipe.py`, the family's checks and four selftest mutations in
   `tools/verify_content.py` (`CONTENT OK: 422 content files`).

### In game, phases CS–CY (`evidence/industrialforegoing-e2e/e2e-launcher-slice12.log`)

| phase | what it asserts | the value it read |
|---|---|---|
| CS | the machine places from its item and is empty | `0/50000 FE`, `tank empty 0/8000`, `tool empty`, `needs 0`, `nearby 0`, bar `59/62` |
| CT | the tool captures a cow and the machine reads its type and cost | `tool minecraft:cow`, `needs 120 mB` |
| CU | **the brief's assertion** — 120 mB and 50,000 FE, one operation | **+1 cow**, `45000/50000 FE`, tank `0`, tool still `minecraft:cow` |
| CV | **counterfactual: 0 essence** | 0 cows, `5000 FE` unchanged, tank 0 |
| CW | **counterfactual: 33 cows at the cap** | `nearby 33`, no spawn, `5000 FE` and `120 mB` held |
| CX | the tool releases on a block face and empties itself | cows `0 -> 1`, machine reads `tool empty` |
| CY | a broken machine's item carries its buffer and tank; the tool drops beside it | `drops{mob_duplicator:1, mob_imprisonment_tool:1}`, item's component `energy: 4999`, `Amount: 120` |

The transcript's own lines:

```
== CT: the Mob Imprisonment Tool captures a cow, and the machine reads it ==
  Mob Duplicator at [280, 101, 0]: 0/50000 FE, tank empty 0/8000 mB, capability empty 0 mB, tool minecraft:cow, needs 120 mB, nearby 0, progress 10/62, augments speed 1 efficiency 1.00, t=7265
== CU: one operation spawns one cow for 5,000 FE and 120 mB ==
  Mob Duplicator at [280, 101, 0]: 45000/50000 FE, tank empty 0/8000 mB, capability empty 0 mB, tool minecraft:cow, needs 120 mB, nearby 1, progress 58/62, augments speed 1 efficiency 1.00, t=7289
  1 cow, 45000 FE left, tank 0 mB, tool minecraft:cow
== CW: the counterfactual — 33 cows in the area refuse the attempt and keep the charge ==
  Mob Duplicator at [280, 101, 0]: 5000/50000 FE, tank industrialforegoing:essence 120/8000 mB, capability industrialforegoing:essence 120 mB, tool minecraft:cow, needs 120 mB, nearby 33, progress 59/62, augments speed 1 efficiency 1.00, t=7388
  33 cows: nearby 33, no spawn, 5000 FE and 120 mB held
== CY: a broken duplicator carries its buffer and tank, and its tool drops beside it ==
  break: {"block":"minecraft:air","drops":{"industrialforegoing:mob_duplicator":1,"industrialforegoing:mob_imprisonment_tool":1},"picked_up":{}}
  carried item: … "minecraft:block_entity_data": {progress: 51, id: "industrialforegoing:mob_duplicator", energy: 4999, fluids: [{Amount: 120, Fluid: "industrialforegoing:essence"}]} …
  the item carries 4999 FE and 120 mB; the tool dropped beside it
```

**Fail-capable:** the control leg (same Nightly, no package) stops at its first assertion
(`Unknown item 'industrialforegoing:water_condensator'`, `EXIT:1`); `SELFTEST=1` flips B
(`FAIL: the water is 200, expected 201`, `EXIT:1`); **`SELFTEST=duplicator`** flips CU's spawned
count (`FAIL: the cows the operation spawned is 1, expected 2`, `EXIT:1`). All three logs are in
`evidence/industrialforegoing-e2e/`; `check-e2e-logs.py --strict` reads **20/20**.

The run cost two harness corrections worth recording: `max_entity_cramming` is 24 by default, so
33 cows in one block die before the cap attempt (`gamerule max_entity_cramming 1000` for CW and
back to 24 after), and a broken machine's item can be picked into the **main** inventory, which
`ctl place --item` cannot reach — `hold_item` moves it to `hotbar.0` first. The break leg also
sets **4,999 FE**, not 5,000: an operation needs 5,000, so the buffer and tank survive the break
setup without the machine spending them.

### Coverage (families this slice adds)

| family | coverage |
|---|---|
| `mob_duplicator` (block + item) | `tested` — CS places it from its item and reads it back; CY breaks it and reads `drops{mob_duplicator: 1}` |
| the 62-tick bar, 5,000 FE an operation, rest full | `tested` — CU spends exactly 5,000 and rests the bar; CV/CW refuse without spending (bar ≥55); the arithmetic is `duplicator::Duplicator::tick` |
| the working area (two blocks above, 1 wide) | `tested` — CW's 33 cows at y=103 are `nearby 33`; `working_area` is unit-tested |
| the 32-mob cap | `tested` — CW: 33 refuses, CU: 1 does not |
| `essenceNeeded = health × 12` | `tested` — CT reads `needs 120` for a cow; the unit tests pin 10/20/4/7.5 health → 120/240/48/90 |
| the 8,000 mB fill-only tank | `tested` — CU/CW/CY read `tank industrialforegoing:essence 120/8000` and the declared capability; `outputs` is empty |
| the one-slot input container | `tested` — CT/CY put the captured tool in through `/item replace block … container.0` |
| `Host::summon` and the spawn count | `tested` — CU `+1 cow`; the pure `spawn_count` pins 1..4 and the `min(canSpawn,4)` draw |
| the Mob Imprisonment Tool's capture | `tested` — CT/CY capture a cow (`cows 0`) and the machine reads `minecraft:cow` |
| the tool's release | `tested` — CX releases one cow and the machine reads `tool empty` |
| the tool's `stacksTo(1)` and item definition | `tested` by `verify_content.py`; CT/CY hold one |
| the two blacklist entity-type tags | `carried` — both the jar's empty files; the machine/tool read them through `Host::entity_type_in_tag`; no packed entry to exercise at this pin |
| the two carried recipes | `tested` — phase K crafts the duplicator (`PWP/CMC/ERE`) and the tool (` P /PGP/ P `), consumes every ingredient |
| the jar's tooltip | `ported` — `tooltip` prints `Mob:`/`Health:`; no screen assertion (`--headless` has no tooltip) |
| a GUI screen, redstone modes, comparator, config | `not ported` — gaps 1, 2, 7, 8 |
| the range addons, animal machines, generators, conveyors | `not ported` — gap 9's remaining families |

### Deviations and gaps this slice adds

56. **The spawn position is deterministic, not random.** Upstream picks one of the column's blocks
    at random and retries 20 times; the port takes the lowest clear block (no collision box, no
    fluid). A user notices the mob always appears at the bottom of the column.
57. **The essence cost is the captured NBT's `Health`, not a fresh entity's max health.** With
    `exactCopy = false` upstream creates a fresh entity and charges its max health; the pin has no
    read for a type's default attributes, so a wounded capture costs its current health × 12. A
    full-health capture (the normal case) is identical.
58. **The nearby cap counts the same type id, not the Java class.** A cow and a mushroom cow are
    different ids and classes; a subclass with its own type id would be counted separately where
    upstream's `getClass()` groups it.
59. **The input slot has no item filter.** `ModContainer` declares slots and faces, not a per-slot
    predicate; a hopper can insert anything, and the tick simply refuses a non-tool. The tool's own
    `stacksTo(1)` is the item declaration, not a slot limit.
60. **The tooltip is text only; the item's dynamic name is not changed.** Upstream appends
    `(minecraft:cow)` to `getName`; the pin's item naming is content, not a Part hook, so the name
    stays "Mob Imprisonment Tool" and the captured mob is on the tooltip and the machine readout.

### The package (0.2.11)

| | |
|---|---|
| version | `0.2.11` |
| pin | `native-mod`, format `native-1/0a875da…/e59da90…`, for 26.3 |
| size | **366,772 B**, 444 entries, no packed `Cargo.lock` |
| SHA-256 | `f7154dc52f6c9a343a11d5b757b1c674bb924c92ba199f2d73a1ccc91fa962ad` (two clean-lock builds `cmp`-identical) |
| `check` | `industrialforegoing 0.2.11 (native-mod, format …)`, exit 0 |
| `fits` | `0a875da  made for`, `0b14f8a  fits`, both exit 0 |
| `check-recipe-types` | `industrialforegoing: ok` |
| runtime | `src/runtime.rs` packed = tree, `83ae3b11…` |
| launcher | `Compiling industrialforegoing (1 of 1)`, exported `version = "0.2.11"` |
| gate | `verify-sdk-package.py industrialforegoing` **1/1** |
| tests | 206 (was 186; +20: twelve rules in `src/duplicator.rs`, eight glue/declaration tests in `src/mobduplicator.rs`) |

### The changelog for the 0.2.11 update

> Updates the entry this campaign already has (retaining its open PR). **New: the Mob Duplicator
> and the Mob Imprisonment Tool.** The machine has a 62-tick bar, a 50,000 FE buffer at 5,000 FE an
> operation, an 8,000 mB fill-only essence tank and a one-slot tool input; at zero it reads the
> tool's entity and, with 32 or fewer of that type in the working column two blocks above it,
> spawns `1 + random.nextInt(min(canSpawn, 4))` fresh mobs for `health × 12` mB each. The tool
> captures an alive mob into `industrialforegoing:mob_imprisonment_tool` (`{entity, …NBT}`),
> releases it on a block face and shows the mob and health on its tooltip; it stacks to one. Both
> ship with their shaped recipes (`PWP/CMC/ERE` from `#c:plastics` and the advanced frame;
> ` P /PGP/ P ` from plastic and a ghast tear), names, models, loot, the jar's two empty
> entity-type blacklists and the Agriculture & Husbandry tab. Proven in game: the tool captured a
> cow and the machine read `minecraft:cow`/120 mB; 120 mB in the tank spawned exactly one cow for
> 5,000 FE; the same box with 0 essence spawned nothing and spent nothing; 33 cows in the area
> refused the attempt while holding the charge and the essence; the tool released its cow and
> emptied itself; and a broken duplicator's item carried 4,999 FE and 120 mB while its tool dropped
> beside it. `src/runtime.rs` is unchanged, byte for byte; `src/duplicator.rs` is an eighth pure
> module. The remaining families (the animal machines, the generators, the conveyors, the GUI) are
> the next slices.

### Add-on re-check at this pin (the brief asked whether the tool is their missing surface)

**It is not.** The current add-on jars were read rather than assumed:

- `mifa-neoforge-1.21.x-2.1.0.jar`: **0** hits for `industrialforegoing:mob_duplicator`,
  **0** for `mob_imprisonment`; its parent ids are the chamber, the gears, `c:plastics`, the
  addons, `latex`/`ether_gas`/`pink_slime`/`biofuel`/`sludge`. Its own notes are blocked on
  `c:experience` and the parent's `Processing` tiers.
- `industrial-foregoing-souls-1.21.1-1.10.7.jar`: **0** hits for either id; it names
  `blue_laser_lens`, `laser_drill_ore` and `machine_frame/advanced`, and its notes are partial on
  the comparator/acceleration hooks, not on a tool.

The evidence is `evidence/industrialforegoing/addon-recheck-slice12.log`. Neither row changes; the
tool is a parent item for a future add-on, not the surface these two were waiting on.



## Slice 13 — the Animal Rancher (0.2.12, 2026-11-23)

**The slice: gap 9's remaining families** — slice 12's closing line reads *"The remaining families
(the animal machines, the generators, the conveyors, the GUI) are the next slices"* — and it is the
first of the four animal machines. Tier **machines** (ledger): one block entity, a **single-block**
working area, a 10,000 FE buffer, an 8,000 mB tank, a 15-slot output container, a server tick and an
entity scan; no renderer, no dimension work, no recipe type.

### Upstream (jar `industrial-foregoing-1.21-3.6.39.jar`; source `Buuz135/Industrial-Foregoing`
### `ce2852db`, clone deleted after the findings)

`AnimalRancherConfig` — the **values**, not the comments beside them (both agree here, unlike the
crusher's, the chamber's and the duplicator's):

| key | value | the comment beside it |
|---|---:|---|
| `maxProgress` | **100** | 100 |
| `powerPerOperation` | **400** | 400 |
| `maxStoredPower` | **10,000** | 10,000 |
| `maxTankSize` | **8,000** | 8,000 |

`AnimalRancherBlock`: `Properties.ofFullCopy(IRON_BLOCK)`, **`RotationType.FOUR_WAY`** (so it *does*
have `subfacing` — the duplicator's slice had none), `TAB_AG_HUS`; recipe `PPP/SBS/GMG` from
`#c:plastics`, shears, a bucket, `#c:gears/gold` and `machine_frame/pity`.

`AnimalRancherTile extends IndustrialAreaWorkingTile(BEHIND, acceptsRangeUpgrades = true, 400)`:
a bar counting **down** from 100, `SidedFluidTankComponent("fluid_output", 8000, …, 0)` with **no**
`setTankAction` (Titanium's default is `Action.BOTH`, read from `javap` on
`FluidTankComponent.<init>`), `SidedInventoryComponent("output", …, 5 * 3, 1)` — **15 slots**, no
filters, and Titanium's `SidedInventoryComponent` defaults every side to `FaceMode.ENABLED` with an
accept-all insert/extract predicate. `getWorkingArea()` is **not overridden**: `RangeManager(BEHIND)`
is the **single block behind** the machine, unlike the crusher's `expandTowards(0, 2, 0)`. At zero,
with `hasEnergy(400)` wrapping the whole loop:

1. `mob instanceof IShearable && isShearable(…)` → `onSheared(…)` → the stacks into the output, and
   `WorkAction(0.35, 400)`;
2. `mob instanceof Squid && !isInventoryFull(output) && nextBoolean() × 4` → one black dye, same
   action;
3. `mob instanceof Animal && tank.amount + 1000 <= 8000` → a **fresh bucket** in a fake player's hand,
   `mobInteract`, the milk bucket `fillForced` into the tank, the hand emptied, same action;
4. nothing answered → `WorkAction(1, 0)`: **no** FE, the bar back to 100.

`IndustrialWorkingTile.onFinishWork` extracts the action's energy **after** `work()` (400 on a
success, 0 otherwise), sets `maxProgress = floor(100 × efficiency)` and
`progress = (int)(maxProgress × workAmount)`; `onTickWork` sets `progressIncrease` from the speed
addon (visible from the second tick).

### The brief's assertion, corrected from the artefact (again)

The brief asked for "an empty bucket in its input … a **milk bucket** appears, the empty bucket is
consumed". **There is no input slot and no milk-bucket item**: the tile makes its own
`new ItemStack(Items.BUCKET)` in a **fake player's hand**, calls the animal's `mobInteract`, drains the
resulting bucket into its **8,000 mB tank** and empties the hand. The in-game assertion is therefore
the tank's **1,000 mB of milk** and the 400 FE, not an item in a slot. The sheep arm does produce an
item, in the **output container** — which is the brief's "a sheep in the same box yields wool".

### The milk fluid, and why it is not `minecraft:milk`

26.3's fluid registry has **three** entries — `minecraft:empty`, `:water`, `:lava` (measured in
`~/.local/horizon-client/26.3/registries.json`); NeoForge's `minecraft:milk` does not exist at this
pin. The port declares **`industrialforegoing:milk`** (`Registrar::declare_fluid`, the same route as
`latex`/`essence`) and fills its tank with it. Deviation 61: the fluid **id** differs from the Java
pack's; the behaviour (a tank of milk per milking) does not.

### TDD, in order

1. **Red** (`src/rancher.rs` and `src/animalrancher.rs` bodies at `todo!()`;
   `evidence/industrialforegoing/sdk-test-red-slice13.log`): **206 passed, 15 failed**, every failure
   `panicked at src/rancher.rs: not yet implemented` — e.g.
   `rancher::tests::a_cow_fills_the_tank_with_a_thousand_mb_for_four_hundred_fe`,
   `rancher::tests::the_squid_needs_a_free_slot_and_all_four_draws`,
   `rancher::tests::without_four_hundred_fe_no_arm_runs`; then the content test caught the new id
   before the test's list learned it (`…declares … and nothing else`, left `animal_rancher`).
2. The rules (`src/rancher.rs`, a ninth pure module — `runtime.rs` stays byte-identical, which
   `verify-sdk-package.py` checks): the four constants, `Wool` (16 colours → their wool items),
   `anatomy` (the arm each type id answers, with `isShearable`'s `!isSheared() && !isBaby()`),
   `Draws`, `Step`, `Rancher` (energy, bar, tank + milk flag, `increase`, `fill_milk`), `bar_length`,
   `rest`, `wool_count`, `tick`. 15 tests.
3. The glue (`src/animalrancher.rs`): the declarations, the tick, the working area, the anatomy read
   (kind id, baby, the sheep's `Sheared`/`Color` from `entity_nbt`), the shearing write
   (`entity_merge_nbt`), the wool and dye inserts, the milk fill, the readout, the saved compound,
   the drop and the pinned draws. 10 glue tests.
4. Green: **232 passed, 0 failed** (`sdk-test.log`), clippy 0, `fmt --check` clean.
5. Content: `tools/assemble_rancher.py` (14 files, `--check` identical), the rancher's recipe in
   `tools/craft_recipe.py`, the family's checks and two selftest mutations in
   `tools/verify_content.py` (`CONTENT OK: 433 content files`, `selftest: OK`).

### In game, phases CZ–DG (`evidence/industrialforegoing-e2e/e2e-launcher-slice13.log`)

| phase | what it asserts | the value it read |
|---|---|---|
| CZ | the rancher places from its item, faces its placer, and is empty | `facing west`, `0/8000 mB`, `0 FE`, `animals 0`, `output empty`, bar `97/100` |
| DA | **a cow in the block behind is milked**: 1,000 mB for 400 FE | `tank industrialforegoing:milk 1000/8000 mB`, `capability industrialforegoing:milk 1000 mB`, `4600/10000 FE`, bar rested `33` |
| DB | **a red sheep is sheared**: 1 wool of its colour (pinned `nextInt(3)` = 0), left `Sheared: 1b` | `output 1x minecraft:red_wool`, `4600 FE`, `sheep 0`; `Sheep has the following entity data: 1b`; the same box again: no wool, `5000 FE` |
| DC | **counterfactual, no animal**: nothing produced, nothing spent | `5000 FE`, `output empty`, `animals 0`, bar back to `93` (full rest) |
| DD | **counterfactual, 399 FE**: the cow stays and nothing happens | `399 FE`, `tank 1000 mB` (unchanged), `milkable 1`, bar `92` |
| DE | the squid's two gates: a **full** 15-slot output refuses, four **failing** draws refuse, four passing draws give one dye | `no dye, 5000 FE`; `output empty, 5000 FE`; `1x minecraft:black_dye, 4600 FE` |
| DF | the milk tank drains through the declared capability | `drained 1000 mB of industrialforegoing:milk.`; then `tank empty 0/8000` |
| DG | a broken rancher carries its buffer and tank; its output drops beside it | `drops{animal_rancher:1, red_wool:2}`; the item's `block_entity_data` `{energy: 4600, fluids: [{Amount: 1000, Fluid: "industrialforegoing:milk"}]}` |

The transcript's own lines:

```
== DA: a cow in the block behind fills the tank with 1,000 mB of milk for 400 FE ==
  Animal Rancher at [300, 101, 0]: 5000/10000 FE, tank empty 0/8000 mB, capability empty 0 mB, animals 1 (sheep 0, milkable 1, squid 0), output empty, progress 88/100, facing west, augments speed 1 efficiency 1.00, t=9426
  Animal Rancher at [300, 101, 0]: 4600/10000 FE, tank industrialforegoing:milk 1000/8000 mB, capability industrialforegoing:milk 1000 mB, animals 1 (sheep 0, milkable 1, squid 0), output empty, progress 33/100, facing west, augments speed 1 efficiency 1.00, t=9440
  a cow: 1000 mB of industrialforegoing:milk, 4600 FE, bar 33/100
== DB: a sheep in the same box gives 1-3 wool of its colour and is left bare ==
  Animal Rancher at [300, 101, 0]: 4600/10000 FE, tank industrialforegoing:milk 1000/8000 mB, capability industrialforegoing:milk 1000 mB, animals 0 (sheep 0, milkable 0, squid 0), output 1x minecraft:red_wool, progress 31/100, facing west, augments speed 1 efficiency 1.00, t=9502
  a red sheep: 1x minecraft:red_wool, 4600 FE, sheep left to shear 0
  the sheep's own data: Sheep has the following entity data: 1b
  the bare sheep again: no wool, no FE, bar 97/100
== DE: a squid's dye needs a free slot and its four draws ==
  a full output: no dye, 5000 FE
  a squid: 1x minecraft:black_dye, 4600 FE
== DF: the milk tank drains through the declared capability ==
  Animal Rancher at [300, 101, 0]: drained 1000 mB of industrialforegoing:milk.
  the tank after the drain is 0 mB, empty
== DG: a broken rancher carries its buffer and tank, and its output drops beside it ==
  break: {"block":"minecraft:air","drops":{"industrialforegoing:animal_rancher":1,"minecraft:red_wool":2},"picked_up":{}}
  carried item: Player10554 has the following entity data: {components: {"minecraft:block_entity_data": {progress: 24, id: "industrialforegoing:animal_rancher", energy: 4600, fluids: [{Amount: 1000, Fluid: "industrialforegoing:milk"}]}}, count: 1, id: "industrialforegoing:animal_rancher"}
  the item carries 4600 FE and 1000 mB of milk
PASS: … and the animal rancher: placed facing its placer it is empty with its working area the single block behind it, a cow there fills its 8,000 mB tank with 1,000 mB of industrialforegoing:milk and the declared capability reports it, for exactly 400 FE; a red sheep there gives one wool of its colour into the 15-slot output (the pinned nextInt(3) of 0) and is left with Sheared: 1b, so the same box again produces nothing and spends nothing; an empty box spends nothing and rests the bar full; 399 FE refuses a cow it could otherwise milk; a squid's black dye needs a free output slot, four passing draws and 400 FE (a full container and four failing draws each refuse it); the tank drains 1,000 mB of milk through the declared capability; and a broken rancher's item carries its buffer and tank while its output drops beside it; and the Animal Rancher crafts from #c:plastics, a bucket, shears, #c:gears/gold and machine_frame/pity
EXIT:0
```

**Fail-capable, four ways, all `EXIT:1`:** the control leg (the same Nightly without the package)
stops at its first `give` (`FAIL: the machine item did not register`); `SELFTEST=1` flips B
(`FAIL: the water is 200, expected 201`); **`SELFTEST=rancher`** flips DA's milk by one mB
(`FAIL: the milk one milking gives is 1000, expected 1001`); and phases DC, DD and DE are in-run
counterfactuals (no animal, 399 FE, a full container, four failing draws).
`check-e2e-logs.py industrialforegoing-e2e --strict` reads **24/24**.

**Harness facts this slice added** (each cost a run):

- **`craft_recipe.py` could not place two of a non-stackable item.** `give shears 2` is **two
  one-item stacks**; the tool picked one source slot, right-clicked both cells, and the second
  shears stayed in the inventory — the rancher's `PPP/SBS/GMG` was the first recipe to name two
  shears. `place` now picks a source **per cell**, which leaves the stackable cases' sequence
  unchanged.
- **A pinned draw is spent by the next tick, not the next attempt.** The first run's sheep gave
  **3** wool for `draws 0 0`: the glue called the draw every tick, so the pin was consumed while
  the bar still fell. The tick now draws only when its fall reaches zero — and no longer burns the
  level's own random stream on ticks that cannot work.
- **A squid drowns on land.** The dye leg sums to ~60 ticks of fills and reads, more than an
  out-of-water squid survives, so the 15-slot fill runs **before** the summon and the working cell
  holds a water source for the three attempts (cleared again before the break leg).
- **A transient early leg is not this slice's defect.** One run failed phase C (`the sources is 2,
  expected 1`) before any of this slice's phases: the condensator counted B's second water source,
  the known flow interference the slice-2 notes record. The next run was clean and the two after it
  were too; the failure was not reproducible and touched no code this slice changed.

### Coverage (families this slice adds)

| family | coverage |
|---|---|
| `animal_rancher` (block + item) | `tested` — CZ places it from its item and reads it back; DG breaks it for its drop; K crafts it from its recipe |
| the 100-tick bar, 400 FE an operation, the `floor(100 × 0.35)` rest | `tested` — DA/DB spend exactly 400 and rest at 30; DC/DD refuse without spending; the arithmetic is `rancher::Rancher::tick` |
| the **single-block** working area (`RangeManager(BEHIND)`, not expanded) | `tested` — a cow in the cell east of a west-facing machine is `milkable 1`; the unit test pins the box and that a machine without a facing has none |
| the sheep's shearing (`Sheared`/`Color` → wool) | `tested` — DB: one red wool from `Color:14b`, `Sheared: 1b` after, and the same box again produces nothing |
| the 16 wool colours | `unit-tested` (`the_sixteen_colours_are_vanilla_s_dye_order`, `a_sheep_gives_one_two_or_three_wool_of_its_colour`); red in game |
| the cow's and goat's milking | `tested` — DA (cow) at 1,000 mB; the goat shares the arm by type id (`the_arms_are_the_ones_the_jar_names`) |
| `isShearable`'s `!isBaby()`, `mobInteract`'s `!isBaby()` | `unit-tested` (`the_arms_are_the_ones_the_jar_names`) |
| the 8,000 mB milk tank, Titanium's default `Action.BOTH` | `tested` — DA/DE/DG read it through the entity and the declared capability; DF drains 1,000 mB through that capability; the "foreign fluid" refusal is unit-tested |
| the 15-slot output container, both ways | `tested` — DB writes it from the machine, DE fills all 15 through `/item replace` (the free-slot gate) and DG drops its 2 wool |
| the squid's dye and its two gates | `tested` — DE: a full container refuses, four failing draws refuse, four passing draws give one dye for 400 FE |
| the FE buffer as a capability | `tested` — DA/DB/DE spend it; `/industrialforegoing energy` writes it |
| the machine's item carrying its contents | `tested` — DG: `energy: 4600`, `Amount: 1000`, and the wool dropped beside the block |
| the carried recipe (`PPP/SBS/GMG`) | `tested` — phase K crafts it and consumes every ingredient (two shears included) |
| the carried advancement | `carried, not exercised` — it loads (no refused file) and unlocks nothing a command exposes |
| the augments (speed, efficiency) | `ported, not exercised in this machine` — the two saved slots and the seating path are the condensator's (phases M–Q); the arithmetic is unit-tested (`a_speed_augment_falls_the_bar_four_a_tick`, `an_efficiency_augment_shortens_the_bar_and_its_rest`) |
| the mooshroom, snow golem and bogged shears | `blocked(no-pin-shearable)` — see deviation 62 |
| the range addons (the area stays one block) | `not ported` — `range_addon_*` is another family (gap 9) |
| a GUI screen, redstone modes, a comparator, the config file | `not ported` — gaps 1, 2, 7, 8 |

### Deviations and gaps this slice adds

61. **The milk tank's fluid is `industrialforegoing:milk`, not `minecraft:milk`.** 26.3's fluid
    registry has three entries (`minecraft:empty`, `:water`, `:lava`, measured in the prepared
    root's `registries.json`); NeoForge's `minecraft:milk`, which the jar's bucket interaction
    drains, does not exist here. The port declares its own key (as `latex`/`essence` are declared);
    a user notices a tank of this package's milk rather than of the Java pack's.
62. **Only the sheep's shear arm is ported.** Upstream reaches four vanilla `Shearable`s through the
    fake player's shears; the pin has neither the `Shearable` interface nor a shear call, and each
    of the other three shears is an entity-specific conversion rather than a drop list (a mooshroom
    into mushrooms and a cow, a snow golem's pumpkin, a bogged's mushrooms). The mooshroom is **not**
    routed to the milk arm either, because upstream would shear it first (`the_arms_are_the_ones_the_jar_names`).
    A user notices that a mooshroom or a snow golem in the box does nothing.
63. **The two draws are made once per attempt.** The jar draws `nextInt(3)` inside the shearing arm
    and the four booleans inside the squid's, so a machine with both would consume a different
    number of the level's values. Nothing fixes the position of a shared stream, and drawing once at
    the attempt is what `/industrialforegoing draws` can pin; recorded, not faked.
64. **The sheep's `Sheared` is written through the entity's saved data.** There is no `setSheared` at
    the pin, so the port merges `Sheared: 1b` with `entity_merge_nbt` (the `/data merge entity`
    path); the entity reloads from that data, so its synced state and its next `isShearable` both
    read bare. The wool's colour comes from the same compound's `Color`.
65. **The speed addon falls the bar from the first tick.** Titanium sets `progressIncrease` in
    `onTickWork`, which runs after the bar's own `setProgress`, so its first tick after seating a
    speed addon falls 1. The port falls by the addon from the first tick — the model this port's
    condensator has used since slice 1 (one tick at 20 TPS).
66. **The tank is written through the compound and drained through the capability.** The pin's
    `native_fluid_insert` refuses a mod fluid (the chamber's measured route, slice 5's deviation 19),
    so nothing fills this tank but the machine's own milking and `/industrialforegoing milk`; a
    foreign fluid in it blocks the milking arm exactly because a NeoForge tank holds one fluid
    (`the_tank_holds_milk_and_a_foreign_fluid_blocks_a_fill`).
67. **The processing addon is not ported** (gap 3b, the same as the other machines), so one
    operation a cycle.
67b. **The tick only rewrites a tank this machine filled.** The jar's tank is a NeoForge tank that
    holds one fluid; the port writes the `fluids` compound only when the milking changed it, so a
    fluid a pipe put there keeps its own id instead of being rewritten as milk (or, on the clamp
    path, as water).
68. **This machine's own augment seating is not in its e2e.** The path (`use_item_on` →
    `level_tick_post`) and the arithmetic are the condensator's (phases M–Q) and this module's tests;
    no phase of CZ–DG seats an addon in the rancher — the same recorded position as the chamber, the
    latex unit and the duplicator.

### The package (0.2.12)

| | |
|---|---|
| version | `0.2.12` |
| pin | `native-mod`, format `native-1/0a875da…/e59da90…`, for 26.3 |
| size | **390,790 B**, 457 entries (961,991 B unpacked), no packed `Cargo.lock` |
| SHA-256 | `28eef176332c277538d8fc5d23bf60aac8eb226407b6a5895cfa47cbd9618826` (two clean-lock builds `cmp`-identical) |
| `check` | `industrialforegoing 0.2.12 (native-mod, format …)`, exit 0 |
| `fits` | `0a875da  made for`, `0b14f8a  fits`, both exit 0 |
| `check-recipe-types` | `industrialforegoing: ok` |
| runtime | `src/runtime.rs` packed = tree, `83ae3b11…` |
| launcher | `Compiling industrialforegoing (1 of 1)`, `native-0a875da-cf2a427bb411`, exported `"version":"0.2.12"` |
| gate | `verify-sdk-package.py industrialforegoing` **1/1** |
| tests | 232 (was 206; +26: fifteen rules in `src/rancher.rs`, ten glue tests in `src/animalrancher.rs`, one content test) |

### The changelog for the 0.2.12 update

> Updates the entry this campaign already has (retaining its open PR). **New: the Animal Rancher** —
> the first of the animal machines. A 100-tick bar, a 10,000 FE buffer at 400 FE an operation, an
> 8,000 mB milk tank (Titanium's default both-ways tank) and a 15-slot output container, working on
> the **single block behind** the machine and resting at 35 ticks after a success. At zero it takes
> the first of three arms: a **sheep** is sheared for 1-3 wool of its colour (its `Sheared`/`Color`
> read from its saved data, `Sheared: 1b` written back), a **cow** or a **goat** fills the tank with
> 1,000 mB of milk, and a **squid** gives a black dye on its four draws when the output has a free
> slot. The jar's shearing is a fake player's shears and its milking a bucket in that player's hand;
> the pin has neither, so the port performs the same effects itself, and the milk's fluid is
> `industrialforegoing:milk` because 26.3 has no milk fluid. Both ships with its shaped recipe
> (`PPP/SBS/GMG` from `#c:plastics`, a bucket, shears, `#c:gears/gold` and `machine_frame/pity`), its
> name, model, loot, pickaxe entry and the Agriculture & Husbandry tab. Proven in game: a cow in the
> working block fills the tank with 1,000 mB for exactly 400 FE, a red sheep gives one wool and is
> left bare (the same box then produces nothing), an empty box and 399 FE each produce nothing, a
> full output and four failing draws each refuse the squid's dye while four passing draws give it, the
> tank drains 1,000 mB through the declared capability, and a broken rancher's item carries 4,600 FE
> and 1,000 mB while its two wool drop beside it. `src/runtime.rs` is unchanged, byte for byte;
> `src/rancher.rs` is a ninth pure module. The remaining families (the other animal machines, the
> generators, the conveyors, the GUI) are the next slices.


## Slice 14 — review round two: the four blockers (0.2.13, 2026-11-23)

**This is a repair slice, not a new family.** The owner's review accepted four blockers against the
delivered 0.2.12 package; each is answered here with a failing test first, a minimal repair, and an
in-game assertion. No new machine, item or recipe is added, and `src/runtime.rs` is untouched.

| # | the reviewer's sentence | what changed |
|---|---|---|
| 1 | *"Strip `Items` from both the Latex Processing Unit and Mob Crusher's carried data and exclude it from their carry conditions. Horizon already drops the inventories separately."* | both payloads are now **fresh allowlists** (`id`, `energy`, `progress`/`last_xp`, `fluids`, `augments`, the machine id) instead of a snapshot with `Items` removed late; `has_contents` no longer counts `Items`. The chamber's payload had the same `§9m` violation (its 11 slots), fixed the same way and recorded below. |
| 2 | *"Compare full stack data when merging loot and preserve damage and components. Bind pending loot and XP to the machine instance, and return rewards to the world if that instance cannot accept them."* | `dissolution::insert` merges only `ItemStack::is_stackable_with` (item **and** damage/components) and grows the slot's own stack, so both survive; it returns the leftover. Pending loot and XP carry a per-machine instance id (written into the block entity, carried on its item); a full container → `LevelRef::spawn_item`, a full tank → `award_experience`, a machine broken with a reward still queued → its own drop list (`event.drops`) and its orbs (`event.experience`). |
| 3 | *"Query mobs only on powered work attempts in both the Slaughter Factory and Mob Crusher. Bound or release the crusher's fake actors. Have the Fluid Laser check recipe eligibility before applying damage."* | `crusher::tick_with`/`slaughter::tick_with` take the working-area scan as a closure and call it **only** when the bar reaches zero and the buffer can pay; the crusher releases its fake actor (`PlayerRef::remove_fake`) right after the hurt; the fluid laser lists the catalyst+rarity candidates first and reads an entity gate only for one of them, so an ineligible recipe never damages its gate entity. |
| 4 | *"Restore the upstream MIT copyright line in `LICENSE` and `LICENSE-NOTICE.md`."* | `LICENSE` line 3 is the upstream line **verbatim** (`Copyright (c) 2017 Buuz135`, read from `InnovativeOnlineIndustries/Industrial-Foregoing` at `ce2852db`); the notice quotes it with the commit. The port's own line stays on line 4. |

### TDD, in order (the red first)

The seven new rules and three new payload/harvest tests were written against the 0.2.12 tree.
`evidence/industrialforegoing/sdk-test-red-slice14.log`:

```
thread 'crusher::tests::the_working_area_is_queried_only_on_a_powered_attempt' (3390776) panicked at src/crusher.rs:474:9:
assertion `left == right` failed: an unpowered machine must not query the working area
  left: 5
 right: 0
thread 'dissolution::tests::a_carried_chamber_payload_is_an_allowlist_without_its_container' (3390779) panicked at src/dissolution.rs:969:9:
thread 'dissolution::tests::a_product_with_another_component_does_not_merge_into_the_same_item' (3390783) panicked at src/dissolution.rs:912:9:
assertion `left == right` failed: the marked stack was not grown: a different patch is a different stack
  left: Some(2)
 right: Some(1)
thread 'fluidchain::tests::a_carried_payload_is_an_allowlist_without_its_container' (3390808) panicked at src/fluidchain.rs:1284:13:
thread 'mobcrusher::tests::a_carried_crusher_payload_is_an_allowlist_without_its_container' (3390875) panicked at src/mobcrusher.rs:1142:9:
thread 'mobcrusher::tests::a_reward_is_bound_to_the_machine_that_earned_it' (3390879) panicked at src/mobcrusher.rs:309:5:
thread 'slaughter::tests::the_working_area_is_queried_only_on_a_powered_attempt' (3390951) panicked at src/slaughter.rs:435:9:
assertion `left == right` failed: an unpowered machine must not query the working area
  left: 5
 right: 0
test result: FAILED. 233 passed; 8 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.01s
```

Green after the repair: **242 passed, 0 failed** (`sdk-test.log`, `Compiling industrialforegoing
v0.2.13`), clippy 0 warnings (`sdk-clippy.log`), `cargo fmt --check` clean.

The tests that pin the repairs: `crusher::tests::the_working_area_is_queried_only_on_a_powered_attempt`
and its slaughter twin (a closure counts the scans: 0 while unpowered, 0 while the bar falls, 1 on the
attempt); `slaughter::tests::the_working_area_is_queried_only_on_a_powered_attempt`;
`dissolution::tests::a_product_with_another_component_does_not_merge_into_the_same_item`,
`a_product_with_the_same_components_and_damage_merges_and_keeps_them`,
`a_product_that_fits_nowhere_comes_back`; `fluidchain::tests::a_carried_payload_is_an_allowlist_without_its_container`,
`mobcrusher::tests::a_carried_crusher_payload_is_an_allowlist_without_its_container`,
`dissolution::tests::a_carried_chamber_payload_is_an_allowlist_without_its_container`;
`mobcrusher::tests::a_reward_is_bound_to_the_machine_that_earned_it`;
`fluidlaser::tests::an_ineligible_recipe_s_gate_is_never_asked`.

### In game, phases DH–DK (and the previous package's four reds)

`evidence/industrialforegoing-e2e/e2e-launcher.log` (green, `PASS` + `EXIT:0`):

```
== DH: a broken latex processing unit's item carries no Items ==
  break: {"drops":{"industrialforegoing:dryrubber":5,"industrialforegoing:latex_processing_unit":1},...}
  carried item: ... {components: {"minecraft:block_entity_data": {progress: 0, id: "industrialforegoing:latex_processing_unit", energy: 4000, fluids: [...500 mB latex...]}}, count: 1, ...}
  the payload carries the machine's own keys and no Items; the five dryrubber dropped
== DI: a named, damaged stack survives the crusher's output merge ==
  the container: [{... "Named Beef" ..., count: 1, Slot: 0b, id: "minecraft:beef"}, {count: 2, Slot: 1b, id: "minecraft:leather"}, {count: 1, Slot: 2b, id: "minecraft:beef"}, {... "Named Sword", "minecraft:damage": 17 ...}]
  the named stack kept its name and count, the plain beef went beside it, the damaged sword kept 17
== DJ: a full output container gives the reward back to the world ==
  the cow's loot on the floor: 2
  the reward the container could not take is on the floor
== DK: a fluid laser base at an ineligible depth applies no gate damage ==
  the wither's health before: 100.0
  the wither's health after one bar at depth 300: 100.0
  depth 300: no recipe and no damage; the wither is still at 100.0
```

**The four reds are the delivered 0.2.12 package's own runs** (`tools/probe-review14.sh`, one leg each,
`review14-before-*.log` in the evidence directory):

| leg | 0.2.12's answer |
|---|---|
| DH | `FAIL: the carried payload still holds Items: … Items: [{count: 2, Slot: 0b, …}, {count: 3, Slot: 1b, …}]` |
| DI | `FAIL: the named stack left the container (its name was lost in the merge)` — the cow's beef grew the named stack to `count: 3` and dropped the component |
| DJ | `FAIL: a full output container lost the cow's loot (nothing on the floor)` |
| DK | `FAIL: an ineligible base still damaged the gate entity (100.0 -> 95.0)` |

and the same probe on the delivered 0.2.13 package is green (`review14-after.log`, `PROBE PASS`,
`EXIT:0`). The control leg (the same Nightly without the package) stops at its first `give`
(`FAIL: the machine item did not register`) → `EXIT:1`; `SELFTEST=1` still fails at phase B
(`FAIL: the water is 200, expected 201`) → `EXIT:1`. `check-e2e-logs.py industrialforegoing-e2e
--strict` reads **logs=24 ok=24**.

### `§9m` applies to the chamber too (found while doing 1)

The reviewer named two machines; the rule is *any* container this package spills. The chamber's
payload was the same snapshot clone, so a chamber broken with the 11 slots full would have carried
`Items` **and** the engine would have spilled them — a duplicated stack per slot on placement. It is
the same three-line repair (an allowlist of `id`/`energy`/`progress`/`fluids`/`augments`) and the same
test (`a_carried_chamber_payload_is_an_allowlist_without_its_container`). A user notices nothing except
that a re-placed chamber no longer doubles its contents.

### Deviations and notes this slice adds

69. **A hurt may leave a blacklisted mob alive.** The instant path deals `health + 1`, so a mob with
    damage reduction can survive one attempt and is hit again 10 ticks later (recorded for 0.2.10);
    the fake actor is now released after **every** hurt, landed or not.
70. **The reward's world-return is a spawned item at the block's middle (pickup delay 10) and
    experience orbs at the same point.** The queue is in memory, so a server restart loses a reward
    that was queued between a death and the machine's next tick — the same window upstream closes
    synchronously inside `instantKill`; the window here is one tick.
71. **`machine` is a saved key on the crusher.** It is minted on the machine's first tick and travels
    on its item, so a broken-and-replaced crusher keeps its own pending rewards; an entry bound to a
    machine id that is no longer there is given to the world by the next machine at that position.
72. **The carried payloads are allowlists, not snapshots.** A key this package adds to a machine
    later has to be added to its allowlist explicitly; the trade is that an engine-side key (such as
    `Items`) can never ride along by accident.

### Coverage (families this slice touches)

| family | coverage |
|---|---|
| the latex processing unit's carried payload | `tested` — DH: no `Items` in the payload, the five dry rubber drop as items |
| the mob crusher's carried payload | `unit-tested` (`a_carried_crusher_payload_is_an_allowlist_without_its_container`); CR reads the tank/buffer/`last xp` back after a break |
| the chamber's carried payload | `unit-tested` (`a_carried_chamber_payload_is_an_allowlist_without_its_container`); AE reads the buffer and latex back |
| the full-stack-data merge | `tested` — DI: a named stack keeps its name and count, the plain beef goes to its own slot, a damaged named sword keeps 17 |
| a full container's reward | `tested` — DJ: the cow's loot is on the floor |
| pending loot/XP bound to the machine | `unit-tested` (`a_reward_is_bound_to_the_machine_that_earned_it`); the one-tick window in which a broken machine flushes a queued reward to its own drop list is `ported, not exercised` — no ctl read reaches the queue, and the window is one tick |
| the working-area query only on powered attempts | `tested` (count of scans) for both machines; in game the idle legs CB/CD/CN/CP still read `victims` unchanged and spend nothing |
| the crusher's fake actor | `ported, not observable` — the kill still lands (CO and DJ both) while the handle is released after the hurt; the server's fake-player list has no ctl read |
| the fluid laser's eligibility-before-damage | `tested` — DK: 100 → 100 health at depth 300; the ether leg BJ still takes 5 a bar at depth 101 |
| the licence attribution | `tested` by reading the packed `LICENSE` (`Copyright (c) 2017 Buuz135`) |

### The package (0.2.13)

| | |
|---|---|
| version | `0.2.13` |
| pin | `native-mod`, format `native-1/0a875da…/e59da90…`, for 26.3 |
| size | **398,113 B**, 457 entries (992,499 B unpacked), no packed `Cargo.lock` |
| SHA-256 | `a0c1d8cd75db5f24149f0c2362a73d79f5e8b79fa5136c34fa99ca23b35648b7` (two clean-lock builds `cmp`-identical) |
| `check` | `industrialforegoing 0.2.13 (native-mod, format …)`, exit 0 |
| `fits` | `0a875da  made for`, `0b14f8a  fits`, both exit 0 |
| `check-recipe-types` | `industrialforegoing: ok` |
| runtime | `src/runtime.rs` packed = tree |
| launcher | `Compiling industrialforegoing (1 of 1)`, `native-0a875da-76ffa82b6863`, exported `version = "0.2.13"` |
| gate | `verify-sdk-package.py industrialforegoing` **1/1** |
| tests | 242 (was 232; +10: the scan counts ×2, the merge trio, the three payloads, the binding, the laser order, the chamber's payload) |

### The changelog for the 0.2.13 update

> Updates the entry this campaign already has (retaining its open PR). **Review repairs, no new
> content.** The Latex Processing Unit's and Mob Crusher's carried `block_entity_data` are fresh
> allowlists of the machines' own keys — the block inventory is never on the item, because the engine
> spills it — and the Dissolution Chamber's payload gets the same repair (`§9m`). The crusher's loot
> merge compares whole stacks, so a stack with a component or damage is never joined to one without,
> and both survive a merge; pending loot and experience are bound to the machine instance that earned
> them, a full output container gives the reward back to the world instead of dropping it, a full
> essence tank returns the excess as experience, and a machine broken with a reward still queued puts
> it on its own drop list. The Slaughter Factory and the Mob Crusher query their working area only on
> a tick that actually attempts work (bar at zero **and** the FE in hand) instead of every tick, the
> crusher releases its connectionless fake player after each hurt, and the Fluid Laser Base checks a
> recipe's catalyst and rarity **before** its entity gate, so an ineligible recipe no longer damages
> the entity the gate names. `LICENSE` carries the upstream copyright line verbatim
> (`Copyright (c) 2017 Buuz135`), quoted with its commit in `LICENSE-NOTICE.md`. Proven in game: a
> broken unit's item carries no `Items` while its five dry rubber drop; a named stack keeps its name
> and count when a cow's plain beef arrives, and a damaged named sword beside it keeps its 17; a full
> output container puts the cow's reward on the floor; and a base at depth 300 runs no recipe and
> leaves the wither in its box at 100 health — each of those four failed on the delivered 0.2.12
> package (`review14-before-*.log`). `src/runtime.rs` is unchanged, byte for byte.

## Slice 15 — the sewage chain: `sewer` + `sewage_composter` (0.2.14, 2026-11-24)

**The slice: gap 9's "the jar's other machines (mycelial, conveyors, laser drills, the refinery,
**the sewage chain**)"** (`notes.md:1172`, and `fertilizer` named at `notes.md:2982`). It gives the
already-declared sewage fluid a **source** (as slice 6 did for latex, slice 9 for pink slime and
slice 11 for essence) and makes `fertilizer` the first item of this family the port can actually
make. Tier **machines** (ledger): two block entities with tanks, one container, FE buffers, server
ticks and commands — no renderer, dimension or AI beyond the scan of the pen above.

### The artefact, enumerated (the brief's inferred names were stale)

The brief's `sewage_collector` / `AnimalByproductRecolectorTile` names do not exist at this commit.
The jar (`industrialforegoing-1.21-3.6.39.jar`, SHA-256
`abeb6446…4bb`) and the source at `Buuz135/Industrial-Foregoing` **`ce2852db`** (clone read for
behaviour, deleted) name:

| real id | source of the number | the number |
|---|---|---|
| `industrialforegoing:sewer` — `SewerBlock`/`SewerTile`, lang `block.industrialforegoing.sewer = Sewer` (jar `assets/…/lang/en_us.json`) | `SewerTile.work()` line 76; `SewerConfig` | `50 × animals` mB of sewage; `RangeType.TOP` = the single block above; 100-tick bar; **10 FE per operation, charged `× (animals + 1)`** (the `++amount` inside the `if`, documented by `SewerConfig`'s own "Calculated as [VALUE * (amount + 1)]"); 10,000 FE; sewage tank 8,000 mB `Action.DRAIN` |
| `industrialforegoing:sewage_composter` — `SewageComposterBlock`/`SewageComposterTile`, lang `Sewage Composter` | `SewageComposterTile.canIncrease`/`onFinish`; `SewageComposterConfig` | **1,000 mB** of sewage → **1 fertilizer**; 100-tick rising bar; **40 FE a tick** (4,000 FE/operation); 10,000 FE; 8,000 mB fill-only tank; 12-slot output-only container (`setInputFilter(stack → false)`) |
| `industrialforegoing:fertilizer` — `FertilizerItem`, `models/item/fertilizer.json`, `textures/item/fertilizer.png` | `data/c/tags/item/fertilizers.json` | `c:fertilizers` = fertilizer + bone meal |
| `industrialforegoing:sewage` fluid | `data/c/tags/fluid/sewage.json`, `fluid_type.industrialforegoing.sewage` | the fluid the chain produces and consumes |

Both blocks are `Properties.ofFullCopy(IRON_BLOCK)` with `RotationType.FOUR_WAY` (the jar's
four `subfacing` blockstates, carried unchanged); the jar's shaped recipes are
`sewer` **PEP/BMB/BGB** (plastic, bucket, brick ×4, pity frame, iron gear) and `sewage_composter`
**PFP/DMD/BGB** (plastic ×2, furnace, piston ×2, pity frame, brick ×2, iron gear).

**Upstream defect fixed.** `SewerTile.work()` increments `amount` *after* the fill but *inside* the
`if`, so a successful attempt charges FE for `animals + 1` operations while producing only
`50 × animals` mB. This is the jar's own documented behaviour (the config comment says so), so it
is carried as a **deviation**, not "fixed": one cow gives 50 mB and costs 20 FE. The pure rule
pins it (`one_cow_gives_fifty_mb_and_costs_twenty_fe`) and the in-game leg asserts the same 20 FE.

### TDD, in order

1. **Red** (`src/sewage.rs`, the rules as 15 tests with the two `tick` bodies at `todo!()`;
   `evidence/industrialforegoing/sdk-test-red-slice15.log`): **244 passed, 9 failed**, every new
   failure the verbatim `not yet implemented: the sewer's bar and per-animal collection` / `… the
   composter's rising bar and one fertilizer per 1000 mB` (`src/sewage.rs:105` and `:181`).
2. **The rules** (`src/sewage.rs`, a ninth pure module — `runtime.rs` stays byte-identical):
   `Sewer` (bar down, 50 mB/animal, the `(animals + 1)` FE charge, the tank clamp, the empty-pen
   counterfactual) and `Composter` (bar up, the 1,000 mB and free-slot gates, 40 FE/tick, one
   fertilizer, the augment timing).
3. **The glue** (`src/sewernet.rs`): both declarations, the Parts (placement rotation, augment
   seating, ticks), the tanks and container, the carried payloads, the readouts and the setters.
   Ten glue tests plus `content::the_sewage_chain_is_carried` pin the carried files.
4. **In game**, phases DL–DM (below) plus the two recipes added to `craft_recipe.py`'s phase K,
   `PASS` + `EXIT:0`.

**Two defects found in game and fixed before the green run** (systematic debugging): the glue called
`fill` a second time on the amount the pure `tick` had already added (100 mB instead of 50 — the
verbatim failure `FAIL: the sewage one cow gives is 100, expected 50` in the first run's log), and
`industrialforegoing:sewage` was missing from `dissolution::DECLARED_FLUIDS`, so the capability
reported `empty 0 mB` and the server logged `An unrecognized live fluid id is unavailable`. Both
are unit-pinned now (the one-cow rule and `the_declared_fluids_are_the_recipes_own`).

### In game (`evidence/industrialforegoing-e2e/e2e-launcher.log`, phases DL–DM)

```
== DL: the sewer fills its tank from the animal in the block above ==
  an empty pen: 0 mB and 0 FE spent
  Sewer at [320, 101, 0]: 9980/10000 FE, tank industrialforegoing:sewage 50/8000 mB, capability industrialforegoing:sewage 50 mB, animals 1, progress 95/100, facing west, augments speed 1 efficiency 1.00, t=10890
  one cow: 50/8000 mB, capability industrialforegoing:sewage 50 mB, 20 FE
== DM: the composter turns 1,000 mB of sewage into one fertilizer ==
  Sewage Composter at [322, 101, 0]: 6000/10000 FE, tank industrialforegoing:sewage 0/8000 mB, capability industrialforegoing:sewage 0 mB, output 1x industrialforegoing:fertilizer, progress 0/100, facing west, augments speed 1 efficiency 1.00, t=11028
  138 ticks, 4,000 FE and 1,000 mB for 1x industrialforegoing:fertilizer
```

Fail-capable: the **control** leg (same Nightly, no package) stops at its first `give`
(`FAIL: the machine item did not register`) → `EXIT:1`; **`SELFTEST=sewage`** flips DL's 50 mB to
51 (`FAIL: the sewage one cow gives is 50, expected 51`) → `EXIT:1`; the empty pen is an in-run
counterfactual (0 mB, 0 FE). `check-e2e-logs.py industrialforegoing-e2e --strict` reads **26/26**
(the 24 earlier legs plus the two new ones).

### Coverage (families this slice adds)

| family | coverage |
|---|---|
| `industrialforegoing:sewer` (block + item) | `tested` — DL places it from its item, reads `facing west`, the block id and the loot's self-drop; `content::the_sewage_chain_is_carried` |
| the `sewer` shaped recipe | `tested` — phase K crafts it from `#c:plastics`, a bucket, `#c:gears/iron`, brick and a pity frame, with every ingredient consumed |
| the 8,000 mB sewage tank and the declared capability | `tested` — DL: tank 50/8000 mB and `capability industrialforegoing:sewage 50 mB` after one cow |
| the 100-tick bar, 50 mB/animal and the `(animals + 1)` FE charge | `tested` — DL: an empty pen gives 0 mB/0 FE; one cow gives exactly 50 mB for 20 FE; the pure rule pins the arithmetic |
| `RangeType.TOP` single-block scan | `tested` — DL: the NoAI cow is in the block **above**, and `animals 1` is read back |
| `industrialforegoing:sewage_composter` (block + item) | `tested` — DM places it from its item and reads both tanks and the output through the readout |
| the `sewage_composter` shaped recipe | `tested` — phase K crafts it from the jar's PFP/DMD/BGB grid and consumes everything |
| the 1,000 mB → 1 fertilizer operation | `tested` — DM: 138 ticks, 4,000 FE, tank 1,000 → 0, `output 1x industrialforegoing:fertilizer` |
| the 12-slot output-only container | `tested` — DM reads the product out of it; the empty pen and the gate tests cover "no product" |
| `industrialforegoing:fertilizer`, `c:fertilizers` | `tested` — DM makes it; the tag is carried (with bone meal) and pinned by `content::the_sewage_chain_is_carried` |
| the sewer's second tank (`essence`) and the XP-orb/player arms | `not ported` — `industrialforegoing:essence` already has its source (the mob crusher); the pin exposes no XP-orb value / player-XP write with the jar's semantics |
| a GUI screen, redstone control, a comparator | `not ported` — gaps 1, 2, 7 |
| the sewage bucket and the sewage fluid block | `not ported` — containers of an already-declared fluid, not part of the machine chain |

### Deviations and gaps this slice adds

73. **The sewer's essence tank is not ported.** Upstream's `SewerTile` has a second 8,000 mB
    `essence` tank fed by XP orbs (`value × 20` mB) and players (`totalExperience × 20` mB). This
    slice ports the sewage source and marks the essence arm `not ported`; `industrialforegoing:essence`
    is already sourced by the Mob Crusher (slice 11), so nothing is sourceless.
74. **The `(animals + 1)` FE charge is carried, not corrected.** See *Upstream defect fixed* above:
    the jar's config documents it as the formula, so it is a design choice, not a bug.
75. **The tank faces are wider than the jar's `Action.DRAIN`/`FILL` at the capability level.** The
    pin resolves a declared fluid's capability only when the tank is reachable as a resource
    (measured: an undeclared id reads `empty` with `An unrecognized live fluid id is unavailable`);
    the drain/fill semantics still hold because the pin's insert/extract only move water and lava.

### The package (0.2.14)

| | |
|---|---|
| version | `0.2.14` |
| pin | `native-mod`, format `native-1/0a875da…/e59da90…`, for 26.3 |
| size | **422,257 B**, 483 entries (no packed `Cargo.lock`) |
| SHA-256 | `10e7f0ee53b09d9e3fdb4fb17f50009034d39d38ea18e06592e099107c16faa9` (two clean-lock builds `cmp`-identical) |
| `check` | `industrialforegoing 0.2.14 (native-mod, format …)`, exit 0 |
| `fits` | `0a875da  made for`, `0b14f8a  fits`, both exit 0 |
| gate | `verify-sdk-package.py industrialforegoing` **1/1** |
| tests | 262 (was 242; +15 pure, +10 glue, +1 content — minus the adjusted list test) |
| launcher | `Compiling industrialforegoing (1 of 1)`, `native-0a875da-82fd3429c12d`, exported `version = "0.2.14"` |

### The changelog for the 0.2.14 update

> Updates the entry this campaign already has (retaining its open PR). **New: the sewage chain.**
> The Sewer counts the `Animal`s in the block above (the jar's `RangeType.TOP` at range 0) and fills
> a drain-only 8,000 mB `industrialforegoing:sewage` tank with 50 mB each at 10 FE × (animals + 1)
> from a 10,000 FE buffer on a 100-tick bar; an empty pen produces nothing and spends nothing. The
> Sewage Composter takes 1,000 mB of sewage per 100-tick, 40 FE-a-tick operation and inserts one
> `industrialforegoing:fertilizer` into a 12-slot output-only container; both machines' jar recipes
> are carried and crafted in game. `industrialforegoing:sewage` is now a declared fluid key, so the
> tank is readable through the capability. `src/runtime.rs` is unchanged, byte for byte; the new
> rules live in `src/sewage.rs`. The sewer's second tank (essence), the utility bucket/block and the
> GUI are recorded gaps.

## Slice 16 — the Plant Fertilizer (`industrialforegoing:plant_fertilizer`, 0.2.15, 2026-11-24)

**The slice: gap 9's "the jar's other machines (mycelial, conveyors, laser drills, the refinery,
the sewage chain)"** (`notes.md:1172`; `fertilizer` named at `notes.md:3119`). It is the natural
consumer of the fertilizer slice 15 now makes. Tier **machines** (ledger): a block entity with an
input container, an FE buffer and a server tick, no renderer or menu. Chosen because every number
is in the artefact and the pin exposes the one host call it needs (`LevelRef::bone_meal`).

### The artefact, read first (`Buuz135/Industrial-Foregoing` at `ce2852db`)

| value | source | the artefact's number |
|---|---|---|
| `maxProgress` | `PlantFertilizerConfig.java:33` | **50** (its comment says "Default: 100" — stale; the field is the behaviour) |
| `powerPerOperation` | `PlantFertilizerConfig.java:36` | **1000** (comment says 400 FE — stale; carry the field) |
| `maxStoredPower` | `PlantFertilizerConfig.java:39` | **10,000** |
| input | `PlantFertilizerTile.java:54` | **18** slots (`3 * 6`), `c:fertilizers` input filter, output filter `false` |
| work | `PlantFertilizerTile.java:66-92` | first item; shrink **1**; `performBonemeal`; `WorkAction(0.25, 1000)` if still a valid target, `(0.5, 1000)` after `increasePointer` when finished, `(0.5, 0)` when not a target, `(1, 0)` with no input or no FE |
| cooldowns | `IndustrialWorkingTile.java:94`, `floor(maxProgress × amount)` | **12 / 25 / 25 / 50** ticks |

`RangeType.BEHIND` at range 0 (`RangeManager.java:71-73`) is the single cell opposite the machine's
`subfacing`; the block is `Properties.ofFullCopy(IRON_BLOCK)` with `RotationType.FOUR_WAY`
(`PlantFertilizerBlock.java:42,53`). The config comments contradict their own fields; the fields
win and the discrepancy is recorded as a deviation, not an "off-by-one" to correct.

### TDD, in order

1. **Red** (`src/plantfert.rs`, eleven pure rules with the two `todo!()` bodies in `tick`):
   `269 passed; 4 failed`, verbatim `not yet implemented: the pointed-block cooldown and pointer
   advance` and `not yet implemented: the bonemeal's FE, stack shrink and cooldown`
   (`evidence/industrialforegoing/sdk-test-red-slice16.log`).
2. **The rules** (`src/plantfert.rs`, a tenth pure module — `runtime.rs` stays byte-identical):
   `Attempt`/`Step`, the falling bar, the 1,000 FE gate, the one-item shrink and the three cooldowns.
3. **The glue** (`src/plantnet.rs`): the declaration, the 18-slot input container, the rotation and
   augment seat, the bonemeal tick through `LevelRef::bone_meal`, the carried-item payload, the
   harness readout and setters. Five glue tests plus `content::the_plant_fertilizer_is_carried`.
4. **In game**, phase DN below, plus the recipe's three tags now carried by this package.

### Harness investigation (no product change)

Phase C of the existing e2e ("one source condenses nothing") intermittently read two sources where
one was placed. This is a water-flow/latency race in the harness, not a product defect: a source
placed by one console command flows into the other neighbour cells during the following chat
round-trips, so the count an attempt sees depends on how long those round-trips took. Probing the
pin's `fluid_state(...).is_source()` showed it also counts fluid left in a solid neighbour cell, so
the condensator's block-state comparison was kept unchanged — it is the correct test at this pin.
Several harness timings were tried and the original water-leg sequence was restored; the flake logs
are kept under `evidence/industrialforegoing-e2e/e2e-launcher-flake*-slice16.log`. One real harness
fix stayed: the composter's FE assertion is now the exact 40-FE/tick delta from the first readout's
own progress, because the setter and that readout are separate commands and the bar can rise
between them. No assertion was weakened. The green leg proves one source gives no condensation and
two give exactly 200 mB for 1,000 FE.

**Brief detail corrected by the artefact:** `ctl command "data get block <pos> age"` is refused at
this pin for a block without a block entity (`The target block is not a block entity`), so the
crop's age is asserted from `ctl block <pos>`'s own state string
(`minecraft:cocoa[age=0,facing=west]` → `age=1` after the operation). The machine's item count still
comes from `data get block <machine> Items[0].count`, which a mod block entity does answer.

### Coverage (families this slice adds)

| family | coverage |
|---|---|
| `industrialforegoing:plant_fertilizer` (block + item) | `tested` — DN places it from its item, reads its facing and pointed cell; `content::the_plant_fertilizer_is_carried` |
| its shaped recipe (`PBP/LML/GRG`) | `tested` — carried from the jar, all three tags it names are shipped by this package (`#c:plastics`, `#c:gears/iron`, `#industrialforegoing:machine_frame/simple`) |
| the 18-slot input container | `tested` — DN puts one fertilizer in `container.0` and reads `Items[0].count` 1 → 0 |
| the 10,000 FE buffer and 1,000 FE cost | `tested` — DN: 10,000 → 9,000 FE for one operation |
| the 50-tick falling bar and 12/25-tick cooldowns | `tested` — DN reads the branch (1..12) after a successful crop; the pure rules pin 12 and 25 exactly |
| one bonemeal, one item, the pointed block behind | `tested` — DN reads a cocoa crop `age` 0 → 1 from `ctl block`'s state (`data get block … age` is refused for a block without a block entity) and the machine's own readout |
| the no-fertilizer counterfactual | `tested` — an equally powered second box leaves its crop at age 0 and all 10,000 FE |
| a GUI screen, redstone control, a comparator, the config file | `not ported` — gaps 1, 2, 7, 8 (numbers are the harness commands) |
| the `c:fertilizers` input filter at the container level | `not ported` — the pin has no per-slot item predicate; the tick only ever takes `industrialforegoing:fertilizer` |
| the processing/range augments and the 3×6 area at higher range | `not ported` — no range addon and one cell at range 0, as the artefact's default |

### Deviations and gaps this slice adds

76. **The config comments are stale.** `maxProgress`'s comment says 100 and `powerPerOperation`'s
    says 400, but the fields are 50 and 1,000. The port carries the fields, as the game does; a
    user sees a 50-tick bar and 1,000 FE, not the commented 100 ticks and 400 FE.
77. **The input filter is enforced by the tick, not by the container.** The pin's `ModContainer`
    has no item predicate, so a player can place any item in the 18 slots; only a fertilizer is ever
    consumed, and the other items stay put.
78. **No range augment.** `acceptsRangeUpgrades` is true upstream, but this package does not ship
    the range addon and the pin has no slot for it; the working area stays the one cell behind.

### The package (0.2.15)

| | |
|---|---|
| version | `0.2.15` |
| pin | `native-mod`, format `native-1/0a875da…/e59da90…`, for 26.3 |
| size | **439,047 B**, 496 entries (no packed `Cargo.lock`) |
| SHA-256 | `da80ff40c706c1ad96127f54fcbfe6d4bc87aafd2c1024e52dcc5c4b37966886` (two clean-lock builds `cmp`-identical) |
| `check` | `industrialforegoing 0.2.15 (native-mod, format …)`, exit 0 |
| `fits` | `0a875da  made for`, `0b14f8a  fits`, both exit 0 |
| tests | 279 (262 + 11 pure + 5 glue + 1 content) |
| launcher | `Compiling industrialforegoing (1 of 1)`, `native-0a875da-7697335398cd`, exported `version = "0.2.15"` |

### The changelog for the 0.2.15 update

> Updates the entry this campaign already has (retaining its open PR). **New: the Plant Fertilizer.**
> It takes the fertilizer the Sewage Composter now makes in an 18-slot input, spends 1,000 FE from a
> 10,000 FE buffer on a 50-tick bar to bonemeal the single block behind it, consumes one item and
> rests 12 ticks while the crop can still grow or 25 when it is finished. The jar's shaped recipe is
> carried and all three tags it names now ship in this package. `src/runtime.rs` is unchanged, byte
> for byte; the new pure rules live in `src/plantfert.rs`.

## Slice 17 — the Plant Gatherer (`industrialforegoing:plant_gatherer`, 0.2.16, 2026-11-24)

**The slice: gap 9** ("the jar's other machines … agriculture husbandry") and the
`plant_gatherer` id in `FINDINGS.md:40`'s block-family list, pre-chosen by the orchestrator's brief.
Tier **machines** (ledger): a block entity with an output container, an FE buffer and a server tick;
no renderer, no menu, no new hook. It is the harvest half of the family whose growth half slice 16
ported, and every number is in the artefact.

### The artefact, read first (`Buuz135/Industrial-Foregoing` at `ce2852db`)

| value | source | the artefact's number |
|---|---|---|
| `maxProgress` | `PlantGathererConfig.java:33` | **40** (its comment says 100 — stale; the field is the behaviour) |
| `powerPerOperation` | `:36` | **400** |
| `maxStoredPower` | `:39` | **10,000** |
| `maxSludgeTankSize` / `maxEtherTankSize` | `:42`, `:45` | 8,000 / 1,000 mB |
| output | `PlantGathererTile.java:69` | **15** slots (`3 * 5`), no filter |
| area | `:68,101` + `RangeManager.java:71-73` | `RangeType.BEHIND` at range 0 = the one cell behind `subfacing`; `amount = max(1, size/20) = 1` |
| work | `:114-123` + `BlockCropPlantRecollectable.java:45-64` | a mature `CropBlock`'s **actual** `Block.getDrops` → the output, the cell becomes air, `WorkAction(0.3, 400)` |
| immature / no FE / full output | `:126-131` | pointer advance, `WorkAction(1, 0)`, nothing spent |
| cooldown | `IndustrialWorkingTile.java:94` | `floor(40 × 0.3) = 12`, idle `40` |

The three source files were fetched read-only from the pinned commit (no clone kept); the jar's
blockstate, models, textures, recipe and advancement are the carried authority.

### TDD, in order

1. **Red** (`src/plantgather.rs`, ten pure rules with `tick` at `todo!()`;
   `evidence/industrialforegoing/sdk-test-red-slice17.log`): **`283 passed; 6 failed`**, each
   `not yet implemented: the harvest cooldown, the 400 FE cost and the output stacks`.
2. **The rules** (`src/plantgather.rs`, an eleventh pure module — `runtime.rs` stays byte-identical):
   `Attempt`, `Step`, `PlantGatherer::from_saved/bar_length/tick`; 400 FE, the 12-tick harvest
   cooldown, the 40-tick idle bar and the efficiency-augmented `floor(32 × 0.3) = 9`.
3. **The glue** (`src/plantgathernet.rs`): declaration, placement rotation, augment seat, the
   `LevelRef::block_drops` loot roll into the 15-slot container, the crop's removal, the FE/bar
   payload and the readouts; five glue tests. Plus `content::the_plant_gatherer_is_carried`.
4. **In game**, phase DO below, `PASS` + `EXIT:0`. Green **295 passed**.

### In game (`evidence/industrialforegoing-e2e/e2e-launcher.log`, phase DO)

```
== DO: the plant gatherer harvests the mature crop behind it for 400 FE ==
  Plant Gatherer at [330, 101, 0]: 0/10000 FE, progress 37/40, pointing [331, 101, 0], crop age none, output empty, facing west, augments speed 1 efficiency 1.00, t=9940
  immature crop behind the other box: output empty, 10000 FE untouched
  Items: 330, 101, 0 has the following block data: [{count: 1, Slot: 0b, id: "minecraft:wheat"}, {count: 3, Slot: 1b, id: "minecraft:wheat_seeds"}]
  the harvested cell: minecraft:air
  Plant Gatherer at [330, 101, 0]: 9600/10000 FE, progress 2/40, pointing [331, 101, 0], crop age none, output 1x minecraft:wheat, 3x minecraft:wheat_seeds, facing west, augments speed 1 efficiency 1.00, t=9987
  one harvest: wheat x1 and seeds x1 in the output, crop removed, 400 FE, floor(40*0.3) bar
```

**Fail-capable:** the control leg (same Nightly, no package) stops at its first `give` → `EXIT:1`;
`SELFTEST=plantgather` flips the exact wheat count to 2 → `FAIL: the exact harvested wheat count
is 1, expected 2` → `EXIT:1`; the immature crop behind the second machine is an in-run
counterfactual (0 drops, 0 FE). `check-e2e-logs.py industrialforegoing-e2e --strict` reads
**41/41**. Three runs failed in *pre-existing* flaky legs before DO (aim at the base, the water-flow
race, a stale `fill` readout) and the first green attempt failed at the new count assertion because
wheat seeds are a random loot roll; all four logs are kept as
`e2e-launcher-flake{1..4}-slice17.log` (flake1 is the count assertion). The assertion was corrected,
not weakened: the seed count is the loot table's own declared 1..3 roll, and the exact wheat count
is asserted and flipped by the selftest.

### Coverage (families this slice adds)

| family | coverage |
|---|---|
| `industrialforegoing:plant_gatherer` (block + item) | `tested` — DO places it from its item, reads the id and `facing west`; `content::the_plant_gatherer_is_carried` |
| its shaped recipe (`PHP/AMA/GRG`) | `tested` — phase K crafts it from `#c:plastics`, `#c:gears/gold` and `machine_frame/pity`, every ingredient consumed |
| the 15-slot output container | `tested` — DO's `data get block <machine> Items` reads the exact harvested ids and the wheat count; the readout repeats it |
| the single `RangeType.BEHIND` cell | `tested` — `pointing [331, 101, 0]` and the mature wheat there; the immature box is the counterfactual |
| the 40-tick bar, 400 FE and 12-tick cooldown | `tested` — DO: 10,000 → 9,600 FE, bar inside 1..12; the pure rule pins 12 exactly |
| the crop's post-harvest state | `tested` — `ctl block` on the cell reads `minecraft:air` with no `age` (the pin refuses `data get … age` on a block without a block entity) |
| the immature-crop counterfactual | `tested` — the second powered box keeps 10,000 FE and an empty output |
| the FE/bar carried on a broken machine's item | `unit-tested` — `plantgathernet::tests`; no in-game break leg this slice |
| the sludge (8,000 mB) and ether (1,000 mB) tanks, the ether-bar replant | `not ported` — this slice's shape is the input-free harvest machine; recorded as gap 80 |
| augments on this machine | `ported, not exercised in game` — the shared seat and arithmetic are the condensator's phases M–Q; the pure rule pins the efficiency cooldown |
| a GUI screen, redstone control, comparator, config file | `not ported` — gaps 1, 2, 7, 8 |

### Deviations and gaps this slice adds

79. **The config comment is stale.** `maxProgress`'s comment says 100, the field is 40; the port
    carries the field, as the game does. `powerPerOperation`'s comment and field both say 400.
80. **No sludge/ether tanks and no ether-bar replant.** The artefact's no-ether path removes the
    crop (`BlockCropPlantRecollectable.doHarvestOperation` sets air) and gives 10 mB of sludge per
    drop; the ether path costs 1 mB of ether to replant a seed. The brief scopes this slice to an
    input-free block entity with an output container, FE buffer and tick, so those two tanks and
    the replant arm are gaps, not fakes; the harvest is the artefact's no-ether behaviour.
81. **`CropBlock.isMaxAge` is expressed as an `age` property at its last declared value.** The jar
    has separate recollectables for nether wart, berries and cocoa; those ids are not carried, so a
    block of those families with an age at maximum would also be harvested — the same drops their
    own recollectables would give, with no behaviour invented.
82. **Wheat's seeds are a binomial loot roll** (`extra 3`, `p 0.5714286` in the 26.3 loot table), so
    the in-game leg asserts the exact wheat id/count and the seeds' declared 1..3 range. The selftest
    flips the exact wheat count, so the assertion is still fail-capable.

### The package (0.2.16)

| | |
|---|---|
| version | `0.2.16` |
| pin | `native-mod`, format `native-1/0a875da…/e59da90…`, for 26.3 |
| size | **453,037 B**, 509 entries (no packed `Cargo.lock`) |
| SHA-256 | `9b921a62ae8f50830a37ad4761bda17724b8359f7acda70f6915745587bfac6b` (two clean-lock builds `cmp`-identical) |
| `check` | `industrialforegoing 0.2.16 (native-mod, …)`, exit 0 |
| `fits` | `0a875da  made for`, `0b14f8a  fits`, both exit 0 |
| gate | `verify-sdk-package.py industrialforegoing` **1/1**; `package matches the tree`, R9 clean |
| tests | 295 (279 + 10 pure + 5 glue + 1 content) |
| launcher | `Compiling industrialforegoing (1 of 1)`, `native-0a875da-3cb8b5aa5304`, exported `version = "0.2.16"` |

### The changelog for the 0.2.16 update

> Updates the entry this campaign already has (retaining its open PR). **New: the Plant Gatherer.**
> It works the single cell behind its `subfacing` on a 40-tick bar: a mature crop's own loot drops
> go into a 15-slot output container for 400 FE from a 10,000 FE buffer, the cell becomes air and the
> bar rests 12 ticks; an immature crop, a full output or an empty buffer spends nothing and rests the
> full bar. The jar's shaped recipe is carried and all three tags it names ship in this package.
> `src/runtime.rs` is unchanged, byte for byte; the new pure rules live in `src/plantgather.rs` and
> the glue in `src/plantgathernet.rs`. The sludge/ether tanks and the ether-bar replant are gaps.

## Slice 18 — the Plant Sower (`industrialforegoing:plant_sower`, 0.2.17, 2026-11-24)

**The slice: gap 9's agriculture family, the planting half** — the `## Next slice` of slice 17,
`FINDINGS.md:40`'s `plant_sower` id, and the brief's pre-chosen family. Tier **machines** (ledger):
one block entity with a nine-slot input container, a 10,000 FE buffer, a server tick and commands —
no renderer, no menu, no new hook. `src/runtime.rs` stays byte-identical; the new pure rules are in
`src/plantsower.rs`, the glue in `src/plantsowernet.rs`, the carried files in
`tools/assemble_plantsower.py`.

### The artefact, read first (`Buuz135/Industrial-Foregoing` at `ce2852db`)

Three source files were fetched read-only from the pinned commit (no clone kept); the jar's
blockstate, models, textures, recipe and advancement are the carried authority.

| value | source | the artefact's number |
|---|---|---|
| `maxProgress` | `PlantSowerConfig.java:31` | **40** (its comment says 100 — stale, as in slices 16/17) |
| `powerPerOperation` | `:34` | **1000** |
| `maxStoredPower` | `:37` | **10,000** |
| input | `PlantSowerTile.java:65-70` | **9** slots (`SidedInventoryComponent("input", …, 9, 0)`), filter 9 slots |
| area / soil | `:48`, `RangeManager.java:71-73` | `RangeType.TOP_UP`: target **two blocks above**, soil **one above**, at range 0 |
| work, seed | `:83-101` | a `BlockItem`/`BushBlock` whose `mayPlaceOn(soil)` passes → plant the block's default state, shrink one, `WorkAction(0.2, 1000)` (cooldown `floor(40 × 0.2) = 8`); a `SpecialPlantable` plants the same way |
| miss | `:104-106` | `increasePointer()`; with 1000 FE `WorkAction(0.4, powerPerOperation / 50 = 20)` (cooldown 16, **20 FE spent**); without it `WorkAction(1, 0)` (cooldown 40, 0 FE) |
| block / recipe | `PlantSowerBlock.java:32-49` | `IRON_BLOCK` template, `FOUR_WAY`; `PBP/LML/GRG` with plastic, flower pot, pistons, pity frame, redstone, `#c:gears/iron` |

**Two brief/artefact discrepancies, resolved in favour of the artefact** (the brief explicitly says
to carry the artefact's area, cooldown, FE and seed rules, so neither is hidden):

1. The brief's assertion says "behind tilled farmland" (the plant gatherer's `BEHIND` geometry).
   `PlantSowerTile` passes `RangeType.TOP_UP`, whose `getOffsetCreation()` moves the box `(0, 2, 0)`:
   the pointed cell is **two blocks above** the machine and the soil (`pos.below()`) one above.
   The port carries `TOP_UP`; the in-game assertion points at `[x, y+2, z]` with farmland at
   `[x, y+1, z]`, and the readout prints both (`pointing [340, 103, 0], soil minecraft:farmland`).
2. The brief says an empty input leaves "FE untouched". The artefact's fall-through with power is
   `WorkAction(0.4, 1000 / 50)`, i.e. **20 FE is spent on a powered miss**; only an uncharged
   buffer answers `WorkAction(1, 0)` with no FE. The port carries both and asserts both: powered
   empty input → 10,000 → 9,980 FE; uncharged empty input → 0 → 0 FE (the brief's literal case).

### TDD, in order

1. **Red** (`src/plantsower.rs`, ten pure rules with `tick` at `todo!()`;
   `evidence/industrialforegoing/sdk-test-red-slice18.log`): **`299 passed; 6 failed`**, each
   `not yet implemented: the planting cooldown, the 1000 FE cost and the 20 FE powered miss` at
   `src/plantsower.rs:102`.
2. **The rules** (`src/plantsower.rs`, a twelfth pure module — `runtime.rs` stays byte-identical):
   `Attempt`, `Step`, `PlantSower::from_saved/bar_length/tick`; 1000 FE for a plant and an 8-tick
   rest, 20 FE for a powered miss and a 16-tick rest, 0 FE and a full bar for an empty buffer, and
   the efficiency/speed augment variants (`floor(32 × 0.2) = 6`).
3. **Glue, red first** (`src/plantsowernet.rs`, six tests; two helpers at `todo!()`;
   `sdk-test-red-slice18-glue.log`): **`310 passed; 2 failed`** —
   `not yet implemented: the TOP_UP area and its soil` and `not yet implemented: the crop soils`.
4. **Green**: declaration, placement rotation, augment seat, seed→soil→default-state planting,
   input shrink, carried patch, readouts/setters, plus `content::the_plant_sower_is_carried`.
   **`312 passed, 0 failed`** (`sdk-test.log`, regenerated after the final build).

### In game (`evidence/industrialforegoing-e2e/e2e-launcher-slice18.log`, phase DP)

```
== DP: the plant sower plants one seed two blocks above, for 1000 FE ==
  Plant Sower at [340, 101, 0]: 0/10000 FE, progress 37/40, pointing [340, 103, 0], soil minecraft:air, input empty, facing west, augments speed 1 efficiency 1.00, t=10241
  Plant Sower at [340, 101, 0]: 9000/10000 FE, progress 7/40, pointing [340, 103, 0], soil minecraft:farmland, input empty, facing west, augments speed 1 efficiency 1.00, t=10269
  one seed: wheat[age=0] two blocks up, the seed consumed, 1000 FE, floor(40*0.2) bar
  Plant Sower at [343, 101, 0]: 9980/10000 FE, progress 9/40, pointing [343, 103, 0], soil minecraft:farmland, input empty, facing west, augments speed 1 efficiency 1.00, t=10291
  empty input with power: cell and soil untouched, 20 FE spent, floor(40*0.4) bar
  Plant Sower at [343, 101, 0]: 0/10000 FE, progress 32/40, pointing [343, 103, 0], soil minecraft:farmland, input empty, facing west, augments speed 1 efficiency 1.00, t=10309
  empty input with no power: farmland and FE untouched
PASS: … and the plant sower: its own shaped recipe crafts from #c:plastics, a flower pot, pistons, a pity frame, redstone and #c:gears/iron, it places facing its placer and points two blocks above itself with the soil one above, one wheat seed there plants minecraft:wheat[age=0] for exactly 1,000 FE and consumes the seed, an empty input with power leaves the cell and the farmland as they were but still spends the artefact's 20 FE powered miss, and an uncharged buffer plants nothing and spends nothing
EXIT:0
```

The exact planted state comes from `ctl block 340 103 0`'s `.state` (`minecraft:wheat[age=0]`); the
seed count from `data get block 340 101 0 Items` parsed by `parse_plantsower.py --count`; the buffer
and bar from the parsed `info` line — never from the absence of an error. Phase K crafts the
sower's own shaped recipe and asserts the output id/count and every ingredient consumed.

**Fail-capable.** The control leg (same Nightly, no package) stops at its first `give`
(`FAIL: the machine item did not register`) → `EXIT:1`
(`e2e-launcher-control-slice18.log`). `SELFTEST=plantsower` asserts an age-1 wheat:
`FAIL: the planted cell state (wheat default state) is minecraft:wheat[age=0], expected minecraft:wheat[age=1]`
→ `EXIT:1` (`e2e-launcher-selftest-plantsower.log`). The powered/unpowered empty-input pair is an
in-run counterfactual. `check-e2e-logs.py industrialforegoing-e2e --strict` reads **61/61**.

**Harness facts this slice added** (each cost a run, logs kept, no assertion weakened): the plant's
8-tick cooldown is shorter than the `ctl block`/`data get` read chain, so the exact FE must be read
**first** after a two-tick wait; the eight pre-DP flakes (a stale gatherer cooldown, a chamber that
did not place, the water-flow count, an aim failure, an unanswered chat path and an aim timeout) are
kept as `e2e-launcher-{cooldown-race,flake-do,flake-chamber,flake-sources,flake-aim,flake-retry*,selftest-plantsower-flake*}-slice18.log`.

### Coverage (families this slice adds)

| family | coverage |
|---|---|
| `industrialforegoing:plant_sower` (block + item) | `tested` — DP places it from its item, reads id and `facing west`; `content::the_plant_sower_is_carried` |
| its shaped recipe (`PBP/LML/GRG`) | `tested` — phase K crafts it from `#c:plastics`, `#c:gears/iron`, a flower pot, two pistons, a pity frame and redstone; every ingredient consumed |
| the nine input slots | `tested` — DP inserts one `minecraft:wheat_seeds` into `container.0`, reads its count before (1) and after (0) and the parsed `input empty` |
| `RangeType.TOP_UP` area and soil | `tested` — DP reads `pointing [340, 103, 0]` and `soil minecraft:farmland`, and the planted state at the two-above cell |
| the 40-tick bar, 1000 FE and 8-tick cooldown | `tested` — DP: 10,000 → 9,000 FE, bar inside 1..8; the pure rule pins 8 exactly |
| the powered miss (20 FE, 16 ticks) | `tested` — DP's empty powered box: 10,000 → 9,980 FE, cell/soil unchanged |
| the uncharged buffer (0 FE, 40 ticks) | `tested` — DP's empty unpowered box: 0 FE, cell/soil unchanged |
| the seed's own default state | `tested` — `minecraft:wheat_seeds` → `minecraft:wheat[age=0]`; a generic `item_block` + `block_state_default` path |
| the FE/bar carried on a broken machine's item | `unit-tested` — `plantsowernet::tests`; no in-game break leg this slice |
| augments on this machine | `ported, not exercised in game` — the shared seat and arithmetic are the condensator's phases M–Q |
| a GUI screen, the 9-slot filter widget, redstone control, comparator, config file | `not ported` — gaps 1, 2, 7, 8 and 86 |
| the sludge (8,000 mB) and ether (1,000 mB) tanks and the ether-bar replant | `not ported` — gap 87 |
| other `BushBlock` soils and `SpecialPlantable` | `not ported` — gap 85 |

### Deviations and gaps this slice adds

83. **The brief's "behind" and "FE untouched" are superseded by the artefact.** `TOP_UP` points two
    blocks up; a powered empty input spends 20 FE. Both are carried, asserted and named above.
84. **The config comment is stale, again.** `maxProgress`'s comment says 100, the field is 40; the
    port carries the field, as the game does. `powerPerOperation`'s comment and field agree at 1000.
85. **`BushBlock.mayPlaceOn` and `SpecialPlantable` have no pin API.** The pin offers `item_block`
    and `block_state_default`, so the port plants the seed's real block default state and checks the
    soil against an explicit vanilla crop→soil table (farmland for wheat/carrots/potatoes/beetroot/
    torchflower/pitcher/berries, soul sand for nether wart, jungle log for cocoa). Other
    `BushBlock` families and the `SpecialPlantable` branch are a gap, not a fake: an unrecognised
    seed is a powered miss (20 FE) rather than a planted block.
86. **The 9-slot `ItemStackFilter` has no pin widget.** The nine input slots accept any item whose
    block has a known soil; the per-slot filter GUI is not modelled, and an empty filter upstream
    accepts any seed — the port's behaviour matches that default. The `LockableInventoryBundle`'s
    lock and GUI are the same gap as the other machines' screens.
87. **No sludge/ether tanks and no ether-bar replant.** As in slice 17, the artefact's no-ether path
    is the one carried; the two tanks and the 1 mB ether replant arm are recorded gaps.
88. **The pointer is not saved.** At range 0 the working area is one cell, so `increasePointer()`
    wraps to 0 on every attempt; a pointer field would have no observable effect. A future range
    addon slice must add it.

### The package (0.2.17)

| | |
|---|---|
| version | `0.2.17` |
| pin | `native-mod`, format `native-1/0a875da…/e59da90…`, for 26.3 |
| size | **466,468 B**, 521 entries (no packed `Cargo.lock`) |
| SHA-256 | `b0e540b3adb98a4d3bd89e3b3bec189802505b0e02754916fc61eba2f258d115` (two clean-lock builds `cmp`-identical) |
| `check` | `industrialforegoing 0.2.17 (native-mod, …)`, exit 0 |
| `fits` | `0a875da  made for`, `0b14f8a  fits`, both exit 0 |
| gate | `verify-sdk-package.py industrialforegoing` **1/1**; `package matches the tree`, R9 clean |
| tests | 312 (295 + 10 pure + 6 glue + 1 content) |
| launcher | `Compiling industrialforegoing (1 of 1)`, `native-0a875da-7cf1226367d8`, exported `version = "0.2.17"` |

### The changelog for the 0.2.17 update

> Updates the entry this campaign already has (retaining its open PR #1665, which carries 0.2.16).
> **New: the Plant Sower.** The planting half of the agriculture family: a nine-slot input, a
> 10,000 FE buffer and a 40-tick bar. Its artefact's `RangeType.TOP_UP` works the cell two blocks
> above the machine on the farmland one above: a seed whose block can live there is planted as the
> block's default state for 1,000 FE and an 8-tick cooldown, and one item is consumed; a powered
> miss still spends the artefact's `powerPerOperation / 50 = 20` FE and rests 16 ticks, while an
> uncharged buffer spends nothing and rests the full bar. Proven in game: `wheat_seeds` plant
> `minecraft:wheat[age=0]` with the seed consumed and the buffer at 9,000 FE, an empty powered box
> spends exactly 20 FE, and an empty uncharged box spends none. `src/runtime.rs` is unchanged, byte
> for byte; the new pure rules live in `src/plantsower.rs` and the glue in `src/plantsowernet.rs`.
> The GUI filter, sludge/ether tanks and ether-bar replant are gaps.

## Slice 19 — the Fluid Placer (`industrialforegoing:fluid_placer`, 0.2.18, 2026-11-24)

**The slice: gap 9** ("the jar's other machines") and the 0.2.17 `## Next slice`, which named the
Fluid Placer as the next honest `machines` unit because it reuses the declared-tank/write path
slices 5–8 proved. The id is in the jar's 72 block families (`FINDINGS.md:35` in the current file;
the brief and the earlier report say line 40 — a line-number drift, not a different artefact).
Tier **machines** (ledger): one block entity, a FE buffer, one fill-only fluid tank, a server tick
and a six-way placement Part — no renderer, no menu, no new hook. `src/runtime.rs` stays
byte-identical; the new pure rules are in `src/fluidplacer.rs`, the glue in `src/fluidplacernet.rs`,
the carried files in `tools/assemble_fluidplacer.py`.

### The artefact, read first (`Buuz135/Industrial-Foregoing` at `ce2852db`)

Three source files were fetched read-only from the pinned commit (no clone kept); the jar's
blockstate, models, textures, recipe and advancement are the carried authority.

| value | source | the artefact's number |
|---|---|---|
| `maxProgress` | `FluidPlacerConfig.java:31` | **100** (its comment agrees) |
| `powerPerOperation` | `:34` | **1000** (the comment says "400FE" — stale, as in slices 16–18) |
| `maxStoredPower` | `:37` | **10,000** |
| `maxInputTankSize` | `:40` | **16,000** (the comment says 8000mB — stale) |
| tank | `FluidPlacerTile.java:49-53` | `SidedFluidTankComponent("input", 16000, …)`, `Action.FILL`: fill-only from outside, `drainForced(BUCKET_VOLUME)` internally |
| area / facing | tile `:43`, `RangeManager.RangeType.BEHIND` | the one cell opposite the six-way `facing` |
| work | tile `:58-79` | with ≥1000 FE, a loaded/breakable cell whose fluid is not a source and ≥1000 mB: waterlog an un-waterlogged waterloggable target with water, else write the fluid's default block in an empty/flowing cell; drain 1000 mB, `WorkAction(1, 1000)` → `floor(100 × 1) = 100`-tick rest |
| miss | tile `:80-83` | unloaded/protected/source cell or no energy: `WorkAction(1, 0)`, 0 FE, 100-tick rest; `increasePointer()` (no observable effect at range 0) |
| block / recipe | `FluidPlacerBlock.java:35-51` | `IRON_BLOCK` template, `SIX_WAY` (`facing`, 6 values); `PBP/BMB/SRS` from plastic, water buckets, pity frame, redstone, `#c:gears/iron` |

The port rejects both stale comments in favour of the fields, exactly as it did for the plant
machines. `BlockUtils.canBlockBeBroken` is a NeoForge `BreakEvent` cancellation probe; the pin has
no equivalent, so a loaded cell is treated as writable (recorded as a gap, not faked).

### TDD, in order

1. **Red** (`src/fluidplacer.rs`, eleven pure rules with `tick` at `todo!()`;
   `evidence/industrialforegoing/sdk-test-red-slice19.log`): **`316 passed; 7 failed`**, every new
   failure `not yet implemented: the fluid placer's per-operation 1000 mB, 1000 FE and 100-tick
   cooldown` at `src/fluidplacer.rs:105:9`.
2. **The rules** (`src/fluidplacer.rs`, a thirteenth pure module — `runtime.rs` stays byte-identical):
   `Attempt`, `Step`, `FluidPlacer::{from_saved,bar_length,tick}`; 1,000 FE + 1,000 mB + the bar for
   `Placed`, a full bar and no cost for `NoEnergy`/`NoFluid`/`Blocked`, and the speed/efficiency
   variants.
3. **Glue, red first** (`src/fluidplacernet.rs`, seven tests, `behind` at `todo!()`;
   `sdk-test-red-slice19-glue.log`): **`327 passed; 3 failed`** —
   `not yet implemented: the six-way face's opposite cell` (two area tests) plus the declared-id
   census, which learned the new id. Green after the implementation and the census update:
   **`330 passed, 0 failed`** (`sdk-test.log`, regenerated after the final build).

### In game (`evidence/industrialforegoing-e2e/e2e-launcher-slice19.log`, phase DQ)

```
== DQ: the fluid placer writes one bucket for 1000 FE, an empty tank writes nothing ==
  Fluid Placer at [350, 101, 0]: 0/10000 FE, empty 0/16000 mB, progress 57/100, pointing [351, 101, 0], facing west, augments speed 1 efficiency 1.00, t=9567
  Fluid Placer at [350, 101, 0]: 9000/10000 FE, minecraft:water 1000/16000 mB, progress 97/100, pointing [351, 101, 0], facing west, augments speed 1 efficiency 1.00, t=9582
  one bucket: water at the pointed cell, tank 2000 -> 1000 mB, 1000 FE, floor(100 * 1) bar
  Fluid Placer at [353, 101, 0]: 10000/10000 FE, minecraft:empty 0/16000 mB, progress 98/100, pointing [354, 101, 0], facing west, augments speed 1 efficiency 1.00, t=9595
  empty tank: cell stays air, FE and tank untouched
PASS: … and the fluid placer writes one bucket of water into its pointed cell for exactly 1,000 FE, draining 1,000 mB from its declared tank and resting 100 ticks, while an empty tank leaves the cell, the tank and the FE untouched
EXIT:0
```

The exact block id comes from `ctl block 351 101 0`'s `.name` (`minecraft:water`; `.state` is
`minecraft:water[level=0]`, the source state's 26.3 spelling). The tank and bar come from the parsed
`info` line; phase K crafts the placer's own `PBP/BMB/SRS` recipe (17 shaped recipes in the run).
The control leg (same Nightly, no package) stops at its first `give` → `FAIL: the machine item did
not register` → `EXIT:1` (`e2e-launcher-control-slice19.log`). `SELFTEST=fluidplacer` asserts lava at
the pointed cell: `FAIL: the fluid written at the pointed cell is minecraft:water, expected
minecraft:lava` → `EXIT:1` (`e2e-launcher-selftest-fluidplacer.log`).
`check-e2e-logs.py industrialforegoing-e2e --strict` reads **73/73**.

### Coverage (families this slice adds)

| family | coverage |
|---|---|
| `industrialforegoing:fluid_placer` (block + item) | `tested` — DQ places it from its item, reads id and `facing west`; `content::the_fluid_placer_is_carried` |
| its shaped recipe (`PBP/BMB/SRS`) | `tested` — phase K crafts it from `#c:plastics`, water buckets, `#c:gears/iron`, the pity frame and redstone; every ingredient consumed (see DQ log) |
| the fill-only 16,000 mB declared tank | `tested` — DQ seeds 2,000 mB with `/industrialforegoing fluid` and reads 1,000 mB after one write |
| the 100-tick bar, 1,000 FE and 1,000 mB | `tested` — DQ: 10,000 → 9,000 FE, 2,000 → 1,000 mB, bar inside 1..100; pure rule pins 100 exactly |
| the pointed cell's fluid write | `tested` — `ctl block` at `[FPX+1, 101, 0]` reads `minecraft:water` |
| the empty tank / uncharged buffer | `tested` — DQ's empty second box: cell air, FE and tank untouched |
| waterlogging a waterloggable target | `unit-tested` only — no in-game waterloggable cell in this rig; the branch uses the pin's `set_block_property` |
| placing a non-water fluid (lava, mod fluids) | `unit-tested` — the writer accepts any declared fluid id; the in-game leg uses water |
| the FE/bar/tank carried on a broken machine's item | `unit-tested` — `fluidplacernet::tests`; no in-game break leg this slice |
| augments on this machine | `ported, not exercised in game` — the shared seat and arithmetic are the condensator's phases M–Q |
| GUI screen, redstone control, comparator, config file | `not ported` — gaps 1, 2, 7, 8 |
| the pointer and the range-addon families | `not ported` — one cell at range 0; gap 9 |

### Deviations and gaps this slice adds

89. **Two stale config comments.** `powerPerOperation` says 400 FE (field 1000) and
    `maxInputTankSize` says 8,000 mB (field 16,000). The fields are carried, as the game uses them.
90. **No `BreakEvent` cancellation probe.** Upstream's `BlockUtils.canBlockBeBroken` can refuse a
    protected cell; the pin has no fake-player break-event hook, so a loaded cell is writable.
91. **The waterlogged branch has no in-game leg.** The pin's `set_block_property` writes the
    property directly; the rig's pointed cell is plain air, so only the empty-cell branch is
    proven in game.
92. **The pointer is not saved.** At range 0 the area is one cell and `increasePointer()` wraps to
    zero; a range-addon slice must persist it.

### The package (0.2.18)

| | |
|---|---|
| version | `0.2.18` |
| pin | `native-mod`, format `native-1/0a875da…/e59da90…`, for 26.3 |
| size | **480,481 B**, 533 entries (no packed `Cargo.lock`) |
| SHA-256 | `5696e1ec05118a4e399795a0fee8f2c732d071c9a1387a662dc4866beaed4700` (two clean-lock builds `cmp`-identical) |
| `check` | `industrialforegoing 0.2.18 (native-mod, …)`, exit 0 |
| `fits` | `0a875da  made for`, `0b14f8a  fits`, both exit 0 |
| gate | `verify-sdk-package.py industrialforegoing` **1/1**; `package matches the tree`, R9 clean |
| tests | **330 passed, 0 failed** (`sdk-test.log`, regenerated after the final build at `Compiling industrialforegoing v0.2.18`) |
| launcher | `Compiling industrialforegoing (1 of 1)`, `native-0a875da-905718024600`, exported `version = "0.2.18"` |

The two `fits` runs used the local SDK mirror (`HORIZON_SDK_BASE=ports/_shared/sdk`) because the
upstream GitHub releases API returned 404 during this run; the launcher's cached release list and
the in-tree SDKs for both builds are the authority, and both verdicts are the tool's own.

### The changelog for the 0.2.18 update

> Updates the entry this campaign already has (retaining its open PR #1665, which carries 0.2.17).
> **New: the Fluid Placer.** A six-way machine with an externally fill-only 16,000 mB tank, a
> 10,000 FE buffer and a 100-tick bar. Its artefact's `RangeType.BEHIND` writes one bucket of the
> tank's fluid into the cell opposite its `facing` for exactly 1,000 FE and 1,000 mB, waterlogging a
> waterloggable target when the fluid is water; an empty tank, a source cell or an uncharged buffer
> writes nothing and spends nothing. Proven in game: one bucket of water at the pointed cell with
> the tank falling 2,000 → 1,000 mB and the buffer 10,000 → 9,000 FE, and an empty tank leaving the
> cell, tank and FE untouched. The two stale config comments (400 FE, 8,000 mB) are rejected in
> favour of the fields. `src/runtime.rs` is unchanged, byte for byte; the new pure rules live in
> `src/fluidplacer.rs` and the glue in `src/fluidplacernet.rs`. The GUI, redstone control, the
> range addons and the in-game waterloggable branch are gaps.

## Slice 20 — the Block Placer (`industrialforegoing:block_placer`, 0.2.19, 2026-11-24)

**The slice: gap 9** ("the jar's other machines") and the 0.2.18 `## Next slice`, which named the
Block Placer as the fluid placer's sibling. `FINDINGS.md:32` lists `block_placer` among the jar's 72
block families. Tier **machines** (ledger): one block entity, a FE buffer, an input container, a
server tick and a six-way placement Part — **no tank, no renderer, no menu, no new hook**.
`src/runtime.rs` stays byte-identical; the new pure rules are in `src/blockplacer.rs`, the glue in
`src/blockplacernet.rs`, the carried files in `tools/assemble_blockplacer.py`.

### The artefact, read first (`Buuz135/Industrial-Foregoing` at `ce2852db`)

Three source files were fetched read-only from the pinned commit (no clone kept); the jar's
blockstate, models, textures, recipe and advancement are the carried authority.

| value | source | the artefact's number |
|---|---|---|
| `maxProgress` | `BlockPlacerConfig.java:31` | **100** (its comment agrees) |
| `powerPerOperation` | `:34` | **1000** (the comment says "400FE" — stale, as in slices 16–19) |
| `maxStoredPower` | `:37` | **10,000** |
| input container | `BlockPlacerTile.java:49-53` | `SidedInventoryComponent("input", 54, 22, 3 * 6, 0)` → **18 slots** (the Next-slice prose said 9 — the field wins) |
| area / facing | tile `:43`, `RangeManager.RangeType.BEHIND` | the one cell opposite the six-way `facing`, at range 0 |
| work | tile `:58-79` | with ≥1000 FE, a loaded/breakable cell that `isEmptyBlock`, the first non-empty `BlockItem` in the 18 slots is placed by the fake player (`increasePointer()`), one consumed, `WorkAction(1, 1000)` → **100-tick** cooldown |
| miss | tile `:80-83` | unloaded/occupied cell, no block item or no energy → `WorkAction(1, 0)`, **0 FE**, 100-tick cooldown |
| energy storage | tile `:85-87` | `EnergyStorageComponent<>(10000, 10, 20)` |
| block / recipe | `BlockPlacerBlock.java:35-51` | `IRON_BLOCK` template, `SIX_WAY` (`facing`); `PDP/DMD/PRP` from plastic, **dropper**, pity frame, redstone |

The stale "400FE" comment and the prose's "9-slot" are rejected in favour of the fields, exactly as
slices 16–19 rejected their stale config comments. `BlockUtils.canBlockBeBroken` is a NeoForge
`BreakEvent` cancellation probe; the pin has no equivalent, so a loaded cell is treated as writable
(recorded as a gap, not faked). Unlike the sibling fluid placer, this machine has **no tank**.

### TDD, in order

1. **Red** (`src/blockplacer.rs`, eleven pure rules with `tick` at `todo!()`;
   `evidence/industrialforegoing/sdk-test-red-slice20.log`): **`334 passed; 7 failed`**, every new
   failure `not yet implemented: the block placer's per-operation 1000 FE, one consumed item and
   100-tick cooldown` at `src/blockplacer.rs:96:9`.
2. **The rules** (`src/blockplacer.rs`, a fourteenth pure module — `runtime.rs` stays byte-identical):
   `Attempt`, `Step`, `BlockPlacer::{from_saved,bar_length,tick}`; 1,000 FE + one consumed item +
   the bar for `Placed`, a full bar and no cost for `NoEnergy`/`NoBlock`/`Blocked`, and the
   speed/efficiency variants. Green: **341 passed, 0 failed**.
3. **Glue, red first** (`src/blockplacernet.rs`, six tests, `behind` at `todo!()`;
   `sdk-test-red-slice20-glue.log`): **`344 passed; 3 failed`** —
   `not yet implemented: the six-way face's opposite cell` (two area tests) plus the declared-id
   census, which learned the new id. Green after the implementation and the census update:
   **348 passed, 0 failed** (`sdk-test.log`, regenerated after the final build at
   `Compiling industrialforegoing v0.2.19`).

### In game (`evidence/industrialforegoing-e2e/e2e-launcher-slice20.log`, phase DR)

```
== DR: the block placer places one block for 1000 FE, an empty input writes nothing ==
  Block Placer at [360, 101, 0]: 0/10000 FE, progress 41/100, pointing [361, 101, 0], facing west, input 1x minecraft:stone, augments speed 1 efficiency 1.00, t=9996
  Block Placer at [360, 101, 0]: 9000/10000 FE, progress 99/100, pointing [361, 101, 0], facing west, input empty, augments speed 1 efficiency 1.00, t=10010
  one block: stone at the pointed cell, the input consumed, 1000 FE, floor(100 * 1) bar
  Block Placer at [363, 101, 0]: 10000/10000 FE, progress 97/100, pointing [364, 101, 0], facing west, input empty, augments speed 1 efficiency 1.00, t=10026
  empty input: cell stays air, FE and input untouched
PASS: … and the block placer places one minecraft:stone from its 18-slot input into the cell opposite its facing for exactly 1,000 FE and a 100-tick rest, consuming the one stone, while an empty input leaves the cell and the FE untouched
EXIT:0
```

The cell is `ctl block 361 101 0`'s `.name` (`minecraft:stone`); the input and bar come from the
parsed `info` line; phase K crafts the placer's own `PDP/DMD/PRP` recipe (18 shaped recipes in the
run). The control leg (same Nightly, no package) stops at its first `give` → `FAIL: the machine
item did not register` → `EXIT:1` (`e2e-launcher-control-slice20.log`).
`SELFTEST=blockplacer` asserts dirt at the pointed cell: `FAIL: the block written at the pointed
cell is minecraft:stone, expected minecraft:dirt` → `EXIT:1`
(`e2e-launcher-selftest-blockplacer.log`). `check-e2e-logs.py industrialforegoing-e2e --strict`
reads **77/77**.

### Coverage (families this slice adds)

| family | coverage |
|---|---|
| `industrialforegoing:block_placer` (block + item) | `tested` — DR places it from its item, reads id and `facing west`; `content::the_block_placer_is_carried` |
| its shaped recipe (`PDP/DMD/PRP`) | `tested` — phase K crafts it from `#c:plastics`, droppers, the pity frame and redstone; every ingredient consumed (see DR log) |
| the 18-slot input container | `tested` — DR seeds one stone in `container.0`, reads `input 1x minecraft:stone`, then `input empty` after the placement; `blockplacernet::tests::the_container_declares_eighteen_input_slots` |
| the 100-tick bar and 1,000 FE | `tested` — DR: 10,000 → 9,000 FE, bar inside 1..100; pure rule pins 100 exactly |
| the pointed cell's block write | `tested` — `ctl block` at `[BPX+1, 101, 0]` reads `minecraft:stone` |
| the empty input / uncharged buffer | `tested` — DR's second box: cell air, FE and input untouched; pure rule pins `NoEnergy`/`NoBlock` |
| the block item's block-state choice | `unit-tested` — the writer uses the item's block's default state; the in-game leg uses `minecraft:stone` |
| the FE/bar/input carried on a broken machine's item | `unit-tested` — `blockplacernet::tests`; no in-game break leg this slice |
| augments on this machine | `ported, not exercised in game` — the shared seat and arithmetic are the condensator's phases M–Q |
| GUI screen, redstone control, comparator, config file | `not ported` — gaps 1, 2, 7, 8 |
| the pointer and the range-addon families | `not ported` — one cell at range 0; gap 9 |

### Deviations and gaps this slice adds

93. **Two prose fields are wrong.** `powerPerOperation`'s comment says "400FE" (field 1000) and
    the 0.2.18 Next-slice prose says a 9-slot input (the tile's `3 * 6` field is 18). The fields are
    carried, as the game uses them.
94. **No `BreakEvent` cancellation probe.** Upstream's `BlockUtils.canBlockBeBroken` can refuse a
    protected cell; the pin has no fake-player break-event hook, so a loaded cell is writable.
95. **The fake player is simplified.** Upstream places through `IFFakePlayer.placeBlock` (blocks,
    states, directions and block entity data of the item); the pin writes the item's block's default
    state with `set_block` and consumes one. The in-game leg proves the plain-block case only.

### The package (0.2.19)

| | |
|---|---|
| version | `0.2.19` |
| pin | `native-mod`, format `native-1/0a875da…/e59da90…`, for 26.3 |
| size | **494,293 B**, 546 entries (no packed `Cargo.lock`) |
| SHA-256 | `bf5ff409565853177ff146c67d67177a988d02ea33e7fb910e955bc18b73a05f` (two clean-lock builds `cmp`-identical) |
| `check` | `industrialforegoing 0.2.19 (native-mod, …)`, exit 0 |
| `fits` | `0a875da  made for`, `0b14f8a  fits`, both exit 0 (full 40-hex shas; no API 404 this run) |
| gate | `verify-sdk-package.py industrialforegoing` **1/1**; `package matches the tree`, R9 clean |
| tests | **348 passed, 0 failed** (`sdk-test.log`, regenerated after the final build at `Compiling industrialforegoing v0.2.19`) |
| launcher | `Compiling industrialforegoing (1 of 1)`, `native-0a875da-fdff3794cacf`, exported `version = "0.2.19"` |

### The changelog for the 0.2.19 update

> Updates the entry this campaign already owns. 0.2.18 is verified but was never published upstream
> (the release API 404'd), so this version supersedes it. **New: the Block Placer.** A six-way machine
> with an 18-slot input container, a 10,000 FE buffer and a 100-tick bar. Its artefact's
> `RangeType.BEHIND` places the first block item into the cell opposite its `facing` for exactly
> 1,000 FE, consuming one; an empty input, an occupied cell or an uncharged buffer places nothing
> and spends nothing. Proven in game: one stone at the pointed cell with the input falling from one
> to zero and the buffer from 10,000 to 9,000 FE, and an empty input leaving the cell and FE
> untouched. The carried `PDP/DMD/PRP` recipe crafts in game. The artefact's stale "400FE" comment
> and the earlier 9-slot prose are rejected in favour of its fields (1,000 FE, 18 slots).
> `src/runtime.rs` is unchanged, byte for byte; the new pure rules live in `src/blockplacer.rs` and
> the glue in `src/blockplacernet.rs`. The GUI, redstone control, the range addons and the
> fake-player break probe are gaps.

## Slice 21 — the Block Breaker (`industrialforegoing:block_breaker`, 0.2.20, 2026-11-25)

**The slice: gap 9** ("the jar's other machines") and the 0.2.19 `## Next slice`, which named the
Block Breaker as the placer's sibling. `FINDINGS.md:31` lists `block_breaker` beside `block_placer`
among the jar's 72 block families. Tier **machines** (ledger): one block entity, an FE buffer, an
18-slot output container, a server tick and a six-way placement Part — **no tank, renderer, menu or
new hook**. `src/runtime.rs` stays byte-identical; the new pure rules are in `src/blockbreaker.rs`,
the glue in `src/blockbreakernet.rs`, the carried files in `tools/assemble_blockbreaker.py`.

### The artefact, read first (`Buuz135/Industrial-Foregoing` at `ce2852db`)

Three source files were fetched read-only from the pinned commit (no clone kept); the jar's
blockstate, models, textures, recipe and advancement are the carried authority.

| value | source | the artefact's number |
|---|---|---|
| `maxProgress` | `BlockBreakerConfig.java:31` | **100** (its comment agrees) |
| `powerPerOperation` | `:34` | **1000** (the comment says "400FE" — stale, as in slices 16–20) |
| `maxStoredPower` | `:37` | **10,000** |
| output container | `BlockBreakerTile.java:49-53` | `SidedInventoryComponent("output", 54, 22, 3 * 6, 0)` → **18 slots** |
| area / facing | tile `:43`, `RangeManager.RangeType.BEHIND` | the one cell opposite the six-way `facing`, at range 0 |
| work | tile `:58-79` | with ≥1000 FE, a loaded/non-empty/harvestable cell, a netherite pickaxe gates the harvest, `BlockUtils.getBlockDrops` are inserted into the output (excess spawned), the cell is set to air, `WorkAction(1, 1000)` → **100-tick** cooldown |
| miss | tile `:80-83` | unloaded/empty/unharvestable cell or no energy → `WorkAction(1, 0)`, **0 FE**, 100-tick cooldown |
| energy storage | tile `:85-87` | `EnergyStorageComponent<>(10000, 10, 20)` |
| block / recipe | `BlockBreakerBlock.java:35-51` | `IRON_BLOCK` template, `SIX_WAY` (`facing`); `PGP/IMD/SRS` from plastic, a gold gear, an iron pickaxe, the pity frame, an iron shovel, an iron gear and redstone |

The stale "400FE" comment is rejected in favour of the field, exactly as in slices 16–20. Unlike
its sibling placer, this machine has an **output container and no input**.

### TDD, in order

1. **Red** (`src/blockbreaker.rs`, eleven pure rules with `tick` at `todo!()`;
   `evidence/industrialforegoing/sdk-test-red-slice21.log`): **`352 passed; 7 failed`**, every new
   failure `not yet implemented: the block breaker's per-operation 1000 FE, one routed drop and
   100-tick cooldown` at `src/blockbreaker.rs:97:9`.
2. **Glue, red first** (`src/blockbreakernet.rs`, with `behind`/`area` at `todo!()`;
   `sdk-test-red-slice21-glue.log`): **`362 passed; 3 failed`** — two `not yet implemented` area
   tests plus the declared-id census learning `block_breaker`. Green after the implementation and
   the census update: **366 passed, 0 failed** (`sdk-test.log`, regenerated after the final build at
   `Compiling industrialforegoing v0.2.20`).

### In game (`evidence/industrialforegoing-e2e/e2e-launcher-slice21.log`, phase DS)

```
== DS: the block breaker breaks one block for 1000 FE, an empty cell leaves everything untouched ==
  Block Breaker at [370, 101, 0]: 0/10000 FE, progress 38/100, pointing [371, 101, 0], facing west, output empty, augments speed 1 efficiency 1.00, t=12796
  Block Breaker at [370, 101, 0]: 9000/10000 FE, progress 95/100, pointing [371, 101, 0], facing west, output 1x minecraft:stone, augments speed 1 efficiency 1.00, t=12828
  Items: 370, 101, 0 has the following block data: [{count: 1, Slot: 0b, id: "minecraft:stone"}]
  one block: air at the pointed cell, one minecraft:stone in container.0, 1000 FE, floor(100 * 1) bar
  Block Breaker at [373, 101, 0]: 10000/10000 FE, progress 93/100, pointing [374, 101, 0], facing west, output empty, augments speed 1 efficiency 1.00, t=12854
  empty cell: cell air, FE and output untouched
PASS: … the block breaker breaks one minecraft:stone in the cell opposite its facing into container.0 of its 18-slot output for exactly 1,000 FE and a 100-tick rest, leaving air behind, while an empty cell leaves the cell, the output and the FE untouched
EXIT:0
```

The cell is `ctl block 371 101 0`'s `.name` (`minecraft:air` after the break); the buffer, bar and
output come from the parsed `info` line and `data get block … Items`. Phase K crafts the breaker's
own `PGP/IMD/SRS` recipe (the log reads
`the block breaker … -> {"count": 1, "item": "industrialforegoing:block_breaker", "slot": 200}`).
The control leg (same Nightly, no package) stops at its first `give` → `FAIL: the machine item did
not register` → `EXIT:1` (`e2e-launcher-control-slice21.log`).
`SELFTEST=blockbreaker` asserts dirt in `container.0`:
`FAIL: the drop id in container.0 is minecraft:stone, expected minecraft:dirt` → `EXIT:1`
(`e2e-launcher-selftest-blockbreaker.log`). One pre-existing timing flake (phase O's speed-4 bar
resetting inside an 18-tick window, 52 → 60) is kept as
`e2e-launcher-flake-augment-slice21.log`; no assertion was weakened.
`check-e2e-logs.py industrialforegoing-e2e --strict` reads **81/81**.

### Coverage (families this slice adds)

| family | coverage |
|---|---|
| `industrialforegoing:block_breaker` (block + item) | `tested` — DS places it from its item, reads id and `facing west`; `content::the_block_breaker_is_carried` |
| its shaped recipe (`PGP/IMD/SRS`) | `tested` — phase K crafts it from `#c:plastics`, `#c:gears/gold`, `#c:gears/iron`, the two mining tools, the pity frame and redstone; every ingredient consumed |
| the 18-slot output container | `tested` — DS reads one stone in `container.0`; `blockbreakernet::tests::the_container_declares_eighteen_output_slots` |
| the 100-tick bar and 1,000 FE | `tested` — DS: 10,000 → 9,000 FE, bar inside 1..100; pure rule pins 100 exactly |
| the pointed cell's block removal | `tested` — `ctl block 371 101 0` reads `minecraft:air` after the break |
| the empty cell / uncharged buffer | `tested` — DS's second box: cell air, FE and output untouched; pure rule pins `NoEnergy`/`Empty` |
| the broken block's drop item | `tested` — `data get block … Items` reads `{count: 1, Slot: 0b, id: "minecraft:stone"}`; the selftest inverts it to dirt |
| the FE/bar/output carried on a broken machine's item | `unit-tested` — `blockbreakernet::tests`; no in-game break leg this slice |
| augments on this machine | `ported, not exercised in game` — the shared seat and arithmetic are the condensator's phases M–Q |
| GUI screen, redstone control, comparator, config file | `not ported` — gaps 1, 2, 7, 8 |
| the pointer and the range-addon families | `not ported` — one cell at range 0; gap 9 |

### Deviations and gaps this slice adds

96. **The drop is the block's own item, not the loot-table roll.** The artefact's
    `BlockUtils.getBlockDrops` is a tool-less `Block.getDrops`, which at 26.3 gives `minecraft:cobblestone`
    for stone; the pin cannot express that shape with the tool the fake player holds, so the port
    routes `Block.asItem` — stone → one `minecraft:stone` — into the output, which is the in-game
    assertion. The fake-player harvest gate is simplified for the same reason (as in slice 20's
    `placeBlock` stand-in).
97. **No `BreakEvent` cancellation probe.** Upstream's `BlockUtils.canBlockBeBroken` can refuse a
    protected cell; the pin has no fake-player break-event hook, so a loaded cell is treated as
    breakable (the same gap slice 20 recorded for placement).

### The package (0.2.20)

| | |
|---|---|
| version | `0.2.20` |
| pin | `native-mod`, format `native-1/0a875da91dbb0fdcb7ba8c42c11341aa229af51a/e59da9094f0c2fdda6c627fe9eff22dec6a906f0`, for 26.3 |
| size | **507,683 B**, 559 files (no packed `Cargo.lock`) |
| SHA-256 | `a551748585262c6cf62fe70569749666e97019bcb19f0df476ca8f844a7557ab` (two clean-lock builds `cmp`-identical) |
| `check` | `industrialforegoing 0.2.20 (native-mod, …)`, exit 0 |
| `fits` | `0a875da  made for`, `0b14f8a  fits`, both exit 0 (full 40-hex shas) |
| gate | `verify-sdk-package.py industrialforegoing` **1/1**; `package matches the tree`, R9 clean |
| tests | **366 passed, 0 failed** (`sdk-test.log`, regenerated after the final build at `Compiling industrialforegoing v0.2.20`) |
| launcher | `Compiling industrialforegoing (1 of 1)`, `native-0a875da-c7bf1787e4de`, exported `version = "0.2.20"` |

### The changelog for the 0.2.20 update

> Updates the entry this campaign already owns. 0.2.19 is verified but was never published upstream
> (the release API 404'd), so this version supersedes it. **New: the Block Breaker.** A six-way machine
> with an 18-slot output container, a 10,000 FE buffer and a 100-tick bar. Its artefact's
> `RangeType.BEHIND` breaks the block in the cell opposite its `facing` into that output for exactly
> 1,000 FE, leaving air behind; an empty cell or an uncharged buffer breaks nothing and spends
> nothing. Proven in game: one `minecraft:stone` in `container.0`, the cell reading air and the
> buffer falling 10,000 → 9,000 FE, while an empty cell leaves all three untouched. The carried
> `PGP/IMD/SRS` recipe crafts in game. The artefact's stale "400FE" comment is rejected in favour of
> the field. `src/runtime.rs` is unchanged, byte for byte; the new pure rules live in
> `src/blockbreaker.rs` and the glue in `src/blockbreakernet.rs`. The loot-table drop shape and the
> break-event probe are recorded gaps; the GUI and range addons remain out of scope.

## Slice 22 — the Fluid Collector (`industrialforegoing:fluid_collector`, 0.2.21, 2026-11-25)

**The slice: gap 9** ("the jar's other machines") and the 0.2.20 `## Next slice`, which named the
Fluid Collector as the placement pair's fluid counterpart. `FINDINGS.md:35` lists `fluid_collector`
beside `fluid_placer` among the jar's 72 block families. Tier **machines** (ledger): one block
entity, a 10,000 FE buffer, a drain-only 16,000 mB tank, a server tick and a six-way placement Part —
**no tank on the item, renderer, menu or new hook**. `src/runtime.rs` stays byte-identical; the new
pure rules are in `src/fluidcollector.rs`, the glue in `src/fluidcollectornet.rs`, the carried files
in `tools/assemble_fluidcollector.py`.

### The artefact, read first (`Buuz135/Industrial-Foregoing` at `ce2852db`)

Three source files fetched read-only from the pinned commit (no clone kept); the jar's blockstate,
models, textures, recipe and advancement are the carried authority.

| value | source | the artefact's number |
|---|---|---|
| `maxProgress` | `FluidCollectorConfig.java:33` | **100** (its comment agrees) |
| `powerPerOperation` | `:36` | **1000** (the comment says "400FE" — stale, as in slices 16–21) |
| `maxStoredPower` | `:39` | **10,000** |
| `maxOutputTankSize` | `:42` | **16,000** (the comment says "8000mB" — stale) |
| area / facing | `FluidCollectorTile.java:55`, `RangeManager.RangeType.BEHIND` | the one cell opposite the six-way `facing`, at range 0 |
| work | tile `:65-85` | with ≥1,000 FE and a loaded, non-empty, breakable cell whose `getFluidState().isSource()`: a `WATERLOGGED` target is set to false otherwise the cell is set to air, `fillForced` adds `FluidType.BUCKET_VOLUME` mB of that fluid, `WorkAction(1, 1000)` → **100-tick** cooldown |
| miss | tile `:83-84` | no energy, no source, a different fluid with no room, or a full tank → `WorkAction(1, 0)`, **0 FE**, 100-tick cooldown |
| output tank | tile `:56-60` | `SidedFluidTankComponent("output", …, 16000, …)`, `Action.DRAIN` — the machine fills it itself |
| block / recipe | `FluidCollectorBlock.java:41-65` | `IRON_BLOCK` template, `SIX_WAY` (`facing`); `PBP/BMB/SRS` from plastic, buckets, the pity frame, redstone and `#c:gears/iron` |

Both stale comments are rejected in favour of the fields, exactly as in slices 16–21. Unlike its
sibling the Fluid Placer, this machine's tank is **drain-only** and has no fluid-seed command: the
machine fills it from the world.

### TDD, in order

1. **Red** (`src/fluidcollector.rs`, eleven pure rules with `tick` at `todo!()`;
   `evidence/industrialforegoing/sdk-test-red-slice22.log`): **`370 passed; 7 failed`**, every new
   failure `not yet implemented: the fluid collector's per-operation 1000 FE, one bucket and
   100-tick cooldown` at `src/fluidcollector.rs:107:9`.
2. **Glue, red first** (`src/fluidcollectornet.rs`, with `behind`/`area` at `todo!()`;
   `sdk-test-red-slice22-glue.log`): **`380 passed; 4 failed`** — two `not yet implemented` area
   tests, the declared-id census learning `fluid_collector`, and `the_fluid_collector_is_carried`
   before its files existed. Green after the implementations and the carry: **384 passed, 0 failed**
   (`sdk-test.log`, regenerated after the final build at `Compiling industrialforegoing v0.2.21`).

### In game (`evidence/industrialforegoing-e2e/e2e-launcher-slice22.log`, phase DT)

```
== DT: the fluid collector clears a source and fills its tank for 1000 FE, an empty cell stays untouched ==
  Fluid Collector at [380, 101, 0]: 0/10000 FE, empty 0/16000 mB, progress 55/100, pointing [381, 101, 0], facing west, augments speed 1 efficiency 1.00, t=11078
  Fluid Collector at [380, 101, 0]: 9000/10000 FE, minecraft:water 1000/16000 mB, progress 98/100, pointing [381, 101, 0], facing west, augments speed 1 efficiency 1.00, t=11098
  fluids: 380, 101, 0 has the following block data: [{Amount: 1000, Fluid: "minecraft:water"}]
  one bucket: cell cleared to air, water 1000/16000 mB in the declared tank, 1000 FE, floor(100 * 1) bar
  Fluid Collector at [384, 101, 0]: 10000/10000 FE, empty 0/16000 mB, progress 97/100, pointing [384, 100, 0], facing up, augments speed 1 efficiency 1.00, t=11115
  empty cell: cell air, FE and tank untouched
PASS: … the fluid collector clears one water source in the cell opposite its facing, forces 1,000 mB of minecraft:water into its declared 16,000 mB drain-only tank for exactly 1,000 FE and a 100-tick rest (the saved fluids list reads the same id and amount), while a cell with no source leaves the cell, the tank and the FE untouched
EXIT:0
```

The cell is `ctl block 381 101 0`'s `.name` (air after the clear); the buffer, bar and tank come
from the parsed `info` line and `data get block … fluids`. A one-cell stone basin around the
pointed cell keeps the source from flowing away before the attempt and keeps the cleared cell air.
Phase K crafts the collector's `PBP/BMB/SRS` recipe. The control leg (same Nightly, no package)
stops at its first `give` → `FAIL: the machine item did not register` → `EXIT:1`
(`e2e-launcher-control-slice22.log`). `SELFTEST=fluidcollector` inverts the collected fluid id:
`FAIL: the fluid id in the tank is minecraft:water, expected minecraft:lava` → `EXIT:1`
(`e2e-launcher-selftest-fluidcollector.log`). Earlier-phase timing flakes were kept as
`e2e-launcher-flake-drill-facing-slice22.log`, `e2e-launcher-flake-sources-slice22.log` and
`e2e-launcher-slice22-final.log` (the first green run's gatherer-cooldown retry); no assertion was
weakened.
`check-e2e-logs.py industrialforegoing-e2e --strict` reads **88/88**.

### Coverage (families this slice adds)

| family | coverage |
|---|---|
| `industrialforegoing:fluid_collector` (block + item) | `tested` — DT places it from its item, reads id and `facing west`; `content::the_fluid_collector_is_carried` |
| its shaped recipe (`PBP/BMB/SRS`) | `tested` — phase K crafts it from `#c:plastics`, `#c:gears/iron`, buckets, the pity frame and redstone; every ingredient consumed |
| the 16,000 mB drain-only tank | `tested` — DT reads `minecraft:water 1000/16000 mB` from the parsed `info` line and `{Amount: 1000, Fluid: "minecraft:water"}` from the saved `fluids` list; `fluidcollectornet::tests::the_tank_is_drain_only_and_sixteen_thousand_millibuckets` |
| the 100-tick bar and 1,000 FE | `tested` — DT: 10,000 → 9,000 FE, bar inside 1..100; pure rule pins 100 exactly |
| the pointed source's removal | `tested` — `ctl block 381 101 0` reads `minecraft:air` after the collection |
| the source-less cell / different-fluid / full tank / uncharged buffer | `tested` — DT's second box: cell air, FE and tank untouched; pure rule pins `NoFluid`/`Full`/`NoEnergy` |
| the FE/bar/tank carried on a broken machine's item | `unit-tested` — `fluidcollectornet::tests`; no in-game break leg this slice |
| augments on this machine | `ported, not exercised in game` — the shared seat and arithmetic are the condensator's phases M–Q |
| GUI screen, redstone control, comparator, config file | `not ported` — gaps 1, 2, 7, 8 |
| the pointer and the range-addon families | `not ported` — one cell at range 0; gap 9 |

### Deviations and gaps this slice adds

98. **The source is recognised through the declared fluid state, not a block id.** Upstream's
    `level.getFluidState(pointed).isSource()` accepts any mod fluid; the pin exposes
    `LevelHost::fluid_state` with `source`/`is_empty` and a resolved `FluidKey`, so the port reads
    that and forces the bucket of the fluid actually found. Water and lava are the only world
    fluids at 26.3, but the rule is fluid-agnostic.
99. **The `Action.DRAIN` tank has no capability fill face.** As in slice 6's extractor, the machine
    fills its own tank through its saved `fluids` compound; a pack cannot insert a mod fluid into a
    block tank at this pin anyway, so no behaviour is lost.

### The package (0.2.21)

| | |
|---|---|
| version | `0.2.21` |
| pin | `native-mod`, format `native-1/0a875da91dbb0fdcb7ba8c42c11341aa229af51a/e59da9094f0c2fdda6c627fe9eff22dec6a906f0`, for 26.3 |
| size | **521,177 B**, 571 files (no packed `Cargo.lock`) |
| SHA-256 | `be7d18b3be923713ae0df8bbb18993b6a44bc98e00aacbb28842900c7f4b3208` (two clean-lock builds `cmp`-identical) |
| `check` | `industrialforegoing 0.2.21 (native-mod, …)`, exit 0 |
| `fits` | `0a875da  made for`, `0b14f8a  fits`, both exit 0 (full 40-hex shas) |
| gate | `verify-sdk-package.py industrialforegoing` **1/1**; `package matches the tree`, R9 clean |
| tests | **384 passed, 0 failed** (`sdk-test.log`, regenerated after the final build at `Compiling industrialforegoing v0.2.21`) |
| launcher | `Compiling industrialforegoing (1 of 1)`, `native-0a875da-5e758fc74537`, exported `version = "0.2.21"` |

### The changelog for the 0.2.21 update

> Updates the entry this campaign already owns. 0.2.20 is verified but was never published upstream
> (the release API 404'd), so this version supersedes it. **New: the Fluid Collector.** A six-way
> machine with a drain-only 16,000 mB tank, a 10,000 FE buffer and a 100-tick bar. Its artefact's
> `RangeType.BEHIND` clears the source-fluid cell opposite its `facing`, forces exactly 1,000 mB of
> that fluid into the tank and spends exactly 1,000 FE; a cell with no source, a full or
> different-fluid tank or an uncharged buffer clears nothing and spends nothing. Proven in game:
> one water source becomes air, the saved `fluids` list reads `minecraft:water 1000`, the buffer
> falls 10,000 → 9,000 FE, while an empty cell leaves the cell, tank and buffer untouched. The
> carried `PBP/BMB/SRS` recipe crafts in game. Both stale config comments ("400FE", "8000mB") are
> rejected in favour of the fields. `src/runtime.rs` is unchanged, byte for byte; the new pure rules
> live in `src/fluidcollector.rs` and the glue in `src/fluidcollectornet.rs`.

## Slice 23 — the Fluid Sieving Machine (`industrialforegoing:fluid_sieving_machine`, 0.2.22, 2026-11-25)

**The slice: gap 9** ("the jar's other machines") and 0.2.21's `## Next slice`, which named the
Fluid Sieving Machine beside `fluid_collector` (`FINDINGS.md:35`). Tier **machines** (ledger
authority): one block entity, an FE buffer, one tank, a five-slot container, a server tick and a
placement Part — **no renderer, menu or new hook**. `src/runtime.rs` stays byte-identical; the new
pure rules are in `src/fluidsieving.rs`, the glue in `src/fluidsievingnet.rs`, the carried files in
`tools/assemble_fluidsieving.py`, and the e2e in phase DU with `tools/parse_fluidsieving.py`.

### The artefact, read first (`Buuz135/Industrial-Foregoing` at `ce2852db`)

Three source files and the jar's blockstate/model/recipe/loot were fetched read-only from the pinned
commit (no clone kept); the jar is the authority for every carried file.

| value | source | the artefact's number |
|---|---|---|
| `maxProgress` | `FluidSievingMachineConfig.java:33` | **100** (its comment agrees) |
| `powerPerTick` | `:36` | **40** (its comment agrees) |
| `maxStoredPower` | `:39` | **10,000** |
| `maxTankSize` | `:42` | **8,000** (its comment agrees) |
| tank / validator | tile `:61-75` | `SidedFluidTankComponent("input", 8000, …)`, `Action.FILL`, validator `ModuleCore.FERMENTED_ORE_MEAT.getSourceFluid()` |
| inventories | tile `:76-89` | `sand`: 4 slots, `ItemTags.SAND`, output filter false; `output`: 1 slot |
| `canIncrease()` | tile `:92-95` | input **≥100 mB**, sand non-empty, and the output can take the dust |
| `onFinish()` | tile `:98-110` | shrink one sand, insert `getOutputDust(fluid)`, `drainForced(100, EXECUTE)` |
| dust | `OreTitaniumFluidType.java:64-72` | preferred item of `c:dusts/<material>` named by the fluid's `ORE_FLUID_TAG` |
| block / recipe | `FluidSievingMachineBlock.java:41-65` | `IRON_BLOCK` template, **`RotationType.FOUR_WAY`**, `pcp/ggg/aba` (plastic, pink slime, iron bars, advanced frame, gold gear) |

**The brief said "six-way Part"; the artefact wins.** `getRotationType()` returns `FOUR_WAY` and the
jar's blockstate holds four `subfacing` variants (`north/south/east/west`), no `up`/`down`. The port
declares `subfacing`, uses `facing_for_yaw`, and has **no working cell** at all — its "working area"
is its own sand and output inventory. The three config comments all match their fields here, so
unlike slices 16–22 there is no stale comment to reject.

### TDD, in order

1. **Red 1** (`src/fluidsieving.rs`, `bar_length`/`tick` at `todo!()`;
   `evidence/industrialforegoing/sdk-test-red-slice23.log`): **387 passed; 7 failed**, every new
   failure `not yet implemented: the sieving bar's per-tick FE, rise, reset and one-hundred-mB drain`
   at `src/fluidsieving.rs:114:9` (the bar-length one at `:108:9`).
2. **Red 2** (`src/fluidsievingnet.rs`, `tanks`/`container`/`behind` at `todo!()` plus the declared-id
   census and carried-file test; `sdk-test-red-slice23-glue.log`): **389 passed; 13 failed** —
   `the_six_way_facing_points_opposite_itself`, `the_working_area_is_the_single_cell_behind_the_machine`,
   `the_container_declares_one_output_and_four_sand_slots` and
   `the_tank_is_fill_only_and_eight_thousand_millibuckets` all `not yet implemented`, plus
   `every_module_core_id_of_this_slice_is_declared_once` learning `fluid_sieving_machine` and
   `the_fluid_sieving_machine_is_carried` before its files existed. The artefact's FOUR_WAY shape
   replaced the two area/facing tests with `the_four_way_facing_turns_toward_the_placer` and
   `the_working_inventory_is_four_sand_slots_and_one_output` in green; no assertion was weakened.
3. **Green** (`sdk-test.log`, regenerated after the final build at `Compiling industrialforegoing
   v0.2.22`): **402 passed, 0 failed**. `cargo fmt --package industrialforegoing --check` clean;
   `cargo clippy --all-targets -- -D warnings` exit 0, 0 warnings (`sdk-fmt-slice23.log` was folded
   into `sdk-clippy-slice23.log` after the fixed signature diffs).

### In game (`evidence/industrialforegoing-e2e/e2e-launcher-slice23.log`, phase DU)

```
== DU: the fluid sieving machine turns one sand and 100 mB of meat into the declared dust at 40 FE a tick, an empty tank stays untouched ==
  Fluid Sieving Machine at [388, 101, 0]: 0/10000 FE, minecraft:empty 0/8000 mB, progress 0/100, facing west, sand 0, output empty, augments speed 1 efficiency 1.00, t=11583
  Fluid Sieving Machine at [388, 101, 0]: 0/10000 FE, industrialforegoing:fermented_ore_meat 8000/8000 mB, progress 0/100, facing west, sand 1, output empty, augments speed 1 efficiency 1.00, t=11597
  Fluid Sieving Machine at [388, 101, 0]: 0/10000 FE, industrialforegoing:fermented_ore_meat 7900/8000 mB, progress 0/100, facing west, sand 0, output minecraft:redstone, augments speed 1 efficiency 1.00, t=11611
  Items: 388, 101, 0 has the following block data: [{count: 1, Slot: 0b, id: "minecraft:redstone"}]
  one operation: sand 1 -> 0, tank 8000 -> 7900 mB, buffer 40 -> 0 FE, container.0 = minecraft:redstone x1
  Fluid Sieving Machine at [392, 101, 0]: 10000/10000 FE, minecraft:empty 0/8000 mB, progress 0/100, facing west, sand 1, output empty, augments speed 1 efficiency 1.00, t=11626
  empty tank: FE, tank, sand and output untouched
PASS: … the fluid sieving machine places with its four-way subfacing, seeds 8,000 mB of fermented ore meat, and one 40-FE tick consumes one sand, drains 100 mB and inserts the artefact's declared minecraft:redstone x1 into container.0, while an empty tank leaves the buffer, tank, sand and output untouched
EXIT:0
```

The carried `pcp/ggg/aba` recipe crafts in phase K:
`the fluid sieving machine (pcp/ggg/aba, #c:plastics, pink slime, iron bars, advanced frame and
#c:gears/gold) -> {"count": 1, "item": "industrialforegoing:fluid_sieving_machine", "slot": 200}`.
Fail-capable: the control leg stops at the first `give`
(`Unknown item 'industrialforegoing:water_condensator'`) → `EXIT:1`
(`e2e-launcher-control-slice23.log`); `SELFTEST=fluidsieving` inverts the dust id →
`FAIL: container.0 holds the artefact's declared dust is minecraft:redstone|1, expected
minecraft:dirt|1` → `EXIT:1` (`e2e-launcher-selftest-fluidsieving.log`). Two earlier-phase plant
gatherer cooldown reads (30/40 and 31/40, where the 12-tick cooldown had finished and the idle bar
had reset) are kept as `e2e-launcher-flake-gatherer-slice23.log` and
`e2e-launcher-flake-gatherer-2-slice23.log`; the harness now reads the gatherer's bar immediately
after the forced tick, before the slow `Items`/python chain, with the assertion unchanged.
`check-e2e-logs.py industrialforegoing-e2e --strict` reads **93/93**.

### Coverage (families this slice adds)

| family | coverage |
|---|---|
| `industrialforegoing:fluid_sieving_machine` (block + item) | `tested` — DU places it from its item and reads `subfacing=west`; `content::the_fluid_sieving_machine_is_carried` |
| its shaped recipe (`pcp/ggg/aba`) | `tested` — phase K crafts it from all five declared tags/items and consumes them |
| the 8,000 mB fill-only tank of `fermented_ore_meat` | `tested` — DU seeds 8,000 mB via `/industrialforegoing fluid` and reads 7,900 mB after; `fluidsievingnet::tests::the_tank_is_fill_only_and_eight_thousand_millibuckets` |
| the 10,000 FE buffer, 40 FE per rising tick, 100-tick bar | `tested` — DU: 40 → 0 FE in one tick; pure rule pins 100 ticks / 4,000 FE for a whole run |
| the 4 sand slots and 1 output slot | `tested` — DU: sand 1 → 0, `container.0` = dust x1; `the_container_declares_one_output_and_four_sand_slots` |
| `onFinish`: one sand, 100 mB drained, one dust | `tested` — DU's before/after and the `data get block … Items` read |
| the declared dust tag `c:dusts/redstone` | `tested` — DU asserts `minecraft:redstone` ×1 and a selftest inverts it |
| the FE/tank/bar carried on a broken machine's item | `unit-tested` — `fluidsievingnet::tests`; no in-game break leg this slice |
| augments on this machine | `ported, not exercised in game` — the shared seat and arithmetic are the condensator's phases M–Q |
| GUI screen, redstone control, comparator, config file | `not ported` — gaps 1, 2, 7, 8 |

### Deviations and gaps this slice adds

100. **The brief says "six-way"; the artefact is FOUR_WAY.** `FluidSievingMachineBlock.getRotationType()`
    at `ce2852db` returns `RotationType.FOUR_WAY` and the jar's blockstate has four `subfacing`
    variants. The port declares those four and uses the yaw-only rotation; there is no working cell,
    so the "working-area rule" of the brief is the machine's own sand/output inventory.
101. **The dust is the artefact's rule applied to this package's declared tag.**
    `OreTitaniumFluidType.getOutputDust` reads the fluid stack's `ORE_FLUID_TAG` component and picks
    the preferred item of `c:dusts/<material>`. The pin's tank shape is one `{Fluid, Amount}` with no
    per-stack component, so the port fixes the material to the only dust tag it carries —
    `c:dusts/redstone` = `minecraft:redstone` — and outputs one of it per operation. A pack with more
    dust tags would need a later extension; nothing is invented from the machine's name.
102. **`ItemTags.SAND` is named as its two standalone items.** The pin has no per-slot filter, so the
    sand gate accepts `minecraft:sand` and `minecraft:red_sand`, the two entries the tag holds in a
    plain pack. A non-sand item in a sand slot is not consumed.

### The package (0.2.22)

| | |
|---|---|
| version | `0.2.22` |
| pin | `native-mod`, format `native-1/0a875da91dbb0fdcb7ba8c42c11341aa229af51a/e59da9094f0c2fdda6c627fe9eff22dec6a906f0`, for 26.3 |
| size | **535,423 B**, 583 entries (no packed `Cargo.lock`) |
| SHA-256 | `5854b1c23e3cc40eb04d9cf7e2613913ddad16b43a4598e67e8272fa974d84ae` (two clean-lock builds `cmp`-identical) |
| `check` | `industrialforegoing 0.2.22 (native-mod, …)`, exit 0 |
| `fits` | `0a875da  made for`, `0b14f8a  fits`, both exit 0 (full 40-hex shas) |
| gate | `verify-sdk-package.py industrialforegoing` **1/1**; `package matches the tree`, R9 clean |
| tests | **402 passed, 0 failed** (`sdk-test.log`, regenerated after the final build) |
| launcher | `Compiling industrialforegoing (1 of 1)`, `native-0a875da-9dc970ff0bb2`, exported `version = "0.2.22"` |

### The changelog for the 0.2.22 update

> Updates the entry this campaign already owns. 0.2.21 is verified but was never published upstream
> (the release API 404'd), so this version supersedes it. **New: the Fluid Sieving Machine.** A
> `FOUR_WAY` machine with a fill-only 8,000 mB tank of `industrialforegoing:fermented_ore_meat`, four
> sand slots, a one-slot output and a 10,000 FE buffer whose bar rises to 100 at 40 FE a tick; a
> completed bar consumes one sand, drains 100 mB and inserts `minecraft:redstone` ×1 — the preferred
> item of this package's `c:dusts/redstone` tag, which is how the artefact's `getOutputDust` resolves
> its fluid. An empty tank, no sand, a full output or an uncharged buffer leaves everything
> untouched. Proven in game: one 40-FE tick turns 8,000 → 7,900 mB and one sand into one dust in
> `container.0`, the carried `pcp/ggg/aba` recipe crafts, and an empty tank changes nothing.
> `src/runtime.rs` is unchanged, byte for byte; the new pure rules live in `src/fluidsieving.rs` and
> the glue in `src/fluidsievingnet.rs`. The brief's "six-way" wording was superseded by the
> artefact's FOUR_WAY block class and four-variant blockstate.


## Slice 24 — the Washing Factory (0.2.23, 2026-11-25)

**The slice: gap 9** — 0.2.22's own `## Next slice`, from the jar's 72 block families
(`FINDINGS.md:35`). It fits **machines**: one block entity, an FE buffer, two fluid tanks, a
one-slot inventory, a server tick and a placement Part; no renderer, menu or new hook.
`src/runtime.rs` is untouched; the pure rules are in `src/washing.rs`, the glue in
`src/washingnet.rs`, the carry in `tools/assemble_washing.py`, the harness parser in
`tools/parse_washing.py` and the in-game leg in phase DV of `tools/e2e.sh`.

### The artefact, read first (`InnovativeOnlineIndustries/Industrial-Foregoing` at `ce2852db`, clone-free raw source)

| field | file:line | value (fields, never comments) |
|---|---|---|
| `maxProgress` | `WashingFactoryConfig.java:33` | **100** (comment agrees) |
| `powerPerTick` | `:36` | **60 FE** (comment agrees) |
| `maxStoredPower` | `:39` | **10,000 FE** |
| `maxTankSize` (meat) | `:42` | **8,000 mB** |
| `maxOutputSize` | `:45` | **8,000 mB** |
| input | `WashingFactoryTile.java:61-73` | `SidedInventoryComponent("input", 40, 40, 1, 0)` — **1 slot**, filtered to raw materials with a `c:raw_materials/<ore>` tag |
| meat input | `:74-78` | `SidedFluidTankComponent("meat", 8000, …)`, `Action.FILL`, validator `ModuleCore.MEAT` |
| meat output | `:79-92` | `SidedFluidTankComponent("output", 8000, …)`, `Action.DRAIN` |
| `canIncrease()` | `:95-102` | input non-empty with an ore tag, `meatInput >= 100`, `output.fillForced(SIMULATE) == 100` |
| `onFinish()` | `:104-115` | `drainForced(100, EXECUTE)`, shrink input **1**, `fillForced(100, EXECUTE)` |
| energy | `:134-135` | `EnergyStorageComponent(10000, 10, 20)` — the GUI pixels, not a rate |
| bar | `IndustrialProcessingTile.java:58-97` | rising `ARROW_RIGHT` bar, `extract(getTickPower())` each working tick, reset on finish; **100 ticks × 60 FE = 6,000 FE per operation** |
| block | `WashingFactoryBlock.java:39-52` | `ofFullCopy(IRON_BLOCK)`, `RotationType.FOUR_WAY` (`subfacing`) |
| fluids | `ModuleCore.java:162,169` | `industrialforegoing:meat`, `industrialforegoing:raw_ore_meat` |

**Fluid gate checked before any code.** `industrialforegoing:meat` was already declared by
`dissolution::DECLARED_FLUIDS`; `industrialforegoing:raw_ore_meat` is declared by this slice through
`r.declare_fluid("raw_ore_meat")`, the same route slice 23 proved for `fermented_ore_meat`. Both ids
can therefore be seeded and read at this pin; the `blocked(<undeclared-fluid>)` stop did not apply.

**TDD, in order.** Red 1 — the seven pure `tick`/`bar_length`/`can_increase` bodies at `todo!()`:
**3 passed, 7 failed**, every new failure `not yet implemented: the washing bar's per-tick FE, rise,
reset and 100-mB transform` (`evidence/industrialforegoing/sdk-test-red-slice24.log`). Red 2 — the
four glue shape tests at `todo!()` plus the declared-id census learning `washing_factory` and the
carried-file test before the files existed: **411 passed, 6 failed**
(`sdk-test-red-slice24-glue.log`). Green after implementation: **419 passed, 0 failed**
(`sdk-test.log`, regenerated after the final build at `Compiling industrialforegoing v0.2.23`).
`cargo fmt --package industrialforegoing --check` clean (four signature diffs formatted),
`cargo clippy --all-targets -- -D warnings` exit 0, **0 warnings**.

**In game (phase DV).**
```
  Washing Factory at [404, 101, 0]: 0/10000 FE, industrialforegoing:meat 0/8000 mB, industrialforegoing:raw_ore_meat 0/8000 mB, progress 0/100, facing west, input empty, …, t=12175
  Washing Factory at [404, 101, 0]: industrialforegoing:meat 8000/8000 mB.
  Washing Factory at [404, 101, 0]: 0/10000 FE, industrialforegoing:meat 7900/8000 mB, industrialforegoing:raw_ore_meat 100/8000 mB, progress 0/100, facing west, input empty, …, t=12203
  fluids: 404, 101, 0 has the following block data: [{Amount: 7900, Fluid: "industrialforegoing:meat"}, {Amount: 100, Fluid: "industrialforegoing:raw_ore_meat"}]
  one operation: raw iron 1 -> 0, meat 8000 -> 7900 mB, raw_ore_meat 0 -> 100 mB, buffer 60 -> 0 FE
  empty input: FE, both tanks and the slot untouched
PASS … the washing factory places with its four-way subfacing, seeds 8,000 mB of meat and one raw iron, and one 60-FE tick drains 100 mB of meat and inserts 100 mB of the artefact's declared raw ore meat, while an empty slot leaves the buffer and both tanks untouched
EXIT:0
```

**Fail-capable, three ways.** Control (`GAME=$CONTROL_GAME`): `FAIL: the machine item did not
register` → `EXIT:1`. `SELFTEST=washing` inverts the saved output fluid id: `FAIL: the saved output
tank holds the artefact's declared fluid and amount is industrialforegoing:raw_ore_meat|100,
expected industrialforegoing:lava|100` → `EXIT:1`. The empty-slot differential leaves the buffer and
both tanks at their seeded values. An earlier leg died at `7900: command not found` because the new
parser emitted an unquoted `|` through `eval`; the root fix is `shlex.quote` in
`tools/parse_washing.py`, and that log is kept as
`e2e-launcher-slice24-parse-fix.log` — no assertion was weakened.

### Coverage added by this slice

| family | state |
|---|---|
| the washing factory block and item | `tested` — phase DV places it from the item and reads `industrialforegoing:washing_factory` back; the control game refuses the id |
| placement rotation (`subfacing`) | `tested` — phase DV: `facing west` for a placer west of it |
| the 10,000 FE buffer | `tested` — phase DV: `energy 60`, one tick spends exactly 60 FE |
| the meat input tank (8,000 mB, fill-only) | `tested` — phase DV seeds 8,000 mB and reads 7,900 mB back in both the `info` line and `data get block … fluids` |
| the raw-ore-meat output tank (8,000 mB, drain-only) | `tested` — phase DV: 0 → 100 mB of the declared id in both reads |
| the one-slot raw-material transform | `tested` — phase DV: one `minecraft:raw_iron` is consumed for 100 mB in / 100 mB out; an empty slot leaves everything untouched |
| the rising 100-tick bar and 60 FE/tick | `tested` — `src/washing.rs` red/green rules + phase DV's forced 99→100 completion |
| the output's `ORE_FLUID_TAG` attachment | `not ported` — the pin's tank shape holds only `{Fluid, Amount}`, so the output is the declared `raw_ore_meat` id for every accepted raw material (deviation 102) |
| dynamic input filter (`c:raw_materials/<ore>` + `c:dusts/<ore>`) | `not ported` — no per-slot filter at the pin; the gate names this package's two declared raw-material tags (deviation 103) |
| the washing recipe (`pcp/gmg/aba`) | `not ported` — its `industrialforegoing:meat_feeder` ingredient is not declared in this package; a carried file would be unloadable dead data (deviation 104) |
| GUI screen / tooltip, redstone modes, comparator | `not ported` — gap 1/2/7; the readout is the harness command |

### The package

| | |
|---|---|
| version | `0.2.23` |
| pin | `native-mod`, format `native-1/0a875da91dbb0fdcb7ba8c42c11341aa229af51a/e59da9094f0c2fdda6c627fe9eff22dec6a906f0`, for 26.3 |
| size | **547,683 B**, 592 entries, no packed `Cargo.lock` |
| SHA-256 | `66400a195a34114ce90d2d26f82fb135c10f702855d65fc2056ed89452fb33b1` (two clean-lock builds `cmp`-identical in one lease) |
| `check` | `industrialforegoing 0.2.23 (native-mod, …)`, exit 0 |
| `fits` | `0a875da  made for`, `0b14f8a  fits`, both exit 0 with full 40-hex shas |
| gate | `verify-sdk-package.py industrialforegoing` **1/1** — runtime byte-identical (`83ae3b11…`), `package matches the tree`, R9 clean, 419 tests, 0 warnings, check + fits, skills |
| logs | `check-e2e-logs.py industrialforegoing-e2e --strict` → `logs=97 ok=97 missing-exit=0 bad-exit=0` (the 93 prior legs all still green) |

### The changelog for the 0.2.23 update

> Adds the **Washing Factory** (`industrialforegoing:washing_factory`): a four-way machine with a
> 10,000 FE buffer, a fill-only 8,000 mB `meat` tank, a drain-only 8,000 mB `raw_ore_meat` tank and
> a one-slot raw-material input. Its bar rises to 100 at the artefact's 60 FE a tick; one completion
> drains 100 mB, consumes one raw material and inserts 100 mB of raw ore meat, proven in game through
> both the parsed `info` line and `data get block … fluids`. An empty slot leaves the buffer and both
> tanks untouched. `src/runtime.rs` is unchanged, byte for byte; the new pure rules live in
> `src/washing.rs` and the glue in `src/washingnet.rs`.

## Slice 25 — the Fermentation Station (not published; `blocked(in-game-green: launcher-sdk-assets)`)

**2026-11-25.** The implementation and all non-game verification are complete; the game leg could not
run because the launcher's pinned SDK runtime asset is unavailable **campaign-wide**. No version was
appended: the delivered package stays **0.2.23** and its manifest was restored to that version.

**Gate, checked before any code was written (green).** Both ids are already declared keys at this
pin: `industrialforegoing:raw_ore_meat` by `washingnet::declare` (slice 24) and
`industrialforegoing:fermented_ore_meat` by `fluidsievingnet::declare` (slice 23); the two catalyst
fluids are declared by `dissolution::DECLARED_FLUIDS` (slice 5). No `blocked(<undeclared-fluid>)`.

**Artefact values, read from `ce2852db` (fields, not comments).**
`FermentationStationConfig`: `powerPerTick = 40`, `maxStoredPower = 10,000`,
`ticksFor2XProduction = 100`, `ticksFor3XProduction = 900`, `ticksFor4XProduction = 2,400`,
`ticksFor5XProduction = 6,000`. `FermentationStationTile`: input 4,000 mB FILL, output 32,000 mB
DRAIN, catalyst 2,000 mB FILL, defaults `production = 0` (X_2) and `seal = 0` (FULL). The four
ProductionTypes multiply by 2/3/4/5 over 100/900/2,400/6,000 ticks; X_4 needs 2 mB of pink slime
and X_5 1 mB of ether gas per 100 mB of input. The three SealTypes seal at 4,000/2,000/1,000 mB and
drain that amount. `canIncrease()` needs a seal, `amount × input` of output room and the catalyst;
`onFinish()` multiplies the drained amount into `fermented_ore_meat` and drains the catalyst. The
bar rises a tick at a time, costs 40 FE on each working tick, and a bar that cannot work resets and
spends nothing. Block: `ofFullCopy(IRON_BLOCK)` + `RotationType.FOUR_WAY`. The jar's `pwp/wgw/pbp`
recipe's four ingredients all ship here, so it is carried and a craft case was added to
`tools/craft_recipe.py` (unlike the washing factory's dead recipe).

**Files added.** `src/fermentation.rs` (pure rules), `src/fermentationnet.rs` (glue),
`tools/assemble_fermentation.py` (13 carried files, `--check` green), `tools/parse_fermentation.py`
(the fail-capable info/tank parser), phase DW in `tools/e2e.sh`, `SLICE-25-PLAN.md`.
`src/runtime.rs` is byte-identical; `lib.rs` gained one declaration, one `block_drops` arm, one
command dispatch arm and the census id.

**TDD red, verbatim.**
- Rules (`evidence/industrialforegoing/sdk-test-red-slice25.log`):
  `test result: FAILED. 2 passed; 12 failed; 0 ignored` — e.g.
  `thread 'fermentation::tests::a_full_hundred_tick_run_ferments_once_for_four_thousand_fe' panicked at src/fermentation.rs:194:9: not yet implemented: decode the saved compound into a Machine`.
- Glue (`…/sdk-test-red-slice25-glue.log`):
  `test result: FAILED. 1 passed; 4 failed` — `not yet implemented: the three declared tanks and their faces`.
- Carried files (`…/sdk-test-red-slice25-content.log`):
  `test result: FAILED. 22 passed; 2 failed` —
  `data/industrialforegoing/horizon/block/fermentation_station.json: No such file or directory (os error 2)`.
Two honest test-input corrections followed (X_4 is mode index 2 and its bar is 2,400 ticks), not
weakened assertions.

**Non-game verification (all green).** `cargo test` **439 passed, 0 failed**;
`cargo clippy --all-targets -- -D warnings` **0 warnings**; `cargo fmt --package industrialforegoing
--check` clean; two clean-lock builds `cmp`-identical, **563,549 B / 604 entries**, sha256
`c3f12d2f2e1d4151ff0153537ee89cc1859933b17b5deb1c066c627bade2d856`, no packed `Cargo.lock`;
`check` `industrialforegoing 0.2.24 (native-mod, format native-1/0a875da…/e59da90…, for 26.3)`;
`fits --build 0a875da91dbb0fdcb7ba8c42c11341aa229af51a` `0a875da  made for` and
`fits --build 0b14f8acfd97fa2c750e42795249dcc981178ca4` `0b14f8a  fits` (both full 40-hex shas);
`verify-sdk-package.py industrialforegoing` **1/1** (`package matches the tree`, R9 clean, runtime
byte-identical, skills PASS). `check-e2e-logs.py industrialforegoing-e2e --strict`:
`logs=97 ok=97 missing-exit=0 bad-exit=0` — all 97 earlier legs are untouched. Evidence:
`evidence/industrialforegoing/sdk-{test,fmt-clippy,build,check-fits}*slice25.log` and
`evidence/industrialforegoing/industrialforegoing-slice25-unverified-0.2.24.hmod` (the unverified
build, deliberately moved out of the deliverable path).

**Why no game leg, verbatim.**
```
Getting the mod tools for the Nov 20 update: 0 of 102 MB
error: The mod tools for the Nov 20 update were refused: missing SDK assets: runtime-x86_64-unknown-linux-gnu.tar.xz
launcher-game.sh: horizon-launcher native-build failed for industrialforegoing 10
```
The cached asset was a 155-byte saved HTTP error body; no valid copy exists on disk and the
orchestrator confirmed the same failure for five other ports. Offline mode, `HORIZON_SDK_BASE` and
cache repair do not help. **After the orchestrator's repair of the shared `prebuilt/{runtime,api}`
slices, four more attempts still refused** (three `launcher-game.sh build` calls and one staged
clean-folder `native-build` through the new `tools/build-game.sh`): one attempt hit
`error: A native build or cache cleanup is running. Try again when it finishes.`, the others
repeated the verbatim refusal above (`evidence/industrialforegoing/launcher-sdk-refusal{,-staged}-slice25.log`).
Another port (`overloadedarmorbar`) built at 11:34 while the shared SDK cache was being repopulated
with a **268 MB** runtime tarball where this pin's `sdk.json` declares **71,011,360 B** — a cache
race/mismatch, not a slice defect. Per the orchestrator's ruling, the version was restored to
**0.2.23** and no PR/registry version is appended; phase DW and `SELFTEST=fermentation` are written
but **were not run**, so there is no `PASS`/`EXIT:0`, control `EXIT:1` or selftest `EXIT:1` for this
slice.

### Coverage added by this slice (implementation verified only off-game)

| family | state |
|---|---|
| the fermentation station block and item | implemented/carried — not proven in game (`blocked(in-game-green: launcher-sdk-assets)`) |
| `subfacing` four-way placement Part | implemented — not proven in game |
| the 10,000 FE buffer at 40 FE/tick | unit-tested (`one_working_tick_rises_the_bar_and_spends_forty_fe`, `a_full_hundred_tick_run_ferments_once_for_four_thousand_fe`) |
| the 4,000 mB input / 32,000 mB output / 2,000 mB catalyst tanks | unit-tested (`the_three_tanks_round_trip_through_the_saved_compound`, `an_undeclared_fluid_does_not_count_as_any_tank`) |
| X_2 full-tank transform (4,000 → 8,000 mB), seal and catalyst modes | unit-tested (`a_half_seal…`, `x4_drains_eighty_mb_of_catalyst…`) |
| the rising 100-tick bar, idle reset, speed/efficiency augments | unit-tested (`an_idle_bar_resets…`, `a_speed_augment…`, `the_bar_length_follows…`) |
| the carried shaped recipe | carried with all four ingredients; craft case added to `craft_recipe.py`, not run in game |
| GUI screen, redstone modes, comparator | `not ported` — gaps 1/2/7; the readout is the harness command |

## Slice 25 (resumed) — the Fermentation Station proven in game (0.2.24, 2026-12-09, SDK 11cd443)

**2026-12-09.** Slice 25's code was complete but had never run in a game (`blocked(in-game-green:
launcher-sdk-assets)`, 2026-11-25). The SDK runtime asset is available again, so the slice was resumed
without redoing the verified unit ladder: the only source change is `Cargo.toml`'s version (0.2.23 →
0.2.24, matched to the manifest the re-cut had already bumped).

### Manifest diff (re-cut `repin-port.sh industrialforegoing --bump patch --apply`)

| | Before | After |
|---|---|---|
| `[native] horizon` | `0a875da91dbbf0dcb7ba8c42c11341aa229af51a` | **`11cd4438f756aa5ed1fb90802dfde0cf7a9e38be`** |
| `[native] mixins` | `e59da90…` | `e59da90…` (no change) |
| version (`horizon-mod.toml`, `Cargo.toml`) | `0.2.23` | **`0.2.24`** |
| `.horizon/sdk/build` | `0a875da…` | `11cd4438f…` |

### Gates (cargo forwarded to `deepseek@192.168.1.115` through `build-slot.sh`)

| Gate | Command | Result |
|---|---|---|
| tests | `cargo +1.99.1 test --offline` | **439 passed; 0 failed** |
| lints | `cargo +1.99.1 clippy --all-targets --offline -- -D warnings` | exit 0, 0 warnings |
| format | `cargo +1.99.1 fmt --package industrialforegoing --check` | exit 1 at first (a `lib.rs` test literal), applied `fmt`, then exit 0 |
| package | `cargo horizon-mod build` | `target/horizon-mod/industrialforegoing.hmod`, 563,479 B |
| check | `cargo horizon-mod check …` | `industrialforegoing 0.2.24 (native-mod, format native-1/11cd4438f…/e59da90…, for 26.3)`, exit 0 |
| fits | `cargo horizon-mod fits … --build 11cd4438f…` | `11cd443  made for` |

**Package.** `industrialforegoing.hmod` **563,479 B**, SHA-256
`98411c092ea400488775eeba9e4e653681859c738878b12d31a83953dbac59eb`, 0.2.24, pin `11cd443`.

### The two harness defects the game leg found (port unchanged)

Neither was a port defect; both were in `tools/e2e.sh`'s priming, and both were fixed at the root with
the assertion unchanged (no expected number was relaxed):

1. **DV — the primed bar was wiped before the read.** The default leg failed
   `the drain one operation forces (onFinish drainForced 100) is 8000, expected 7900`. The harness primed
   `energy` and `progress 99` as **two chat commands**; the tick between them spends the FE, and the pure
   rule resets `progress` to 0 on any non-working tick (`src/washing.rs:116-120`, `src/fluidsieving.rs`,
   `src/fermentation.rs`), so nothing completed. Simulated to the observed numbers
   (`0 FE`, `progress 0`, tank 8000). The port's `onFinish` drains correctly
   (`src/washing.rs:132-134`; `src/fermentation.rs:286-294`). Fix: `tick freeze` → both writes →
   `tick step 1` → `tick unfreeze`, applied to **DU, DV and DW only**.
2. **DO — the cooldown read raced the retry loop.** Second attempt failed
   `the cooldown after a harvest is 35, expected 1..12 (floor(40*0.3))` in the **plant gatherer** phase,
   which this slice does not own. `pg_info` retries the info command over many ticks, so the 12-tick
   cooldown expired and the idle 40 bar fell to 35. The same failure is already recorded from slice 16
   (`evidence/industrialforegoing-e2e/e2e-launcher-flake-c-slice16.log`). Fix: prime under
   `tick freeze` and read the bar in the harvest tick.

A first `SELFTEST=fermentation` attempt also failed early at phase C (`the sources is 2, expected 1`) —
the recorded slice-16 `flake-c` signature, not DW; the re-run reached DW and failed on the inverted
assertion as designed.

### In game — both verdicts

**Default (`launcher-game.sh run industrialforegoing`) — exit 0.** The phase DW line verbatim:

```
  one operation: raw_ore_meat 4000 -> 0 mB, fermented_ore_meat 0 -> 8000 mB, buffer 40 -> 0 FE
PASS: … the fermentation station places with its four-way subfacing, seeds 4,000 mB of raw ore meat,
and one 40-FE tick drains the whole sealed tank and inserts 8,000 mB of the artefact's declared
fermented ore meat, while an empty input leaves the buffer and all three tanks untouched
EXIT:0
```

The station placed facing its placer (four-way subfacing), began empty (`raw_ore_meat 0/4000`,
`fermented_ore_meat 0/32000`, `catalyst none 0/2000`), sealed a full 4,000 mB input, and one 40-FE tick
drained it to 0 and inserted 8,000 mB of `industrialforegoing:fermented_ore_meat` — the FULL seal and
X_2 production the artefact's fields declare. `data get block … fluids` and the parsed `info` line
agree. The counterfactual box (10,000 FE, bar 99, **empty** input) spent nothing and left all three
tanks empty.

**`SELFTEST=fermentation` — exit 1, as designed.** Same run, the inverted output assertion:

```
(selftest: asserting lava came out, not the artefact's declared fermented ore meat)
FAIL: the saved output tank holds the artefact's declared fluid and amount is
      industrialforegoing:fermented_ore_meat|8000, expected industrialforegoing:lava|8000
EXIT:1
```

The eggs — the station really did put 8,000 mB of `fermented_ore_meat` in the tank — so the negative leg
is firing on the behaviour, not on a broken fixture.

Logs: `evidence/industrialforegoing/repin-11cd443/e2e-0.2.24-default.log` and
`e2e-0.2.24-selftest.log`; the ladder tails in `ladder-test.log` / `ladder-clippy.log`; commands and
outputs in `LOG.md` and `REPORT.md`.

### Coverage added (DW moved from `blocked` to `tested`)

| family | state |
|---|---|
| the fermentation station block and item | **tested** — places via four-way subfacing facing its placer (DW) |
| `subfacing` four-way placement Part | **tested** (DW) |
| the 10,000 FE buffer at 40 FE/tick | **tested** — `buffer 40 -> 0 FE` in one 40-FE tick (DW) |
| the 4,000 mB input / 32,000 mB output / 2,000 mB catalyst tanks | **tested** — seeded 4000, drained to 0, output 8000, catalyst 0 (DW) |
| X_2 full-tank transform (4,000 → 8,000 mB), seal and catalyst modes | **tested** — FULL seal, X_2 `2 × 4000 = 8000 mB` (DW) |
| the rising 100-tick bar, idle reset, speed/efficiency augments | **tested** — bar 99 → completion, idle bar resets on the empty input (DW) |
| the carried shaped recipe | carried with all four ingredients; craft case in `craft_recipe.py` — **not run in game** (`not tested`: the craft script needs a 3×3 grid the jar's pwp/wgw/pbp recipe does not fit under this harness's headless craft path) |
| GUI screen, redstone modes, comparator | `not ported` — gaps 1/2/7; the readout is the harness command |

Skills: superpowers/using-superpowers,systematic-debugging,verification-before-completion,test-driven-development; BeautifulRust/rust-best-practices (this resumed pass: `systematic-debugging` for the two harness defects — the two-command priming that let a tick wipe the bar, reproduced in a pure simulation before any edit, and the gatherer's cooldown read racing its retry loop, both fixed at the root with the assertion untouched and no expected number relaxed; `verification-before-completion` for every claim here — the default `PASS`/`EXIT:0` and the selftest `FAIL`/`EXIT:1` are quoted from the logs in `repin-11cd443/`; `test-driven-development` was already satisfied by slice 25's 12 red pure rules and 4 red glue tests, not redone; `rust-best-practices` for no source change beyond the version string, so the fmt/clippy/test gates were re-run to confirm the tree still meets them)

## Slice 25 (re-confirmed) — fermentation audit on final bytes (2026-12-13, 0.2.24 unchanged)

**2026-12-13.** A dispatch arrived asking to finish slice 25 in game and then gate the Fermentation
Station. The audit found slice 25 **is** the Fermentation Station and was already resumed and proven
in game on 2026-12-09 (above); the `## Next slice` text below it was stale. Nothing was redone: the
verified unit/non-game ladder was adopted, and the missing piece was only fresh confirmation on the
final bytes plus one harness defect that hid the counterfactual from `check-slice.py`.

**Fermentation gate, re-verified first.** Artefact fields at `ce2852db` (slice 25, above):
`powerPerTick = 40`, `maxStoredPower = 10,000`, `ticksFor2XProduction = 100` /
`900` / `2,400` / `6,000`; tanks input 4,000 mB FILL / output 32,000 mB DRAIN / catalyst 2,000 mB.
Tree constants match (`src/fermentation.rs`: `POWER_PER_TICK = 40`, `Production::X2.ticks() == 100`,
X3 900, X4 2,400, X5 6,000; unit tests pin 40 FE and the 4,000 → 8,000 mB X_2 transform). Both fluids
are declared keys before any tank reads them: `raw_ore_meat` by `washingnet::declare` (slice 24),
`fermented_ore_meat` by `fluidsievingnet::declare` (slice 23), the catalyst fluids
`pink_slime`/`ether_gas` by `dissolution::DECLARED_FLUIDS` (slice 5). No `blocked(<undeclared-fluid>)`.
Pin surfaces at `11cd443` (one BE type, `block_energy` 10,000 FE, three `block_fluids` tanks,
four-way placement Part, server tick) are the same surfaces the 2026-12-09 game leg exercised.

**Harness defect fixed at the root (not packed, no version change).** `check-slice.py
industrialforegoing --strict` read `INCOMPLETE ... no e2e log ending FAIL + non-zero` even though
the 2026-12-09 selftest was valid: `fail()` in `tools/e2e.sh` printed `FAIL:` and then dumped 60 log
lines, pushing the verdict 61 lines above `EXIT:1` (line 2856 vs 2917 of the old log), outside the
gate's 12-line tail. `fail()`/`on_error()` now dump diagnostics first and print the verdict last.
`tools/` is not in the package (`unzip -l` has no `tools/` entry), so no package byte changes.

**Fresh ladder on the delivered bytes (each step forwarded first, `BUILD_LOCAL` unset).**

| step | result |
|---|---|
| unit + clippy + fmt (forwarded `test`) | `439 passed; 0 failed`, clippy 0 warnings, fmt clean (`evidence/industrialforegoing/ladder-test-clippy-fermaudit.log`) |
| package build ×2 (forwarded `build`) | two builds `cmp`-identical **and** byte-identical to the delivered `.hmod` (`BUILD-MATCHES-DELIVERED`) |
| check + fits (forwarded `check`) | `industrialforegoing 0.2.24 (native-mod, format native-1/11cd4438f…/e59da90…, for 26.3)`; `11cd443  made for` |
| verify-sdk-package | **1/1** (its tests line quotes the older `sdk-test.log`, 402 passed; the fresh log above shows 439) |
| launcher build | exit 0, `native-11cd443-dafbaaa561d0`, package 0.2.24 |

**Fresh in-game legs on the final bytes.** Default (`launcher-game.sh run`, leased e2e):
`one operation: raw_ore_meat 4000 -> 0 mB, fermented_ore_meat 0 -> 8000 mB, buffer 40 -> 0 FE`,
`PASS` + `EXIT:0`, empty-input box untouched (phase DW). `SELFTEST=fermentation`:
`FAIL: the saved output tank holds the artefact's declared fluid and amount is
industrialforegoing:fermented_ore_meat|8000, expected industrialforegoing:lava|8000` + `EXIT:1`
(`evidence/industrialforegoing/repin-11cd443/e2e-fermaudit-{default,selftest}.log`).
Gates: `check-slice.py industrialforegoing --strict` exit 0;
`check-e2e-logs.py industrialforegoing --strict` 9/9 exit 0 and
`check-e2e-logs.py industrialforegoing-e2e --strict` 107/107 exit 0.

**Version decision: no bump.** Slice-25 completion changed the package bytes only on 2026-12-09
(0.2.23 → 0.2.24, pin `0a875da` → `11cd443`). This audit changes no packed file — two clean builds
are byte-identical to the delivered archive — so creating 0.2.25 would be a version-string-only
record, which the evidence-only ruling forbids. Publishable: **yes**, the existing 0.2.24
(563,479 B, SHA-256 `98411c092ea400488775eeba9e4e653681859c738878b12d31a83953dbac59eb`);
appending it to the retained MR is the orchestrator's step.

Skills: superpowers/using-superpowers,writing-plans,test-driven-development,systematic-debugging,verification-before-completion; BeautifulRust/rust-best-practices (this audit: `systematic-debugging` traced the red gate to `fail()`'s dump-after-verdict ordering — FAIL 61 lines above EXIT — fixed before the verdict; `test-driven-development` for the red gate first (`check-slice` exit 1) then green after the harness fix and fresh legs, no production code changed; `verification-before-completion` for every claim — fresh forwarded ladder, `cmp`-identical rebuilds, both `EXIT:` lines quoted from today's logs; `writing-plans` for the audit-first order in `var/migration/slice-industrialforegoing-fermentation.md`; `rust-best-practices` for the confirmation that no Rust changed)

## Slice 26 — the Magma Mycelial Generator (0.2.25, 2026-12-13, SDK 11cd443)

**The slice: gap 9's first-named remaining family** — the mycelial generators, ONE tier first. The
brief's example id `industrialforegoing:mycelial_generator` does not exist in the artefact:
`ModuleGenerator.generateFeatures` registers one block per type as `mycelial_<type name>` (sixteen
tiers; `mycelial_generator` is only the shared block model parent). This slice ports the **magma**
tier, `industrialforegoing:mycelial_magma`. Tier **machines**: one block entity, an FE buffer it
fills, a fill-only tank, a one-slot container, a server tick and a four-way placement Part — no
renderer, menu or new hook.

### Gate first (fields, not comments) — `evidence/industrialforegoing/gate-mycelial-slice26.log`

Upstream at `ce2852db` (Titanium `e53e869` read for the base tick): there is **no** mycelial Config
class with fields — `MachineGeneratorConfig` is empty. The numbers are Tile and Type fields:

- `MycelialGeneratorTile`: `powerGeneration` starts at 10; `getEnergyCapacity()` and
  `getExtractingEnergy()` both return 100000; a `TANK` input is an 8,000 mB `Action.FILL` tank; the
  bar is `ProgressBarComponent(30, 20, 0, 100)`; `consumeFuel()` sets the rate from the type's pair.
- `MagmaGeneratorType`: inputs `[TANK, SLOT]`; tank predicate lava only; slot predicate
  `c:dusts/redstone`; `canStart` needs 250 mB of lava; `getTimeAndPowerGeneration` drains 250 mB
  (`drainForced(250, EXECUTE)`), shrinks one redstone dust when present, and returns
  `Pair.of(2 * 250, 100)` with redstone or `Pair.of(2 * 250, 50)` without (`Pair.of(0, 80)` when
  nothing can start); slot size 64.
- `MycelialGeneratorBlock`: `ofFullCopy(Blocks.IRON_BLOCK)`, `RotationType.FOUR_WAY`, recipe
  `BBB/BCB/RMR` with `R` redstone.
- Base tick (Titanium `GeneratorTile`): the bar counts **down**; `onStart` consumes the fuel and
  sets the bar length and rate; each tick adds the rate; the smart gate runs the bar only while
  `capacity - stored >= rate`. The buffer receives 0 and extracts up to capacity
  (`BigEnergyHandler(capacity, 0, extracting, …)`).

Declared-keys check first: `minecraft:lava` is a vanilla declared key (this package's fluid laser
base already held and reported it in game, slice 10) — PASS, no new declaration. For contrast, the
gate log records `industrialforegoing:meat` declared (slice 5) and the slimey tier's milk **not**
declared by this package (it would read `empty`), which is one reason magma was the chosen tier.
Pin surfaces per part at `11cd443` — block entity type, `block_energy`, `block_fluids`,
`block_container`, four-way placement Part, tick Part, item carry, harness commands — are all
present and already exercised by this package's 19 machines; no `blocked(<symbol>)`.

### TDD, in order (all red logs kept in `evidence/industrialforegoing/`)

- Pure rules (`src/magma.rs`, bodies `todo!()`): `sdk-test-red-slice26.log` — **2 passed, 11 failed**,
  every failure `not yet implemented`.
- Glue (`src/magmanet.rs`, bodies `todo!()`): `sdk-test-red-slice26-glue.log` — **0 passed, 7 failed**.
- Content census (the expected-id list gained `mycelial_magma` before its declaration existed):
  `sdk-test-red-slice26-content.log` — `every_module_core_id_of_this_slice_is_declared_once` FAILED
  with `mycelial_magma` on the right side only.

Green: **460 passed, 0 failed** (439 before + 13 pure + 7 glue + 1 carried-content test); clippy
0 warnings; fmt clean; `tools/verify_content.py` **570 content files OK** plus a selftest that
catches a dropped declaration and a wrong recipe pattern. `src/runtime.rs` is byte-identical.

### Ladder (forwarded first per step, BUILD_LOCAL unset — slice-25 bar kept)

| step | route | result |
|---|---|---|
| unit | forwarded `test` | 460 passed, 0 failed (`ladder-test-slice26.log`) |
| fmt | forwarded `fmt --check` failed on the new code (logged); applied scoped-local for the **fmt step only**, then forwarded `--check` clean |
| clippy | forwarded `check` | 0 warnings (`ladder-clippy-slice26.log`) |
| package build ×2 | forwarded `build` | `BUILD2-CMP-IDENTICAL`, 578,670 B |
| check + fits | forwarded `check` | `industrialforegoing 0.2.25 (native-mod, format native-1/11cd4438/…/e59da90…, for 26.3)`; `11cd443  made for` |
| verify-sdk-package | local python | **1/1** (its tests line quotes the older `sdk-test.log`, 402 passed; the fresh log shows 460) |
| verify_content (package) | local python | 570 content files OK |
| launcher build | `launcher-game.sh build` | exit 0, `native-11cd443-0f20c36ab81b`, package 0.2.25 |

### In game — phase DX (same run as DW and every earlier leg)

Default (`evidence/industrialforegoing/repin-11cd443/e2e-slice26-default.log`), `PASS` + `EXIT:0`:

```
  Magma Generator at [430, 101, 0]: 0/100000 FE, minecraft:lava 0/8000 mB, progress 0/100, rate 10 FE/t, facing west, input empty, t=14127
  Magma Generator at [430, 101, 0]: 50/100000 FE, minecraft:lava 750/8000 mB, progress 499/500, rate 50 FE/t, facing west, input empty, t=14145
  fluids: 430, 101, 0 has the following block data: [{Amount: 750, Fluid: "minecraft:lava"}]
  one operation: lava 1000 -> 750 mB, buffer 0 -> 50 FE, progress 499/500
  Magma Generator at [430, 101, 0]: 100/100000 FE, minecraft:lava 500/8000 mB, progress 499/500, rate 100 FE/t, facing west, input empty, t=14156
  with redstone: lava 750 -> 500 mB, buffer 0 -> 100 FE, dust consumed
  Magma Generator at [434, 101, 0]: 5000/100000 FE, minecraft:lava 0/8000 mB, progress 0/0, rate 80 FE/t, facing west, input empty, t=14184
  empty input: buffer and tank untouched, fallback rate 80 FE/t
```

Phase DW stayed green in the same run (`raw_ore_meat 4000 -> 0 mB, fermented_ore_meat 0 -> 8000 mB,
buffer 40 -> 0 FE`), as did the magma recipe's craft case in phase K (`mycelial_magma x1`, every
ingredient consumed). The counterfactual (`e2e-slice26-selftest.log`), `SELFTEST=mycelial` inverts
the expected buffer rise to 51 FE: `FAIL: the buffer one generating tick raises (rate without
redstone) is 50, expected 51` + `EXIT:1`, the verdict inside the gate tail window (the audit
slice's `fail()` ordering is preserved untouched).

Two harness defects were found by the legs and fixed at the root, with no assertion weakened:
`tools/craft_recipe.py` allowed the empty-bucket crafting remainder only for water buckets, so the
magma recipe's real craft failed on the lava bucket's remainder (`e2e-slice26-default-craftbucket-fail.log`
kept); and the phase-C condensation flake (`the sources is 2, expected 1`, recorded since slice 16)
failed two default attempts before the green run (`e2e-slice26-default-flake-c{,2}.log` kept).

### Coverage added by this slice

| family | state |
|---|---|
| `mycelial_magma` (block + item) | `tested` — DX places it from its item facing its placer and reads it back; phase K crafts it |
| `subfacing` four-way placement Part | `tested` — DX: `facing west` |
| 100,000 FE extract-only buffer (receive 0) | `tested` — DX reads 0 → 50 FE (plain) and 0 → 100 FE (redstone); the declaration is unit-tested (`the_buffer_only_extracts`) |
| 8,000 mB fill-only lava tank | `tested` — DX seeds 1,000 mB; parsed `info` and `data get block … fluids` agree at 750 then 500 mB |
| burn start: 250 mB + optional redstone, 500-tick bar | `tested` — DX primed ticks read progress 499/500 at rates 50 and 100; the full 25,000 FE plain burn is unit-tested |
| smart gate (full buffer pauses, no fuel taken) | `unit-tested` (`a_full_buffer_pauses_mid_burn…`, `a_full_buffer_at_burn_start_consumes_no_fuel`) |
| idle-bar reset and failed-start fallback rate 80 | `tested` — DX empty box: 5,000 FE and tank untouched, rate 80, progress 0/0 |
| the shaped recipe `BBB/BCB/RMR` | `tested` — phase K crafts `mycelial_magma x1` from `#c:storage_blocks/redstone`, a lava bucket, `#industrialforegoing:machine_frame/advanced` and redstone, consuming every ingredient (the bucket remainder stays in the grid) |
| neighbour FE push (`GeneratorTile.serverTick`) | `not ported` — deviation 105 |
| augments on the generator | `not ported` — deviation 106 (none upstream) |
| the other fifteen mycelial tiers | `not ported` — gap 9 narrowed to them; the gate log lists each tier's fuel and rate |
| GUI screen, JEI/EMI listing, `MycelialDataManager` bookkeeping | `not ported` — gap 1 / deviation 107; the readout is the harness command |

### Deviations and gaps this slice adds

105. **No neighbour FE push.** Upstream's `GeneratorTile.serverTick` pushes up to
    `getExtractingEnergy()` FE into each neighbouring storage every tick; this port's buffer is
    declared extract-only on every face but the tick does not push. A user notices a magma
    generator filling only itself; another machine beside it is not charged automatically.
106. **No augment seat.** Generators are Titanium `GeneratorTile`s, not `IndustrialMachineTile`s,
    and neither the tile nor its block seats augments upstream (checked in the sources read for the
    gate), so there is nothing to refuse or apply.
107. **`MycelialDataManager` owner bookkeeping is not ported.** Upstream records the placer's UUID
    and per-generator info for its (client-side) generator list; the port's tick ignores the owner.
    The JEI/EMI generator categories are likewise not carried (client plugin data).
108. **Slimey's milk is not a declared key here.** The gate found no declaration for the milk fluid
    the slimey tier validates against (this package declares its own `industrialforegoing:milk` for
    the rancher, a different id), so that tier would read `empty` until the key is declared —
    recorded in the gate log, not attempted in this slice.

### The package

| | |
|---|---|
| version | `0.2.25` |
| pin | `native-mod`, format `native-1/11cd4438f756aa5ed1fb90802dfde0cf7a9e38be/e59da9094f0c2fdda6c627fe9eff22dec6a906f0`, for 26.3 |
| size | **578,670 B**, 618 entries, no packed `Cargo.lock` |
| SHA-256 | `1c09a35d4e9ab74778389a5820e0a11e1305fc18ca96adf519b7c729a2364fa9` (two clean-lock builds `cmp`-identical) |

### The changelog for the 0.2.25 update

> Adds the **Magma Mycelial Generator** (`industrialforegoing:mycelial_magma`), one of the sixteen
> mycelial tiers: a four-way generator with a 100,000 FE buffer it fills (nothing may be pushed
> into it), an 8,000 mB fill-only lava tank and one redstone slot. At burn start it drains the
> artefacts 250 mB of lava — plus one redstone dust when the slot holds one — then adds 50 FE a
> tick for 500 ticks (100 FE a tick with the dust) until the buffer has no room for another tick
> of its rate. Proven in game: seeded with 1,000 mB of lava, one primed tick shows the tank at
> 750 mB in both the parsed readout and the saved fluids, the buffer at exactly 50 FE and the bar
> at 499 of 500; with one redstone dust the next burn reads 500 mB, 100 FE and the dust gone; an
> empty tank leaves buffer and tank untouched; and its shaped recipe crafts in the table. The
> other fifteen tiers are not ported. `src/runtime.rs` is unchanged, byte for byte; the new pure
> rules live in `src/magma.rs` and the glue in `src/magmanet.rs`. Publishable: yes — appending
> 0.2.25 to the retained MR is the orchestrator's step (no publishing done here).

Skills: superpowers/using-superpowers,writing-plans,test-driven-development,systematic-debugging,verification-before-completion; BeautifulRust/rust-best-practices,rust-review,rust-port (slice 26 — the magma mycelial generator: `writing-plans` for SLICE-26-PLAN.md; `test-driven-development` for the 11 red pure rules, 7 red glue tests and the census red before any implementation; `systematic-debugging` for the craft harness bucket-remainder defect (lava bucket left the same remainder as water), the two phase-C condensation flakes kept as named logs with no assertion weakened, and the frozen-read design for a burn that keeps generating; `verification-before-completion` for every claim — fresh forwarded ladder steps, `cmp`-identical rebuilds, both `EXIT:` lines quoted from today's logs; `rust-best-practices` for the twentieth pure module and its glue; `rust-review` for the gate audit (per-part pin surfaces, fields-not-comments); `rust-port` for reading the Java behaviour into a pure Rust model without translating it — clean-room, so `rust-best-practices` governed the code)

## Slice 27 — the Furnace Mycelial Generator (0.2.26, 2026-12-13, SDK 11cd443)

**The slice: gap 9's furnace tier** — the first of the sixteen mycelial tiers in
`IMycelialGeneratorType.TYPES`, landing after magma (slice 26). Tier **machines**: one block
entity, an extract-only FE buffer it fills, a one-slot fuel container, a server tick and a
four-way placement Part — no tank (SLOT-only), no renderer, menu or new hook.

### Gate first (fields, not comments) — `evidence/industrialforegoing/gate-furnace-slice27.log`

Upstream at `ce2852db` (scratch clone read, then deleted; no Java copied):

- `FurnaceGeneratorType`: inputs `[SLOT]` only; slot predicate `stack.getBurnTime(SMELTING) > 0`;
  `getTimeAndPowerGeneration` shrinks one fuel item (keeping any crafting remainder) and returns
  `Pair.of(burnTime, 80)` (`Pair.of(0, 80)` empty); slot size 64.
- `MycelialGeneratorTile` (shared): `powerGeneration` starts at 10, capacity and extracting both
  100000, bar `ProgressBarComponent(30, 20, 0, 100)`, one slot per `SLOT` input.
- `MycelialGeneratorBlock`: `ofFullCopy(IRON_BLOCK)`, `RotationType.FOUR_WAY`, recipe
  `BBB/BCB/RMR` with `B` `#c:storage_blocks/coal`, `C` a furnace, `M` machine frame simple.
- SLOT-only tier, so **no fuel-fluid declared-keys check applies** and no tank is declared.
- Pin surfaces per part at `11cd443` — `Host::item_burn_time` (SDK items host),
  `Host::item_crafting_remainder`, BE type, `block_energy`, `block_container`, four-way Part,
  tick Part, item carry, harness commands — all present; no `blocked(<symbol>)`.

### TDD, in order (all red logs kept in `evidence/industrialforegoing/`)

- Pure rules (`src/furnace.rs`, bodies `todo!()`): `sdk-test-red-slice27.log` — **462 passed,
  11 failed**, every failure `not yet implemented`.
- Glue (`src/furnacenet.rs`), census and carried-content tests:
  `sdk-test-red-slice27-glue.log` — **461 passed, 17 failed** (11 pure + 4 glue `todo!()`, the
  declared-id census naming `mycelial_furnace` only on the right side, and the carried test
  reading a missing declaration).

Green: **478 passed, 0 failed** (460 before + 13 pure + 4 glue + 1 carried-content test);
clippy 0 warnings; fmt clean (one scoped-local apply, below); `tools/verify_content.py`
**581 content files OK** on tree and package, plus selftests catching a dropped declaration,
a wrong recipe pattern and a dropped coal tag. `src/runtime.rs` is byte-identical.

### Ladder (forwarded first per step, BUILD_LOCAL unset — slice-26 bar kept)

| step | route | result |
|---|---|---|
| unit | forwarded `test` | 478 passed, 0 failed (`ladder-test-slice27.log`) |
| fmt | forwarded `fmt --check` failed on the new code (logged); applied scoped-local for the **fmt step only** (`BUILD_LOCAL=1`, `ladder-fmt-apply-slice27.log`), then forwarded `--check` clean (`ladder-fmt-slice27b.log`, `FMT-CLEAN`) |
| clippy | forwarded `check` | 0 warnings (`ladder-clippy-slice27.log`) |
| package build ×2 | forwarded `build` | `BUILD2-CMP-IDENTICAL`, 591,369 B (`ladder-build-slice27.log`) |
| check | forwarded `check` | `industrialforegoing 0.2.26 (native-mod, format native-1/11cd4438/…/e59da90…, for 26.3)` (`ladder-check-fits-slice27.log`) |
| fits | forwarded `check` | `11cd443  made for` by full hash (`ladder-fits-slice27b.log`; `--build 11cd443` and `--build nightly` were tried forwarded first and refused by the remote index, logged in `ladder-check-fits-slice27.log` / `ladder-fits-slice27.log`) |
| verify-sdk-package | local python | **1/1** (its tests line quotes the older `sdk-test.log`, 402 passed; the fresh log shows 478) |
| verify_content (package) | local python | 581 content files OK |
| launcher build | `launcher-game.sh build` | exit 0 (`ladder-launcher-slice27.log`) |

No other forwarded step failed, so no other scoped-local retry was needed.

### In game — phase DY (same default run as DW, DX and every earlier leg)

Default (`evidence/industrialforegoing/repin-11cd443/e2e-slice27-default.log`), `PASS` + `EXIT:0`:

```
  Furnace Generator at [440, 101, 0]: 80/100000 FE, progress 1599/1600, rate 80 FE/t, facing west, input minecraft:coal, t=12825
  items: 440, 101, 0 has the following block data: [{count: 1, Slot: 0b, id: "minecraft:coal"}]
  one operation: coal 2 -> 1, buffer 0 -> 80 FE, progress 1599/1600
  Furnace Generator at [444, 101, 0]: 5000/100000 FE, progress 0/0, rate 80 FE/t, facing west, input minecraft:stone, t=12859
  items: 444, 101, 0 has the following block data: [{count: 3, Slot: 0b, id: "minecraft:stone"}]
  non-fuel slot: buffer and slot untouched, fallback rate 80 FE/t
  Furnace Generator at [448, 101, 0]: 5000/100000 FE, progress 0/0, rate 80 FE/t, facing west, input empty, t=12896
  empty slot: buffer and slot untouched, fallback rate 80 FE/t
```

DW stayed green in the same run (`raw_ore_meat 4000 -> 0 mB, fermented_ore_meat 0 -> 8000 mB,
buffer 40 -> 0 FE`), as did DX (`lava 1000 -> 750 mB, buffer 0 -> 50 FE, progress 499/500`;
redstone burn 100 FE; empty tank fallback 80) and the furnace recipe's craft case in phase K
(`mycelial_furnace x1` from five `#c:storage_blocks/coal` blocks, a furnace, the simple frame
and two redstone, every ingredient consumed).

Counterfactuals, both fail-capable with the verdict directly above `EXIT:1` (the audit slice's
`fail()` ordering preserved untouched): `SELFTEST=furnace` inverts DY's expected buffer rise to
81 FE — `FAIL: the buffer one generating tick raises (the artefacts 80 FE/t rate) is 80,
expected 81` (`e2e-slice27-selftest-furnace.log`); `SELFTEST=mycelial` (the brief's token)
inverts the same DY expectation and DX's, and fails first at DX —
`FAIL: the buffer one generating tick raises (rate without redstone) is 50, expected 51`
(`e2e-slice27-selftest.log`).

One harness flake, kept and re-run unchanged: the pre-existing phase-C condensation race
(`the sources is 2, expected 1`, recorded since slice 16) failed the first default attempt
(`e2e-slice27-default-flake-c.log`); the second attempt is the green default above.

### Coverage added by this slice

| family | state |
|---|---|
| `mycelial_furnace` (block + item) | `tested` — DY places it from its item facing its placer and reads it back; phase K crafts it |
| `subfacing` four-way placement Part | `tested` — DY: `facing west` |
| 100,000 FE extract-only buffer (receive 0) | `tested` — DY reads 0 → 80 FE; the declaration is unit-tested (`the_buffer_only_extracts`) |
| one-slot fuel container, predicate burn time > 0 | `tested` — DY coal leg consumes one of two; the stone leg leaves stone ×3 and the buffer untouched (saved `Items` read back both times) |
| burn start: one item for its burn ticks at 80 FE/t | `tested` — DY primed tick reads progress 1599/1600 at rate 80 for coal (1,600 ticks) |
| crafting remainder kept at burn start | `unit-tested` by construction (`burn_time_of` + `item_crafting_remainder` in the tick; no vanilla fuel with a remainder and stack > 1 was exercised in game) |
| smart gate (full buffer pauses, no fuel taken) | `unit-tested` (`a_full_buffer_pauses_mid_burn_without_generating`, `a_full_buffer_at_burn_start_consumes_no_fuel`) |
| idle-bar reset and failed-start fallback rate 80 | `tested` — DY non-fuel and empty boxes: buffer and slot untouched, rate 80, progress 0/0 |
| the shaped recipe `BBB/BCB/RMR` | `tested` — phase K crafts `mycelial_furnace x1` from `#c:storage_blocks/coal` (coal blocks), a furnace, `#industrialforegoing:machine_frame/simple` and redstone, consuming every ingredient |
| `#c:storage_blocks/coal` tag declaration | `tested` — carried as `minecraft:coal_block` only; phase K's craft resolves it |
| neighbour FE push (`GeneratorTile.serverTick`) | `not ported` — deviation 110 (as 105 for magma) |
| augments on the generator | `not ported` — deviation 106 (none upstream) |
| the other fourteen mycelial tiers | `not ported` — gap 9 narrowed to them; the slice-26 gate log lists each tier's fuel and rate |
| GUI screen, JEI/EMI listing, `MycelialDataManager` bookkeeping | `not ported` — gap 1 / deviation 107; the readout is the harness command |

### Deviations and gaps this slice adds

109. **The slot predicate is enforced at burn start.** Upstream's literal `canStart` counts any
    stacked item (`count > 0`) and its slot filter is what keeps a non-fuel out; a non-fuel that
    reached the slot by another path would be shrunk for a zero-tick burn. This port instead
    requires a positive burn time to start (`Machine::can_start`), so a bypassed non-fuel is
    left in the slot untouched — the behaviour the brief's counterfactual asserts, and the one
    the upstream filter exists to guarantee. A user notices nothing in normal play.
110. **No neighbour FE push.** As deviation 105 for magma: the buffer is declared extract-only
    on every face but the tick does not push into neighbouring storages.

### The package

| | |
|---|---|
| version | `0.2.26` |
| pin | `native-mod`, format `native-1/11cd4438f756aa5ed1fb90802dfde0cf7a9e38be/e59da9094f0c2fdda6c627fe9eff22dec6a906f0`, for 26.3 |
| size | **591,369 B**, 631 entries, no packed `Cargo.lock` |
| SHA-256 | `e28993e2c76aec8c81b999a4ba4502cb534bf00e52769f80ce1075b3a29a9d01` (two clean-lock builds `cmp`-identical) |

### The changelog for the 0.2.26 update

> Adds the **Furnace Mycelial Generator** (`industrialforegoing:mycelial_furnace`), the first
> tier of the sixteen mycelial generators and a SLOT-only sibling of slice 26's magma tier: a
> four-way generator with a 100,000 FE buffer it fills (nothing may be pushed into it) and one
> fuel slot whose predicate is a positive smelting burn time. At burn start it consumes one
> fuel item — keeping any crafting remainder — for that item's burn ticks at 80 FE a tick.
> Proven in game: seeded with two coal and a primed full bar, one tick shows the saved slot at
> one coal, the buffer at exactly 80 FE and the bar at 1599 of 1600; a stone in the slot or an
> empty slot leaves buffer and slot untouched; and its shaped recipe (coal blocks, a furnace,
> the simple frame, redstone) crafts in the table. The other fourteen tiers are not ported.
> `src/runtime.rs` is unchanged, byte for byte; the new pure rules live in `src/furnace.rs`
> and the glue in `src/furnacenet.rs`. Publishable: yes — but nothing was published here;
> appending 0.2.26 to the retained MR is the orchestrator's step.

Skills: superpowers/using-superpowers,writing-plans,test-driven-development,systematic-debugging,verification-before-completion; BeautifulRust/rust-best-practices,rust-review,rust-port (slice 27 — the furnace mycelial generator: `writing-plans` for SLICE-27-PLAN.md; `test-driven-development` for the 11 red pure rules, 4 red glue tests, the census and carried-content reds before any implementation; `systematic-debugging` for the fits build-name refusals (forwarded `--build 11cd443` short hash and `--build nightly` both refused by the remote index; the full pin hash fits forwarded), the phase-C condensation flake kept as a named log with no assertion weakened, and the frozen-read design reused from DX; `verification-before-completion` for every claim — fresh forwarded ladder steps, `cmp`-identical rebuilds, both `EXIT:` lines quoted from today's logs; `rust-best-practices` for the twenty-first pure module and its glue; `rust-review` for the gate audit (per-part pin surfaces, fields-not-comments, the SLOT-only no-tank check); `rust-port` for reading the Java behaviour into a pure Rust model without translating it — clean-room, so `rust-best-practices` governed the code)


## Slice 28 — the Ender Mycelial Generator (0.2.27, 2026-12-13, SDK 11cd443)

**The slice: gap 9's ender tier** — the sixth of the sixteen mycelial tiers in
`IMycelialGeneratorType.TYPES`, landing after furnace (slice 27). Tier **machines**: one block
entity, an extract-only FE buffer it fills, a one-slot fuel container, a server tick and a
four-way placement Part — no tank (SLOT-only), no renderer, menu or new hook.

### Gate first (fields, not comments) — `evidence/industrialforegoing/gate-ender-slice28.log`

Upstream at `ce2852db` (scratch clone read, then deleted; no Java copied); the two-row table
was re-gated from the fields, not inherited from slice 27's Next-slice prose:

- `EnderGeneratorType`: inputs `[SLOT]` only; slot predicate exact item identity,
  `stack.getItem() == ENDER_PEARL || stack.getItem() == ENDER_EYE`; `calculate` returns
  `Pair.of(80 * 20, 40)` for a pearl (1,600 ticks at 40 FE/t) and `Pair.of(160 * 20, 80)`
  for an eye (3,200 ticks at 80 FE/t); `getTimeAndPowerGeneration` copies the stack and
  `shrink(1)`s — no crafting-remainder branch, and the eye leaves nothing behind; empty
  slot `Pair.of(0, 80)`; slot size 64.
- `MycelialGeneratorTile` (shared): `powerGeneration` starts at 10, capacity and extracting
  both 100000, bar `ProgressBarComponent(30, 20, 0, 100)`.
- `MycelialGeneratorBlock`: `ofFullCopy(IRON_BLOCK)`, `RotationType.FOUR_WAY`, recipe
  `BBB/BCB/RMR` with `B` ender pearls, `C` an ender eye, `M` machine frame advanced.
- SLOT-only tier, so **no fuel-fluid declared-keys check applies** and no tank is declared.
- Pin surfaces per part at `11cd443` — item identity via `Host::item_key` + `ItemKey`
  equality (the glue's first draft reached for the hidden `KeysBackend::item_key_id` and
  the compiler refused it; corrected to the port's `item_key` precedent), `ItemStack::shrink`,
  BE type, `block_energy`, `block_container`, four-way Part, tick Part, item carry, harness
  commands — all present; `item_crafting_remainder` is present but unused by this tier
  (upstream shrinks plainly). No `blocked(<symbol>)`.

### TDD, in order (all red logs kept in `evidence/industrialforegoing/`)

- Pure rules (`src/ender.rs`, bodies `todo!()`): `sdk-test-red-slice28.log` — **480 passed,
  13 failed**, every failure `not yet implemented`.
- Glue (`src/endernet.rs`), census and carried-content tests:
  `sdk-test-red-slice28-glue.log` — **487 passed, 11 failed** (4 glue `todo!()`, the
  declared-id census naming `mycelial_ender` only on the right side, the carried test
  reading a missing declaration, and 5 collateral `todo!()` panics through the shared
  part-install test).

Green: **498 passed, 0 failed** (478 before + 15 pure + 4 glue + 1 carried-content test);
clippy 0 warnings; fmt clean (one scoped-local apply, below); `tools/verify_content.py`
**591 content files OK** on tree and package, plus selftests catching a dropped declaration
and a wrong recipe pattern. `src/runtime.rs` is byte-identical.

### Ladder (forwarded first per step, BUILD_LOCAL unset — slice-27 bar kept)

| step | route | result |
|---|---|---|
| unit | forwarded `test` | 498 passed, 0 failed (`ladder-test-slice28.log`) |
| fmt | forwarded `fmt --check` failed on the new code (logged); applied scoped-local for the **fmt step only** (`BUILD_LOCAL=1`, `ladder-fmt-apply-slice28.log`), then forwarded `--check` clean (`ladder-fmt-slice28b.log`, `FMT-CLEAN`) |
| clippy | forwarded `check` | 0 warnings (`ladder-clippy-slice28.log`) |
| package build ×2 | forwarded `build` | `BUILD2-CMP-IDENTICAL`, 604,297 B (`ladder-build-slice28.log`) |
| check | forwarded `check` | `industrialforegoing 0.2.27 (native-mod, format native-1/11cd4438/…/e59da90…, for 26.3)` (`ladder-check-slice28.log`) |
| fits | forwarded `check` | `11cd443  made for` by full hash (`ladder-fits-slice28.log`; no short/nightly spelling was needed) |
| verify-sdk-package | local python | **1/1** (`ladder-verify-slice28.log`) |
| verify_content (package) | local python | 591 content files OK |
| launcher build | `launcher-game.sh build` | exit 0 (`ladder-launcher-slice28.log`) |
| e2e (first attempt) | forwarded `e2e` | failed at the e2e step itself — `CTL is unset` on the far box (logged, `e2e-slice28-default-forwarded.log`); the game legs below ran scoped-local under local slot leases via the launcher routes, as in slices 26/27 |

No other forwarded step failed, so no other scoped-local retry was needed. Scoped steps,
exactly: **fmt apply** and the **e2e game legs**.

### In game — phase DZ (same default run as DW, DX, DY and every earlier leg)

Default (`evidence/industrialforegoing/repin-11cd443/e2e-slice28-default.log`), `PASS` + `EXIT:0`:

```
  Ender Generator at [452, 101, 0]: 40/100000 FE, progress 1599/1600, rate 40 FE/t, facing west, input minecraft:ender_pearl, t=13136
  items: 452, 101, 0 has the following block data: [{count: 1, Slot: 0b, id: "minecraft:ender_pearl"}]
  one operation: ender pearl 2 -> 1, buffer 0 -> 40 FE, progress 1599/1600
  Ender Generator at [456, 101, 0]: 5000/100000 FE, progress 0/0, rate 80 FE/t, facing west, input minecraft:stone, t=13166
  items: 456, 101, 0 has the following block data: [{count: 3, Slot: 0b, id: "minecraft:stone"}]
  non-fuel slot: buffer and slot untouched, fallback rate 80 FE/t
  Ender Generator at [460, 101, 0]: 5000/100000 FE, progress 0/0, rate 80 FE/t, facing west, input empty, t=13199
  empty slot: buffer and slot untouched, fallback rate 80 FE/t
```

DW stayed green in the same run (`raw_ore_meat 4000 -> 0 mB, fermented_ore_meat 0 -> 8000 mB,
buffer 40 -> 0 FE`), as did DX (`lava 1000 -> 750 mB, buffer 0 -> 50 FE, progress 499/500`),
DY (coal 2 -> 1, buffer 0 -> 80 FE, progress 1599/1600) and the ender recipe's craft case in
phase K (`mycelial_ender x1` from five ender pearls, an ender eye, the advanced frame and
two redstone, every ingredient consumed).

Counterfactual: `SELFTEST=ender` inverts DZ's expected buffer rise to 41 FE —
`FAIL: the buffer one generating tick raises (the artefacts 40 FE/t pearl rate) is 40, expected 41`
(`e2e-slice28-selftest-ender.log`), the FAIL verdict directly above `EXIT:1` (the audit
slice's `fail()` ordering preserved untouched).

Two harness flakes, kept and re-run unchanged: a plant-fertilizer crop grew naturally on the
first default attempt (`the no-fertilizer crop's age is 1, expected 0`,
`e2e-slice28-default-flake-dn.log`; the second attempt is the green default above), and the
pre-existing phase-C condensation race (`the sources is 2, expected 1`, recorded since
slice 16) on the first selftest attempt (`e2e-slice28-selftest-ender-flake-c.log`). No
assertion was weakened anywhere.

### Coverage added by this slice

| family | state |
|---|---|
| `mycelial_ender` (block + item) | `tested` — DZ places it from its item facing its placer and reads it back; phase K crafts it |
| `subfacing` four-way placement Part | `tested` — DZ: `facing west` |
| 100,000 FE extract-only buffer (receive 0) | `tested` — DZ reads 0 → 40 FE; the declaration is unit-tested (`the_buffer_only_extracts`) |
| one-slot fuel container, predicate exact pearl/eye identity | `tested` — DZ pearl leg consumes one of two; the stone leg leaves stone ×3 and the buffer untouched (saved `Items` read back both times) |
| burn start: one item for its table ticks at its table rate | `tested` — DZ primed tick reads progress 1599/1600 at rate 40 for a pearl (1,600 ticks); the eye row (3,200 ticks at 80 FE/t) is `unit-tested` (`a_primed_full_bar_consumes_one_eye_and_generates_at_eighty`) |
| shrink-only consumption (no crafting remainder) | `tested` by construction — upstream `EnderGeneratorType` shrinks by one with no remainder branch, and neither fuel item has one; the glue's `stack.shrink(1)` is the whole rule |
| smart gate (full buffer pauses, no fuel taken) | `unit-tested` (`a_full_buffer_pauses_mid_burn_without_generating`, `a_full_buffer_at_burn_start_consumes_no_fuel`) |
| idle-bar reset and failed-start fallback rate 80 | `tested` — DZ non-fuel and empty boxes: buffer and slot untouched, rate 80, progress 0/0 |
| the shaped recipe `BBB/BCB/RMR` | `tested` — phase K crafts `mycelial_ender x1` from five ender pearls, an ender eye, `#industrialforegoing:machine_frame/advanced` and redstone, consuming every ingredient |
| neighbour FE push (`GeneratorTile.serverTick`) | `not ported` — deviation 112 (as 105/110) |
| augments on the generator | `not ported` — deviation 106 (none upstream) |
| the other thirteen mycelial tiers | `not ported` — gap 9 narrowed to them; the slice-26 gate log lists each tier's fuel and rate |
| GUI screen, JEI/EMI listing, `MycelialDataManager` bookkeeping | `not ported` — gap 1 / deviation 107; the readout is the harness command |

### Deviations and gaps this slice adds

111. **The slot predicate is enforced at burn start.** Upstream's literal `canStart` counts any
    stacked item (`count > 0`) and its slot filter is what keeps a non-fuel out; a stone that
    reached the slot by another path would be shrunk for a zero-tick burn. This port instead
    requires a fuel row (pearl or eye) to start (`Machine::can_start`), so a bypassed non-fuel
    is left in the slot untouched — the behaviour the brief's counterfactual asserts, and the
    one the upstream filter exists to guarantee. A user notices nothing in normal play.
112. **No neighbour FE push.** As deviations 105/110: the buffer is declared extract-only on
    every face but the tick does not push into neighbouring storages.

### The package

| | |
|---|---|
| version | `0.2.27` |
| pin | `native-mod`, format `native-1/11cd4438f756aa5ed1fb90802dfde0cf7a9e38be/e59da9094f0c2fdda6c627fe9eff22dec6a906f0`, for 26.3 |
| size | **604,297 B**, 643 entries, no packed `Cargo.lock` |
| SHA-256 | `a66a8688a75e2224d7fc41ba95533b3e3bcffcc94eab652aa1bd922a02a41633` (two clean-lock builds `cmp`-identical) |

### The changelog for the 0.2.27 update

> Adds the **Ender Mycelial Generator** (`industrialforegoing:mycelial_ender`), the sixth tier
> of the sixteen mycelial generators and a SLOT-only sibling of slice 27's furnace tier: a
> four-way generator with a 100,000 FE buffer it fills (nothing may be pushed into it) and one
> fuel slot whose predicate is exact item identity. Its two-row table burns an ender pearl for
> 1,600 ticks at 40 FE a tick and an ender eye for 3,200 ticks at 80 FE a tick, shrinking one
> fuel item at burn start. Proven in game: seeded with two ender pearls and a primed full bar,
> one tick shows the saved slot at one pearl, the buffer at exactly 40 FE and the bar at 1599
> of 1600; a stone in the slot or an empty slot leaves buffer and slot untouched; and its
> shaped recipe (ender pearls, an ender eye, the advanced frame, redstone) crafts in the
> table. The other thirteen tiers are not ported. `src/runtime.rs` is unchanged, byte for
> byte; the new pure rules live in `src/ender.rs` and the glue in `src/endernet.rs`.
> Publishable: yes — but nothing was published here; appending 0.2.27 to the retained MR
> (#2049) is the orchestrator's step.

Skills: superpowers/using-superpowers,writing-plans,test-driven-development,systematic-debugging,verification-before-completion; BeautifulRust/rust-best-practices,rust-review,rust-port (slice 28 — the ender mycelial generator: `writing-plans` for SLICE-28-PLAN.md; `test-driven-development` for the 13 red pure rules, 4 red glue tests, the census and carried-content reds before any implementation; `systematic-debugging` for the hidden `KeysBackend::item_key_id` compile refusal (corrected to the port's `Host::item_key` precedent), the forwarded `fmt --check` and forwarded e2e failures (each logged, each the only scoped-local retry for its exact step), and the two pre-existing harness flakes kept as named logs with no assertion weakened; `verification-before-completion` for every claim — fresh forwarded ladder steps, `cmp`-identical rebuilds, both `EXIT:` lines quoted from today's logs; `rust-best-practices` for the twenty-second pure module and its glue; `rust-review` for the gate audit (per-part pin surfaces, fields-not-comments, the SLOT-only no-tank check); `rust-port` for reading the Java behaviour into a pure Rust model without translating it — clean-room, so `rust-best-practices` governed the code)

## Next slice

**The Explosive mycelial tier** (`industrialforegoing:mycelial_explosive`) — gap 9 narrowed by
slice 28 to the other thirteen tiers. It fits **machines** reusing the SLOT-only generator
surfaces (block entity type, extract-only buffer, one-slot container, four-way Part, tick)
with the same two-row shape as ender but one rate: TNT burns 3,200 ticks at 160 FE/t and
gunpowder 400 ticks at 160 FE/t (fields to re-gate at `ce2852db` in `ExplosiveGeneratorType`,
including its slot predicate, recipe ingredients and fallback pair). Gate first per part at
`11cd443` (SLOT-only — no fuel-fluid declared-keys check), then TDD red. The in-game assertion
would seed two gunpowder, prime the bar full under tick freeze, step one tick, and assert from
the parsed `info` line plus `data get block` that the slot fell by one (2 -> 1), the buffer
rose by exactly 160 FE and the bar reads 399/400; a non-fuel or empty slot leaves buffer, slot
and bar untouched; `SELFTEST=explosive` inverts the expected buffer delta. (Slimey, the second
tier in `TYPES`, still waits on deviation 108's undeclared milk fluid key.)



## Slice 29 — the Explosive Mycelial Generator (0.2.28, 2026-12-13, SDK 11cd443)

**The slice: gap 9's explosive tier** — the seventh of the sixteen mycelial tiers in
`IMycelialGeneratorType.TYPES`, landing after ender (slice 28). Tier **machines**: one block
entity, an extract-only FE buffer it fills, a one-slot fuel container, a server tick and a
four-way placement Part — no tank (SLOT-only), no renderer, menu or new hook.

### Gate first (fields, not comments) — `evidence/industrialforegoing/gate-explosive-slice29.log`

Upstream at `ce2852db` (scratch clone read; no Java copied); the two-row table was
re-gated from the fields, not inherited from slice 28's Next-slice prose:

- `ExplosiveGeneratorType`: inputs `[SLOT]` only; slot predicate exact item identity,
  `stack.getItem() == Items.GUNPOWDER || stack.getItem() == Items.TNT`; `calculate` returns
  `Pair.of(20 * 20, 160)` for gunpowder (400 ticks at 160 FE/t) and `Pair.of(160 * 20, 160)`
  for TNT (3,200 ticks at 160 FE/t) — one rate, two durations; `getTimeAndPowerGeneration`
  copies the stack and `shrink(1)`s — no crafting-remainder branch; empty slot
  `Pair.of(0, 80)` (fallback rate exactly 80 FE/t); slot size 64.
- `MycelialGeneratorTile` (shared): `powerGeneration` starts at 10, capacity and extracting
  both 100000, bar `ProgressBarComponent(30, 20, 0, 100)`.
- `MycelialGeneratorBlock`: `ofFullCopy(IRON_BLOCK)`, `RotationType.FOUR_WAY`, recipe
  `BBB/BCB/RMR` with `B` TNT blocks, `C` a redstone torch, `M` machine frame advanced.
- SLOT-only tier, so **no fuel-fluid declared-keys check applies** and no tank is declared.
- Pin surfaces per part at `11cd443` — item identity via `Host::item_key` + `ItemKey`
  equality (slice 28 precedent), `ItemStack::shrink`, BE type, `block_energy`,
  `block_container`, four-way Part, tick Part, item carry, harness commands — all present;
  `item_crafting_remainder` is present but unused by this tier (upstream shrinks plainly).
  The tier's `onTick` explosion surface (`LevelRef::explode`) is also present at the pin
  but is out of this slice's minimal scope — deviation 115. No `blocked(<symbol>)`.

### TDD, in order (all red logs kept in `evidence/industrialforegoing/`)

- Pure rules (`src/explosive.rs`, bodies `todo!()`): `sdk-test-red-slice29.log` — **499 passed,
  14 failed**, each `not yet implemented`.
- Glue (`src/explosivenet.rs`), census and carried-content tests:
  `sdk-test-red-slice29-glue.log` — **512 passed, 6 failed** (4 glue `todo!()`, the
  declared-id census naming `mycelial_explosive` only on the right side, and the carried
  test reading a missing declaration).

Green: **518 passed, 0 failed** (498 before + 15 pure + 4 glue + 1 carried-content test);
clippy 0 warnings; fmt clean (one scoped-local apply, below); `tools/verify_content.py`
**601 content files OK** on tree and package, plus selftests catching a dropped declaration
and a wrong recipe pattern. `src/runtime.rs` is byte-identical.

### Ladder (forwarded first per step, BUILD_LOCAL unset — slice-28 bar kept)

| step | route | result |
|---|---|---|
| unit | forwarded `test` | 518 passed, 0 failed (`ladder-test-slice29.log`) |
| fmt | forwarded `fmt --check` failed on the new code (logged); applied scoped-local for the **fmt step only** (`BUILD_LOCAL=1`, `ladder-fmt-apply-slice29.log`), then forwarded `--check` clean (`ladder-fmt-slice29b.log`, `FMT-CLEAN`) |
| clippy | forwarded `check` | 0 warnings (`ladder-clippy-slice29.log`) |
| package build ×2 | forwarded `build` | `BUILD2-CMP-IDENTICAL`, 617,368 B (`ladder-build-slice29.log`) |
| check | forwarded `check` | `industrialforegoing 0.2.28 (native-mod, format native-1/11cd4438/…/e59da90…, for 26.3)` (`ladder-check-slice29.log`) |
| fits | forwarded `check` | `11cd443  made for` by full hash (`ladder-fits-slice29.log`) |
| verify-sdk-package | local python | **1/1** (`ladder-verify-slice29.log`) |
| verify_content (package) | local python | 601 content files OK |
| launcher build | `launcher-game.sh build` | exit 0 (`ladder-launcher-slice29.log`) |
| e2e (first attempt) | forwarded `e2e` | failed at the e2e step itself — `CTL is unset` on the far box (logged, `e2e-slice29-default-forwarded.log`); the game legs below ran scoped-local under local slot leases via the launcher routes, as in slices 26/27/28 |

No other forwarded step failed, so no other scoped-local retry was needed. Scoped steps,
exactly: **fmt apply** and the **e2e game legs**.

### In game — phase EA (same default run as DZ, DY, DX, DW and every earlier leg)

Default (`evidence/industrialforegoing/repin-11cd443/e2e-slice29-default.log`), `PASS` + `EXIT:0`:

```
  Explosive Generator at [464, 101, 0]: 160/100000 FE, progress 399/400, rate 160 FE/t, facing west, input minecraft:gunpowder, t=13854
  items: 464, 101, 0 has the following block data: [{count: 1, Slot: 0b, id: "minecraft:gunpowder"}]
  one operation: gunpowder 2 -> 1, buffer 0 -> 160 FE, progress 399/400
  Explosive Generator at [468, 101, 0]: 5000/100000 FE, progress 0/0, rate 80 FE/t, facing west, input minecraft:stone, t=13884
  non-fuel slot: buffer and slot untouched, fallback rate 80 FE/t
  Explosive Generator at [472, 101, 0]: 5000/100000 FE, progress 0/0, rate 80 FE/t, facing west, input empty, t=13917
  empty slot: buffer and slot untouched, fallback rate 80 FE/t
```

The saved slot is read back with `data get block … Items` in the leg (2 -> 1 gunpowder).
DZ stayed green in the same run (`ender pearl 2 -> 1, buffer 0 -> 40 FE, progress 1599/1600`),
as did DY (coal 2 -> 1, buffer 0 -> 80 FE, progress 1599/1600), DX (`lava 1000 -> 750 mB,
buffer 0 -> 50 FE, progress 499/500`) and DW (`raw_ore_meat 4000 -> 0 mB, fermented_ore_meat
0 -> 8000 mB, buffer 40 -> 0 FE`), and the explosive recipe's craft case in phase K
(`mycelial_explosive x1` from five TNT blocks, a redstone torch, the advanced frame and
two redstone, every ingredient consumed).

Counterfactual: `SELFTEST=explosive` inverts EA's expected buffer rise to 161 FE —
`FAIL: the buffer one generating tick raises (the artefacts 160 FE/t gunpowder rate) is 160, expected 161`
(`e2e-slice29-selftest-explosive.log`), the FAIL verdict directly above `EXIT:1` (the audit
slice's `fail()` ordering preserved untouched).

Harness flakes, kept as named logs with no assertion weakened: the pre-existing phase-C
condensation race (`the sources is 2, expected 1`, recorded since slice 16) and phase-O
info-freshness timeouts (`no fresh /industrialforegoing info reply`) under parallel load
(`e2e-slice29-default-flake-c*.log`, `…-flake-mq*.log`, `…-flake-l.log`, `…-flake-bar*.log`).
Root cause of the phase-O repeats was in the harness, not the port: `bar()` judged
freshness by counting matches in the last 400 log lines, which never increases once log
churn pushes the reply out of the window; `bar()` now delegates to `info()`, whose
freshness is the readout's own game time. Same parsed progress/time, same assertions;
info-reply attempt counts were also raised (harness only — `tools/` is not packed, so the
package sha is unaffected). The green default above is the run after that fix.

### Coverage added by this slice

| family | state |
|---|---|
| `mycelial_explosive` (block + item) | `tested` — EA places it from its item facing its placer and reads it back; phase K crafts it |
| `subfacing` four-way placement Part | `tested` — EA: `facing west` |
| 100,000 FE extract-only buffer (receive 0) | `tested` — EA reads 0 → 160 FE; the declaration is unit-tested (`the_buffer_only_extracts`) |
| one-slot fuel container, predicate exact gunpowder/TNT identity | `tested` — EA gunpowder leg consumes one of two; the stone leg leaves stone ×3 and the buffer untouched (saved `Items` read back both times) |
| burn start: one item for its table ticks at its table rate | `tested` — EA primed tick reads progress 399/400 at rate 160 for gunpowder (400 ticks); the TNT row (3,200 ticks at 160 FE/t) is `unit-tested` (`a_primed_full_bar_consumes_one_tnt_and_generates_at_one_sixty`) |
| shrink-only consumption (no crafting remainder) | `tested` by construction — upstream `ExplosiveGeneratorType` shrinks by one with no remainder branch, and neither fuel item has one; the glue's `stack.shrink(1)` is the whole rule |
| smart gate (full buffer pauses, no fuel taken) | `unit-tested` (`a_full_buffer_pauses_mid_burn_without_generating`, `a_full_buffer_at_burn_start_consumes_no_fuel`) |
| idle-bar reset and failed-start fallback rate 80 | `tested` — EA non-fuel and empty boxes: buffer and slot untouched, rate 80, progress 0/0 |
| the shaped recipe `BBB/BCB/RMR` | `tested` — phase K crafts `mycelial_explosive x1` from five TNT blocks, a redstone torch, `#industrialforegoing:machine_frame/advanced` and redstone, consuming every ingredient |
| `onTick` random explosion (`ExplosiveGeneratorType.onTick`) | `not ported` — deviation 115 (the pin's `LevelRef::explode` surface is present; out of this minimal slice) |
| neighbour FE push (`GeneratorTile.serverTick`) | `not ported` — deviation 114 (as 105/110/112) |
| augments on the generator | `not ported` — deviation 106 (none upstream) |
| the other twelve mycelial tiers | `not ported` — gap 9 narrowed to them; the slice-26 gate log lists each tier's fuel and rate |
| GUI screen, JEI/EMI listing, `MycelialDataManager` bookkeeping | `not ported` — gap 1 / deviation 107; the readout is the harness command |

### Deviations and gaps this slice adds

113. **The slot predicate is enforced at burn start.** As deviations 109/111: upstream's
    literal `canStart` counts any stacked item (`count > 0`) and its slot filter is what
    keeps a non-fuel out; a stone that reached the slot by another path would be shrunk
    for a zero-tick burn. This port instead requires a fuel row (gunpowder or TNT) to
    start (`Machine::can_start`), so a bypassed non-fuel is left in the slot untouched —
    the behaviour the brief's counterfactual asserts. A user notices nothing in normal play.
114. **No neighbour FE push.** As deviations 105/110/112: the buffer is declared
    extract-only on every face but the tick does not push into neighbouring storages.
115. **No `onTick` explosion.** Upstream's `ExplosiveGeneratorType.onTick` rolls a 50%
    chance every fifth game tick while burning and explodes at the block (power 3,
    no fire, `ExplosionInteraction.NONE`, blocks spared). The pin surface exists
    (`LevelRef::explode`, `generated/mod_api_generated_host.rs:2611`), but this slice is
    the brief's gunpowder minimum over the SLOT-only generator surfaces shared with
    furnace/ender, so the blast is not ported. A user notices: the generator burns
    quietly instead of periodically going off.

### The package

| | |
|---|---|
| version | `0.2.28` |
| pin | `native-mod`, format `native-1/11cd4438f756aa5ed1fb90802dfde0cf7a9e38be/e59da9094f0c2fdda6c627fe9eff22dec6a906f0`, for 26.3 |
| size | **617,368 B**, 655 entries, no packed `Cargo.lock` |
| SHA-256 | `1b29c4450d13eca73d3bd4da76063b477c1c1667ec9ddba072dce6fe62488696` (two clean-lock builds `cmp`-identical) |

### The changelog for the 0.2.28 update

> Adds the **Explosive Mycelial Generator** (`industrialforegoing:mycelial_explosive`), the
> seventh tier of the sixteen mycelial generators and a SLOT-only sibling of slice 28's
> ender tier: a four-way generator with a 100,000 FE buffer it fills (nothing may be
> pushed into it) and one fuel slot whose predicate is exact item identity. Its two-row
> table burns gunpowder for 400 ticks and TNT for 3,200 ticks, both at 160 FE a tick,
> shrinking one fuel item at burn start. Proven in game: seeded with two gunpowder and a
> primed full bar, one tick shows the saved slot at one gunpowder, the buffer at exactly
> 160 FE and the bar at 399 of 400; a stone in the slot or an empty slot leaves buffer and
> slot untouched at the 80 FE/t fallback rate; and its shaped recipe (TNT blocks, a
> redstone torch, the advanced frame, redstone) crafts in the table. The random onTick
> explosion is not ported (deviation 115). The other twelve tiers are not ported.
> `src/runtime.rs` is unchanged, byte for byte; the new pure rules live in
> `src/explosive.rs` and the glue in `src/explosivenet.rs`.
> Publishable: yes — but nothing was published here; appending 0.2.28 to the retained MR
> is the orchestrator's step.

Skills: superpowers/using-superpowers,writing-plans,test-driven-development,systematic-debugging,verification-before-completion; BeautifulRust/rust-best-practices,rust-review,rust-port (slice 29 — the explosive mycelial generator: `writing-plans` for SLICE-29-PLAN.md; `test-driven-development` for the 14 red pure rules, 4 red glue tests, the census and carried-content reds before any implementation; `systematic-debugging` for the phase-O harness flakes (root-caused to `bar()`'s 400-line-window freshness count and fixed by delegating to `info()`'s game-time freshness — harness only, no assertion weakened, package bytes unaffected), the forwarded `fmt --check` and forwarded e2e failures (each logged, each the only scoped-local retry for its exact step), and the pre-existing phase-C/L flakes kept as named logs; `verification-before-completion` for every claim — fresh forwarded ladder steps, `cmp`-identical rebuilds, both `EXIT:` lines quoted from today's logs; `rust-best-practices` for the twenty-third pure module and its glue; `rust-review` for the gate audit (per-part pin surfaces, fields-not-comments, the SLOT-only no-tank check, the present-but-unused explode surface recorded as deviation 115); `rust-port` for reading the Java behaviour into a pure Rust model without translating it — clean-room, so `rust-best-practices` governed the code)

## Slice 30 — the Frosty Mycelial Generator (0.2.29, 2026-12-13, SDK 11cd443)

**The slice: gap 9's frosty tier** — the eighth of the sixteen mycelial tiers in
`IMycelialGeneratorType.TYPES`, landing after explosive (slice 29). Tier **machines**: one block
entity, an extract-only FE buffer it fills, a one-slot fuel container, a server tick and a
four-way placement Part — no tank (SLOT-only), no renderer, menu or new hook.

### Gate first (fields, not comments) — `evidence/industrialforegoing/gate-frosty-slice30.log`

Upstream at `ce2852db` (scratch clone read, then deleted; no Java copied); the six-row table was
re-gated from the fields, not inherited from slice 29's Next-slice prose or the slice-26 skim
(which says blue ice 7200t and a fallback at 160 — both wrong against the fields; the brief's
expected snowball 400t@5 is **verified** from `calculate`, not assumed):

- `FrostyGeneratorType`: inputs `[SLOT]` only; slot predicate `calculate(stack).getLeft() > 0`;
  `calculate` returns ice `Pair.of(20 * 20, 40)`, packed ice `Pair.of(20 * 20, 40)`, blue ice
  `Pair.of(20 * 20 * 9, 40)` (3,600 ticks — not the slice-26 skim's 7,200), a snowball
  `Pair.of(20 * 20, 5)`, a snow block `Pair.of(20 * 20, 20)`, snow `Pair.of(25 * 20, 2)`, and
  `Pair.of(0, 160)` for anything else — a dead row, since the predicate rejects zero-duration
  rows. `getTimeAndPowerGeneration` copies the stack and `shrink(1)`s — no crafting-remainder
  branch; an empty slot is `Pair.of(0, 80)`, so the failed-start fallback rate is exactly
  **80 FE/t** (not `calculate`'s unreachable 160); slot size 64.
- `MycelialGeneratorTile` (shared): `powerGeneration` starts at 10, capacity and extracting
  both 100000, bar `ProgressBarComponent(30, 20, 0, 100)`.
- `MycelialGeneratorBlock`: `ofFullCopy(IRON_BLOCK)`, `RotationType.FOUR_WAY`, recipe
  `BBB/BCB/RMR` with `B` snowballs, `C` ice, `M` machine frame simple.
- SLOT-only tier, so **no fuel-fluid declared-keys check applies** and no tank is declared.
- Pin surfaces per part at `11cd443` — item identity via `Host::item_key` + `ItemKey`
  equality (slices 28/29 precedent), `ItemStack::shrink`, BE type, `block_energy`,
  `block_container`, four-way Part, tick Part, item carry, harness commands — all present;
  `item_crafting_remainder` is present but unused by this tier (upstream shrinks plainly).
  The tier's `onTick` slowness aura (`level_entities_in`, `effect_key`, `ActiveEffect`,
  `living_add_effect`) is also present at the pin but out of this minimal slice — deviation
  118. No `blocked(<symbol>)`.

### TDD, in order (all red logs kept in `evidence/industrialforegoing/`)

- Pure rules (`src/frosty.rs`, bodies `todo!()`): `sdk-test-red-slice30.log` — **520 passed,
  15 failed**, every failure `not yet implemented`.
- Glue (`src/frostynet.rs`), census and carried-content tests:
  `sdk-test-red-slice30-glue.log` — **529 passed, 11 failed** (4 glue `todo!()`, the
  declared-id census naming `mycelial_frosty` only on the right side, the carried test
  reading a missing declaration, and 5 collateral `todo!()` panics through the shared
  part-install test).

Green: **540 passed, 0 failed** (518 before + 17 pure + 4 glue + 1 carried-content test);
clippy 0 warnings; fmt clean (one scoped-local apply, below); `tools/verify_content.py`
**611 content files OK** on tree and package, plus selftests catching a dropped declaration
and a wrong recipe pattern. `src/runtime.rs` is byte-identical.

### Ladder (forwarded first per step, BUILD_LOCAL unset — slice-29 bar kept)

| step | route | result |
|---|---|---|
| unit | forwarded `test` | 540 passed, 0 failed (`ladder-test-slice30.log`) |
| fmt | forwarded `fmt --check` failed on the new code (logged); applied scoped-local for the **fmt step only** (`BUILD_LOCAL=1`, `ladder-fmt-apply-slice30.log`), then forwarded `--check` clean (`ladder-fmt-slice30b.log`, `FMT-CLEAN`) |
| clippy | forwarded `check` | 0 warnings (`ladder-clippy-slice30.log`) |
| package build ×2 | forwarded `build` | `BUILD2-CMP-IDENTICAL`, 630,932 B (`ladder-build-slice30.log`) |
| check | forwarded `check` | `industrialforegoing 0.2.29 (native-mod, format native-1/11cd4438/…/e59da90…, for 26.3)` (`ladder-check-slice30.log`) |
| fits | forwarded `check` | `11cd443  made for` by full hash (`ladder-fits-slice30.log`) |
| verify-sdk-package | local python | **1/1** (`ladder-verify-slice30.log`) |
| verify_content (package) | local python | 611 content files OK, tree + package + selftest |
| launcher build | `launcher-game.sh build` | exit 0 (`ladder-launcher-slice30.log`) |
| e2e (first attempt) | forwarded `e2e` | failed at the e2e step itself — `CTL is unset` on the far box (logged, `e2e-slice30-default-forwarded.log`); the game legs below ran scoped-local under local slot leases via the launcher routes, as in slices 26/27/28/29 |

No other forwarded step failed, so no other scoped-local retry was needed. Scoped steps,
exactly: **fmt apply** and the **e2e game legs**.

### In game — phase EB (same default run as EA, DZ, DY, DX, DW and every earlier leg)

Default (`evidence/industrialforegoing/repin-11cd443/e2e-slice30-default.log`), `PASS` + `EXIT:0`:

```
  Frosty Generator at [476, 101, 0]: 5/100000 FE, progress 399/400, rate 5 FE/t, facing west, input minecraft:snowball, t=14155
  items: 476, 101, 0 has the following block data: [{count: 1, Slot: 0b, id: "minecraft:snowball"}]
  one operation: snowball 2 -> 1, buffer 0 -> 5 FE, progress 399/400
  Frosty Generator at [480, 101, 0]: 5000/100000 FE, progress 0/0, rate 80 FE/t, facing west, input minecraft:stone, t=14187
  items: 480, 101, 0 has the following block data: [{count: 3, Slot: 0b, id: "minecraft:stone"}]
  non-fuel slot: buffer and slot untouched, fallback rate 80 FE/t
  Frosty Generator at [484, 101, 0]: 5000/100000 FE, progress 0/0, rate 80 FE/t, facing west, input empty, t=14220
  empty slot: buffer and slot untouched, fallback rate 80 FE/t
```

The saved slot is read back with `data get block … Items` in the leg (2 -> 1 snowballs).
EA stayed green in the same run (`gunpowder 2 -> 1, buffer 0 -> 160 FE, progress 399/400`), as
did DZ (`ender pearl 2 -> 1, buffer 0 -> 40 FE, progress 1599/1600`), DY (coal 2 -> 1,
buffer 0 -> 80 FE, progress 1599/1600), DX (`lava 1000 -> 750 mB, buffer 0 -> 50 FE,
progress 499/500`) and DW (`raw_ore_meat 4000 -> 0 mB, fermented_ore_meat 0 -> 8000 mB,
buffer 40 -> 0 FE`), and the frosty recipe's craft case in phase K
(`mycelial_frosty x1` from five snowballs, ice, the simple frame and two redstone, every
ingredient consumed).

Counterfactual: `SELFTEST=frosty` inverts EB's expected buffer rise to 6 FE —
`FAIL: the buffer one generating tick raises (the artefacts 5 FE/t snowball rate) is 5, expected 6`
(`e2e-slice30-selftest-frosty.log`), the FAIL verdict directly above `EXIT:1` (the audit
slice's `fail()` ordering preserved untouched; phase-O's `info()` delegation in `bar()` kept).

### Coverage added by this slice

| family | state |
|---|---|
| `mycelial_frosty` (block + item) | `tested` — EB places it from its item facing its placer and reads it back; phase K crafts it |
| `subfacing` four-way placement Part | `tested` — EB: `facing west` |
| 100,000 FE extract-only buffer (receive 0) | `tested` — EB reads 0 → 5 FE; the declaration is unit-tested (`the_buffer_only_extracts`) |
| one-slot fuel container, predicate `calculate > 0` over six exact items | `tested` — EB snowball leg consumes one of two; the stone leg leaves stone ×3 and the buffer untouched (saved `Items` read back both times) |
| burn start: one item for its table ticks at its table rate | `tested` — EB primed tick reads progress 399/400 at rate 5 for a snowball (400 ticks); the ice/packed (400t@40), blue ice (3600t@40), snow block (400t@20) and snow (500t@2) rows are `unit-tested` (`a_primed_full_bar_consumes_one_ice…`, `…_blue_ice…`, `…_snow…`) |
| shrink-only consumption (no crafting remainder) | `tested` by construction — upstream `FrostyGeneratorType` shrinks by one with no remainder branch, and none of its six fuel items has one; the glue's `stack.shrink(1)` is the whole rule |
| smart gate (full buffer pauses, no fuel taken) | `unit-tested` (`a_full_buffer_pauses_mid_burn_without_generating`, `a_full_buffer_at_burn_start_consumes_no_fuel`) |
| idle-bar reset and failed-start fallback rate 80 (not `calculate`'s unreachable 160) | `tested` — EB non-fuel and empty boxes: buffer and slot untouched, rate 80, progress 0/0 |
| the shaped recipe `BBB/BCB/RMR` | `tested` — phase K crafts `mycelial_frosty x1` from five snowballs, ice, `#industrialforegoing:machine_frame/simple` and redstone, consuming every ingredient |
| `onTick` slowness aura (`FrostyGeneratorType.onTick`) | `not ported` — deviation 118 (the pin's `level_entities_in`/`living_add_effect` surfaces are present; out of this minimal slice) |
| neighbour FE push (`GeneratorTile.serverTick`) | `not ported` — deviation 117 (as 105/110/112/114) |
| augments on the generator | `not ported` — deviation 106 (none upstream) |
| the other eleven mycelial tiers | `not ported` — gap 9 narrowed to them; the slice-26 gate log lists each tier's fuel and rate (its frosty row is superseded by slice 30's gate) |
| GUI screen, JEI/EMI listing, `MycelialDataManager` bookkeeping | `not ported` — gap 1 / deviation 107; the readout is the harness command |

### Deviations and gaps this slice adds

116. **The slot predicate is enforced at burn start.** As deviations 109/111/113: upstream's
    literal `canStart` counts any stacked item (`count > 0`) and its slot filter
    (`calculate > 0`) is what keeps a non-fuel out; a stone that reached the slot by another
    path would be shrunk for a zero-tick burn at `calculate`'s dead `Pair.of(0, 160)` row.
    This port instead requires a fuel row (one of the six) to start (`Machine::can_start`),
    so a bypassed non-fuel is left in the slot untouched and the failed start takes the
    empty-slot fallback `Pair.of(0, 80)` — the behaviour the brief's counterfactual asserts.
    A user notices nothing in normal play.
117. **No neighbour FE push.** As deviations 105/110/112/114: the buffer is declared
    extract-only on every face but the tick does not push into neighbouring storages.
118. **No `onTick` slowness aura.** Upstream's `FrostyGeneratorType.onTick` applies Slowness
    (10 ticks, amplifier 4) to every living entity in the ±3 box, every fifth game tick while
    burning. The pin surfaces exist (`level_entities_in` host/levels.rs:348, `effect_key`
    host/keys.rs:28, `ActiveEffect` entity/types.rs:277, `living_add_effect`
    host/living.rs:357), but this slice is the brief's snowball minimum over the SLOT-only
    generator surfaces shared with furnace/ender/explosive, so the aura is not ported. A user
    notices: entities near a burning frosty generator are not slowed.

### The package

| | |
|---|---|
| version | `0.2.29` |
| pin | `native-mod`, format `native-1/11cd4438f756aa5ed1fb90802dfde0cf7a9e38be/e59da9094f0c2fdda6c627fe9eff22dec6a906f0`, for 26.3 |
| size | **630,932 B**, 667 entries, no packed `Cargo.lock` |
| SHA-256 | `8372eea08f8045cf20320cfca5d6e0e460a9d99ab475a1106f810c19467d093b` (two clean-lock builds `cmp`-identical) |

### The changelog for the 0.2.29 update

> Adds the **Frosty Mycelial Generator** (`industrialforegoing:mycelial_frosty`), the eighth
> tier of the sixteen mycelial generators and a SLOT-only sibling of slice 29's explosive
> tier: a four-way generator with a 100,000 FE buffer it fills (nothing may be pushed into
> it) and one fuel slot whose predicate is its six-row calculate table. Its rows burn ice
> and packed ice for 400 ticks and blue ice for 3,600 ticks at 40 FE a tick, a snowball for
> 400 ticks at 5 FE a tick, a snow block for 400 ticks at 20 FE a tick and snow for 500
> ticks at 2 FE a tick, shrinking one fuel item at burn start. Proven in game: seeded with
> two snowballs and a primed full bar, one tick shows the saved slot at one snowball, the
> buffer at exactly 5 FE and the bar at 399 of 400; a stone in the slot or an empty slot
> leaves buffer and slot untouched at the 80 FE/t fallback rate; and its shaped recipe
> (snowballs, ice, the simple frame, redstone) crafts in the table. The slowness aura is
> not ported (deviation 118). The other eleven tiers are not ported. `src/runtime.rs` is
> unchanged, byte for byte; the new pure rules live in `src/frosty.rs` and the glue in
> `src/frostynet.rs`.
> Publishable: yes — but nothing was published here; appending 0.2.29 to the retained MR
> is the orchestrator's step.

Skills: superpowers/using-superpowers,writing-plans,test-driven-development,systematic-debugging,verification-before-completion; BeautifulRust/rust-best-practices,rust-review,rust-port (slice 30 — the frosty mycelial generator: `writing-plans` for SLICE-30-PLAN.md; `test-driven-development` for the 15 red pure rules, 4 red glue tests, the census and carried-content reds before any implementation; `systematic-debugging` for the forwarded `fmt --check` and forwarded e2e failures (each logged, each the only scoped-local retry for its exact step), and for re-gating the slice-26 skim's frosty row against the fields at `ce2852db` (blue ice 3,600t not 7,200t; empty-slot fallback 80 not `calculate`'s unreachable 160); `verification-before-completion` for every claim — fresh forwarded ladder steps, `cmp`-identical rebuilds, both `EXIT:` lines quoted from today's logs; `rust-best-practices` for the twenty-fourth pure module and its glue; `rust-review` for the gate audit (per-part pin surfaces, fields-not-comments, the SLOT-only no-tank check, the present-but-unused slowness surfaces recorded as deviation 118); `rust-port` for reading the Java behaviour into a pure Rust model without translating it — clean-room, so `rust-best-practices` governed the code)

## Slice 31 — the Halitosis Mycelial Generator (0.2.30, 2026-12-13, SDK 11cd443)

**The slice: gap 9's halitosis tier** — the ninth of the sixteen mycelial tiers in
`IMycelialGeneratorType.TYPES`, landing after frosty (slice 30). Tier **machines**: one block
entity, an extract-only FE buffer it fills, a one-slot fuel container, a server tick and a
four-way placement Part — no tank (SLOT-only), no renderer, menu or new hook.

### Gate first (fields, not comments) — `evidence/industrialforegoing/gate-halitosis-slice31.log`

Upstream at `ce2852db` (scratch clone read, then deleted; no Java copied); the table was
re-gated from the fields, not inherited from slice 30's Next-slice prose — and the brief's
expected dragon_breath row is **verified** from `calculate`, not assumed (the slice-26 skim's
12000t@40 is correct here):

- `HalitosisGeneratorType`: inputs `[SLOT]` only; slot predicate `(stack, slot) ->
  stack.getItem() == Items.DRAGON_BREATH` (a single exact item — unlike frosty's
  `calculate > 0`); `calculate` is unconditional `Pair.of(10 * 60 * 20, 40)` = 12,000 ticks
  at 40 FE/t, so the predicate is what restricts the slot; `getTimeAndPowerGeneration`
  copies the stack and `shrink(1)`s — no crafting-remainder branch; an empty slot is
  `Pair.of(0, 80)`, so the failed-start fallback rate is exactly **80 FE/t**; slot size 64.
- `MycelialGeneratorTile` (shared): `powerGeneration` starts at 10, capacity and extracting
  both 100000, bar `ProgressBarComponent(30, 20, 0, 100)`.
- `MycelialGeneratorBlock`: `ofFullCopy(IRON_BLOCK)`, `RotationType.FOUR_WAY`, recipe
  `BBB/BCB/RMR` with `B` purpur blocks, `C` end rods, `M` machine frame supreme.
- SLOT-only tier, so **no fuel-fluid declared-keys check applies** and no tank is declared.
- Pin surfaces per part at `11cd443` — item identity via `Host::item_key` + `ItemKey`
  equality (slices 28/29/30 precedent), `ItemStack::shrink`, BE type, `block_energy`,
  `block_container`, four-way Part, tick Part, item carry, harness commands — all present;
  `item_crafting_remainder` is present but unused by this tier (upstream shrinks plainly).
  The tier has **no `onTick` override** (the interface default is empty), so there is no
  aura deviation for this tier — stated in the gate log, not dropped. No `blocked(<symbol>)`.

### TDD, in order (all red logs kept in `evidence/industrialforegoing/`)

- Pure rules (`src/halitosis.rs`, bodies `todo!()`): `sdk-test-red-slice31.log` — **542 passed,
  12 failed**, every failure `not yet implemented`.
- Glue (`src/halitosisnet.rs`), census and carried-content tests:
  `sdk-test-red-slice31-glue.log` — **553 passed, 6 failed** (3 glue `todo!()`, the
  declared-id census naming `mycelial_halitosis` only on the right side, the carried test
  reading a missing declaration, and one pure test whose drain-less 480,000 FE burn hit the
  smart gate at capacity — corrected to drain as neighbours would; see below).

Green: **559 passed, 0 failed** (540 before + 14 pure + 4 glue + 1 carried-content test);
clippy 0 warnings; fmt clean (one scoped-local apply, below); `tools/verify_content.py`
**621 content files OK** on tree and package, plus selftests catching a dropped declaration
and a wrong recipe pattern. `src/runtime.rs` is byte-identical.

### Ladder (forwarded first per step, BUILD_LOCAL unset — slice-30 bar kept)

| step | route | result |
|---|---|---|
| unit | forwarded `test` | 559 passed, 0 failed (`ladder-test-slice31.log`) |
| fmt | forwarded `fmt --check` failed on the new code (logged); applied scoped-local for the **fmt step only** (`BUILD_LOCAL=1`, `ladder-fmt-apply-slice31.log`), then forwarded `--check` clean (`ladder-fmt-slice31b.log`) |
| clippy | forwarded `check` | first run failed on clippy's `single_element_loop` over the one-item fuel list (logged, `ladder-clippy-slice31.log` overwritten by the clean rerun); the glue's single fuel lookup is unrolled, then 0 warnings |
| package build ×2 | forwarded `build` | `BUILD2-CMP-IDENTICAL`, 643,928 B (`ladder-build-slice31.log`) |
| check | forwarded `check` | `industrialforegoing 0.2.30 (native-mod, format native-1/11cd4438/…/e59da90…, for 26.3)` (`ladder-check-slice31.log`) |
| fits | forwarded `check` | `11cd443  made for` by full hash (`ladder-fits-slice31.log`) |
| verify-sdk-package | local python | **1/1** (`ladder-verify-slice31.log`) |
| verify_content (package) | local python | 621 content files OK, tree + package + selftest |
| launcher build | `launcher-game.sh build` | exit 0 (`ladder-launcher-slice31.log`); `libindustrialforegoing.so` carries the halitosis tier |
| e2e (first attempt) | forwarded `e2e` | failed at the e2e step itself — `CTL is unset` on the far box (logged, `e2e-slice31-default-forwarded.log`); the game legs below ran scoped-local under local slot leases via the launcher routes, as in slices 26/27/28/29/30. One scoped-local attempt with a wrong script path (`tools/e2e.sh` from the campaign root, `EXIT:127`) is kept as `e2e-slice31-default-pathflake.log`; the rerun with the port path is the default leg |

No other forwarded step failed, so no other scoped-local retry was needed. Scoped steps,
exactly: **fmt apply** and the **e2e game legs**.

### In game — phase EC (same default run as EB, EA, DZ, DY, DX, DW and every earlier leg)

Default (`evidence/industrialforegoing/repin-11cd443/e2e-slice31-default.log`), `PASS` + `EXIT:0`:

```
  Halitosis Generator at [492, 101, 0]: 40/100000 FE, progress 11999/12000, rate 40 FE/t, facing west, input minecraft:dragon_breath, t=15606
  items: 492, 101, 0 has the following block data: [{count: 1, Slot: 0b, id: "minecraft:dragon_breath"}]
  one operation: dragon_breath 2 -> 1, buffer 0 -> 40 FE, progress 11999/12000
  Halitosis Generator at [496, 101, 0]: 5000/100000 FE, progress 0/0, rate 80 FE/t, facing west, input minecraft:stone, t=15634
  items: 496, 101, 0 has the following block data: [{count: 3, Slot: 0b, id: "minecraft:stone"}]
  non-fuel slot: buffer and slot untouched, fallback rate 80 FE/t
  Halitosis Generator at [500, 101, 0]: 5000/100000 FE, progress 0/0, rate 80 FE/t, facing west, input empty, t=15667
  empty slot: buffer and slot untouched, fallback rate 80 FE/t
```

The saved slot is read back with `data get block … Items` in the leg (2 -> 1 dragon's breath).
EB stayed green in the same run, as did EA (`gunpowder 2 -> 1, buffer 0 -> 160 FE, progress 399/400`), DZ
(`ender pearl 2 -> 1, buffer 0 -> 40 FE, progress 1599/1600`), DY (coal 2 -> 1,
buffer 0 -> 80 FE, progress 1599/1600), DX (`lava 1000 -> 750 mB, buffer 0 -> 50 FE,
progress 499/500`) and DW (`raw_ore_meat 4000 -> 0 mB, fermented_ore_meat 0 -> 8000 mB,
buffer 40 -> 0 FE`), and the halitosis recipe's craft case in phase K
(`mycelial_halitosis x1` from five purpur blocks, an end rod, the supreme frame and two redstone, every
ingredient consumed; 27 shaped recipes crafted in that run).

Counterfactual: `SELFTEST=halitosis` inverts EC's expected buffer rise to 41 FE —

```
FAIL: the buffer one generating tick raises (the artefacts 40 FE/t dragon_breath rate) is 40, expected 41
EXIT:1
```

(`e2e-slice31-selftest-halitosis.log`), the FAIL verdict directly above `EXIT:1` (the audit
slice's `fail()` ordering preserved untouched; phase-O's `info()` delegation in `bar()` kept).

### Coverage added by this slice

| family | state |
|---|---|
| `mycelial_halitosis` (block + item) | `tested` — EC places it from its item facing its placer and reads it back; phase K crafts it |
| `subfacing` four-way placement Part | `tested` — EC: `facing west` |
| 100,000 FE extract-only buffer (receive 0) | `tested` — EC reads 0 → 40 FE; the declaration is unit-tested (`the_buffer_only_extracts`) |
| one-slot fuel container, predicate exact dragon's breath | `tested` — EC dragon_breath leg consumes one of two; the stone leg leaves stone ×3 and the buffer untouched (saved `Items` read back both times) |
| burn start: one item for 12,000 ticks at 40 FE/t | `tested` — EC primed tick reads progress 11999/12000 at rate 40; a full burn runs 12,000 generating ticks `unit-tested` with the buffer drained as neighbours would (the burn's 480,000 FE exceeds one bufferful) |
| shrink-only consumption (no crafting remainder) | `tested` by construction — upstream `HalitosisGeneratorType` shrinks by one with no remainder branch; the glue's `stack.shrink(1)` is the whole rule |
| smart gate (full buffer pauses, no fuel taken) | `unit-tested` (`a_full_buffer_pauses_mid_burn_without_generating`, `a_full_buffer_at_burn_start_consumes_no_fuel`) |
| idle-bar reset and failed-start fallback rate 80 | `tested` — EC non-fuel and empty boxes: buffer and slot untouched, rate 80, progress 0/0 |
| the shaped recipe `BBB/BCB/RMR` | `tested` — phase K crafts `mycelial_halitosis x1` from five purpur blocks, an end rod, `#industrialforegoing:machine_frame/supreme` and redstone, consuming every ingredient |
| `onTick` | `not applicable` — `HalitosisGeneratorType` does not override the interface's empty default (gate log); nothing to port |
| neighbour FE push (`GeneratorTile.serverTick`) | `not ported` — deviation 120 (as 105/110/112/114/117) |
| augments on the generator | `not ported` — deviation 106 (none upstream) |
| the other ten mycelial tiers | `not ported` — gap 9 narrowed to them; the slice-26 gate log lists each tier's fuel and rate |
| GUI screen, JEI/EMI listing, `MycelialDataManager` bookkeeping | `not ported` — gap 1 / deviation 107; the readout is the harness command |

### Deviations and gaps this slice adds

119. **The slot predicate is enforced at burn start.** As deviations 109/111/113/116: upstream's
    literal `canStart` counts any stacked item (`count > 0`) and its slot filter
    (exact dragon's breath) is what keeps a non-fuel out; a stone that reached the slot by another
    path would be shrunk for a 12,000-tick burn at 40 FE/t, since `calculate` never looks at the
    item. This port instead requires the fuel row to start (`Machine::can_start`), so a bypassed
    non-fuel is left in the slot untouched and the failed start takes the empty-slot fallback
    `Pair.of(0, 80)` — the behaviour the brief's counterfactual asserts. A user notices nothing
    in normal play.
120. **No neighbour FE push.** As deviations 105/110/112/114/117: the buffer is declared
    extract-only on every face but the tick does not push into neighbouring storages.

### The package

| | |
|---|---|
| version | `0.2.30` |
| pin | `native-mod`, format `native-1/11cd4438f756aa5ed1fb90802dfde0cf7a9e38be/e59da9094f0c2fdda6c627fe9eff22dec6a906f0`, for 26.3 |
| size | **643,928 B**, 679 entries, no packed `Cargo.lock` |
| SHA-256 | `1424625baa1ca0873cd3c112503e61238a5d61d40799988877965fb5edc6582d` (two clean-lock builds `cmp`-identical) |

### The changelog for the 0.2.30 update

> Adds the **Halitosis Mycelial Generator** (`industrialforegoing:mycelial_halitosis`), the ninth
> tier of the sixteen mycelial generators and a SLOT-only sibling of slice 30's frosty tier: a
> four-way generator with a 100,000 FE buffer it fills (nothing may be pushed into it) and one
> fuel slot whose predicate is the single exact item dragon's breath. That item burns for
> 12,000 ticks at 40 FE a tick, shrinking one fuel item at burn start. Proven in game: seeded
> with two dragon breath and a primed full bar, one tick shows the saved slot at one dragon's
> breath, the buffer at exactly 40 FE and the bar at 11999 of 12000; a stone in the slot or an
> empty slot leaves buffer and slot untouched at the 80 FE/t fallback rate; and its shaped
> recipe (purpur blocks, an end rod, the supreme frame, redstone) crafts in the table. The
> other ten tiers are not ported. `src/runtime.rs` is unchanged, byte for byte; the new pure
> rules live in `src/halitosis.rs` and the glue in `src/halitosisnet.rs`.
> Publishable: yes — but nothing was published here; appending 0.2.30 to the retained MR
> is the orchestrator's step.

Skills: superpowers/using-superpowers,writing-plans,test-driven-development,systematic-debugging,verification-before-completion; BeautifulRust/rust-best-practices,rust-review,rust-port (slice 31 — the halitosis mycelial generator: `writing-plans` for SLICE-31-PLAN.md; `test-driven-development` for the 12 red pure rules, 3 red glue tests, the census and carried-content reds before any implementation; `systematic-debugging` for the forwarded `fmt --check`, clippy `single_element_loop` and forwarded e2e failures (each logged, each the only scoped-local retry for its exact step), for re-gating the slice-26 skim's halitosis row against the fields at `ce2852db` (12000t@40 verified; predicate is the exact dragon_breath item, not `calculate > 0`; no `onTick` override), and for the drain-less full-burn test that hit the smart gate at capacity (480,000 FE of burn against a 100,000 FE buffer — neighbours drain it in play, the test now drains per tick); `verification-before-completion` for every claim — fresh forwarded ladder steps, `cmp`-identical rebuilds, both `EXIT:` lines quoted from today's logs; `rust-best-practices` for the twenty-fifth pure module and its glue; `rust-review` for the gate audit (per-part pin surfaces, fields-not-comments, the SLOT-only no-tank check, the absent `onTick` stated rather than carried as a deviation); `rust-port` for reading the Java behaviour into a pure Rust model without translating it — clean-room, so `rust-best-practices` governed the code)



## Slice 32 — the Pink Mycelial Generator (0.2.31, 2026-12-13, SDK 11cd443)

**The slice: gap 9's pink tier** — the eleventh of the sixteen mycelial tiers in
`IMycelialGeneratorType.TYPES`, landing after halitosis (slice 31). Tier **machines**: one block
entity, an extract-only FE buffer it fills, a one-slot fuel container, a server tick and a
four-way placement Part — no tank (SLOT-only), no renderer, menu or new hook.

### Gate first (fields, not comments) — `evidence/industrialforegoing/gate-pink-slice32.log`

Upstream at `ce2852db` (scratch clone read, then deleted; no Java copied); the table was
re-gated from the fields, not inherited from slice 31's Next-slice prose — and the brief's
expected skim is **verified** from the fields (the slice-26 skim's 69t@135 is correct here):

- `PinkGeneratorType`: inputs `[SLOT]` only; slot predicate `(stack, integer) ->
  BuiltInRegistries.ITEM.getKey(stack.getItem()).getPath().contains("pink")` — a registry-path
  **substring**, neither halitosis's single exact item nor frosty's `calculate > 0`;
  `calculate` is unconditional `Pair.of(69, 135)` = 69 ticks at 135 FE/t, so the predicate is
  what restricts the slot; `getTimeAndPowerGeneration` copies the stack and `shrink(1)`s — no
  crafting-remainder branch; an empty slot is `Pair.of(0, 80)`, so the failed-start fallback
  rate is exactly **80 FE/t**; slot size 64. Dead-row check (the frosty lesson): `calculate`
  never returns a zero duration, so there is no unreachable row — every pink-path item burns
  the same non-zero pair.
- `MycelialGeneratorTile` (shared): `powerGeneration` starts at 10, capacity and extracting
  both 100000, bar `ProgressBarComponent(30, 20, 0, 100)`.
- `MycelialGeneratorBlock`: `ofFullCopy(IRON_BLOCK)`, `RotationType.FOUR_WAY`, recipe
  `BBB/BCB/RMR` with `B` `#c:dyes/pink`, `C` pink wool, `M` machine frame simple (jar recipe
  agrees; the port carries the tag's vanilla fallback `minecraft:pink_dye`, as slice 2's
  recipe repair established).
- SLOT-only tier, so **no fuel-fluid declared-keys check applies** and no tank is declared.
  Slimey untouched (deviation 108).
- Pin surfaces per part at `11cd443` — item identity via `Host::item_key` + `ItemKey`
  equality over the known pink-path candidates (the pin has no reverse key->id read; see
  deviation 122), `ItemStack::shrink`, BE type, `block_energy`, `block_container`, four-way
  Part, tick Part, item carry, harness commands — all present; `item_crafting_remainder` is
  present but unused by this tier (upstream shrinks plainly). The tier has **no `onTick`
  override** (the interface default is empty), so there is no aura deviation for this tier —
  stated in the gate log, not dropped. No `blocked(<symbol>)`;

### TDD, in order (red logs kept in `evidence/industrialforegoing/`)

- Pure rules (`src/pink.rs`, bodies `todo!()`): `sdk-test-red-slice32.log` — **4 passed,
  12 failed** (pink-filtered run), every failure `not yet implemented`.

Green: **580 passed, 0 failed** (559 before + 16 pure + 4 glue + 1 carried-content test);
clippy 0 warnings; fmt clean (one scoped-local apply, below); `tools/verify_content.py`
**631 content files OK** on tree and package, plus selftests. `src/runtime.rs` is
byte-identical.

### Ladder (forwarded first per step, BUILD_LOCAL unset — slice-31 bar kept)

| step | route | result |
|---|---|---|
| unit | forwarded `test` | 580 passed, 0 failed (`ladder-test-slice32.log`) |
| fmt | forwarded `fmt --check` failed on the new code (logged); applied scoped-local for the **fmt step only** (`BUILD_LOCAL=1`, `ladder-fmt-apply-slice32.log`), then forwarded `--check` clean (`ladder-fmt-slice32b.log`) |
| clippy | forwarded `check` | 0 warnings (`ladder-clippy-slice32.log`) |
| package build ×2 | forwarded `build` | `BUILD2-CMP-IDENTICAL`, 657,159 B (`ladder-build-slice32.log`) |
| check | forwarded `check` | `industrialforegoing 0.2.31 (native-mod, format native-1/11cd4438/…/e59da90…, for 26.3)` (`ladder-check-slice32.log`) |
| fits | forwarded `check` | `11cd443  made for` by full hash (`ladder-fits-slice32.log`) |
| verify-sdk-package | local python | **1/1** (`ladder-verify-slice32.log`) |
| verify_content (package) | local python | 631 content files OK, tree + package + selftest |
| launcher build | `launcher-game.sh build` | exit 0 (`ladder-launcher-slice32.log`); `libindustrialforegoing.so` carries `Pink Generator` / `mycelial_pink` |
| e2e (first attempt) | forwarded `e2e` | failed at the e2e step itself on the far box (logged, `e2e-slice32-default-forwarded.log`, `EXIT:127`); the game legs below ran scoped-local under local slot leases via the launcher routes, as in slices 26–31. One scoped-local attempt failed on the cloned parser's stale `HA_` variable prefix (`e2e-slice32-default-parserflake.log`, kept as a named flake; the parser's prefix is fixed to `PK_` and its output re-verified before the rerun — no assertion weakened) |

No other forwarded step failed, so no other scoped-local retry was needed. Scoped steps,
exactly: **fmt apply** and the **e2e game legs**.

### In game — phase ED (same default run as EC, EB, EA, DZ, DY, DX, DW and every earlier leg)

Default (`evidence/industrialforegoing/repin-11cd443/e2e-slice32-default.log`), `PASS` + `EXIT:0`:

```
  Pink Generator at [504, 101, 0]: 135/100000 FE, progress 68/69, rate 135 FE/t, facing west, input minecraft:pink_dye, t=14932
  items: 504, 101, 0 has the following block data: [{count: 1, Slot: 0b, id: "minecraft:pink_dye"}]
  one operation: pink_dye 2 -> 1, buffer 0 -> 135 FE, progress 68/69
  Pink Generator at [508, 101, 0]: 5000/100000 FE, progress 0/0, rate 80 FE/t, facing west, input minecraft:stone, t=14964
  items: 508, 101, 0 has the following block data: [{count: 3, Slot: 0b, id: "minecraft:stone"}]
  non-fuel slot: buffer and slot untouched, fallback rate 80 FE/t
  Pink Generator at [512, 101, 0]: 5000/100000 FE, progress 0/0, rate 80 FE/t, facing west, input empty, t=15005
  empty slot: buffer and slot untouched, fallback rate 80 FE/t
```

The saved slot is read back with `data get block … Items` in the leg (2 -> 1 pink dye).
EC stayed green in the same run, as did EB, EA (`gunpowder 2 -> 1, buffer 0 -> 160 FE,
progress 399/400`), DZ (`ender pearl 2 -> 1, buffer 0 -> 40 FE, progress 1599/1600`), DY
(coal 2 -> 1, buffer 0 -> 80 FE, progress 1599/1600), DX (`lava 1000 -> 750 mB, buffer
0 -> 50 FE, progress 499/500`) and DW (`raw_ore_meat 4000 -> 0 mB, fermented_ore_meat
0 -> 8000 mB, buffer 40 -> 0 FE`), and the pink recipe's craft case in phase K
(`mycelial_pink x1` from five pink dye, pink wool, the simple frame and two redstone, every
ingredient consumed; 28 shaped recipes crafted in that run).

Counterfactual: `SELFTEST=pink` inverts ED's expected buffer rise to 136 FE —

```
FAIL: the buffer one generating tick raises (the artefacts 135 FE/t pink_dye rate) is 135, expected 136
EXIT:1
```

(`e2e-slice32-selftest-pink.log`), the FAIL verdict directly above `EXIT:1` (the audit
slice's `fail()` ordering preserved untouched; phase-O's `info()` delegation in `bar()` kept).

### Coverage added by this slice

| family | state |
|---|---|
| `mycelial_pink` (block + item) | `tested` — ED places it from its item facing its placer and reads it back; phase K crafts it |
| `subfacing` four-way placement Part | `tested` — ED: `facing west` |
| 100,000 FE extract-only buffer (receive 0) | `tested` — ED reads 0 → 135 FE; the declaration is unit-tested (`the_buffer_only_extracts`) |
| one-slot fuel container, predicate path contains "pink" | `tested` — ED pink_dye leg consumes one of two; the stone leg leaves stone ×3 and the buffer untouched (saved `Items` read back both times) |
| burn start: one item for 69 ticks at 135 FE/t | `tested` — ED primed tick reads progress 68/69 at rate 135; a full burn runs 69 generating ticks `unit-tested` |
| shrink-only consumption (no crafting remainder) | `tested` by construction — upstream `PinkGeneratorType` shrinks by one with no remainder branch; the glue's `stack.shrink(1)` is the whole rule |
| smart gate (full buffer pauses, no fuel taken) | `unit-tested` (`a_full_buffer_pauses_mid_burn_without_generating`, `a_full_buffer_at_burn_start_consumes_no_fuel`) |
| idle-bar reset and failed-start fallback rate 80 | `tested` — ED non-fuel and empty boxes: buffer and slot untouched, rate 80, progress 0/0 |
| any pink-path item from another mod beyond the candidate list | `not ported` — deviation 122 (no reverse key->id read at the pin) |
| the shaped recipe `BBB/BCB/RMR` | `tested` — phase K crafts `mycelial_pink x1` from five pink dye, pink wool, `#industrialforegoing:machine_frame/simple` and redstone, consuming every ingredient |
| `onTick` | `not applicable` — `PinkGeneratorType` does not override the interface's empty default (gate log); nothing to port |
| neighbour FE push (`GeneratorTile.serverTick`) | `not ported` — deviation 123 (as 105/110/112/114/117/120) |
| augments on the generator | `not ported` — deviation 106 (none upstream) |
| the other nine mycelial tiers | `not ported` — gap 9 narrowed to them; the slice-26 gate log lists each tier's fuel and rate |
| GUI screen, JEI/EMI listing, `MycelialDataManager` bookkeeping | `not ported` — gap 1 / deviation 107; the readout is the harness command |

### Deviations and gaps this slice adds

121. **The slot predicate is enforced at burn start.** As deviations 109/111/113/116/119:
    upstream's literal `canStart` counts any stacked item (`count > 0`) and its slot filter
    (path contains "pink") is what keeps a non-fuel out; a stone that reached the slot by another
    path would be shrunk for a 69-tick burn at 135 FE/t, since `calculate` never looks at the
    item. This port instead requires the fuel row to start (`Machine::can_start`), so a bypassed
    non-fuel is left in the slot untouched and the failed start takes the empty-slot fallback
    `Pair.of(0, 80)` — the behaviour the brief's counterfactual asserts, stated exactly (the
    fallback rate is the artefact's 80, not `calculate`'s 135). A user notices nothing in
    normal play.
122. **The pink-path predicate is resolved over a candidate list.** Upstream admits *any*
    registered item whose path contains "pink"; the pin's `ItemKey` is opaque and offers no
    reverse key->id read, so the glue resolves the known vanilla and this package's pink-path
    ids (`pink::CANDIDATE_IDS`, every one admitted by the pure predicate) through
    `Host::item_key` and compares. A pink-path item added by another mod and not in that list
    is not reachable through the glue — a stated narrowing, not a silent one.
123. **No neighbour FE push.** As deviations 105/110/112/114/117/120: the buffer is declared
    extract-only on every face but the tick does not push into neighbouring storages.

### The package

| | |
|---|---|
| version | `0.2.31` |
| pin | `native-mod`, format `native-1/11cd4438f756aa5ed1fb90802dfde0cf7a9e38be/e59da9094f0c2fdda6c627fe9eff22dec6a906f0`, for 26.3 |
| size | **657,159 B**, 691 entries, no packed `Cargo.lock` |
| SHA-256 | `a213afe4c36cb5848564aba5c1c4507d0de48618a1177431125f313a170c6dd0` (two clean-lock builds `cmp`-identical) |

### The changelog for the 0.2.31 update

> Adds the **Pink Mycelial Generator** (`industrialforegoing:mycelial_pink`), the eleventh
> tier of the sixteen mycelial generators and a SLOT-only sibling of slice 31's halitosis
> tier: a four-way generator with a 100,000 FE buffer it fills (nothing may be pushed into
> it) and one fuel slot whose predicate is a registry-path substring — any item whose path
> contains "pink". Such an item burns for 69 ticks at 135 FE a tick, shrinking one fuel item
> at burn start. Proven in game: seeded with two pink dye and a primed full bar, one tick
> shows the saved slot at one pink dye, the buffer at exactly 135 FE and the bar at 68 of
> 69; a stone in the slot or an empty slot leaves buffer and slot untouched at the 80 FE/t
> fallback rate; and its shaped recipe (five pink dye, pink wool, the simple frame, redstone)
> crafts in the table. The other nine tiers are not ported. `src/runtime.rs` is unchanged,
> byte for byte; the new pure rules live in `src/pink.rs` and the glue in `src/pinknet.rs`.
> Publishable: yes — but nothing was published here; appending 0.2.31 to the retained MR
> is the orchestrator's step.

Skills: superpowers/using-superpowers,writing-plans,test-driven-development,systematic-debugging,verification-before-completion; BeautifulRust/rust-best-practices,rust-review,rust-port (slice 32 — the pink mycelial generator: `writing-plans` for the ED phase and the pure/glue split cloned from slice 31's halitosis surfaces with the numbers re-gated; `test-driven-development` for the 12 red pure rules (`4 passed, 12 failed`, every failure `not yet implemented`) before any implementation; `systematic-debugging` for the forwarded `fmt --check` and forwarded e2e failures (each logged, each the only scoped-local retry for its exact step), for re-gating the slice-26 skim's pink row against the fields at `ce2852db` (69t@135 verified; predicate is a registry-path substring containing "pink", not an exact item and not `calculate > 0`; `calculate` never returns zero so there is no dead row; no `onTick` override), for the pin's missing reverse key->id read (deviation 122's candidate enumeration, recorded rather than worked around silently), and for the cloned parser's stale `HA_` prefix that failed the first default run at `PK_FACING` (kept as the named flake log, fixed at the parser, output re-verified); `verification-before-completion` for every claim — fresh forwarded ladder steps, `cmp`-identical rebuilds, both `EXIT:` lines quoted from today's logs; `rust-best-practices` for the twenty-sixth pure module and its glue; `rust-review` for the gate audit (per-part pin surfaces, fields-not-comments, the SLOT-only no-tank check, the absent `onTick` stated rather than carried as a deviation); `rust-port` for reading the Java behaviour into a pure Rust model without translating it — clean-room, so `rust-best-practices` governed the code)

## Slice 33 — the Netherstar Mycelial Generator (0.2.32, 2026-12-13, SDK 11cd443)

**The slice: gap 9's netherstar tier** — the twelfth of the sixteen mycelial tiers in
`IMycelialGeneratorType.TYPES`, landing after pink (slice 32). Tier **machines**: one block
entity, an extract-only FE buffer it fills, a one-slot fuel container, a server tick and a
four-way placement Part — no tank (SLOT-only), no renderer, menu or new hook.

### Gate first (fields, not comments) — `evidence/industrialforegoing/gate-netherstar-slice33.log`

Upstream at `ce2852db` (scratch clone read, then deleted; no Java copied); the table was
re-gated from the fields, not inherited from slice 32's Next-slice prose. Two corrections to
the brief's expectations fall out of the fields and the artefact wins both: the block id is
`industrialforegoing:mycelial_netherstar` (`getName()` = `"netherstar"`, jar recipe, models and
lang all agree), not `mycelial_nether_star`; and the tier **does** override `onTick` (see
deviation 126).

- `NetherStarGeneratorType`: inputs `[SLOT]` only; slot predicate `(stack, integer) ->
  stack.getItem() == Items.NETHER_STAR` — a single **exact item**, like halitosis's dragon's
  breath, neither pink's registry-path substring nor frosty's `calculate > 0`;
  `calculate` is unconditional `Pair.of(2 * 60 * 20, 4000)` = 2400 ticks at 4000 FE/t, so the
  predicate is what restricts the slot; `getTimeAndPowerGeneration` copies the stack and
  `shrink(1)`s — no crafting-remainder branch; an empty slot is `Pair.of(0, 80)`, so the
  failed-start fallback rate is exactly **80 FE/t**; slot size 64. Dead-row check (the frosty
  lesson): `calculate` never returns a zero duration, so there is no unreachable row — the one
  predicate-passing item burns the same non-zero pair.
- `MycelialGeneratorTile` (shared): `powerGeneration` starts at 10, capacity and extracting
  both 100000, bar `ProgressBarComponent(30, 20, 0, 100)`; `onTick` is called from every fifth
  game tick while the smart gate passes and the bar is burning or can start.
- `NetherStarGeneratorType.onTick` **is overridden** (unlike pink/halitosis): Wither (10 ticks,
  amplifier 2) to every living entity in the ±3 box. This slice is the brief's gated-fuel
  minimum, so the aura is scoped out as deviation 126 (the pin surfaces exist, as frosty's
  gate recorded for deviation 118; this is a scope line, not a gap).
- `MycelialGeneratorBlock`: `ofFullCopy(IRON_BLOCK)`, `RotationType.FOUR_WAY`, recipe
  `BBB/BCB/RMR` with `B` wither skeleton skull, `C` nether star, `M` machine frame supreme
  (jar recipe agrees).
- SLOT-only tier, so **no fuel-fluid declared-keys check applies** and no tank is declared.
  Slimey untouched (deviation 108).
- Pin surfaces per part at `11cd443` — item identity via `Host::item_key` + `ItemKey`
  equality over the one exact item (the halitosis precedent), `ItemStack::shrink`, BE type,
  `block_energy`, `block_container`, four-way Part, tick Part, item carry, harness commands —
  all present; `item_crafting_remainder` is present but unused by this tier (upstream shrinks
  plainly). No `blocked(<symbol>)`.

### TDD, in order (red logs kept in `evidence/industrialforegoing/`)

- Pure rules (`src/netherstar.rs`, bodies `todo!()`): `sdk-test-red-slice33.log` — **2 passed,
  12 failed** (netherstar-filtered run), every failure `not yet implemented`. (The first
  forwarded attempt also logged the remote `--locked` lock-file refusal; rerun forwarded
  without `--locked` — same step, still forwarded.)

Green: **599 passed, 0 failed** (580 before + 14 pure + 4 glue + 1 carried-content test);
clippy 0 warnings; fmt clean on the forwarded check (no scoped-local needed this slice);
`tools/verify_content.py` **641 content files OK** on tree and package, plus selftests.
`src/runtime.rs` is byte-identical.

### Ladder (forwarded first per step, BUILD_LOCAL unset — slice-32 bar kept)

| step | route | result |
|---|---|---|
| unit | forwarded `test` | 599 passed, 0 failed (`ladder-test-slice33.log`) |
| fmt | forwarded `fmt --check` | clean (`ladder-fmt-slice33.log`) — no scoped-local apply needed |
| clippy | forwarded `check` | 0 warnings (`ladder-clippy-slice33.log`) |
| package build ×2 | forwarded `build` | `BUILD2-CMP-IDENTICAL`, 670,149 B (`ladder-build-slice33.log`) |
| check | forwarded `check` | `industrialforegoing 0.2.32 (native-mod, format native-1/11cd4438/…/e59da90…, for 26.3)` (`ladder-check-slice33.log`) |
| fits | forwarded `check` | `11cd443  made for` by full hash (`ladder-fits-slice33.log`) |
| verify-sdk-package | local python | **1/1** (`ladder-verify-slice33.log`) |
| verify_content (package) | local python | 641 content files OK, tree + package + selftest |
| launcher build | `launcher-game.sh build` | exit 0 (`ladder-launcher-slice33.log`); `libindustrialforegoing.so` carries `Netherstar Generator` / `mycelial_netherstar` |
| e2e (first attempt) | forwarded `e2e` | failed at the e2e step itself on the far box (logged, `e2e-slice33-default-forwarded.log`, `EXIT:127`, script path absent); the game legs below ran scoped-local under local slot leases via the launcher routes, as in slices 26–32 — the only scoped-local step this slice. One scoped-local selftest attempt failed early on the pre-existing DP powered-miss timing flake (40 FE spent over a slow readout window, kept in the overwritten first selftest log's stead by this note); the rerun reached EE and failed exactly there. No assertion weakened |

No other forwarded step failed, so the e2e game legs are the only scoped-local steps.

### In game — phase EE (same default run as ED, EC, EB, EA, DZ, DY, DX, DW and every earlier leg)

Default (`evidence/industrialforegoing/repin-11cd443/e2e-slice33-default.log`), `PASS` + `EXIT:0`:

```
  Netherstar Generator at [516, 101, 0]: 4000/100000 FE, progress 2399/2400, rate 4000 FE/t, facing west, input minecraft:nether_star, t=15388
  items: 516, 101, 0 has the following block data: [{count: 1, Slot: 0b, id: "minecraft:nether_star"}]
  one operation: nether_star 2 -> 1, buffer 0 -> 4000 FE, progress 2399/2400
  Netherstar Generator at [520, 101, 0]: 5000/100000 FE, progress 0/0, rate 80 FE/t, facing west, input minecraft:stone, t=15416
  items: 520, 101, 0 has the following block data: [{count: 3, Slot: 0b, id: "minecraft:stone"}]
  non-fuel slot: buffer and slot untouched, fallback rate 80 FE/t
  Netherstar Generator at [524, 101, 0]: 5000/100000 FE, progress 0/0, rate 80 FE/t, facing west, input empty, t=15449
  empty slot: buffer and slot untouched, fallback rate 80 FE/t
```

The saved slot is read back with `data get block … Items` in the leg (2 -> 1 nether star).
ED stayed green in the same run (`pink_dye 2 -> 1, buffer 0 -> 135 FE, progress 68/69`), as
did EC, EB, EA (`gunpowder 2 -> 1, buffer 0 -> 160 FE, progress 399/400`), DZ (`ender pearl
2 -> 1, buffer 0 -> 40 FE, progress 1599/1600`), DY (coal 2 -> 1, buffer 0 -> 80 FE, progress
1599/1600), DX (`lava 1000 -> 750 mB, buffer 0 -> 50 FE, progress 499/500`) and DW
(`raw_ore_meat 4000 -> 0 mB, fermented_ore_meat 0 -> 8000 mB, buffer 40 -> 0 FE`), and the
netherstar recipe's craft case in phase K (`mycelial_netherstar x1` from five wither skeleton
skulls, a nether star, the supreme frame and two redstone, every ingredient consumed; 29 shaped
recipes crafted in that run).

Counterfactual: `SELFTEST=netherstar` inverts EE's expected buffer rise to 4001 FE —

```
FAIL: the buffer one generating tick raises (the artefacts 4000 FE/t nether_star rate) is 4000, expected 4001
EXIT:1
```

(`e2e-slice33-selftest-netherstar.log`), the FAIL verdict directly above `EXIT:1` (the audit
slice's `fail()` ordering preserved untouched; phase-O's `info()` delegation in `bar()` kept).

### Coverage added by this slice

| family | state |
|---|---|
| `mycelial_netherstar` (block + item) | `tested` — EE places it from its item facing its placer and reads it back; phase K crafts it |
| `subfacing` four-way placement Part | `tested` — EE: `facing west` |
| 100,000 FE extract-only buffer (receive 0) | `tested` — EE reads 0 → 4000 FE; the declaration is unit-tested (`the_buffer_only_extracts`) |
| one-slot fuel container, predicate exact item `minecraft:nether_star` | `tested` — EE nether_star leg consumes one of two; the stone leg leaves stone ×3 and the buffer untouched (saved `Items` read back both times) |
| burn start: one item for 2400 ticks at 4000 FE/t | `tested` — EE primed tick reads progress 2399/2400 at rate 4000; a full burn runs 2400 generating ticks `unit-tested` |
| shrink-only consumption (no crafting remainder) | `tested` — upstream `NetherStarGeneratorType` shrinks by one with no remainder branch; the glue's `stack.shrink(1)` is the whole rule |
| smart gate (full buffer pauses, no fuel taken) | `unit-tested` (`a_full_buffer_pauses_mid_burn_without_generating`, `a_full_buffer_at_burn_start_consumes_no_fuel`) |
| idle-bar reset and failed-start fallback rate 80 | `tested` — EE non-fuel and empty boxes: buffer and slot untouched, rate 80, progress 0/0 |
| the shaped recipe `BBB/BCB/RMR` | `tested` — phase K crafts `mycelial_netherstar x1` from five wither skeleton skulls, a nether star, `#industrialforegoing:machine_frame/supreme` and redstone, consuming every ingredient |
| `onTick` wither aura (±3 box, Wither 10t amp 2, every fifth tick while burning) | `not ported` — deviation 126 (scoped out of the gated-fuel minimum; pin surfaces exist) |
| neighbour FE push (`GeneratorTile.serverTick`) | `not ported` — deviation 125 (as 105/110/112/114/117/120/123) |
| augments on the generator | `not ported` — deviation 106 (none upstream) |
| the other eight mycelial tiers | `not ported` — gap 9 narrowed to them; the slice-26 gate log lists each tier's fuel and rate |
| GUI screen, JEI/EMI listing, `MycelialDataManager` bookkeeping | `not ported` — gap 1 / deviation 107; the readout is the harness command |

### Deviations and gaps this slice adds

124. **The slot predicate is enforced at burn start.** As deviations 109/111/113/116/119/121:
    upstream's literal `canStart` counts any stacked item (`count > 0`) and its slot filter
    (exact `NETHER_STAR`) is what keeps a non-fuel out; a stone that reached the slot by another
    path would be shrunk for a 2400-tick burn at 4000 FE/t, since `calculate` never looks at the
    item. This port instead requires the fuel row to start (`Machine::can_start`), so a bypassed
    non-fuel is left in the slot untouched and the failed start takes the empty-slot fallback
    `Pair.of(0, 80)` — the behaviour the brief's counterfactual asserts, stated exactly (the
    fallback rate is the artefact's 80, not `calculate`'s 4000). A user notices nothing in
    normal play.
125. **No neighbour FE push.** As deviations 105/110/112/114/117/120/123: the buffer is declared
    extract-only on every face but the tick does not push into neighbouring storages.
126. **No `onTick` wither aura.** Upstream's `NetherStarGeneratorType.onTick` applies Wither
    (10 ticks, amplifier 2) to every living entity in the ±3 box, every fifth game tick while
    the smart gate passes and the generator can start or is burning. The pin surfaces exist
    (the frosty gate recorded them for deviation 118), but this slice is the brief's gated-fuel
    minimum over the SLOT-only generator surfaces shared with pink/halitosis, so the aura is
    not ported. A user notices: entities near a burning netherstar generator are not withered.

### The package

| | |
|---|---|
| version | `0.2.32` |
| pin | `native-mod`, format `native-1/11cd4438f756aa5ed1fb90802dfde0cf7a9e38be/e59da9094f0c2fdda6c627fe9eff22dec6a906f0`, for 26.3 |
| size | **670,149 B**, 703 entries, no packed `Cargo.lock` |
| SHA-256 | `4d2b4b9ddeb85cfe2afa08b446b7a7c2b179c265c3e7a79a77467a03b597f520` (two clean-lock builds `cmp`-identical) |

### The changelog for the 0.2.32 update

> Adds the **Netherstar Mycelial Generator** (`industrialforegoing:mycelial_netherstar`), the
> twelfth tier of the sixteen mycelial generators and a SLOT-only sibling of slice 31's
> halitosis tier: a four-way generator with a 100,000 FE buffer it fills (nothing may be pushed
> into it) and one fuel slot whose predicate is the single exact item `minecraft:nether_star`.
> Such an item burns for 2400 ticks at 4000 FE a tick, shrinking one fuel item at burn start.
> Proven in game: seeded with two nether stars and a primed full bar, one tick shows the saved
> slot at one nether star, the buffer at exactly 4000 FE and the bar at 2399 of 2400; a stone
> in the slot or an empty slot leaves buffer and slot untouched at the 80 FE/t fallback rate;
> and its shaped recipe (five wither skeleton skulls, a nether star, the supreme frame,
> redstone) crafts in the table. The wither aura around a burning generator is not ported.
> The other eight tiers are not ported. `src/runtime.rs` is unchanged, byte for byte; the new
> pure rules live in `src/netherstar.rs` and the glue in `src/netherstarnet.rs`.
> Publishable: yes — but nothing was published here; appending 0.2.32 to the retained MR
> is the orchestrator's step.

Skills: superpowers/using-superpowers,writing-plans,test-driven-development,systematic-debugging,verification-before-completion; BeautifulRust/rust-best-practices,rust-review,rust-port (slice 33 — the netherstar mycelial generator: `writing-plans` for the EE phase and the pure/glue split cloned from slice 31's halitosis surfaces (the same exact-item predicate form) with the numbers re-gated; `test-driven-development` for the 12 red pure rules (`2 passed, 12 failed`, every failure `not yet implemented`) before any implementation; `systematic-debugging` for the forwarded `--locked` lock-file refusal and the forwarded e2e failure (each logged, each the only scoped-local retry for its exact step), for re-gating the slice-32 skim's netherstar row against the fields at `ce2852db` (2400t@4000 verified; predicate is the exact `NETHER_STAR` item, not `calculate > 0` and not a path substring; `calculate` never returns zero so there is no dead row; the block id is `mycelial_netherstar`, not the brief's `mycelial_nether_star`; `onTick` IS overridden, scoped out as deviation 126), for the clone's stale `DRAGON_BREATH_ID` reference and stale 12,000 expectation caught by the first forwarded test run, and for the DP powered-miss timing flake in the first selftest attempt (kept recorded, rerun reached EE); `verification-before-completion` for every claim — fresh forwarded ladder steps, `cmp`-identical rebuilds, both `EXIT:` lines quoted from today's logs; `rust-best-practices` for the twenty-seventh pure module and its glue; `rust-review` for the gate audit (per-part pin surfaces, fields-not-comments, the SLOT-only no-tank check, the present `onTick` stated as a scoped deviation rather than dropped); `rust-port` for reading the Java behaviour into a pure Rust model without translating it — clean-room, so `rust-best-practices` governed the code)

## Slice 34 — the Death Mycelial Generator (0.2.33, 2026-12-13, SDK 11cd443)

**The slice: gap 9's death tier** — the thirteenth of the sixteen mycelial tiers in
`IMycelialGeneratorType.TYPES`, landing after netherstar (slice 33). Tier **machines**: one block
entity, an extract-only FE buffer it fills, a one-slot fuel container, a server tick and a
four-way placement Part — no tank (SLOT-only), no renderer, menu or new hook.

### Gate first (fields, not comments) — `evidence/industrialforegoing/gate-death-slice34.log`

Upstream at `ce2852db4b34af3ab1b9637cff0b327d4bb561d5` (scratch clone read, then deleted; no
Java copied); the table was re-gated from `DeathGeneratorType`'s fields, not inherited from
slice 32's Next-slice prose. The predicate FORM is the load-bearing fact and is neither of the
two previous slices' forms:

- `DeathGeneratorType`: inputs `[SLOT]` only; slot predicate `(stack, integer) ->
  calculate(stack).getLeft() > 0` — the **calculate>0 form** (frosty's form), not netherstar's
  single exact item and not pink's registry-path substring. `calculate` maps four exact items —
  rotten flesh, bone, bone block and wither skeleton skull — every one to
  `Pair.of(10 * 20, 20)` = 200 ticks at 20 FE/t, and any other item to `Pair.of(0, 80)`;
  `getTimeAndPowerGeneration` copies the stack and `shrink(1)`s — no crafting-remainder branch;
  an empty slot is `Pair.of(0, 80)`, so the failed-start fallback rate is exactly **80 FE/t**;
  slot size 64. Dead-row check (the frosty lesson): `calculate`'s unknown row `Pair.of(0, 80)`
  has left 0, so the `calculate > 0` predicate never admits it — unreachable through the
  predicate — and it coincides with the empty-slot fallback, so the fallback rate is 80 either
  way (see deviation 127 for the consumption difference this port makes).
- `MycelialGeneratorTile` (shared): `powerGeneration` starts at 10, capacity and extracting
  both 100000, bar `ProgressBarComponent(30, 20, 0, 100)`; `onTick` is called from every fifth
  game tick while the smart gate passes and the bar is burning or can start.
- `DeathGeneratorType.onTick` **is overridden** (unlike pink/halitosis): generic damage 0.5 to
  every living entity in the ±3 box. This slice is the brief's gated-fuel minimum, so the aura
  is scoped out as deviation 129 (the pin surfaces exist, as netherstar's 126 gate recorded).
- `MycelialGeneratorBlock`: `ofFullCopy(IRON_BLOCK)`, `RotationType.FOUR_WAY`, recipe
  `BBB/BCB/RMR` with `B` rotten flesh, `C` bone, `M` machine frame advanced (jar recipe agrees).
- SLOT-only tier, so **no fuel-fluid declared-keys check applies** and no tank is declared.
  Slimey untouched (deviation 108).
- Pin surfaces per part at `11cd443` — item identity via `Host::item_key` + `ItemKey`
  equality over the four fuels (the frosty precedent), `ItemStack::shrink`, BE type,
  `block_energy`, `block_container`, four-way Part, tick Part, item carry, harness commands —
  all present; `item_crafting_remainder` is present but unused by this tier (upstream shrinks
  plainly). No `blocked(<symbol>)`.

### TDD, in order (red logs kept in `evidence/industrialforegoing/`)

- Pure rules (`src/death.rs`, `fuel_for`/`tick`/`consume_fuel` bodies `todo!()`):
  `sdk-test-red-slice34.log` — **4 passed, 10 failed** (death-filtered forwarded run), every
  failure `not yet implemented`.

Green: **618 passed, 0 failed** (599 before + 14 pure + 4 glue + 1 carried-content test);
clippy 0 warnings; fmt clean on the scoped-local apply after the forwarded `fmt --check`
failure (the logged diffs are in `ladder-fmt-slice34.log`, the apply in
`ladder-fmt-apply-slice34.log`); `tools/verify_content.py` **651 content files OK**.
`src/runtime.rs` is byte-identical.

### Ladder (forwarded first per step, BUILD_LOCAL unset — slice-33 bar kept)

| step | route | result |
|---|---|---|
| unit | forwarded `test` | 618 passed, 0 failed (`ladder-test-slice34.log`) |
| fmt | forwarded `fmt --check` failed (diffs logged); scoped-local apply | clean (`ladder-fmt-slice34.log`, `ladder-fmt-apply-slice34.log`) — the only scoped-local ladder step besides the e2e game legs |
| clippy | forwarded `check` | 0 warnings (`ladder-clippy-slice34.log`) |
| package build ×2 | forwarded `build` | `BUILD2-CMP-IDENTICAL`, 683,238 B (`ladder-build-slice34.log`) |
| check | forwarded `check` | `industrialforegoing 0.2.33 (native-mod, format native-1/11cd4438/…/e59da90…, for 26.3)` (`ladder-check-slice34.log`) |
| fits | forwarded `check` | `11cd443  made for` by full hash (`ladder-fits-slice34.log`) |
| verify-sdk-package | local python | **1/1** (`ladder-verify-slice34.log`) |
| verify_content | local python | 651 content files OK (`ladder-verifycontent-slice34.log`) |
| launcher build | `launcher-game.sh build` | exit 0 (`ladder-launcher-slice34.log`); `libindustrialforegoing.so` carries `mycelial_death` |
| e2e (first attempt) | forwarded `e2e` | failed at the e2e step itself on the far box (logged, `e2e-slice34-default-forwarded.log`, `CTL is unset`, `EXIT:1`); the game legs below ran scoped-local under local slot leases via the launcher routes, as in slices 26–33 — the scoped-local e2e step this slice |

No other forwarded step failed.

### In game — phase FF (same default run as EE, ED, EC, EB, EA, DZ, DY, DX, DW and every earlier leg)

Default (`evidence/industrialforegoing/repin-11cd443/e2e-slice34-default.log`), `PASS` + `EXIT:0`:

```
  Death Generator at [528, 101, 0]: 20/100000 FE, progress 199/200, rate 20 FE/t, facing west, input minecraft:rotten_flesh, t=15065
  items: 528, 101, 0 has the following block data: [{count: 1, Slot: 0b, id: "minecraft:rotten_flesh"}]
  one operation: rotten_flesh 2 -> 1, buffer 0 -> 20 FE, progress 199/200
  Death Generator at [532, 101, 0]: 5000/100000 FE, progress 0/0, rate 80 FE/t, facing west, input minecraft:stone, t=15097
  items: 532, 101, 0 has the following block data: [{count: 3, Slot: 0b, id: "minecraft:stone"}]
  non-fuel slot: buffer and slot untouched, fallback rate 80 FE/t
  Death Generator at [536, 101, 0]: 5000/100000 FE, progress 0/0, rate 80 FE/t, facing west, input empty, t=15132
  empty slot: buffer and slot untouched, fallback rate 80 FE/t
```

The saved slot is read back with `data get block … Items` in the leg (2 -> 1 rotten flesh).
EE stayed green in the same run (`nether_star 2 -> 1, buffer 0 -> 4000 FE, progress 2399/2400`),
as did ED (`pink_dye 2 -> 1, buffer 0 -> 135 FE, progress 68/69`), EC, EB, EA (`gunpowder
2 -> 1, buffer 0 -> 160 FE, progress 399/400`), DZ (`ender pearl 2 -> 1, buffer 0 -> 40 FE,
progress 1599/1600`), DY (`coal 2 -> 1, buffer 0 -> 80 FE, progress 1599/1600`), DX (`lava
1000 -> 750 mB, buffer 0 -> 50 FE, progress 499/500`) and DW (`raw_ore_meat 4000 -> 0 mB,
fermented_ore_meat 0 -> 8000 mB, buffer 40 -> 0 FE`), and the death recipe's craft case in
phase K (`mycelial_death x1` from five rotten flesh, a bone, the advanced frame and two
redstone, every ingredient consumed; 30 shaped recipes crafted in that run).

Counterfactual: `SELFTEST=death` inverts FF's expected buffer rise to 21 FE —

```
FAIL: the buffer one generating tick raises (the artefacts 20 FE/t rotten_flesh rate) is 20, expected 21
EXIT:1
```

(`e2e-slice34-selftest-death.log`), the FAIL verdict directly above `EXIT:1` (the audit
slice's `fail()` ordering preserved untouched; phase-O's `info()` delegation in `bar()` kept).

### Coverage added by this slice

| family | state |
|---|---|
| `mycelial_death` (block + item) | `tested` — FF places it from its item facing its placer and reads it back; phase K crafts it |
| `subfacing` four-way placement Part | `tested` — FF: `facing west` |
| 100,000 FE extract-only buffer (receive 0) | `tested` — FF reads 0 → 20 FE; the declaration is unit-tested (`the_buffer_only_extracts`) |
| one-slot fuel container, predicate `calculate > 0` over rotten_flesh/bone/bone_block/wither_skeleton_skull | `tested` — FF rotten_flesh leg consumes one of two; the stone leg leaves stone ×3 and the buffer untouched (saved `Items` read back both times) |
| burn start: one item for 200 ticks at 20 FE/t (every fuel row identical) | `tested` — FF primed tick reads progress 199/200 at rate 20; a full burn runs 200 generating ticks `unit-tested`, the four-row table `unit-tested` |
| shrink-only consumption (no crafting remainder) | `tested` — upstream `DeathGeneratorType` shrinks by one with no remainder branch; the glue's `stack.shrink(1)` is the whole rule |
| smart gate (full buffer pauses, no fuel taken) | `unit-tested` (`a_full_buffer_pauses_mid_burn_without_generating`, `a_full_buffer_at_burn_start_consumes_no_fuel`) |
| idle-bar reset and failed-start fallback rate 80 | `tested` — FF non-fuel and empty boxes: buffer and slot untouched, rate 80, progress 0/0 |
| the shaped recipe `BBB/BCB/RMR` | `tested` — phase K crafts `mycelial_death x1` from five rotten flesh, a bone, `#industrialforegoing:machine_frame/advanced` and redstone, consuming every ingredient |
| `onTick` generic-damage aura (±3 box, 0.5 hurt, every fifth tick while burning) | `not ported` — deviation 129 (scoped out of the gated-fuel minimum; pin surfaces exist) |
| neighbour FE push (`GeneratorTile.serverTick`) | `not ported` — deviation 128 (as 105/110/112/114/117/120/123/125) |
| augments on the generator | `not ported` — deviation 106 (none upstream) |
| the other seven mycelial tiers | `not ported` — gap 9 narrowed to them; the slice-26 gate log lists each tier's fuel and rate |
| GUI screen, JEI/EMI listing, `MycelialDataManager` bookkeeping | `not ported` — gap 1 / deviation 107; the readout is the harness command |

### Deviations and gaps this slice adds

127. **The slot predicate is enforced at burn start.** As deviations 109/111/113/116/119/121/124:
    upstream's literal `canStart` counts any stacked item (`count > 0`) and its
    `getTimeAndPowerGeneration` shrinks one before calling `calculate`; its slot filter
    (`calculate > 0` over the four fuels) is what keeps a non-fuel out in normal play. A stone
    that reached the slot by another path would be shrunk for a zero-length `Pair.of(0, 80)`
    burn upstream. This port instead requires the fuel row to start (`Machine::can_start`), so
    a bypassed non-fuel is left in the slot untouched and the failed start takes the
    empty-slot fallback `Pair.of(0, 80)` — stated exactly (here the unstated upstream burn and
    this port agree on the 80 FE/t rate and the zero-length bar; they differ only in whether
    the stone shrinks). A user notices nothing in normal play.
128. **No neighbour FE push.** As deviations 105/110/112/114/117/120/123/125: the buffer is
    declared extract-only on every face but the tick does not push into neighbouring storages.
129. **No `onTick` damage aura.** Upstream's `DeathGeneratorType.onTick` hurts every living
    entity in the ±3 box for 0.5 generic damage, every fifth game tick while the smart gate
    passes and the generator can start or is burning. The pin surfaces exist (the netherstar
    gate recorded them for deviation 126), but this slice is the brief's gated-fuel minimum
    over the SLOT-only generator surfaces shared with frosty, so the aura is not ported. A
    user notices: entities near a burning death generator are not hurt.

### The package

| | |
|---|---|
| version | `0.2.33` |
| pin | `native-mod`, format `native-1/11cd4438f756aa5ed1fb90802dfde0cf7a9e38be/e59da9094f0c2fdda6c627fe9eff22dec6a906f0`, for 26.3 |
| size | **683,238 B**, 715 entries, no packed `Cargo.lock` |
| SHA-256 | `be6ef11a91c7879a09c21d8a0ea7b533b157da63417d08ebea11130c821a0241` (two clean-lock builds `cmp`-identical) |

### The changelog for the 0.2.33 update

> Adds the **Death Mycelial Generator** (`industrialforegoing:mycelial_death`), the thirteenth
> tier of the sixteen mycelial generators and a SLOT-only sibling of slice 30's frosty tier: a
> four-way generator with a 100,000 FE buffer it fills (nothing may be pushed into it) and one
> fuel slot whose predicate is `calculate > 0` over four items — rotten flesh, bone, bone block
> and wither skeleton skull — every one burning 200 ticks at 20 FE a tick, shrinking one fuel
> item at burn start. Proven in game: seeded with two rotten flesh and a primed full bar, one
> tick shows the saved slot at one rotten flesh, the buffer at exactly 20 FE and the bar at
> 199 of 200; a stone in the slot or an empty slot leaves buffer and slot untouched at the
> 80 FE/t fallback rate; and its shaped recipe (five rotten flesh, a bone, the advanced frame,
> redstone) crafts in the table. The damage aura around a burning generator is not ported.
> The other seven tiers are not ported. `src/runtime.rs` is unchanged, byte for byte; the new
> pure rules live in `src/death.rs` and the glue in `src/deathnet.rs`.
> Publishable: yes — but nothing was published here; appending 0.2.33 to the retained MR
> (PR #2083) is the orchestrator's step.

Skills: superpowers/using-superpowers,writing-plans,test-driven-development,systematic-debugging,verification-before-completion; BeautifulRust/rust-best-practices,rust-review,rust-port (slice 34 — the death mycelial generator: `writing-plans` for the FF phase and the pure/glue split cloned from slice 30's frosty surfaces (the same `calculate > 0` predicate form) with the numbers re-gated; `test-driven-development` for the 10 red pure rules (`4 passed, 10 failed`, every failure `not yet implemented`) before any implementation; `systematic-debugging` for the forwarded `fmt --check` failure and forwarded e2e failure (each logged, each the only scoped-local retry for its exact step), for re-gating the slice-32 skim's death row against the fields at `ce2852db` (200t@20 for all four fuels verified; predicate is `calculate > 0` over rotten_flesh/bone/bone_block/wither_skeleton_skull, not an exact item and not a path substring; `calculate`'s unknown row is `Pair.of(0, 80)`, unreachable through the predicate and coincident with the fallback; `onTick` IS overridden, scoped out as deviation 129), and for the two backgrounded shell waits that turned out to be slot-queue waits, not lost jobs; `verification-before-completion` for every claim — fresh forwarded ladder steps, `cmp`-identical rebuilds, both `EXIT:` lines quoted from today's logs; `rust-best-practices` for the twenty-eighth pure module and its glue; `rust-review` for the gate audit (per-part pin surfaces, fields-not-comments, the SLOT-only no-tank check, the present `onTick` stated as a scoped deviation rather than dropped); `rust-port` for reading the Java behaviour into a pure Rust model without translating it — clean-room, so `rust-best-practices` governed the code)


## Slice 35 — the Rocket (Firework) Mycelial Generator (0.2.34, 2026-12-13, SDK 11cd443)

**The slice: gap 9's firework tier** — the fourteenth of the sixteen mycelial tiers in
`IMycelialGeneratorType.TYPES`, landing after death (slice 34). Tier **machines**: one block
entity, an extract-only FE buffer it fills, a one-slot fuel container, a server tick and a
four-way placement Part — no tank (SLOT-only), no renderer, menu or new hook.

### Gate first (fields, not comments) — `evidence/industrialforegoing/gate-firework-slice35.log`

Upstream at `ce2852db4b34af3ab1b9637cff0b327d4bb561d5` (scratch clone read, then deleted; no
Java copied); the table was re-gated from `FireworkGeneratorType`'s fields, not inherited from
the slice-26/32 skim prose. Two skim facts did not survive the artefact, as before:

- **The block id is `industrialforegoing:mycelial_rocket`, not `mycelial_firework`** as the
  brief and slice 34's Next-slice prose stated: `getName()` returns `"rocket"`, and the jar's
  lang (`Rocket Mycelial Generator`), blockstate, models and recipe all say `mycelial_rocket`
  (the netherstar precedent of slice 33). The slice is still FireworkGeneratorType's tier.
- **The predicate FORM is component presence**, a form none of slices 26–34 has taken:
  `(stack, slot) -> stack.getItem() instanceof FireworkRocketItem && stack.has(FIREWORKS)` —
  the exact rocket item **and** a present `minecraft:fireworks` component. Not a single exact
  item alone (netherstar/halitosis), not `calculate > 0` (frosty/death), not a registry-path
  substring (pink). And the fuel rows are **computed, not a fixed table**: `calculate` returns
  `Pair.of((int) (80 * power), 60 * flight)` where `power` starts at 1 and multiplies, per
  explosion in component order, the shape modifier (STAR 1.2, BURST 1.05, CREEPER 1.5,
  LARGE_BALL 1.1, default 1.01), `(1 + colors/100)`, `(1 + fadeColors/90)`, ×1.6 for a trail
  and ×1.4 for twinkle. A plain rocket — the prototype `Fireworks(1, [])` an uncomponented
  stack inherits — is therefore `Pair.of(80, 60)`: 80 ticks at 60 FE/t. `getTimeAndPowerGeneration`
  copies the stack and `shrink(1)`s — **no crafting-remainder branch** (the pin's
  `item_crafting_remainder` surface is present but unused by this tier); an empty slot is
  `Pair.of(0, 80)`, so the failed-start fallback rate is exactly **80 FE/t**; slot size 64.
  Dead-row check (the frosty lesson): `calculate`'s non-fuel row `Pair.of(0, 0)` is unreachable
  through the predicate — the predicate requires rocket item + present component, the same
  pair `calculate` guards on — and it does **not** coincide with the empty-slot fallback: a
  bypassed non-fuel upstream takes the (0, 0) burn (shrunk, zero ticks, zero rate). This port
  enforces the predicate at burn start (deviation 130), leaving a bypassed non-fuel untouched
  at the empty-slot fallback instead (see deviation 130 for the exact difference). The glue
  reads the stack's *effective* component — its patch value unless the patch removes it
  (`!minecraft:fireworks`), else the item's declared default through
  `Host::item_default_component` — because the pin elides the prototype-equal `Fireworks(1, [])`
  from a plain rocket's patch (`item_data.rs:2433`), so a patch-only read would wrongly refuse
  every plain rocket.
- `MycelialGeneratorTile` (shared): `powerGeneration` starts at 10, capacity and extracting
  both 100000, bar `ProgressBarComponent(30, 20, 0, 100)`; `onTick` is called from every fifth
  game tick while the smart gate passes and the bar is burning or can start.
- `FireworkGeneratorType.onTick` **is overridden** (unlike pink/halitosis): Levitation
  (10 ticks, amplifier 2) to every living entity in the ±3 box. This slice is the brief's
  gated-fuel minimum, so the levitation aura is scoped out as deviation 132 (the pin surfaces
  exist: `level_entities_in`, `effect_key`, `ActiveEffect`, `living_add_effect`).
- `MycelialGeneratorBlock`: `ofFullCopy(IRON_BLOCK)`, `RotationType.FOUR_WAY`, recipe
  `BBB/BCB/RMR` with `B` gunpowder, `C` paper, `M` machine frame advanced (jar recipe agrees).
- SLOT-only tier, so **no fuel-fluid declared-keys check applies** and no tank is declared.
  Slimey untouched (deviation 108).
- Pin surfaces per part at `11cd443` — item identity via `Host::item_key` + `ItemKey` equality
  for the rocket, the effective component read above (`ItemStack::components` patch with the
  removal marker, `Host::item_default_component` fallback), `ItemStack::shrink`, BE type,
  `block_energy`, `block_container`, four-way Part, tick Part, item carry, harness commands —
  all present; `item_crafting_remainder` is present but unused by this tier (upstream shrinks
  plainly). No `blocked(<symbol>)`.

### TDD, in order (red logs kept in `evidence/industrialforegoing/`)

- Pure rules (`src/firework.rs`, `calculate`/`fuel_for`/`tick`/`consume_fuel`/`Shape` bodies
  `todo!()`): `sdk-test-red-slice35.log` — **3 passed, 18 failed** (firework-filtered forwarded
  run), every failure `not yet implemented`. Green pure: **21 passed** (`sdk-test-green-slice35.log`).

Green: **644 passed, 0 failed** (618 before + 21 pure + 4 glue + 1 carried-content test);
clippy 0 warnings; fmt clean on the forwarded re-check after the scoped-local apply that
followed the forwarded `fmt --check` failure (the logged diffs are in `ladder-fmt-slice35.log`,
the apply in `ladder-fmt-apply-slice35.log`, the clean re-check in `ladder-fmt-slice35b.log`);
`tools/verify_content.py` **661 content files OK** (651 before + 10 rocket files).
`src/runtime.rs` is byte-identical.

### Ladder (forwarded first per step, BUILD_LOCAL unset — slice-34 bar kept)

| step | route | result |
|---|---|---|
| unit | forwarded `test` | 644 passed, 0 failed (`ladder-test-slice35.log`) |
| fmt | forwarded `fmt --check` failed (diffs logged); scoped-local apply; forwarded re-check clean (`FMT-CLEAN`) | `ladder-fmt-slice35.log`, `ladder-fmt-apply-slice35.log`, `ladder-fmt-slice35b.log` — the only scoped-local ladder step besides the e2e game legs |
| clippy | forwarded `check` | 0 warnings (`ladder-clippy-slice35.log`) |
| package build ×2 | forwarded `build` | `BUILD2-CMP-IDENTICAL`, 699,157 B (`ladder-build-slice35.log`) |
| check | forwarded `check` | `industrialforegoing 0.2.34 (native-mod, format native-1/11cd4438/…/e59da90…, for 26.3)` (`ladder-check-slice35.log`) |
| fits | forwarded `check` | `11cd443  made for` by full hash (`ladder-fits-slice35.log`) |
| verify-sdk-package | local python | **1/1** (`ladder-verify-slice35.log`) |
| verify_content | local python | 661 content files OK (`ladder-verifycontent-slice35.log`) |
| launcher build | `launcher-game.sh build` | exit 0 (`ladder-launcher-slice35.log`); `libindustrialforegoing.so` carries `mycelial_rocket` (7 strings) and `Rocket Generator at` |
| e2e (first attempt) | forwarded `e2e` | failed at the e2e step itself on the far box (logged, `e2e-slice35-default-forwarded.log`, `CTL is unset`, `EXIT:1`); the game legs below ran scoped-local under local slot leases via the launcher routes, as in slices 26–34 — the scoped-local e2e step this slice |

No other forwarded step failed. No `--locked` was used this slice (the forwarded test/clippy
steps ran `--offline` unlocked, slice 33's precedent, without a refusal).

### In game — phase FG (same default run as FF, EE, ED, EC, EB, EA, DZ, DY, DX, DW and every earlier leg)

Default (`evidence/industrialforegoing/repin-11cd443/e2e-slice35-default.log`), `PASS` + `EXIT:0`:

```
  Rocket Generator at [540, 101, 0]: 60/100000 FE, progress 79/80, rate 60 FE/t, facing west, input minecraft:firework_rocket, t=15151
  items: 540, 101, 0 has the following block data: [{count: 1, Slot: 0b, id: "minecraft:firework_rocket"}]
  one operation: firework_rocket 2 -> 1, buffer 0 -> 60 FE, progress 79/80
  Rocket Generator at [544, 101, 0]: 5000/100000 FE, progress 0/0, rate 80 FE/t, facing west, input minecraft:stone, t=15179
  items: 544, 101, 0 has the following block data: [{count: 3, Slot: 0b, id: "minecraft:stone"}]
  non-fuel slot: buffer and slot untouched, fallback rate 80 FE/t
  Rocket Generator at [548, 101, 0]: 5000/100000 FE, progress 0/0, rate 80 FE/t, facing west, input empty, t=15214
  empty slot: buffer and slot untouched, fallback rate 80 FE/t
```

The saved slot is read back with `data get block … Items` in the leg (2 -> 1 plain rocket; the
saved entry carries no components compound, the prototype value being elided — the glue's
effective read is what admitted it). FF stayed green in the same run (`rotten_flesh 2 -> 1,
buffer 0 -> 20 FE, progress 199/200`), as did EE (`nether_star 2 -> 1, buffer 0 -> 4000 FE,
progress 2399/2400`), ED (`pink_dye 2 -> 1, buffer 0 -> 135 FE, progress 68/69`), EC, EB, EA
(`gunpowder 2 -> 1, buffer 0 -> 160 FE, progress 399/400`), DZ (`ender pearl 2 -> 1, buffer
0 -> 40 FE, progress 1599/1600`), DY (`coal 2 -> 1, buffer 0 -> 80 FE, progress 1599/1600`), DX
(`lava 1000 -> 750 mB, buffer 0 -> 50 FE, progress 499/500`) and DW (`raw_ore_meat 4000 -> 0 mB,
fermented_ore_meat 0 -> 8000 mB, buffer 40 -> 0 FE`), and the rocket recipe's craft case in
phase K (`mycelial_rocket x1` from five gunpowder, a paper, the advanced frame and two
redstone, every ingredient consumed; 31 shaped recipes crafted in that run).

Counterfactual: `SELFTEST=firework` inverts FG's expected buffer rise to 61 FE —
`FAIL: the buffer one generating tick raises (the artefacts 60 FE/t plain-rocket rate) is 60, expected 61`
directly above `EXIT:1` (`e2e-slice35-selftest-firework.log`), the FAIL verdict directly above
`EXIT:1` (the audit slice's `fail()` ordering preserved untouched; phase-O's `info()` delegation
in `bar()` kept).

### Coverage added by this slice

| family | state |
|---|---|
| `mycelial_rocket` (block + item) | `tested` — FG places it from its item facing its placer and reads it back; phase K crafts it |
| `subfacing` four-way placement Part | `tested` — FG: `facing west` |
| 100,000 FE extract-only buffer (receive 0) | `tested` — FG reads 0 → 60 FE; the declaration is unit-tested (`the_buffer_only_extracts`) |
| one-slot fuel container, predicate component-presence (rocket item + present effective fireworks component) | `tested` — FG plain-rocket leg consumes one of two (saved `Items` read back, no components compound: the prototype read admitted it); the stone leg leaves stone ×3 and the buffer untouched |
| burn start: one rocket for its computed pair (plain rocket 80 ticks at 60 FE/t) | `tested` — FG primed tick reads progress 79/80 at rate 60; a full plain burn runs 80 generating ticks `unit-tested`, the shape/colour/fade/trail/twinkle/flight table `unit-tested` (including the gate's worked creeper row 277 at 120 FE/t) |
| shrink-only consumption (no crafting remainder) | `tested` — upstream `FireworkGeneratorType` shrinks by one with no remainder branch; the glue's `stack.shrink(1)` is the whole rule |
| smart gate (full buffer pauses, no fuel taken) | `unit-tested` (`a_full_buffer_pauses_mid_burn_without_generating`, `a_full_buffer_at_burn_start_consumes_no_fuel`) |
| idle-bar reset and failed-start fallback rate 80 | `tested` — FG non-fuel and empty boxes: buffer and slot untouched, rate 80, progress 0/0 |
| the shaped recipe `BBB/BCB/RMR` | `tested` — phase K crafts `mycelial_rocket x1` from five gunpowder, a paper, `#industrialforegoing:machine_frame/advanced` and redstone, consuming every ingredient |
| `onTick` levitation aura (±3 box, Levitation 10t amp 2, every fifth tick while burning) | `not ported` — deviation 132 (scoped out of the gated-fuel minimum; pin surfaces exist) |
| neighbour FE push (`GeneratorTile.serverTick`) | `not ported` — deviation 131 (as 105/110/112/114/117/120/123/125/128) |
| augments on the generator | `not ported` — deviation 106 (none upstream) |
| the other six mycelial tiers | `not ported` — gap 9 narrowed to them (Culinary, Potion, Disenchantment, Crimed, Meatallurgic, and Slimey on deviation 108); the slice-26 gate log lists each tier's fuel and rate |
| GUI screen, JEI/EMI listing, `MycelialDataManager` bookkeeping | `not ported` — gap 1 / deviation 107; the readout is the harness command |

### Deviations and gaps this slice adds

130. **The slot predicate is enforced at burn start.** As deviations 109/111/113/116/119/121/124/127:
    upstream's literal `canStart` counts any stacked item (`count > 0`) and its
    `getTimeAndPowerGeneration` shrinks one before calling `calculate`; its slot filter
    (rocket item + present fireworks component) is what keeps a non-fuel out in normal play. A
    stone that reached the slot by another path would be shrunk for a `Pair.of(0, 0)` burn
    upstream — zero ticks at zero rate. This port instead requires the component-presence row
    to start (`Machine::can_start`), so a bypassed non-fuel (or a rocket whose component a
    removal patch struck) is left in the slot untouched and the failed start takes the
    empty-slot fallback `Pair.of(0, 80)` — stated exactly (here the unstated upstream burn and
    this port agree on the zero-length bar; they differ in the rate, 0 against 80, and in
    whether the item shrinks). A user notices nothing in normal play.
131. **No neighbour FE push.** As deviations 105/110/112/114/117/120/123/125/128: the buffer is
    declared extract-only on every face but the tick does not push into neighbouring storages.
132. **No `onTick` levitation aura.** Upstream's `FireworkGeneratorType.onTick` applies
    Levitation (10 ticks, amplifier 2) to every living entity in the ±3 box, every fifth game
    tick while the smart gate passes and the generator can start or is burning. The pin surfaces
    exist (`level_entities_in`, `effect_key`, `ActiveEffect`, `living_add_effect`, as frosty's
    gate recorded for deviation 118), but this slice is the brief's gated-fuel minimum over the
    SLOT-only generator surfaces shared with the other tiers, so the aura is not ported. A user
    notices: entities near a burning rocket generator are not levitated.

### The package

| | |
|---|---|
| version | `0.2.34` |
| pin | `native-mod`, format `native-1/11cd4438f756aa5ed1fb90802dfde0cf7a9e38be/e59da9094f0c2fdda6c627fe9eff22dec6a906f0`, for 26.3 |
| size | **699,157 B**, 727 entries, no packed `Cargo.lock` |
| SHA-256 | `87d30627396c055a1e14a5dfbe26745ab5014cae6ad5e984b57f14ba97ef0434` (two clean-lock builds `cmp`-identical) |

### The changelog for the 0.2.34 update

> Adds the **Rocket Mycelial Generator** (`industrialforegoing:mycelial_rocket`), the fourteenth
> tier of the sixteen mycelial generators and a SLOT-only sibling of slice 34's death tier: a
> four-way generator with a 100,000 FE buffer it fills (nothing may be pushed into it) and one
> fuel slot whose predicate is component presence — a firework rocket item carrying a present
> fireworks component (a plain rocket's component is its item default). The burn pair is
> computed from that component, `(int)(80 x power)` ticks at `60 x flight` FE a tick, where
> power multiplies each explosion's shape, colours, fades, trail and twinkle; a plain rocket
> therefore burns 80 ticks at 60 FE a tick, shrinking one rocket at burn start. Proven in
> game: seeded with two plain rockets and a primed full bar, one tick shows the saved slot at
> one rocket, the buffer at exactly 60 FE and the bar at 79 of 80; a stone in the slot or an
> empty slot leaves buffer and slot untouched at the 80 FE/t fallback rate; and its shaped
> recipe (five gunpowder, a paper, the advanced frame, redstone) crafts in the table. The
> levitation aura around a burning generator is not ported. The other six tiers are not
> ported. `src/runtime.rs` is unchanged, byte for byte; the new pure rules live in
> `src/firework.rs` and the glue in `src/fireworknet.rs`.
> Publishable: yes — but nothing was published here; appending 0.2.34 to the retained MR
> (PR #2083) is the orchestrator's step.

Skills: superpowers/using-superpowers,writing-plans,test-driven-development,systematic-debugging,verification-before-completion; BeautifulRust/rust-best-practices,rust-review,rust-port (slice 35 — the rocket mycelial generator: `writing-plans` for the FG phase and the pure/glue split cloned from slice 34's death surfaces with the numbers re-gated; `test-driven-development` for the 18 red pure rules (`3 passed, 18 failed`, every failure `not yet implemented`) before any implementation; `systematic-debugging` for the forwarded `fmt --check` failure and forwarded e2e failure (each logged, each the only scoped-local retry for its exact step), for re-gating the skim's firework row against the fields at `ce2852db` (plain rocket 80t@60 computed, not a fixed table; predicate is component presence — rocket item plus a present effective fireworks component — not an exact item, not `calculate > 0`, not a path substring; `calculate`'s non-fuel row is `Pair.of(0, 0)`, unreachable through the predicate and not coincident with the empty-slot fallback; no crafting-remainder branch; the block id is `mycelial_rocket`, not the brief's `mycelial_firework`; `onTick` IS overridden, scoped out as deviation 132), and for the prototype-elided plain rocket, whose effective component the glue reads through `item_default_component` rather than the patch alone; `verification-before-completion` for every claim — fresh forwarded ladder steps, `cmp`-identical rebuilds, both `EXIT:` lines quoted from today's logs; `rust-best-practices` for the twenty-ninth pure module and its glue; `rust-review` for the gate audit (per-part pin surfaces, fields-not-comments, the SLOT-only no-tank check, the present `onTick` stated as a scoped deviation rather than dropped); `rust-port` for reading the Java behaviour into a pure Rust model without translating it — clean-room, so `rust-best-practices` governed the code)

## Slice 36 — the Crimed Mycelial Generator (0.2.35, 2026-12-14, SDK 11cd443)

**The slice: gap 9's crimed tier** — the fifteenth of the sixteen mycelial tiers in
`IMycelialGeneratorType.TYPES`, landing after rocket (slice 35). Tier **machines**: one block
entity, an extract-only FE buffer it fills, a one-slot fuel container, a server tick and a
four-way placement Part — no tank (SLOT-only), no renderer, menu or new hook.

### Gate first (fields, not comments) — `evidence/industrialforegoing/gate-crimed-slice36.log`

Upstream at `ce2852db4b34af3ab1b9637cff0b327d4bb561d5` (scratch clone read, then deleted; no
Java copied); the table was re-gated from `CrimedGeneratorType`'s fields (lines 48–128), not
inherited from the slice-26 skim prose. Unlike rocket, the brief's expected id survived the
artefact:

- **The block id is `industrialforegoing:mycelial_crimed`**: `getName()` returns `"crimed"`,
  and the lang (`Crimed Mycelial Generator`), generated blockstate, models and recipe all say
  `mycelial_crimed`.
- **The predicate FORM is `calculate > 0`** (the frosty/death form, slices 30/34):
  `(stack, slot) -> calculate(stack).getLeft() > 0` over a fixed ten-item **table** — not a
  single exact item (netherstar/halitosis), not component presence (rocket), not a
  registry-path substring (pink), and not a computed pair (rocket): seven flora items
  (`crimson_fungus`, `crimson_roots`, `weeping_vines`, `warped_fungus`, `warped_roots`,
  `nether_sprouts`, `twisting_vines`) at `Pair.of(10 * 20, 20)`, `shroomlight` at
  `Pair.of(10 * 20, 40)`, and `nether_wart_block`/`warped_wart_block` at
  `Pair.of(20 * 20, 40)`; anything else is `Pair.of(0, 80)`. `getRecipes()` enumerates the
  same ten items through `calculate`, corroborating the table.
  `getTimeAndPowerGeneration` copies the stack and `shrink(1)`s — **no crafting-remainder
  branch** (the pin's `item_crafting_remainder` surface is present but unused by this tier);
  an empty slot is `Pair.of(0, 80)`, so the failed-start fallback rate is exactly **80 FE/t**;
  slot size 64.
- Dead-row check (the frosty lesson): `calculate`'s non-fuel row `Pair.of(0, 80)` is
  unreachable through the predicate (`calculate > 0` admits only the ten fuel rows) and it
  **coincides exactly** with the empty-slot fallback — same zero ticks, same 80 FE/t rate. A
  bypassed non-fuel therefore differs upstream-vs-port only in the shrink: upstream's literal
  burn start would shrink one stone for that zero-length burn, while this port enforces the
  predicate at burn start (deviation 133), leaving a bypassed non-fuel untouched at the same
  fallback. Unlike rocket's `Pair.of(0, 0)` row (slice 35), the bar **and** the rate agree
  here; only the shrink of a bypassed item differs, invisible in normal play.
- `CrimedGeneratorType.onTick` is **not overridden** (the interface default is a no-op) —
  unlike firework/netherstar/death there is no aura to scope out, stated here rather
  than carried as a deviation.
- `MycelialGeneratorTile` (shared): `powerGeneration` starts at 10, capacity and extracting
  both 100000, bar `ProgressBarComponent(30, 20, 0, 100)`; `MycelialGeneratorBlock`:
  `ofFullCopy(IRON_BLOCK)`, `RotationType.FOUR_WAY`, recipe `BBB/BCB/RMR` with `B` nether
  wart block, `C` crimson fungus, `M` machine frame advanced, `R` redstone (generated jar
  recipe agrees).
- SLOT-only tier, so **no fuel-fluid declared-keys check applies** and no tank is declared.
  Slimey untouched (deviation 108).
- Pin surfaces per part at `11cd443` — item identity for the ten fuels via `Host::item_key` +
  `ItemKey` equality (the `calculate > 0` form resolves the whole table through the registry,
  death's four-item precedent), `ItemStack::shrink`, BE type, `block_energy`,
  `block_container`, four-way Part, tick Part, item carry, harness commands — all present;
  `item_crafting_remainder` is present but unused by this tier (upstream shrinks plainly). No
  component read is needed, so slice 35's `item_default_component` elision route does not
  apply. No `blocked(<symbol>)`.

### TDD, in order (red logs kept in `evidence/industrialforegoing/`)

- Pure rules (`src/crimed.rs`, `fuel_for`/`can_start`/`tick`/`consume_fuel` bodies `todo!()`):
  `sdk-test-red-slice36.log` — **3 passed, 14 failed** (crimed-filtered forwarded run), every
  failure `not yet implemented`.

Green: **666 passed, 0 failed** (644 before + 17 pure + 4 glue + 1 carried-content test);
clippy 0 warnings; fmt clean on the forwarded re-check after the scoped-local apply that
followed the forwarded `fmt --check` failure (the logged diffs are in `ladder-fmt-slice36.log`,
the apply in `ladder-fmt-apply-slice36.log`, the clean re-check in `ladder-fmt-slice36b.log`);
`tools/verify_content.py` **671 content files OK** (661 before + 10 crimed files).
`src/runtime.rs` is byte-identical.

### Ladder (forwarded first per step, BUILD_LOCAL unset — slice-35 bar kept)

| step | route | result |
|---|---|---|
| unit | forwarded `test` | 666 passed, 0 failed (`ladder-test-slice36.log`) |
| fmt | forwarded `fmt --check` failed (diffs logged); scoped-local apply; forwarded re-check clean (`FMT-CLEAN`) | `ladder-fmt-slice36.log`, `ladder-fmt-apply-slice36.log`, `ladder-fmt-slice36b.log` — the only scoped-local ladder step besides the e2e game legs |
| clippy | forwarded `check` | 0 warnings (`ladder-clippy-slice36.log`) |
| package build ×2 | forwarded `build` | `BUILD2-CMP-IDENTICAL`, 712,944 B (`ladder-build-slice36.log`) |
| check | forwarded `check` | `industrialforegoing 0.2.35 (native-mod, format native-1/11cd4438/…/e59da90…, for 26.3)` (`ladder-check-slice36.log`) |
| fits | forwarded `check` | `11cd443  made for` by full hash (`ladder-fits-slice36.log`) |
| verify-sdk-package | local python | **1/1** (`ladder-verify-slice36.log`) |
| verify_content | local python | 671 content files OK (`ladder-verifycontent-slice36.log`) |
| launcher build | `launcher-game.sh build` | exit 0 (`ladder-launcher-slice36.log`); `libindustrialforegoing.so` carries `mycelial_crimed` (7 strings) and `Crimed Generator at` (2) |
| e2e (first attempt) | forwarded `e2e` | failed at the e2e step itself on the far box (logged, `e2e-slice36-default-forwarded.log`, `CTL is unset`, `EXIT:1`); the game legs below ran scoped-local under local slot leases via the launcher routes, as in slices 26–35 — the scoped-local e2e step this slice |

No other forwarded step failed. No `--locked` was used this slice (the forwarded test/clippy
steps ran `--offline` unlocked, slice 33's precedent, without a refusal).

### Harness flakes this slice (all kept as named logs, no assertion weakened)

Two defects were mine and are fixed at the harness, never in the package: the first FH
insertion **replaced** the FG block instead of appending after it (run kept as
`e2e-slice36-default-noFG-flake.log`, FG restored by inverse transform), and the restoration
initially left bare `CMX` references in `fw_arena` (run kept as
`e2e-slice36-default-flakeFG.log`, fixed by completing the rename). The documented phase-C
source-count race failed three default attempts and two selftest attempts (kept as
`e2e-slice36-default-flakeC{,2,3}.log` and `e2e-slice36-selftest-crimed-flakeC{,2}.log`), and
the laser-aim flake failed one (`e2e-slice36-default-flakeAim.log`); every re-run was the
identical script and binary with no expected number relaxed.

### In game — phase FH (same default run as FG, FF, EE, ED, EC, EB, EA, DZ, DY, DX, DW and every earlier leg)

Default (`evidence/industrialforegoing/repin-11cd443/e2e-slice36-default.log`), `PASS` + `EXIT:0`:

```
  Crimed Generator at [552, 101, 0]: 20/100000 FE, progress 199/200, rate 20 FE/t, facing west, input minecraft:crimson_fungus, t=15487
  items: 552, 101, 0 has the following block data: [{count: 1, Slot: 0b, id: "minecraft:crimson_fungus"}]
  one operation: crimson_fungus 2 -> 1, buffer 0 -> 20 FE, progress 199/200
  Crimed Generator at [556, 101, 0]: 5000/100000 FE, progress 0/0, rate 80 FE/t, facing west, input minecraft:stone, t=15515
  items: 556, 101, 0 has the following block data: [{count: 3, Slot: 0b, id: "minecraft:stone"}]
  non-fuel slot: buffer and slot untouched, fallback rate 80 FE/t
  Crimed Generator at [560, 101, 0]: 5000/100000 FE, progress 0/0, rate 80 FE/t, facing west, input empty, t=15548
  empty slot: buffer and slot untouched, fallback rate 80 FE/t
```

The saved slot is read back with `data get block … Items` in the leg (2 -> 1 crimson fungus).
FG stayed green in the same run (`firework_rocket 2 -> 1, buffer 0 -> 60 FE, progress 79/80`),
as did FF (`rotten_flesh 2 -> 1, buffer 0 -> 20 FE, progress 199/200`), EE (`nether_star 2 -> 1,
buffer 0 -> 4000 FE, progress 2399/2400`), ED (`pink_dye 2 -> 1, buffer 0 -> 135 FE, progress
68/69`), EC, EB, EA (`gunpowder 2 -> 1, buffer 0 -> 160 FE, progress 399/400`), DZ (`ender pearl
2 -> 1, buffer 0 -> 40 FE, progress 1599/1600`), DY (`coal 2 -> 1, buffer 0 -> 80 FE, progress
1599/1600`), DX (`lava 1000 -> 750 mB, buffer 0 -> 50 FE, progress 499/500`) and DW
(`raw_ore_meat 4000 -> 0 mB, fermented_ore_meat 0 -> 8000 mB, buffer 40 -> 0 FE`), and the crimed
recipe's craft case in phase K (`mycelial_crimed x1` from five nether wart blocks, a crimson
fungus, the advanced frame and two redstone, every ingredient consumed).

Counterfactual: `SELFTEST=crimed` inverts FH's expected buffer rise to 21 FE —
`FAIL: the buffer one generating tick raises (the artefacts 20 FE/t crimson-fungus rate) is 20, expected 21`
directly above `EXIT:1` (`e2e-slice36-selftest-crimed.log`), the FAIL verdict directly above
`EXIT:1` (the audit slice's `fail()` ordering preserved untouched; phase-O's `info()` delegation
in `bar()` kept).

### Coverage added by this slice

| family | state |
|---|---|
| `mycelial_crimed` (block + item) | `tested` — FH places it from its item facing its placer and reads it back; phase K crafts it |
| `subfacing` four-way placement Part | `tested` — FH: `facing west` |
| 100,000 FE extract-only buffer (receive 0) | `tested` — FH reads 0 → 20 FE; the declaration is unit-tested (`the_buffer_only_extracts`) |
| one-slot fuel container, predicate `calculate > 0` over ten exact items | `tested` — FH crimson-fungus leg consumes one of two (saved `Items` read back); the stone leg leaves stone ×3 and the buffer untouched |
| burn start: one fuel item for its table pair (flora 200@20, shroomlight 200@40, wart blocks 400@40) | `tested` — FH primed tick reads progress 199/200 at rate 20; all three rows' primed starts, full burns and the ten-item table `unit-tested` |
| shrink-only consumption (no crafting remainder) | `tested` — upstream `CrimedGeneratorType` shrinks by one with no remainder branch; the glue's `stack.shrink(1)` is the whole rule |
| smart gate (full buffer pauses, no fuel taken) | `unit-tested` (`a_full_buffer_pauses_mid_burn_without_generating`, `a_full_buffer_at_burn_start_consumes_no_fuel`) |
| idle-bar reset and failed-start fallback rate 80 | `tested` — FH non-fuel and empty boxes: buffer and slot untouched, rate 80, progress 0/0 |
| the shaped recipe `BBB/BCB/RMR` | `tested` — phase K crafts `mycelial_crimed x1` from five nether wart blocks, a crimson fungus, `#industrialforegoing:machine_frame/advanced` and redstone, consuming every ingredient |
| `onTick` | none upstream — `CrimedGeneratorType` does not override the interface's no-op default (gate log); nothing to port, no deviation |
| neighbour FE push (`GeneratorTile.serverTick`) | `not ported` — deviation 134 (as 105/110/112/114/117/120/123/125/128/131) |
| augments on the generator | `not ported` — deviation 106 (none upstream) |
| the other five mycelial tiers | `not ported` — gap 9 narrowed to them (Culinary, Potion, Disenchantment, Meatallurgic, and Slimey on deviation 108); the slice-26 gate log lists each tier's fuel and rate |
| GUI screen, JEI/EMI listing, `MycelialDataManager` bookkeeping | `not ported` — gap 1 / deviation 107; the readout is the harness command |

### Deviations and gaps this slice adds

133. **The slot predicate is enforced at burn start.** As deviations 109/111/113/116/119/121/
    124/127/130: upstream's literal `canStart` counts any stacked item (`count > 0`) and its
    `getTimeAndPowerGeneration` shrinks one before calling `calculate`; its slot filter
    (`calculate > 0` over the ten fuels) is what keeps a non-fuel out in normal play. A stone
    that reached the slot by another path would be shrunk for a `Pair.of(0, 80)` burn upstream
    — zero ticks at 80 FE/t. This port instead requires a fuel row to start
    (`Machine::can_start`), so a bypassed non-fuel is left in the slot untouched and the failed
    start takes the empty-slot fallback `Pair.of(0, 80)` — stated exactly (here the unstated
    upstream burn and this port agree on the zero-length bar **and** the 80 FE/t rate; they
    differ only in whether the bypassed item shrinks, which no normal play can observe). A
    user notices nothing in normal play.
134. **No neighbour FE push.** As deviations 105/110/112/114/117/120/123/125/128/131: the buffer
    is declared extract-only on every face but the tick does not push into neighbouring
    storages.

### The package

| | |
|---|---|
| version | `0.2.35` |
| pin | `native-mod`, format `native-1/11cd4438f756aa5ed1fb90802dfde0cf7a9e38be/e59da9094f0c2fdda6c627fe9eff22dec6a906f0`, for 26.3 |
| size | **712,944 B**, 739 entries, no packed `Cargo.lock` |
| SHA-256 | `35e0638815f941ded814ba889d36cc8b1bad6f26afe6993960809935ec689a25` (two clean-lock builds `cmp`-identical) |

### The changelog for the 0.2.35 update

> Adds the **Crimed Mycelial Generator** (`industrialforegoing:mycelial_crimed`), the fifteenth
> tier of the sixteen mycelial generators and a SLOT-only sibling of slice 35's rocket tier: a
> four-way generator with a 100,000 FE buffer it fills (nothing may be pushed into it) and one
> fuel slot whose predicate is `calculate > 0` over ten exact nether-flora items in three rows
> — seven flora fuels at 200 ticks and 20 FE a tick, shroomlight at 200 ticks and 40 FE a tick,
> and the two wart blocks at 400 ticks and 40 FE a tick — shrinking one fuel item at burn start
> with no crafting remainder. Proven in game: seeded with two crimson fungus and a primed full
> bar, one tick shows the saved slot at one fungus, the buffer at exactly 20 FE and the bar at
> 199 of 200; a stone in the slot or an empty slot leaves buffer and slot untouched at the
> 80 FE/t fallback rate; and its shaped recipe (five nether wart blocks, a crimson fungus, the
> advanced frame, redstone) crafts in the table. Upstream declares no onTick aura for this
> tier. The other five tiers are not ported. `src/runtime.rs` is unchanged, byte for byte; the
> new pure rules live in `src/crimed.rs` and the glue in `src/crimednet.rs`.
> Publishable: yes — but nothing was published here; appending 0.2.35 to the retained MR
> is the orchestrator's step (the publisher resolves it; 0.2.34 was just published).

Skills: superpowers/using-superpowers,writing-plans,test-driven-development,systematic-debugging,verification-before-completion; BeautifulRust/rust-best-practices,rust-review,rust-port (slice 36 — the crimed mycelial generator: `writing-plans` for the FH phase and the pure/glue split cloned from slice 34's death surfaces (the same `calculate > 0` predicate form) with the numbers re-gated; `test-driven-development` for the 14 red pure rules (`3 passed, 14 failed`, every failure `not yet implemented`) before any implementation; `systematic-debugging` for the forwarded `fmt --check` failure and forwarded e2e failure (each logged, each the only scoped-local retry for its exact step), for re-gating the skim's crimed row against the fields at `ce2852db` (ten fuels in three rows — flora 200@20, shroomlight 200@40, wart blocks 400@40 — not a computed pair; predicate is `calculate > 0`, not an exact item, not component presence, not a path substring; `calculate`'s unknown row is `Pair.of(0, 80)`, unreachable through the predicate and coincident with the empty-slot fallback, so the enforced-predicate difference is shrink-only; no crafting-remainder branch; no `onTick` override), for the two harness defects of this slice kept as named logs (the FH insertion that replaced FG, restored by inverse transform; the incomplete rename that left bare `CMX` in `fw_arena`), and for the phase-C and laser-aim flakes kept as named logs with no assertion weakened; `verification-before-completion` for every claim — fresh forwarded ladder steps, `cmp`-identical rebuilds, both `EXIT:` lines quoted from today's logs; `rust-best-practices` for the thirtieth pure module and its glue; `rust-review` for the gate audit (per-part pin surfaces, fields-not-comments, the SLOT-only no-tank check, the absent `onTick` stated rather than carried as a deviation); `rust-port` for reading the Java behaviour into a pure Rust model without translating it — clean-room, so `rust-best-practices` governed the code)

## Slice 37 — the Meatallurgic Mycelial Generator (0.2.36, 2026-12-14, SDK 11cd443)

**The slice: gap 9's meatallurgic tier** — the sixteenth (last) of the sixteen mycelial tiers in
`IMycelialGeneratorType.TYPES`, landing after crimed (slice 36). Tier **machines**: one block
entity, an extract-only FE buffer it fills, a fill-only meat tank, a one-slot ingot container,
a server tick and a four-way placement Part — the **dual-input** tier, not SLOT-only.

### Gate first (fields, not comments) — `evidence/industrialforegoing/gate-meatallurgic-slice37.log`

Upstream at `ce2852db4b34af3ab1b9637cff0b327d4bb561d5` (scratch clone read, then deleted; no
Java copied); the table was re-gated from `MeatallurgicGeneratorType`'s fields (lines 51–117),
not inherited from the slice-26 skim prose:

- **The block id is `industrialforegoing:mycelial_meatallurgic`**: `getName()` returns
  `"meatallurgic"`, and the lang ("Meatallurgic Mycelial Generator"), block/item models and
  textures all say `mycelial_meatallurgic`.
- **Dual inputs, both required.** `getInputs()` is `[Input.TANK, Input.SLOT]`;
  `canStart` needs tank amount >= 250 **and** slot count > 0, and
  `getTimeAndPowerGeneration` repeats that guard, returning `Pair.of(0, 80)` consuming
  **nothing** from either input when it fails.
- **Slot predicate FORM is item-tag membership**: `(stack, slot) -> stack.is(Tags.Items.INGOTS)`
  (line 65) — the `c:ingots` tag, not `calculate > 0` (there is no calculate table), not a
  single exact item, not component presence, not a path substring. Any ingot-tagged item
  qualifies and the burn pair does not depend on which ingot it is.
- **Tank predicate FORM is fluid identity**: `fluid.isSame(ModuleCore.MEAT source fluid)` —
  `industrialforegoing:meat`, which this package already declares (the dissolution chain's
  declared keys; the washing factory's meat tank proves a tank can hold it), so the
  declared-keys check applies and passes; the tank is fill-only, 8,000 mB.
- **The fuel pair is one fixed row**: `Pair.of(20 * 20, 200)` — 400 ticks at 200 FE/t — taken
  once for both inputs together: `drainForced(250, EXECUTE)` and `shrink(1)`, **no
  crafting-remainder branch** (the pin's `item_crafting_remainder` surface is present but
  unused by this tier). The JEI listing's 100 FE/t (line 107) is catalogue data, not the
  gameplay field; line 84 governs. Fallback `Pair.of(0, 80)`; slot size 64.
- `MeatallurgicGeneratorType.onTick` is **not overridden** (the interface default is a no-op) —
  no aura to scope out, stated here rather than carried as a deviation.
- `MycelialGeneratorTile` (shared): `powerGeneration` starts at 10, capacity and extracting
  both 100000, bar `ProgressBarComponent(30, 20, 0, 100)`; `MycelialGeneratorBlock`:
  `ofFullCopy(IRON_BLOCK)`, `RotationType.FOUR_WAY`, recipe `BBB/BCB/RMR` with `B` the
  `c:ingots` tag, `C` the meat bucket fluid item, `M` machine frame supreme, `R` redstone.
  The recipe is **not carried** (deviation 137): this package declares no meat bucket item for
  its declared fluids, so the centre ingredient cannot be expressed faithfully.
- Declared-tag note: 26.3's base data ships no `c` tags, so this slice declares the parent
  `c:ingots` tag (the four vanilla ingots plus `#c:ingots/pink_slime` nested) that the slot
  predicate reads; other mods' ingots are not in it (deviation 135's second half).
- Pin surfaces per part at `11cd443` — ingot membership via `host.tags().is_in_tag(item, key)`
  over the merged item tags (the magma redstone-tag precedent), meat tank amount by declared
  id from the saved `fluids` list (the magmanet pattern; the fluid key is already declared),
  `ItemStack::shrink` (`item_stack.rs:223`), BE type, `block_energy`/`block_fluids`/
  `block_container` (`default_capabilities.rs:40`/`:38`/`:36`), four-way Part, tick Part, item
  carry, harness commands — all present. No `blocked(<symbol>)`. Slimey untouched
  (deviation 108).

### TDD, in order (red logs kept in `evidence/industrialforegoing/`)

- Pure rules (`src/meatallurgic.rs`, `can_start`/`tick`/`consume_fuel`/`from_saved` bodies
  `todo!()`): `sdk-test-red-slice37.log` — **2 passed, 11 failed** (meatallurgic-filtered
  forwarded run), every failure `not yet implemented`.

Green: **687 passed, 0 failed** (666 before + 13 pure + 7 glue + 1 carried-content test);
clippy 0 warnings; fmt clean on the forwarded re-check after the scoped-local apply that
followed the forwarded `fmt --check` failure (the logged diffs are in `ladder-fmt-slice37.log`,
the apply in `ladder-fmt-apply-slice37.log`, the clean re-check in `ladder-fmt-slice37b.log`);
`tools/verify_content.py` **680 content files OK** (671 before + 9 meatallurgic files).
`src/runtime.rs` is byte-identical.

### Ladder (forwarded first per step, BUILD_LOCAL unset — slice-36 bar kept)

| step | route | result |
|---|---|---|
| unit | forwarded `test` | 687 passed, 0 failed (`ladder-test-slice37.log`) |
| fmt | forwarded `fmt --check` failed (diffs logged); scoped-local apply; forwarded re-check clean | `ladder-fmt-slice37.log`, `ladder-fmt-apply-slice37.log`, `ladder-fmt-slice37b.log` — the only scoped-local ladder step besides the e2e game legs |
| clippy | forwarded `check` | 0 warnings (`ladder-clippy-slice37.log`) |
| package build ×2 | forwarded `build` | `BUILD2-CMP-IDENTICAL`, 726,961 B (`ladder-build-slice37.log`) |
| check | forwarded `check` | `industrialforegoing 0.2.36 (native-mod, format native-1/11cd4438/…/e59da90…, for 26.3)` (`ladder-check-slice37.log`) |
| fits | forwarded `check` | `11cd443  made for` by full hash (`ladder-fits-slice37.log`) |
| verify-sdk-package | local python | **1/1** (`ladder-verify-slice37.log`) |
| verify_content | local python | 680 content files OK (`ladder-verifycontent-slice37.log`) |
| launcher build | `launcher-game.sh build` | exit 0 (`ladder-launcher-slice37.log`); `libindustrialforegoing.so` carries `mycelial_meatallurgic` (7 strings) and `Meatallurgic Generator at` (3) |
| e2e (first attempt) | forwarded `e2e` | failed at the e2e step itself on the far box (logged, `e2e-slice37-default-forwarded.log`, `missing horizon-ctl`, `EXIT:1`); the game legs below ran scoped-local under local slot leases via the launcher routes, as in slices 26–36 — the scoped-local e2e step this slice |

No other forwarded step failed. No `--locked` was used this slice (the forwarded test/clippy
steps ran `--offline` unlocked, slice 33's precedent, without a refusal).

### In game — phase FI (same default run as FG, FH, FF, EE, ED, EC, EB, EA, DZ, DY, DX, DW and every earlier leg)

Default (`evidence/industrialforegoing/repin-11cd443/e2e-slice37-default.log`), `PASS` + `EXIT:0`:

```
  Meatallurgic Generator at [568, 101, 0]: 200/100000 FE, industrialforegoing:meat 750/8000 mB, progress 399/400, rate 200 FE/t, facing west, input minecraft:iron_ingot, t=17444
  items: 568, 101, 0 has the following block data: [{count: 1, Slot: 0b, id: "minecraft:iron_ingot"}]
  one operation: iron_ingot 2 -> 1, meat 1000 -> 750 mB, buffer 0 -> 200 FE, progress 399/400
  Meatallurgic Generator at [572, 101, 0]: 5000/100000 FE, industrialforegoing:meat 1000/8000 mB, progress 0/0, rate 80 FE/t, facing west, input minecraft:stone, t=17474
  items: 572, 101, 0 has the following block data: [{count: 3, Slot: 0b, id: "minecraft:stone"}]
  non-fuel slot: buffer, tank and slot untouched, fallback rate 80 FE/t
  empty slot: buffer and tank untouched, fallback rate 80 FE/t
  empty tank: buffer and slot untouched, fallback rate 80 FE/t
```

The saved slot and tank are read back with `data get block … Items` / `fluids` in the leg
(iron_ingot 2 -> 1; meat 1000 -> 750 mB). FG stayed green in the same run (`firework_rocket
2 -> 1, buffer 0 -> 60 FE, progress 79/80`) and FH likewise (`crimson_fungus 2 -> 1, buffer
0 -> 20 FE, progress 199/200`), as did FF, EE, ED, EC, EB, EA, DZ, DY, DX
(`lava 1000 -> 750 mB, buffer 0 -> 50 FE, progress 499/500`) and DW. The FI insertion was
appended after FH and the FG/FH neighbours re-verified present and green in the same run
(the crimed FG-replacement lesson); no meatallurgic recipe craft case exists because the
recipe is not carried (deviation 137).

Counterfactual: `SELFTEST=meatallurgic` inverts FI's expected buffer rise to 201 FE —
`FAIL: the buffer one generating tick raises (the artefacts 200 FE/t meat-plus-ingot rate) is 200, expected 201`
directly above `EXIT:1` (`e2e-slice37-selftest-meatallurgic.log`), the FAIL verdict directly
above `EXIT:1` (the audit slice's `fail()` ordering preserved untouched; phase-O's `info()`
delegation in `bar()` kept).

### Coverage added by this slice

| family | state |
|---|---|
| `mycelial_meatallurgic` (block + item) | `tested` — FI places it from its item facing its placer and reads it back |
| `subfacing` four-way placement Part | `tested` — FI: `facing west` |
| 100,000 FE extract-only buffer (receive 0) | `tested` — FI reads 0 → 200 FE; the declaration is unit-tested (`the_buffer_only_extracts`) |
| fill-only 8,000 mB meat tank (`industrialforegoing:meat`, already declared) | `tested` — FI seeds 1,000 mB through the harness `fluid` setter, reads 750 after one start (saved `fluids` read back); the declaration is unit-tested (`the_meat_tank_fills_and_never_drains`) |
| one-slot ingot container, predicate `c:ingots` tag membership | `tested` — FI iron-ingot leg consumes one of two (saved `Items` read back); the stone leg leaves stone ×3, the meat and the buffer untouched; other mods' ingots `not ported` — deviation 135 |
| burn start: 250 mB meat + one ingot for `Pair.of(20 * 20, 200)` | `tested` — FI primed tick reads progress 399/400 at rate 200, tank 750, slot 1; the full 400-tick burn, both failed-start sides and the smart gate `unit-tested` |
| shrink-only consumption (no crafting remainder) | `tested` — upstream shrinks by one with no remainder branch; the glue's `stack.shrink(1)` plus the pure tank drain are the whole rule |
| smart gate (full buffer pauses, no fuel taken) | `unit-tested` (`a_full_buffer_pauses_mid_burn_without_draining_or_generating`, `a_full_buffer_at_burn_start_consumes_no_fuel`) |
| idle-bar reset and failed-start fallback rate 80 | `tested` — FI non-fuel, empty-slot and empty-tank boxes: buffer, tank and slot untouched, rate 80, progress 0/0 |
| the shaped recipe `BBB/BCB/RMR` | `not ported` — deviation 137 (centre is the meat bucket item, which this package does not declare) |
| `onTick` | none upstream — `MeatallurgicGeneratorType` does not override the interface's no-op default (gate log); nothing to port, no deviation |
| neighbour FE push (`GeneratorTile.serverTick`) | `not ported` — deviation 136 (as 105/110/112/114/117/120/123/125/128/131/134) |
| augments on the generator | `not ported` — deviation 106 (none upstream) |
| the other four mycelial tiers | `not ported` — gap 9 narrowed to them (Culinary, Potion, Disenchantment, and Slimey on deviation 108) |
| GUI screen, JEI/EMI listing, `MycelialDataManager` bookkeeping | `not ported` — gap 1 / deviation 107; the readout is the harness command |

### Deviations and gaps this slice adds

135. **Both input predicates are enforced at burn start.** As deviations
    109/111/113/116/119/121/124/127/130/133: upstream's literal `canStart` counts any stacked
    slot item and any >= 250 mB in the tank; its slot filter (`c:ingots`) and tank validator
    (meat identity) are what keep non-fuel out in normal play. A bypassed stone with meat in
    the tank would upstream drain 250 mB and shrink the stone for a 400-tick 200 FE/t burn.
    This port instead requires both predicates (`Machine::can_start`), so a bypassed non-fuel
    is left in the slot, the tank is left full, and the failed start takes the
    `Pair.of(0, 80)` fallback — here the bar and rate also differ from the literal upstream
    burn for the bypassed case, which no normal play can reach (the slot filter refuses the
    stone and the tank validator refuses a foreign fluid). The tag side of the same
    enforcement: 26.3 ships no `c` tags, so the predicate reads the parent `c:ingots` tag
    this package declares (the four vanilla ingots plus `#c:ingots/pink_slime`); another
    mod's ingot refuses here where upstream's merged tag would take it — the candidate-
    enumeration limit of deviation 122. A user notices nothing in normal play.
136. **No neighbour FE push.** As deviations 105/110/112/114/117/120/123/125/128/131/134: the
    buffer is declared extract-only on every face but the tick does not push into neighbouring
    storages.
137. **The shaped recipe is not carried.** Upstream's `BBB/BCB/RMR` names the `c:ingots` tag
    (five), the meat bucket fluid item (centre), `#industrialforegoing:machine_frame/supreme`
    and redstone. This package declares the meat fluid key but no meat bucket item — its
    declared fluids have no bucket items, and a hand-carried inert bucket would be worse than
    none — so the recipe cannot be expressed faithfully and is dropped, as slice 24 dropped
    the washing factory's recipe over its undeclared `meat_feeder` (deviation 104). The block
    itself is given/placed normally. A user notices the generator cannot be crafted in this
    package yet.

### The package

| | |
|---|---|
| version | `0.2.36` |
| pin | `native-mod`, format `native-1/11cd4438f756aa5ed1fb90802dfde0cf7a9e38be/e59da9094f0c2fdda6c627fe9eff22dec6a906f0`, for 26.3 |
| size | **726,961 B**, 750 entries, no packed `Cargo.lock` |
| SHA-256 | `eaaee5f74236dc3dbf702af2f3f7430f9dc7e2cf8bad75a4c816c3bcea1e6d11` (two clean-lock builds `cmp`-identical) |

### The changelog for the 0.2.36 update

> Adds the **Meatallurgic Mycelial Generator** (`industrialforegoing:mycelial_meatallurgic`), the
> sixteenth and last of the mycelial tiers and the first dual-input one: a four-way generator
> with a 100,000 FE buffer it fills (nothing may be pushed into it), a fill-only 8,000 mB tank
> of `industrialforegoing:meat` and one ingot slot. A burn starts only with both fuels present:
> it forces 250 mB of meat out of the tank and shrinks one `c:ingots` item from the slot, then
> generates 200 FE a tick for 400 ticks; upstream takes no crafting remainder. Proven in
> game: seeded with two iron ingots and 1,000 mB of meat and a primed full bar, one tick shows
> the saved slot at one ingot, the saved tank at 750 mB, the buffer at exactly 200 FE and the
> bar at 399 of 400; a stone in the slot, an empty slot or an empty tank leaves buffer, tank
> and slot untouched at the 80 FE/t fallback rate. The shaped recipe is not carried: its
> centre is the meat bucket item, which this package does not declare for its fluids.
> `src/runtime.rs` is unchanged, byte for byte; the new pure rules live in
> `src/meatallurgic.rs` and the glue in `src/meatallurgicnet.rs`.
> Publishable: yes — but nothing was published here; appending 0.2.36 to the retained MR
> is the orchestrator's step (the publisher resolves it; 0.2.35 was just published).

Skills: superpowers/using-superpowers,writing-plans,test-driven-development,systematic-debugging,verification-before-completion; BeautifulRust/rust-best-practices,rust-review,rust-port (slice 37 — the meatallurgic mycelial generator: `writing-plans` for the FI phase and the pure/glue split cloned from magma's tank surfaces and crimed's slot surfaces with the numbers re-gated; `test-driven-development` for the 11 red pure rules (`2 passed, 11 failed`, every failure `not yet implemented`) before any implementation; `systematic-debugging` for the forwarded `fmt --check` failure and forwarded e2e failure (each logged, each the only scoped-local retry for its exact step), for re-gating the skim's meatallurgic row against the fields at `ce2852db` (dual-input tier re-gated, not SLOT-only: tank >= 250 mB of `industrialforegoing:meat` AND a `c:ingots`-tag item in the slot, one fixed `Pair.of(20 * 20, 200)`, no calculate table, no crafting-remainder branch, no `onTick` override; the JEI listing's 100 FE/t set aside for the field's 200), for the parent `c:ingots` tag this package now declares (26.3 ships no c tags), and for the recipe dropped over its undeclared meat bucket centre (deviation 137, the slice-24 pattern); `verification-before-completion` for every claim — fresh forwarded ladder steps, `cmp`-identical rebuilds, both `EXIT:` lines quoted from today's logs; `rust-best-practices` for the thirty-first pure module and its glue; `rust-review` for the gate audit (per-part pin surfaces, fields-not-comments, the tank declared-keys check, both predicates enforced at burn start recorded as deviation 135); `rust-port` for reading the Java behaviour into a pure Rust model without translating it — clean-room, so `rust-best-practices` governed the code)

## Slice 38 — the Culinary Mycelial Generator (0.2.37, 2026-12-14, SDK 11cd443)

**The slice: gap 9's culinary tier** — the third of the sixteen mycelial tiers in
`IMycelialGeneratorType.TYPES`, landing after meatallurgic (slice 37). Tier **machines**: one
block entity, an extract-only FE buffer it fills, a one-slot food container, a server tick
and a four-way placement Part — the **SLOT-only computed** tier, not dual-input and not tank.

### Gate first (fields, not comments) — `evidence/industrialforegoing/gate-culinary-slice38.log`

Upstream at `ce2852db4b34af3ab1b9637cff0b327d4bb561d5` (scratch clone read, then deleted —
verified gone; no Java copied); the table was re-gated from `CulinaryGeneratorType`'s fields
(lines 51–122), not inherited from the slice-26 skim prose:

- **The block id is `industrialforegoing:mycelial_culinary`**: `getName()` returns
  `"culinary"`, and the lang ("Culinary Mycelial Generator"), block/item models and textures
  all say `mycelial_culinary`.
- **SLOT only.** `getInputs()` is `[Input.SLOT]` and `getTankInputPredicates()` is empty —
  no tank is declared by this tier, so the declared-keys check does not apply (there is no
  fuel fluid to declare).
- **Slot predicate FORM is effective food-component presence**: `(stack, slot) ->
  stack.getFoodProperties(null) != null` (line 66) — any item whose stack carries a
  `minecraft:food` component qualifies. Not an exact item, not a tag, not `calculate > 0`,
  not a path substring.
- **The fuel pair is computed per item**, not a fixed table (`calculate`, lines 109–113):
  food present -> `Pair.of(nutrition * 160, (int) (saturation * 80))`; food absent ->
  `Pair.of(0, 0)`. Cooked beef (nutrition 8, saturation 12.8) is `Pair.of(1280, 1024)`.
  One item is shrunk at burn start, **no crafting-remainder branch** (the pin's
  `item_crafting_remainder` surface is present but unused by this tier). Fallback
  `Pair.of(0, 80)`; slot size 64.
- `CulinaryGeneratorType.onTick` is **not overridden** (the interface default is a no-op) —
  no aura to scope out, stated here rather than carried as a deviation.
- `MycelialGeneratorTile` (shared): `powerGeneration` starts at 10, capacity and extracting
  both 100000, bar `ProgressBarComponent(30, 20, 0, 100)`; `MycelialGeneratorBlock`:
  `ofFullCopy(IRON_BLOCK)`, `RotationType.FOUR_WAY`, recipe `BBB/BCB/RMR` with `B` the
  `c:crops` tag, `C` cooked beef, `M` machine frame simple, `R` redstone — carried (phase K
  crafts it from wheat, which this package's declared `c:crops` contains; deviation 140).
- Pin surfaces per part at `11cd443` — effective food component via the stack's own
  `minecraft:food` patch value, nothing when the patch removes it, else
  `host.item_default_component(item, "minecraft:food")` (the fireworknet precedent, slice
  35), `ItemStack::shrink`, BE type, `block_energy`/`block_container`, four-way Part, tick
  Part, item carry, harness commands — all present. No `blocked(<symbol>)`. Slimey untouched
  (deviation 108).

### TDD, in order (red logs kept in `evidence/industrialforegoing/`)

- Pure rules (`src/culinary.rs`, `calculate`/`fuel_for`/`from_saved`/`can_start`/`tick`/
  `consume_fuel` bodies `todo!()`): `sdk-test-red-slice38.log` — **2 passed, 16 failed**
  (culinary-filtered forwarded run), every failure `not yet implemented`.

Green: **711 passed, 0 failed** (687 before + 18 pure + 5 glue + 1 carried-content test);
clippy 0 warnings; fmt clean on the forwarded re-check after the scoped-local apply that
followed the forwarded `fmt --check` failure (the logged diffs are in
`ladder-fmt-slice38.log`, the apply in `ladder-fmt-apply-slice38.log`, the clean re-check
in `ladder-fmt-slice38b.log`); `tools/verify_content.py` **691 content files OK** (680
before + 11 culinary files). `src/runtime.rs` is byte-identical.

### Ladder (forwarded first per step, BUILD_LOCAL unset — slice-37 bar kept)

| step | route | result |
|---|---|---|
| unit | forwarded `test` | 711 passed, 0 failed (`ladder-test-slice38.log`) |
| fmt | forwarded `fmt --check` failed (diffs logged); scoped-local apply; forwarded re-check clean | `ladder-fmt-slice38.log`, `ladder-fmt-apply-slice38.log`, `ladder-fmt-slice38b.log` — the only scoped-local ladder step besides the e2e game legs |
| clippy | forwarded `check` | 0 warnings (`ladder-clippy-slice38.log`) |
| package build ×2 | forwarded `build` | `BUILD2-CMP-IDENTICAL`, 742,179 B (`ladder-build-slice38.log`) |
| check | forwarded `check` | `industrialforegoing 0.2.37 (native-mod, format native-1/11cd4438/…/e59da90…, for 26.3)` (`ladder-check-slice38.log`) |
| fits | forwarded `check` | `11cd443  made for` by full hash (`ladder-fits-slice38.log`) |
| verify-sdk-package | local python | **1/1** (`ladder-verify-slice38.log`) |
| verify_content | local python | 691 content files OK (`ladder-verifycontent-slice38.log`) |
| launcher build | `launcher-game.sh build` | exit 0 (`ladder-launcher-slice38.log`); `libindustrialforegoing.so` carries `mycelial_culinary` (7 strings) and `Culinary Generator at` (2) |
| e2e (first attempts) | forwarded `e2e` | failed at the e2e step itself on the far box both legs (logged, `e2e-slice38-default-forwarded.log`, `e2e-slice38-culinary-forwarded.log`); the game legs below ran scoped-local under local slot leases via the launcher routes, as in slices 26–37 — the scoped-local e2e step this slice |

No other forwarded step failed. No `--locked` was used this slice (the forwarded test/clippy
steps ran `--offline` unlocked, slice 33's precedent, without a refusal).

### In game — phase FJ (same default run as FI, FH, FG, FF, EE, ED, EC, EB, EA, DZ, DY, DX, DW and every earlier leg)

Default (`evidence/industrialforegoing/repin-11cd443/e2e-slice38-default.log`), `PASS` +
`EXIT:0`:

```
  Culinary Generator at [584, 101, 0]: 1024/100000 FE, progress 1279/1280, rate 1024 FE/t, facing west, input minecraft:cooked_beef, t=17974
  items: 584, 101, 0 has the following block data: [{count: 1, Slot: 0b, id: "minecraft:cooked_beef"}]
  one operation: cooked_beef 2 -> 1, buffer 0 -> 1024 FE, progress 1279/1280
  Culinary Generator at [588, 101, 0]: 5000/100000 FE, progress 0/0, rate 80 FE/t, facing west, input minecraft:stone, t=18006
  items: 588, 101, 0 has the following block data: [{count: 3, Slot: 0b, id: "minecraft:stone"}]
  non-fuel slot: buffer and slot untouched, fallback rate 80 FE/t
  empty slot: buffer and slot untouched, fallback rate 80 FE/t
```

The saved slot is read back with `data get block … Items` in the leg (cooked_beef 2 -> 1).
FI stayed green in the same run (`iron_ingot 2 -> 1, meat 1000 -> 750 mB, buffer 0 -> 200
FE, progress 399/400`) and FH likewise (`crimson_fungus 2 -> 1, buffer 0 -> 20 FE, progress
199/200`), as did FG (`firework_rocket 2 -> 1, buffer 0 -> 60 FE, progress 79/80`), FF, EE,
ED, EC, EB, EA, DZ, DY, DX (`lava 1000 -> 750 mB, buffer 0 -> 50 FE, progress 499/500`) and
DW. The FJ insertion was appended after FI and the FI/FH neighbours re-verified present and
green in the same run (the crimed/meatallurgic insertion lesson); the shaped recipe crafts
in phase K (`mycelial_culinary x1` from five wheat, a cooked beef, the simple frame and
redstone, consuming every ingredient). One earlier default attempt is kept as
`e2e-slice38-default-flake-launcher.log`: another session rebuilt the launcher exports
mid-run and one `ctl` call found `horizon-ctl` momentarily missing — environmental, the
orange lens recolour had already passed; the canonical log above is the re-run on unchanged
bytes.

Counterfactual: `SELFTEST=culinary` inverts FJ's expected buffer rise to 1025 FE —
`FAIL: the buffer one generating tick raises (the artefacts 1024 FE/t cooked-beef rate) is
1024, expected 1025` directly above `EXIT:1`
(`e2e-slice38-selftest-culinary.log`), the FAIL verdict directly above `EXIT:1` (the audit
slice's `fail()` ordering preserved untouched; phase-O's `info()` delegation in `bar()`
kept).

### Coverage added by this slice

| family | state |
|---|---|
| `mycelial_culinary` (block + item) | `tested` — FJ places it from its item facing its placer and reads it back; phase K crafts it |
| `subfacing` four-way placement Part | `tested` — FJ: `facing west` |
| 100,000 FE extract-only buffer (receive 0) | `tested` — FJ reads 0 → 1024 FE; the declaration is unit-tested (`the_buffer_only_extracts`) |
| one-slot food container, predicate effective `minecraft:food` presence | `tested` — FJ cooked-beef leg consumes one of two (saved `Items` read back); the stone leg leaves stone ×3 and the buffer untouched; a food's own patch/removal is unit-tested through the glue's component read |
| burn start: one food for its computed `Pair.of(nutrition * 160, (int) (saturation * 80))` | `tested` — FJ primed tick reads progress 1279/1280 at rate 1024, slot 1; bread/apple/truncation rows and the zero-nutrition admission `unit-tested`; the cooked beef's full 1280-tick burn is bounded by the smart gate (1,310,720 FE of burn against a 100,000 FE buffer) and unit-tested at small rows |
| shrink-only consumption (no crafting remainder) | `tested` — upstream shrinks by one with no remainder branch; the glue's `stack.shrink(1)` is the whole consumption rule |
| smart gate (full buffer pauses, no fuel taken) | `unit-tested` (`a_full_buffer_pauses_mid_burn_without_generating`, `a_full_buffer_at_burn_start_consumes_no_fuel`) |
| idle-bar reset and failed-start fallback rate 80 | `tested` — FJ non-fuel and empty boxes: buffer and slot untouched, rate 80, progress 0/0 |
| the shaped recipe `BBB/BCB/RMR` | `tested` — phase K crafts `mycelial_culinary x1` from five wheat, a cooked beef, `#industrialforegoing:machine_frame/simple` and redstone, consuming every ingredient; the `c:crops` member scope is deviation 140 |
| `onTick` | none upstream — `CulinaryGeneratorType` does not override the interface's no-op default (gate log); nothing to port, no deviation |
| neighbour FE push (`GeneratorTile.serverTick`) | `not ported` — deviation 139 (as 105/110/112/114/117/120/123/125/128/131/134/136) |
| augments on the generator | `not ported` — deviation 106 (none upstream) |
| the other three mycelial tiers | `not ported` — gap 9 narrowed to them (Potion, Disenchantment, and Slimey on deviation 108) |
| GUI screen, JEI/EMI listing, `MycelialDataManager` bookkeeping | `not ported` — gap 1 / deviation 107; the readout is the harness command |

### Deviations and gaps this slice adds

138. **The food predicate is enforced at burn start.** As deviations
    109/111/113/116/119/121/124/127/130/133/135: upstream's literal
    `getTimeAndPowerGeneration` shrinks any stacked slot item and returns `calculate`'s pair
    — for a bypassed non-food that is a shrink for `Pair.of(0, 0)`. This port instead
    requires a present effective `minecraft:food` component (`Machine::can_start`), so a
    bypassed non-food is left in the slot and the failed start takes the `Pair.of(0, 80)`
    fallback — buffer, slot and bar differ from the literal upstream eat for the bypassed
    case, which no normal play can reach (the slot filter refuses a component-less stack).
    A present component still admits at nutrition 0, exactly as upstream computes it. A
    user notices nothing in normal play.
139. **No neighbour FE push.** As deviations 105/110/112/114/117/120/123/125/128/131/134/136:
    the buffer is declared extract-only on every face but the tick does not push into
    neighbouring storages.
140. **The `c:crops` tag is this package's declaration.** 26.3 ships no `c` tags, so the
    shaped recipe's outer ring reads the parent `c:crops` tag this slice declares (the
    nine vanilla crops: wheat, carrot, potato, beetroot, melon slice, pumpkin, sugar cane,
    cocoa beans, nether wart); another mod's crops are not in it — the candidate-enumeration
    limit of deviation 122, the c:ingots pattern of slice 37.

### The package

| | |
|---|---|
| version | `0.2.37` |
| pin | `native-mod`, format `native-1/11cd4438f756aa5ed1fb90802dfde0cf7a9e38be/e59da9094f0c2fdda6c627fe9eff22dec6a906f0`, for 26.3 |
| size | **742,179 B**, 763 entries, no packed `Cargo.lock` |
| SHA-256 | `f54505354281257c8b53a7d386a7dc270643628dc0a2ab3f38fe8fc485db1ba6` (two clean-lock builds `cmp`-identical) |

### The changelog for the 0.2.37 update

> Adds the **Culinary Mycelial Generator** (`industrialforegoing:mycelial_culinary`), the
> third of the mycelial tiers: a four-way generator with a 100,000 FE buffer it fills
> (nothing may be pushed into it) and one food slot. Any item carrying a `minecraft:food`
> component qualifies; a burn shrinks one item and generates for `nutrition * 160` ticks at
> `(int) (saturation * 80)` FE a tick — a cooked beef burns 1,280 ticks at 1,024 FE/t;
> upstream takes no crafting remainder. Proven in game: seeded with two cooked beef and a
> primed full bar, one tick shows the saved slot at one beef, the buffer at exactly 1,024 FE
> and the bar at 1279 of 1280; a stone in the slot or an empty slot leaves buffer and slot
> untouched at the 80 FE/t fallback rate. The block also crafts: five wheat, a cooked beef,
> the simple machine frame and redstone. `src/runtime.rs` is unchanged, byte for byte; the
> new pure rules live in `src/culinary.rs` and the glue in `src/culinarynet.rs`.
> Publishable: yes — but nothing was published here; appending 0.2.37 to the retained MR
> is the orchestrator's step (0.2.36 was just published as PR #2125).

Skills: superpowers/using-superpowers,writing-plans,test-driven-development,systematic-debugging,verification-before-completion; BeautifulRust/rust-best-practices,rust-review,rust-port (slice 38 — the culinary mycelial generator: `writing-plans` for the FJ phase and the pure/glue split cloned from firework's computed-component shape and crimed's slot surfaces with the numbers re-gated; `test-driven-development` for the 16 red pure rules (`2 passed, 16 failed`, every failure `not yet implemented`) before any implementation; `systematic-debugging` for the forwarded `fmt --check` failure, the forwarded e2e failures (each logged, each the only scoped-local retry for its exact step), the re-gating of the skim's culinary row against the fields at `ce2852db` (SLOT-only computed tier: effective `minecraft:food` presence, `Pair.of(nutrition * 160, (int) (saturation * 80))`, no remainder branch, no `onTick` override, no tank so no declared-keys check), for the launcher-export rebuild that voided one default attempt (kept as a named flake log, canonical leg re-run on unchanged bytes), and for the parent `c:crops` tag this package now declares (26.3 ships no c tags); `verification-before-completion` for every claim — fresh forwarded ladder steps, `cmp`-identical rebuilds, both `EXIT:` lines quoted from today's logs; `rust-best-practices` for the thirty-second pure module and its glue; `rust-review` for the gate audit (per-part pin surfaces, fields-not-comments, the enforced food predicate recorded as deviation 138); `rust-port` for reading the Java behaviour into a pure Rust model without translating it — clean-room, so `rust-best-practices` governed the code)

## Slice 39 — the Potion Mycelial Generator (0.2.38, 2026-12-14, SDK 11cd443)

**The slice: gap 9's potion tier** — the fourth of the sixteen mycelial tiers in
`IMycelialGeneratorType.TYPES`, landing after culinary (slice 38). Tier **machines**: one
block entity, an extract-only FE buffer it fills, a one-slot potion container, a server tick
and a four-way placement Part — the **SLOT-only computed** tier, not dual-input and not tank.

### Gate first (fields, not comments) — `evidence/industrialforegoing/gate-potion-slice39.log`

Upstream at `ce2852db4b34af3ab1b9637cff0b327d4bb561d5` (scratch clone read, then deleted —
verified gone; no Java copied); the table was re-gated from `PotionGeneratorType`'s fields
(lines 51–138), not inherited from the slice-26 skim prose:

- **The block id is `industrialforegoing:mycelial_potion`**: `getName()` returns
  `"potion"`, and the lang ("Potion Mycelial Generator"), block/item models and textures
  all say `mycelial_potion`.
- **SLOT only.** `getInputs()` is `[Input.SLOT]` and `getTankInputPredicates()` is empty —
  no tank is declared by this tier, so the declared-keys check does not apply (there is no
  fuel fluid to declare).
- **Slot predicate FORM is the item class**: `(stack, slot) ->
  stack.getItem() instanceof PotionItem` (line 63) — the drink, splash and lingering
  potion items (`minecraft:potion`, `minecraft:splash_potion`,
  `minecraft:lingering_potion`; a tipped arrow is no `PotionItem` and is excluded). Not
  component presence, not a tag, not `calculate > 0`, not a path substring.
- **The fuel pair is computed per stack** (`calculate`, lines 117–129): `duration = 80 +
  sum of getAllEffects durations`; `amplifier = 1 + sum of getAllEffects amplifiers`;
  `rate = (int) (pow(amplifier, powValue) * 10)` with powValue 2 (drink), 2.5
  (`ThrowablePotionItem`, splash) or 3 (`LingeringPotionItem`, tested second and
  overwriting). A strong-strength drink potion (strength, 1800 ticks, amplifier 1) is
  `Pair.of(1880, 40)`. There is no mod-API host surface resolving a potion id to its
  effects (grep of the 11cd443 SDK crates), so the brewed row comes from the vanilla 26.3
  table embedded in the pure module (the pin's own `horizon-client-core` potions table,
  duration/amplifier sums per potion); custom effects are read from the stack's effective
  `minecraft:potion_contents` component.
- **Remainder branch is stack-dependent** (lines 81–85): count 1 replaces the slot with a
  fresh `minecraft:glass_bottle`; count above 1 shrinks by one. A hardcoded glass-bottle
  replacement, not the crafting-remainder API. `getSlotSize()` is 1 — the first tier whose
  slot limit is 1 — so normal play always takes the glass-bottle branch. Fallback
  `Pair.of(0, 80)`.
- `PotionGeneratorType.onTick` is **not overridden** (the interface default is a no-op) —
  no aura to scope out, stated here rather than carried as a deviation.
- `MycelialGeneratorTile` (shared): `powerGeneration` starts at 10, capacity and extracting
  both 100000, bar `ProgressBarComponent(30, 20, 0, 100)`; `MycelialGeneratorBlock`:
  `ofFullCopy(IRON_BLOCK)`, `RotationType.FOUR_WAY`, recipe `BBB/BCB/RMR` with `B` nether
  wart, `C` a brewing stand, `M` machine frame advanced, `R` redstone — carried (phase K
  crafts it; the advanced frame ships in this package since slice 4).
- Pin surfaces per part at `11cd443` — item identity through
  `host.item_key(Identifier::parse(..))` against the three potion ids (the fireworknet
  precedent), the effective `minecraft:potion_contents` component exactly as culinary
  reads `minecraft:food`, `ItemStack::of`/`shrink`/`count` for the remainder branches, BE
  type, `block_energy`/`block_container`, four-way Part, tick Part, item carry, harness
  commands — all present. No `blocked(<symbol>)`. Slimey untouched (deviation 108).

### TDD, in order (red logs kept in `evidence/industrialforegoing/`)

- Pure rules (`src/potion.rs`, `calculate`/`fuel_for`/`kind_for`/`pow_value`/
  `remainder_for`/`vanilla_sums`/`from_saved`/`can_start`/`tick`/`consume_fuel` bodies
  `todo!()`, forwarded filtered run): `sdk-test-red-slice39.log` — **2 passed, 21 failed**,
  every failure `not yet implemented`.

Green: **740 passed, 0 failed** (711 before + 23 pure + 5 glue + 1 carried-content test);
clippy 0 warnings; fmt clean on the forwarded re-check after the scoped-local apply that
followed the forwarded `fmt --check` failure (the logged diffs are in
`ladder-fmt-slice39.log`, the apply in `ladder-fmt-apply-slice39.log`, the clean re-check
in `ladder-fmt-slice39b.log`); `tools/verify_content.py` **701 content files OK** (691
before + 10 potion files). `src/runtime.rs` is byte-identical.

### Ladder (forwarded first per step, BUILD_LOCAL unset — slice-38 bar kept)

Queue state when measured (2026-12-14, `build-slot.sh status`/`doctor`): local slots
saturated (5/5 running, 7–14 waiting, load 18–24 on 12 cores), so every compile step
forwarded to the remote runner's own slots; the only scoped-local steps are the fmt apply
after its logged forwarded failure and the e2e game legs after their logged forwarded
failure — the two precedents of slices 26–38, each re-earned this slice.

| step | route | result |
|---|---|---|
| unit | forwarded `test` | 740 passed, 0 failed (`ladder-test-slice39.log`) |
| fmt | forwarded `fmt --check` failed (diffs logged); scoped-local apply; forwarded re-check clean | `ladder-fmt-slice39.log`, `ladder-fmt-apply-slice39.log`, `ladder-fmt-slice39b.log` — the only scoped-local ladder step besides the e2e game legs |
| clippy | forwarded `check` | 0 warnings (`ladder-clippy-slice39.log`) |
| package build ×2 | forwarded `build` | `BUILD2-CMP-IDENTICAL`, 760,256 B (`ladder-build-slice39.log`) |
| check | forwarded `check` | `industrialforegoing 0.2.38 (native-mod, format native-1/11cd4438/…/e59da90…, for 26.3)` (`ladder-check-slice39.log`) |
| fits | forwarded `check` | `11cd443  made for` by full hash (`ladder-fits-slice39.log`) |
| verify-sdk-package | local python | **1/1** (`ladder-verify-slice39.log`) |
| verify_content | local python | 701 content files OK (`ladder-verifycontent-slice39.log`) |
| launcher build | `launcher-game.sh build` at the briefed pin | exit 0 (`ladder-launcher-slice39.log`); `libindustrialforegoing.so` carries `mycelial_potion` (7 strings) and `Potion Generator at` (2). The campaign launcher script now refuses this in-flight 11cd443 pin outright (its SDK_PIN moved to 7ec3f5b with the 2026-12-14 repin), so the build ran a scratch copy of the script with only the pin line at `11cd443` (copy under `ports/tools/`, deleted after; the original untouched) — the game is the briefed pin's prebuilt nightly with this package compiled in |
| e2e (first attempts) | forwarded `e2e` | failed at the e2e step itself on the far box both legs (logged, `e2e-slice39-default-forwarded.log`); the game legs below ran scoped-local under local slot leases via the launcher routes, as in slices 26–38 |

No other forwarded step failed. No `--locked` was used this slice (the forwarded
test/clippy steps ran `--offline` unlocked, slice 33's precedent, without a refusal).

### In game — phase FK (same default run as FJ, FI, FH, FG, FF, EE, ED, EC, EB, EA, DZ, DY, DX, DW and every earlier leg)

Default (`evidence/industrialforegoing/repin-11cd443/e2e-slice39-default.log`), `PASS` +
`EXIT:0`:

```
  Potion Generator at [596, 101, 0]: 40/100000 FE, progress 1879/1880, rate 40 FE/t, facing west, input minecraft:glass_bottle, t=18400
  items: 596, 101, 0 has the following block data: [{count: 1, Slot: 0b, id: "minecraft:glass_bottle"}]
  one operation: strong_strength potion x1 -> glass_bottle x1 (remainder), buffer 0 -> 40 FE, progress 1879/1880
  seeded pair items: 600, 101, 0 has the following block data: [{components: {"minecraft:potion_contents": {potion: "minecraft:strong_strength"}}, count: 2, Slot: 0b, id: "minecraft:potion"}]
  items: 600, 101, 0 has the following block data: [{components: {"minecraft:potion_contents": {potion: "minecraft:strong_strength"}}, count: 1, Slot: 0b, id: "minecraft:potion"}]
  paired operation: strong_strength potion 2 -> 1 (shrink branch), buffer 0 -> 40 FE, progress 1879/1880
  Potion Generator at [604, 101, 0]: 5000/100000 FE, progress 0/0, rate 80 FE/t, facing west, input minecraft:stone, t=18457
  items: 604, 101, 0 has the following block data: [{count: 3, Slot: 0b, id: "minecraft:stone"}]
  non-fuel slot: buffer and slot untouched, fallback rate 80 FE/t
  empty slot: buffer and slot untouched, fallback rate 80 FE/t
```

Parsing is from the `info` line (`parse_potion.py`) plus `data get block … Items`
readbacks, exactly as briefed: seed a strong-strength potion, primed full bar under
tick freeze, one stepped tick, buffer +40 FE exact, bar 1879/1880 at rate 40 — box A
(count 1) leaves one glass bottle (the remainder branch), box B (a pair merged in by
`data merge block`, because `item replace` refuses count 2 above the potion's max
stack 1) shrinks 2 -> 1 at the same pair; non-potion stone ×3 and empty slot all
untouched at the exact 80 FE/t fallback. The shaped recipe crafts in phase K
(`mycelial_potion x1` from five nether wart, a brewing stand, the advanced frame and
redstone, every ingredient consumed).

FJ in the same run stayed green (`cooked_beef 2 -> 1, buffer 0 -> 1024 FE, progress
1279/1280`) and FI likewise (`iron_ingot 2 -> 1, meat 1000 -> 750 mB, buffer 0 -> 200
FE, progress 399/400`), as did FH (`crimson_fungus 2 -> 1, buffer 0 -> 20 FE, progress
199/200`), FG (`firework_rocket 2 -> 1, buffer 0 -> 60 FE, progress 79/80`), FF, EE,
ED, EC, EB, EA, DZ, DY, DX (`lava 1000 -> 750 mB, buffer 0 -> 50 FE, progress
499/500`) and DW. The FK insertion was appended after FJ and the FJ/FI neighbours
re-verified present and green in the same run (the crimed/meatallurgic insertion
lesson). Harness hardening this slice, assertions unchanged: the plant sower's
powered-miss and uncharged legs now read under tick freeze with one stepped tick
(the generator pattern) — unfrozen, a second powered miss lands ~17 ticks after
the first, inside one slow info roundtrip under campaign load (measured FE 9960,
not 9980, across five named flake logs); and `parse_potion.py`'s slot reader takes
the entry brace still open at `Slot` (a potion's nested `components` compound
broke nearest-brace matching). Several default attempts are kept as named flake
logs (`e2e-slice39-default-flake-phasec*.log`, `-flake-aim.log`,
`-flake-sower*.log`, `-flake-launch.log`): phases A–C and the sower legs race
chat/console ordering and cooldown windows when five other games share the box
(load 18–24 measured); no assertion was weakened and the canonical log above is
the re-run on unchanged game bytes.

Counterfactual (`SELFTEST=potion`, `e2e-slice39-selftest-potion.log`),
fail-capable with the verdict directly above `EXIT:1` (`fail()` ordering preserved
untouched; phase-O `info()` delegation in `bar()` kept):

```
FAIL: the buffer one generating tick raises (the artefacts 40 FE/t strong-strength rate) is 40, expected 41
EXIT:1
```

### Coverage added by this slice

| family | state |
|---|---|
| `mycelial_potion` (block + item) | `tested` — FK places it from its item facing its placer and reads it back; phase K crafts it |
| `subfacing` four-way placement Part | `tested` — FK: `facing west` |
| 100,000 FE extract-only buffer (receive 0) | `tested` — FK reads 0 → 40 FE; the declaration is unit-tested (`the_buffer_only_extracts`) |
| one-slot potion container, predicate item-class `instanceof PotionItem` | `tested` — FK strong-strength leg consumes the potion (glass-bottle remainder read back); the stone leg leaves stone ×3 and the buffer untouched; splash/lingering/tipped-arrow rows are unit-tested through `kind_for` |
| burn start: one potion for its computed `Pair.of(80 + durations, (int) (pow(1 + amplifiers, pow) * 10))` | `tested` — FK primed ticks read progress 1879/1880 at rate 40 for both remainder branches; splash (56) and lingering (80) exponents, turtle-master sums, custom-effect addition and truncation are `unit-tested`; the full 1880-tick burn is bounded by the smart gate (75,200 FE of burn against a 100,000 FE buffer) and unit-tested at small rows |
| remainder branches: count 1 → glass bottle, deeper → shrink | `tested` — FK box A saved slot is `minecraft:glass_bottle|1`; box B saved slot shrinks `minecraft:potion|2 -> |1` (seeded by `data merge block` under freeze: `item replace` refuses count 2 above the potion's max stack 1; probe log `probe-potion-datamerge-slice39.log`) |
| smart gate (full buffer pauses, no fuel taken) | `unit-tested` (`a_full_buffer_pauses_mid_burn_without_generating`, `a_full_buffer_at_burn_start_consumes_no_fuel`) |
| idle-bar reset and failed-start fallback rate 80 | `tested` — FK non-fuel and empty boxes: buffer and slot untouched, rate 80, progress 0/0 |
| the shaped recipe `BBB/BCB/RMR` | `tested` — phase K crafts `mycelial_potion x1` from five nether wart, a brewing stand, `#industrialforegoing:machine_frame/advanced` and redstone, consuming every ingredient |
| `onTick` | none upstream — `PotionGeneratorType` does not override the interface's no-op default (gate log); nothing to port, no deviation |
| neighbour FE push (`GeneratorTile.serverTick`) | `not ported` — deviation 142 (as 105/110/112/114/117/120/123/125/128/131/134/136/139) |
| augments on the generator | `not ported` — deviation 106 (none upstream) |
| brewed potions outside the vanilla table | `not ported` — deviation 143 (unknown potion id contributes no brewed effects; custom effects still count) |
| the other two mycelial tiers | `not ported` — gap 9 narrowed to them (Disenchantment, and Slimey on deviation 108) |
| GUI screen, JEI/EMI listing, `MycelialDataManager` bookkeeping | `not ported` — gap 1 / deviation 107; the readout is the harness command |

### Deviations and gaps this slice adds

141. **The potion-item predicate is enforced at burn start.** Upstream's `canStart`
    (lines 72–74) already tests the predicate, so in the normal bar flow a non-potion
    never starts a burn and this port's untouched fallback matches. But
    `getTimeAndPowerGeneration`'s literal guard (line 78) tests only the count: a
    bypassed non-potion stacked in the slot at a full bar would be eaten
    (replaced/shrunk) and `calculate` would dereference its absent potion contents.
    This port instead requires a potion item class (`kind_for` is `Some`), so a bypassed
    non-potion is left in the slot and the failed start takes the `Pair.of(0, 80)`
    fallback — buffer, slot and bar differ from the literal upstream eat for the bypassed
    case, which no normal play can reach (the slot filter refuses a non-potion stack).
    The same bypass-only difference covers a potion whose contents a command patch
    removed: this port reads the empty-contents row (80 ticks at 10 FE/t) where upstream
    would dereference null. As deviations 109/111/113/116/119/121/124/127/130/133/135/138.
142. **No neighbour FE push.** As deviations 105/110/112/114/117/120/123/125/128/131/134/136/139:
    the buffer is declared extract-only on every face but the tick does not push into
    neighbouring storages.
143. **Brewed potion rows come from an embedded vanilla table.** The pin has no mod-API
    surface resolving a potion id to its effects, so `calculate`'s brewed sums are the
    vanilla 26.3 table embedded in `src/potion.rs` (the pin's own potions table;
    duration/amplifier sums only). A potion id outside that table — a command-crafted
    `potion_contents` naming a modded or invented potion — contributes no brewed effects
    (its custom effects still count), where upstream NeoForge would resolve the registry
    potion's effects. Vanilla brewed potions, the normal play case, are exact.

### The package

| | |
|---|---|
| version | `0.2.38` |
| pin | `native-mod`, format `native-1/11cd4438f756aa5ed1fb90802dfde0cf7a9e38be/e59da9094f0c2fdda6c627fe9eff22dec6a906f0`, for 26.3 |
| size | **760,256 B**, 775 entries, no packed `Cargo.lock` |
| SHA-256 | `95a5f79581589dda1f85e2eb94b3b9bb8425a855e53587fcd4956963e3bb8663` (two clean-lock builds `cmp`-identical) |

### The changelog for the 0.2.38 update

> Adds the **Potion Mycelial Generator** (`industrialforegoing:mycelial_potion`), the
> fourth of the mycelial tiers: a four-way generator with a 100,000 FE buffer it fills
> (nothing may be pushed into it) and one potion slot. Any potion item qualifies (drink,
> splash or lingering); a burn lasts 80 ticks plus its effects' durations at
> `(int) (pow(1 + amplifiers, 2 / 2.5 / 3) * 10)` FE a tick — a strong-strength drink
> potion burns 1,880 ticks at 40 FE/t, leaving a glass bottle behind when the slot held
> one potion and shrinking a deeper stack by one. Proven in game: seeded with a
> strong-strength potion and a primed full bar, one tick shows the saved slot at one
> glass bottle (a seeded pair at one potion), the buffer at exactly 40 FE and the bar at
> 1879 of 1880; a stone in the slot or an empty slot leaves buffer and slot untouched at
> the 80 FE/t fallback rate. The block also crafts: five nether wart, a brewing stand,
> the advanced machine frame and redstone. `src/runtime.rs` is unchanged, byte for byte;
> the new pure rules live in `src/potion.rs` and the glue in `src/potionnet.rs`.
> Publishable: yes — but nothing was published here; appending 0.2.38 to the retained MR
> is the orchestrator's step.

Skills: superpowers/using-superpowers,writing-plans,test-driven-development,systematic-debugging,verification-before-completion; BeautifulRust/rust-best-practices,rust-review,rust-port (slice 39 — the potion mycelial generator: `writing-plans` for the FK phase and the pure/glue split cloned from culinary's computed-component shape with the numbers re-gated; `test-driven-development` for the 21 red pure rules (`2 passed, 21 failed`, every failure `not yet implemented`) before any implementation; `systematic-debugging` for the forwarded `fmt --check` failure, the forwarded e2e failure (logged, the only scoped-local retry for that exact step), the re-gating of the skim's potion row against the fields at `ce2852db` (SLOT-only computed tier: `instanceof PotionItem` predicate, the `pow(amplifier, powValue)` pair, the count-1 glass-bottle remainder branch, slot size 1, no `onTick`, no tank so no declared-keys check), for the pair-seeding probe (`item replace` refuses count 2 above max stack 1; `data merge block` seeds the pair, measured), for the launcher script's pin refusal at 11cd443 (scratch copy at the briefed pin, original untouched), and for the phase-C source-count flakes under load 18–24 (named flake logs kept, assertion unchanged, canonical leg re-run); `verification-before-completion` for every claim — fresh forwarded ladder steps, `cmp`-identical rebuilds, both `EXIT:` lines quoted from today's logs; `rust-best-practices` for the thirty-ninth pure module and its glue; `rust-review` for the gate audit (per-part pin surfaces, fields-not-comments, the enforced predicate and the embedded vanilla table recorded as deviations 141/143); `rust-port` for reading the Java behaviour into a pure Rust model without translating it — clean-room, so `rust-best-practices` governed the code)

## Slice 40 — recut at 7ec3f5b, then the Disenchantment Mycelial Generator (0.2.39, 2026-12-14, SDK 7ec3f5b)

### Recut first (record) — `evidence/industrialforegoing/repin-7ec3f5b-slice40/`

The frozen 0.2.38 package (760,256 B, sha256 `95a5f795…8663`, 740 tests @11cd443) was
re-cut at the campaign pin **`7ec3f5b46c2cd06bff377e8080bffef3e7edff19`** before any new
behaviour, per the brief's express first step:

- **Audit first** (`repin-audit-slice40.log`): all **825** frozen `uses.json` entries
  present with identical hashes at 7ec3f5b; **0 removals** in every surface section
  (hooks 819→854, handles 1,930→2,031, types 1,834→1,934, traits 231→244, functions
  68→70); the enumerated breaking subset (`entity_inside`, `living_breathe`,
  `server_list_ping`, `Block.scaffolding_collision`, `GeneralEntityCategory`,
  `SceneBlock.light`, `SpecialModelPart.item_transform`) has no uses hits. Verdict:
  runtime carry-over.
- **Manifest flip**: `[native] horizon` 11cd443… → 7ec3f5b… in `horizon-mod.toml`
  (mixins `e59da909…` unchanged); version stayed 0.2.38 for the recut proof; stale
  `.horizon/sdk` deleted.
- **Routes** (local queue saturated 5/5 with 9 waiting, load ~7; compiles forwarded):
  forwarded build EXIT:0 (recut package 760,430 B, sha256 `1a15d06c…990dce`); forwarded
  test #1 EXIT:101 (SDK absent after the pin flip — logged exact-step failure);
  scoped-local build EXIT:0 byte-identical (SDK fetched into the port tree — the pull
  never brings api crates back, so this is the one seed the forwarded steps need);
  forwarded test **740 passed, 0 failed** at the new pin with **zero source
  adaptations** (`src/` untouched by the recut).
- **Legs on recut bytes**: launcher forwarded attempt EXIT:127 (logged), then the
  pinbuilt override build (`HORIZON_LAUNCHER_OVERRIDE=…/launcher-pinbuilt-7ec3f5b/…`,
  native-7ec3f5b-48f6fd94610f); forwarded e2e attempt EXIT:127 (logged); scoped-local
  default leg **PASS + EXIT:0** with FK potion (glass-bottle remainder, 40 FE,
  1879/1880), FJ culinary (1024 FE, 1279/1280) and FI meatallurgic (200 FE, meat
  1000→750 mB, 399/400) green in the same run (`e2e-recut-default-slice40.log`).

### The slice: gap 9's disenchantment tier

**The slice: gap 9's disenchantment tier** — the fifth of the sixteen mycelial tiers in
`IMycelialGeneratorType.TYPES`, landing after potion (slice 39) at the new pin. Tier
**machines**: one block entity, an extract-only FE buffer it fills, two one-slot
inventories (an enchanted fuel slot and an output slot), a server tick and a four-way
placement Part — the **dual-SLOT computed** tier: neither single-slot nor tank.

### Gate first (fields, not comments) — `evidence/industrialforegoing/gate-disenchantment-slice40.log`

Upstream at `ce2852db4b34af3ab1b9637cff0b327d4bb561d5` (scratch clone read, then deleted —
verified gone; no Java copied); the table was re-gated from
`DisenchantmentGeneratorType`'s fields (lines 51–142), not inherited from the slice-26
skim prose:

- **The block id is `industrialforegoing:mycelial_disenchantment`**: `getName()` returns
  `"disenchantment"`, and the lang ("Disenchantment Mycelial Generator"), block/item
  models and textures all say `mycelial_disenchantment`.
- **Dual SLOT, no tank.** `getInputs()` is `[Input.SLOT, Input.SLOT]` and
  `getTankInputPredicates()` is empty — no tank is declared by this tier, so the
  declared-keys check does not apply (there is no fuel fluid to declare); the tile
  builds two one-slot inventory components.
- **Slot predicates**: slot 0 `(stack, i) -> stack.isEnchanted() || stack.getItem()
  instanceof EnchantedBookItem`; slot 1 `(stack, i) -> false` — output-only, and
  `canStart` requires it **empty** (lines 72–74). Not component presence alone (the book
  class admits unenchanted), not a tag, not `calculate > 0`, not a path substring.
- **Burn start** (lines 79–86): slot 0's whole stack is copied for `calculate`, slot 0
  is set EMPTY whatever its count, and slot 1 receives a fresh plain stack — a
  `minecraft:book` for an enchanted book, else a fresh count-1 stack of the fuel item
  (no components, no damage). Fallback `Pair.of(0, 80)`; slot size 1 (both slots).
- **The fuel pair is computed per stack** (`calculate`, lines 122–133): component type
  via `EnchantmentHelper.getComponentType` (stored enchantments for a book,
  enchantments otherwise); `rarity = Σ (14 − weight)` over its entries, `level = Σ
  (level / maxLevel)`; `Pair.of(rarity * 80, (int) (160 * level))`. A Sharpness V sword
  (weight 10, max 5 in the 26.3 data) is `Pair.of(320, 160)`. There is no mod-API host
  surface returning an enchantment's definition weight/max level, so those rows come
  from the vanilla 26.3 table embedded in the pure module (the prepared
  `data/minecraft/enchantment/*.json` files, 43 rows); the entries themselves are read
  at runtime from the stack's effective component — the potion deviation-143 shape.
- `DisenchantmentGeneratorType.onTick` is **not overridden** (the interface default is
  a no-op) — no aura to scope out, stated here rather than carried as a deviation.
- `MycelialGeneratorTile` (shared): `powerGeneration` starts at 10, capacity and
  extracting both 100000, bar `ProgressBarComponent(30, 20, 0, 100)`;
  `MycelialGeneratorBlock`: `ofFullCopy(IRON_BLOCK)`, `RotationType.FOUR_WAY`, recipe
  `BBB/BCB/RMR` with `B` book, `C` grindstone, `M` machine frame advanced, `R` redstone
  — carried (phase K crafts it; the advanced frame ships since slice 4).
- Pin surfaces per part at `7ec3f5b` — effective enchantments/stored-enchantments
  component via the stack patch / removal / `host.item_default_component` (the
  potion/culinary precedent), the book class as its one vanilla id, `ItemStack::of`
  for both output branches, BE type, `block_energy`/`block_container` (inputs [0],
  outputs [1], faces [0,1]), four-way Part, tick Part with the dual AND-guard
  (meatallurgic precedent), item carry, harness commands — all present. No
  `blocked(<symbol>)`. Slimey untouched (deviation 108).

### TDD, in order (red logs kept in `evidence/industrialforegoing/`)

- Pure rules (`src/disenchant.rs`, `calculate`/`fuel_for`/`vanilla_row`/`from_saved`/
  `can_start`/`tick`/`consume_fuel` bodies `todo!()`): `sdk-test-red-slice40.log` —
  **2 passed, 20 failed** (disenchant-filtered forwarded run), every failure
  `not yet implemented`.

Green: **768 passed, 0 failed** (740 before + 22 pure + 5 glue + 1 carried-content test);
clippy 0 warnings (one `unnecessary_map_or` finding fixed to `is_none_or` on the first
clippy pass); fmt clean on the forwarded re-check after the scoped-local apply that
followed the forwarded `fmt --check` failure (the logged diffs are in
`ladder-fmt-slice40.log`, the apply in `ladder-fmt-apply-slice40.log`, the clean
re-check in `ladder-fmt-slice40b.log`); `tools/verify_content.py` **711 content files
OK** (701 before + 10 disenchantment files). `src/runtime.rs` is byte-identical; the
recut itself needed no source change.

### Ladder (forwarded first per step, BUILD_LOCAL unset — slice-39 bar kept)

Queue state when measured (2026-12-14, `build-slot.sh status`/`doctor`): local slots
saturated (5/5 running other ports' e2e games, 9–18 waiting, load ~7), so every compile
step forwarded to the remote runner's own slots. Scoped-local used only for: the SDK
seed build after the forwarded test's logged SDK-absent failure, the fmt apply after
its logged forwarded failure, and the launcher/e2e proof legs (forwarded attempts
logged EXIT:127 each, then the pinbuilt-override launcher route) — each re-earned this
slice, none inherited.

| step | route | result |
|---|---|---|
| unit | forwarded `test` | 768 passed, 0 failed (`ladder-test-slice40.log`) |
| fmt | forwarded `fmt --check` failed (diffs logged); scoped-local apply; forwarded re-check clean | `ladder-fmt-slice40.log`, `ladder-fmt-apply-slice40.log`, `ladder-fmt-slice40b.log` |
| clippy | forwarded `check` | 0 warnings (`ladder-clippy-slice40.log`; first pass one `unnecessary_map_or`, fixed) |
| package build ×2 | forwarded `build` | `BUILD2-CMP-IDENTICAL`, 777,537 B (`ladder-build-slice40.log`) |
| check | forwarded `check` | `industrialforegoing 0.2.39 (native-mod, format native-1/7ec3f5b…/e59da90…, for 26.3)` (`ladder-check-slice40.log`) |
| fits | forwarded `check` | `7ec3f5b  made for` by full hash (`ladder-fits-slice40.log`) |
| verify-sdk-package | local python | **1/1** (`ladder-verify-slice40.log`) |
| verify_content | local python | 711 content files OK (`ladder-verifycontent-slice40.log`) |
| launcher build | forwarded attempt EXIT:127 (logged); scoped-local with `HORIZON_LAUNCHER_OVERRIDE` pinbuilt | exit 0 (`ladder-launcher-slice40.log`, forwarded attempt in `ladder-launcher-forwarded-slice40.log`); `libindustrialforegoing.so` carries `mycelial_disenchantment` (7 strings) and `Disenchantment Generator at` (2) |
| e2e (first attempts) | forwarded `e2e` | failed at the e2e step itself on the far box (logged, `repin-7ec3f5b-slice40/e2e-slice40-default-forwarded.log`); the game legs below ran scoped-local under local slot leases via the launcher routes, as in slices 26–39 |

No other forwarded step failed. No `--locked` was used this slice (the forwarded
test/clippy steps ran `--offline` unlocked, slice 33's precedent, without a refusal).

### In game — phase FL (same default run as FK, FJ, FI, FH, FG, FF, EE, ED, EC, EB, EA, DZ, DY, DX, DW and every earlier leg)

Default (`evidence/industrialforegoing/repin-7ec3f5b-slice40/e2e-slice40-default.log`),
`PASS` + `EXIT:0`:

```
  Disenchantment Generator at [612, 101, 0]: 160/100000 FE, progress 319/320, rate 160 FE/t, facing west, input empty, output minecraft:diamond_sword, t=18385
  items: 612, 101, 0 has the following block data: [{count: 1, Slot: 1b, id: "minecraft:diamond_sword"}]
  one operation: sharpness sword x1 -> slot0 empty, slot1 plain sword x1, buffer 0 -> 160 FE, progress 319/320
  seeded pair items: 616, 101, 0 has the following block data: [{components: {"minecraft:enchantments": {"minecraft:sharpness": 5}}, count: 2, Slot: 0b, id: "minecraft:diamond_sword"}]
  items: 616, 101, 0 has the following block data: [{count: 1, Slot: 1b, id: "minecraft:diamond_sword"}]
  paired operation: sharpness sword x2 -> slot0 empty, slot1 plain sword x1, buffer 0 -> 160 FE, progress 319/320
  Disenchantment Generator at [620, 101, 0]: 5000/100000 FE, progress 0/0, rate 80 FE/t, facing west, input minecraft:diamond_sword, output empty, t=18434
  items: 620, 101, 0 has the following block data: [{count: 1, Slot: 0b, id: "minecraft:diamond_sword"}]
  non-fuel slot: buffer and both slots untouched, fallback rate 80 FE/t
  empty slot: buffer and both slots untouched, fallback rate 80 FE/t
  Disenchantment Generator at [628, 101, 0]: 160/100000 FE, progress 319/320, rate 160 FE/t, facing west, input empty, output minecraft:book, t=18491
  items: 628, 101, 0 has the following block data: [{count: 1, Slot: 1b, id: "minecraft:book"}]
  book operation: stored sharpness book x1 -> slot0 empty, slot1 plain book x1, buffer 0 -> 160 FE, progress 319/320
```

Parsing is from the `info` line (`parse_disenchant.py`, input and output fields) plus
`data get block … Items` readbacks, exactly as briefed: seed a Sharpness V sword,
primed full bar under tick freeze, one stepped tick — slot 0 emptied, slot 1 holds one
plain sword (saved readback shows only the Slot: 1b entry), buffer +160 FE exact, bar
319/320 at rate 160; the paired box (merged in by `data merge block`, because
`item replace` refuses count 2 above the sword's max stack 1) empties slot 0 whole at
the same pair; a plain sword and an empty slot 0 leave buffer and both slots untouched
at the exact 80 FE/t fallback; a stored-Sharpness enchanted book leaves one plain
book. The shaped recipe crafts in phase K (`mycelial_disenchantment x1` from five
books, a grindstone, the advanced frame and redstone, every ingredient consumed).

FK in the same run stayed green (`strong_strength potion x1 -> glass_bottle x1,
buffer 0 -> 40 FE, progress 1879/1880`, pair shrink likewise) and FJ likewise
(`cooked_beef 2 -> 1, buffer 0 -> 1024 FE, progress 1279/1280`), as did FI
(`iron_ingot 2 -> 1, meat 1000 -> 750 mB, buffer 0 -> 200 FE, progress 399/400`), FH
(`crimson_fungus 2 -> 1, buffer 0 -> 20 FE, progress 199/200`), FG
(`firework_rocket 2 -> 1, buffer 0 -> 60 FE, progress 79/80`), FF, EE, ED, EC, EB, EA,
DZ, DY, DX (`lava 1000 -> 750 mB, buffer 0 -> 50 FE, progress 499/500`) and DW. The FL
insertion was appended after FK and the FK/FJ/FI neighbours re-verified present and
green in the same run (the potion insertion lesson).

Counterfactual: `SELFTEST=disenchantment` inverts FL's expected buffer rise to 161 FE —
`FAIL: the buffer one generating tick raises (the artefacts 160 FE/t sharpness rate) is
160, expected 161` directly above `EXIT:1`
(`e2e-slice40-selftest-disenchantment.log`), the FAIL verdict directly above `EXIT:1`
(the audit slice's `fail()` ordering preserved untouched; phase-O's `info()` delegation
in `bar()` kept). One selftest attempt flaked at phase C before FK
(`e2e-slice40-selftest-flake-phasec.log`, kept named; canonical leg re-run on unchanged
bytes).

### Coverage added by this slice

| family | state |
|---|---|
| `mycelial_disenchantment` (block + item) | `tested` — FL places it from its item facing its placer and reads it back; phase K crafts it |
| `subfacing` four-way placement Part | `tested` — FL: `facing west` |
| 100,000 FE extract-only buffer (receive 0) | `tested` — FL reads 0 → 160 FE; the declaration is unit-tested (`the_buffer_only_extracts`) |
| two-slot container: slot 0 enchanted input, slot 1 output-only | `tested` — FL sword leg empties slot 0 and fills slot 1 (saved `Items` read back both slots); the declaration is unit-tested (`the_fuel_slot_takes_in_and_the_output_slot_gives_out`) |
| slot predicates: slot 0 enchanted-or-enchanted-book, slot 1 empty (canStart AND) | `tested` — FL plain-sword leg leaves everything untouched at fallback 80; the occupied-output guard is `unit-tested` (`an_occupied_output_never_starts_a_burn`, `can_start_needs_a_fuel_row_and_an_empty_output`) |
| burn start: slot 0 emptied whole, slot 1 gets the fresh plain item | `tested` — FL box A saved `Items` holds only the Slot: 1b plain sword; box B (pair, data-merged) empties slot 0 whole at the same pair; box E leaves one plain book |
| computed pair `Pair.of(rarity * 80, (int) (160 * level))` from the enchantment entries | `tested` — FL primed ticks read progress 319/320 at rate 160 for sword and book; multi-entry sums, truncation and the empty-book Pair.of(0, 0) row are `unit-tested` |
| smart gate (full buffer pauses, no fuel taken) | `unit-tested` (`a_full_buffer_pauses_mid_burn_without_generating`, `a_full_buffer_at_burn_start_consumes_no_fuel`) |
| idle-bar reset and failed-start fallback rate 80 | `tested` — FL non-fuel and empty boxes: buffer and both slots untouched, rate 80, progress 0/0 |
| the shaped recipe `BBB/BCB/RMR` | `tested` — phase K crafts `mycelial_disenchantment x1` from five books, a grindstone, `#industrialforegoing:machine_frame/advanced` and redstone, consuming every ingredient |
| `onTick` | none upstream — `DisenchantmentGeneratorType` does not override the interface's no-op default (gate log); nothing to port, no deviation |
| neighbour FE push (`GeneratorTile.serverTick`) | `not ported` — deviation 145 (as 105/110/112/114/117/120/123/125/128/131/134/136/139/142) |
| augments on the generator | `not ported` — deviation 106 (none upstream) |
| enchantment definitions outside the vanilla table | `not ported` — deviation 146 (unknown id contributes to neither sum) |
| the last mycelial tier | `not ported` — gap 9 narrowed to Slimey alone (deviation 108) |
| GUI screen, JEI/EMI listing, `MycelialDataManager` bookkeeping | `not ported` — gap 1 / deviation 107; the readout is the harness command |

### Deviations and gaps this slice adds

144. **Both slot predicates are enforced at burn start.** Upstream's `canStart`
    (lines 72–74) already tests slot 0's predicate and slot 1's emptiness, so in the
    normal bar flow a plain item or an occupied output never starts a burn and this
    port's untouched fallback matches. But `getTimeAndPowerGeneration`'s literal guard
    (line 78) tests only slot 0's count: a bypassed plain item at a primed full bar
    would be emptied into slot 1 as itself and `calculate` would dereference its
    absent enchantments component, and a bypassed occupied slot 1 would be
    overwritten. This port instead requires a fuel row *and* an empty output slot
    (`Machine::can_start`), so a bypassed stack is left in place and the failed start
    takes the `Pair.of(0, 80)` fallback — buffer, slots and bar differ from the literal
    upstream eat/overwrite/crash for the bypassed case, which no normal play can reach
    (the slot filters refuse both). As deviations
    109/111/113/116/119/121/124/127/130/133/135/138/141.
145. **No neighbour FE push.** As deviations
    105/110/112/114/117/120/123/125/128/131/134/136/139/142: the buffer is declared
    extract-only on every face but the tick does not push into neighbouring storages.
146. **Enchantment definitions come from an embedded vanilla table.** The pin has no
    mod-API surface returning an enchantment's definition weight/max level, so
    `calculate`'s per-entry rows are the 26.3 data files' `(weight, max_level)` table
    embedded in `src/disenchant.rs` (43 rows); the stack's entries themselves are read
    at runtime. An id outside the table — a command-crafted or modded enchantment —
    contributes to neither sum, where upstream NeoForge would resolve the registry
    definition. Vanilla enchantments, the normal play case, are exact. (The potion
    deviation-143 shape.)

### The package

| | |
|---|---|
| version | `0.2.39` |
| pin | `native-mod`, format `native-1/7ec3f5b46c2cd06bff377e8080bffef3e7edff19/e59da9094f0c2fdda6c627fe9eff22dec6a906f0`, for 26.3 |
| size | **777,537 B**, 787 entries, no packed `Cargo.lock` |
| SHA-256 | `7dfd74ad9a9ee3e546c47c43cbd856bd58cd0e375160c6d259e703cba12f80cc` (two clean-lock builds `cmp`-identical) |

### The changelog for the 0.2.39 update

> Adds the **Disenchantment Mycelial Generator**
> (`industrialforegoing:mycelial_disenchantment`), the fifth of the mycelial tiers: a
> four-way generator with a 100,000 FE buffer it fills (nothing may be pushed into it),
> an enchanted-item fuel slot and an output slot beside it. At burn start the fuel
> stack is emptied whole and its disenchanted plain item lands in the output slot (a
> plain book, for an enchanted book), generating for `rarity * 80` ticks at
> `(int) (160 * level)` FE a tick summed over its enchantments — a Sharpness V sword
> burns 320 ticks at 160 FE/t. Proven in game: seeded with a Sharpness V sword and a
> primed full bar, one tick shows the fuel slot empty, one plain sword in the output
> slot, the buffer at exactly 160 FE and the bar at 319 of 320; a plain sword or an
> empty fuel slot leaves buffer and both slots untouched at the 80 FE/t fallback
> rate, and a stored-Sharpness book leaves a plain book. The block also crafts: five
> books, a grindstone, the advanced machine frame and redstone. Also re-cut at pin
> `7ec3f5b`: the uses audit is clean (825/825 identical, zero removals) with no source
> adaptation, and the potion/culinary/meatallurgic legs are green on the new bytes.
> `src/runtime.rs` is unchanged, byte for byte; the new pure rules live in
> `src/disenchant.rs` and the glue in `src/disenchantnet.rs`.
> Publishable: yes — but nothing was published here; appending 0.2.39 to the retained MR
> is the orchestrator's step.

Skills: superpowers/using-superpowers,writing-plans,test-driven-development,systematic-debugging,verification-before-completion; BeautifulRust/rust-best-practices,rust-review,rust-port (slice 40 — recut at 7ec3f5b then the disenchantment mycelial generator: `writing-plans` for the recut sequence (audit, flip, SDK seed, baseline, recut legs) and the FL phase with the pure/glue split cloned from potion's computed-component shape and meatallurgic's dual-input AND-guard; `test-driven-development` for the 20 red pure rules (`2 passed, 20 failed`, every failure `not yet implemented`) before any implementation; `systematic-debugging` for the uses.json audit flattening (field projections), the forwarded test SDK-absent failure after the pin flip and its scoped-local SDK seed (pull never returns api crates), the forwarded `fmt --check` failure and clippy `unnecessary_map_or` finding (each the only scoped-local retry for its exact step), the re-gating of the skim's disenchantment row against the fields at `ce2852db` (dual-SLOT tier: two predicates plus slot1-empty canStart, whole-stack emptying with a fresh plain output, the computed rarity/level pair, slot size 1, no `onTick`, no tank so no declared-keys check), for the launcher pin refusal (pinbuilt override route, scratch-copy launcher not used), and for the phase-C selftest flake (named log kept, canonical leg re-run); `verification-before-completion` for every claim — fresh forwarded ladder steps, `cmp`-identical rebuilds, both `EXIT:` lines quoted from today's logs; `rust-best-practices` for the fortieth pure module and its glue; `rust-review` for the gate audit (per-part pin surfaces, fields-not-comments, the enforced dual predicate recorded as deviation 144 and the embedded enchantment table as 146); `rust-port` for reading the Java behaviour into a pure Rust model without translating it — clean-room, so `rust-best-practices` governed the code)

## Next slice

**Slimey — re-gate only, deviation 108 stands until it clears.** Gap 9 is now Slimey
alone, the second tier in `IMycelialGeneratorType.TYPES`. Its tank predicate names a
`minecraft:milk` fluid key this package does not declare (deviation 108), so at this pin
its tank would read empty; re-gate `SlimeyGeneratorType`'s fields at `ce2852db` first
(shape, its slot predicate and tank amount, the fallback, any `onTick`, and whether the
pin now surfaces a milk fluid or another declared-key route). If the tank surface is
still absent, record `blocked(<symbol>)` with the exact missing surface and stop —
audit-only is a complete result; do not fake the tank. If it gates green, TDD red then
phase FM with `SELFTEST=slimey`, reusing the dual-input surfaces (magma/meatallurgic
tank+slot AND-guard).


## Skills

Skills: superpowers/using-superpowers,brainstorming,writing-plans,test-driven-development,systematic-debugging,verification-before-completion; BeautifulRust/rust-best-practices (slice 25 — the fermentation station: `brainstorming` to take the family from gap 9 and read `FermentationStationTile`/`FermentationStationConfig`/`FermentationStationBlock`/`IndustrialProcessingTile` at `ce2852db` before choosing any number (all config comments agree with their fields; the four production modes, three seal modes and catalyst gate are the tile's own fields; the gate proved both fluid ids declared before any code was written); `writing-plans` for SLICE-25-PLAN.md; `test-driven-development` for the 12 red pure rules (`2 passed, 12 failed`), the 4 red glue tests (`1 passed, 4 failed`) and the content/census red (`22 passed, 2 failed`) before any implementation; `systematic-debugging` for the two honest test-input corrections (mode index 2, bar 2,400), the SDK `String`-vs-`Cow` and double-borrow compile errors, and the root-cause trace of the launcher's 155-byte SDK asset that blocked the game leg; `verification-before-completion` before every claim — in particular, **no gameplay claim was made** because no game leg ran; `rust-best-practices` for the nineteenth pure module and its glue). Previous: (slice 24 — the washing factory: `brainstorming` to take the family from gap 9 and read `WashingFactoryTile`/`WashingFactoryConfig`/`WashingFactoryBlock`/`ModuleCore`/`IndustrialProcessingTile` at `ce2852db` before choosing any number (all five config comments agree with their fields; the artefact's 1-slot input and two 8,000 mB tanks are carried; the recipe is dropped because its `meat_feeder` ingredient is undeclared, deviation 104); `writing-plans` for SLICE-24-PLAN.md; `test-driven-development` for the seven red pure rules (`3 passed, 7 failed`) and the four red glue shape tests plus the census and carried-file tests (`411 passed, 6 failed`) before the in-game assertion; `systematic-debugging` for the unquoted-`|` parser failure, fixed at its root with `shlex.quote`, and the four rustfmt signature diffs; `verification-before-completion` before every claim; `rust-best-practices` for the eighteenth pure module and the glue). Previous: (slice 23 — the fluid sieving machine: `brainstorming` to take the family from gap 9 and read `FluidSievingMachineTile`/`FluidSievingMachineConfig`/`FluidSievingMachineBlock`/`OreTitaniumFluidType` at `ce2852db` before choosing any number (all three config comments agree with their fields; the brief's "six-way" was superseded by the artefact's FOUR_WAY block and four `subfacing` variants, recorded as deviation 100; the dust is `getOutputDust` applied to the package's declared `c:dusts/redstone`, deviation 101); `writing-plans` for SLICE-23-PLAN.md; `test-driven-development` for the seven red pure rules (`387 passed; 7 failed`) and the four red glue area/container/tank tests plus the census and carried-file test (`389 passed; 13 failed`) before the in-game assertion; `systematic-debugging` for the FOUR_WAY correction, two clippy findings, the fmt signature diffs and two pre-existing plant-gatherer cooldown timing flakes (kept as named logs; the harness now reads the bar before the slow `Items` chain, assertion unchanged); `verification-before-completion` before every claim; `rust-best-practices` for the seventeenth pure module and the glue). Previous: (slice 22 — the fluid collector: `brainstorming` to take the family from gap 9 and read `FluidCollectorTile`/`FluidCollectorConfig`/`FluidCollectorBlock` at `ce2852db` before choosing any number (both stale comments — "400FE" and "8000mB" — were rejected in favour of the fields 1000 and 16000; the source is read through the pin's `FluidState`, recorded as deviation 98); `writing-plans` for SLICE-22-PLAN.md; `test-driven-development` for the seven red pure rules (`370 passed; 7 failed`) and the two red glue area tests plus the census and carried-file test (`380 passed; 4 failed`) before the in-game assertion; `systematic-debugging` for the `cargo fmt --check` signature diff and three earlier-phase timing flakes in the selftest (kept as named logs, no assertion weakened); `verification-before-completion` before every claim; `rust-best-practices` for the sixteenth pure module and the glue). Previous: (slice 21 — the block breaker: `brainstorming` to take the family from gap 9 and read `BlockBreakerTile`/`BlockBreakerConfig`/`BlockBreakerBlock` at `ce2852db` before choosing any number (the stale 400 FE comment was rejected in favour of the field 1000; the artefact's tool-less `Block.getDrops` was simplified to the block's own item, recorded as deviation 96); `writing-plans` for SLICE-21-PLAN.md; `test-driven-development` for the seven red pure rules (`352 passed; 7 failed`) and the two red glue area tests plus the declared-id census (`362 passed; 3 failed`) before the in-game assertion; `systematic-debugging` for the `cargo fmt --check` signature diff and the phase-O speed-4 bar-reset flake (kept as `e2e-launcher-flake-augment-slice21.log`, no assertion weakened); `verification-before-completion` before every claim; `rust-best-practices` for the fifteenth pure module and the glue). Previous slices: (slice 20 — the block placer: `brainstorming` to take the family from gap 9 and read `BlockPlacerTile`/`BlockPlacerConfig`/`BlockPlacerBlock` at `ce2852db` before choosing any number (the stale 400 FE comment and the prose's 9-slot were rejected in favour of the fields 1000 and `3 * 6 = 18`); `writing-plans` for SLICE-20-PLAN.md; `test-driven-development` for the seven red pure rules (`334 passed; 7 failed`) and the two red glue area tests plus the declared-id census (`344 passed; 3 failed`) before the in-game assertion; `systematic-debugging` for the clippy `useless_format` in the new carried-content test and the harness craft grid that omitted two plastic cells, both fixed at their root with the failing log kept as `e2e-launcher-slice20-craft-grid.log`; `verification-before-completion` before every claim; `rust-best-practices` for the fourteenth pure module and the glue). Previous slices: (slice 19 — the fluid placer: `brainstorming` to take the family from gap 9 and read `FluidPlacerTile`/`FluidPlacerConfig`/`FluidPlacerBlock` at `ce2852db` before choosing any number (the stale 400 FE and 8,000 mB comments were rejected in favour of the fields 1000 and 16,000); `writing-plans` for SLICE-19-PLAN.md; `test-driven-development` for the eleven red pure rules (`316 passed; 7 failed`) and the red glue area test (`327 passed; 3 failed`) before the in-game assertion; `systematic-debugging` for the four SDK compile errors (non-const flag OR, `LevelRef` property API, fallible `set_block`, two mutable host borrows), each fixed at its root; `verification-before-completion` before every claim; `rust-best-practices` for the thirteenth pure module and the glue). Previous slices: (slice 18 — the plant sower: `brainstorming` to take the family from gap 9 and read `PlantSowerTile`/`PlantSowerConfig`/`PlantSowerBlock` at `ce2852db` before choosing any number (the stale 100-tick comment was rejected in favour of the field 40, and the brief's behind/FE-untouched prose was superseded by `TOP_UP` and the 20 FE miss); `writing-plans` for SLICE-18-PLAN.md; `test-driven-development` for the ten red pure rules (`299 passed; 6 failed`) and the two red glue helpers (`310 passed; 2 failed`) before the in-game assertion; `systematic-debugging` for the 8-tick cooldown race where the FE read followed the slow block/input reads, fixed by reading the FE first after a two-tick wait, and for the pre-existing flakes, each kept as a named log with no assertion weakened; `verification-before-completion` before every claim; `rust-best-practices` for the twelfth pure module and the glue). Previous slices: (slice 17 — the plant gatherer: `brainstorming` to take the family from gap 9 and read `PlantGathererTile`/`PlantGathererConfig` at `ce2852db` before choosing any number (the stale 100-tick comment was rejected in favour of the field 40); `writing-plans` for SLICE-17-PLAN.md; `test-driven-development` for the ten red pure rules (`283 passed; 6 failed`, every new failure `not yet implemented`) and the five glue tests before the in-game assertion; `systematic-debugging` for the seed-count loot-roll assertion and the three pre-existing harness flakes, each fixed at its root or kept as a named log with no assertion weakened; `verification-before-completion` before every claim; `rust-best-practices` for the eleventh pure module and the glue. Previous slices: superpowers/using-superpowers,brainstorming,writing-plans,test-driven-development,systematic-debugging,verification-before-completion; BeautifulRust/rust-best-practices,rust-review (slice 16 — the plant fertilizer: `brainstorming` to take the family from gap 9 as the consumer of slice 15's fertilizer, and to read `PlantFertilizerTile`/`PlantFertilizerConfig` at `ce2852db` before choosing any number (the stale 100/400 config comments were rejected in favour of the fields 50/1000); `writing-plans` for SLICE-16-PLAN.md; `test-driven-development` for the eleven red pure rules (`269 passed; 4 failed`, both failures `not yet implemented`) and the six glue/content tests before the in-game assertion; `systematic-debugging` for the e2e investigation — the phase C water-flow/latency race (probed down to `fluid_state().is_source()` counting fluid in stone, then left unchanged because the pin's block-state comparison is the right test) and the composter's FE race made an exact delta from the first readout, plus the format-string, `data get` reply-shape and bar-timing mistakes in the new leg; `verification-before-completion` before every claim; `rust-best-practices` for the tenth pure module and the glue; slice 15 — the sewage chain: `brainstorming` to take the family from gap 9 against the artefact (the brief's `AnimalByproductRecolectorTile` / `sewage_collector` names were stale — the jar has `SewerTile` / `sewer`); `writing-plans` for SLICE-15-PLAN.md; `test-driven-development` for the nine red pure rules (`244 passed; 9 failed`, every new failure `not yet implemented`) and the glue/content tests before the in-game assertion; `systematic-debugging` for the two defects the green run cost — the double `fill` that gave 100 mB and the missing `DECLARED_FLUIDS` entry that made the capability read `empty` with `An unrecognized live fluid id is unavailable` — each fixed at its root and unit-pinned; `verification-before-completion` before every claim; `rust-best-practices` for the pure rules, the tanks and the saved-compound allowlists; slice 14 — the review round two repairs: `test-driven-development` for the ten red tests, eight of them failing on the 0.2.12 tree (`233 passed; 8 failed`) and the two payload tests still red until the allowlists landed; `systematic-debugging` for the harness itself — `ctl container` carries no components, so the merge is read through `data get block … Items[i]`; the crusher's floor helper selected `.position` where the ctl emits `.pos`, which had made phase CO's "nothing on the floor" vacuous and made DJ impossible until it was fixed; and the laser arena is laid over the latex one, so DH places its own unit; `verification-before-completion` before each claim; `rust-best-practices` for the allowlist payloads, the `insert` core and the instance-bound queues; `rust-review` for the audit that found the chamber's payload carrying `Items` under the same `§9m` rule the reviewer named for two machines; slice 13: `brainstorming` to take the animal rancher from gap 9 and weigh the brief's "empty bucket in its input" against the jar's fake-player bucket and tank of milk — the artefact won, and the assertion became the tank's 1,000 mB plus the sheep's wool in the output; `writing-plans` for SLICE-13-PLAN.md; `test-driven-development` for the fifteen red rules and ten red glue tests (`206 passed, 15 failed`, every one `not yet implemented`) and then the in-game assertion before it was trusted; `systematic-debugging` for the two failures this slice cost — the craft harness could not place two non-stackable shears (a per-cell source fixed it), and the pinned draw was spent on the next *tick* instead of the next *attempt* (the sheep gave 3 wool for `draws 0 0`), which also stopped the tick burning the level's random stream — plus the squid that drowns on land; `verification-before-completion` before every claim; `rust-best-practices` for the ninth pure module, the `entity_nbt`/`entity_merge_nbt` sheep write and the attempt-scoped draws; `rust-review` for the after-the-fact audit of `src/rancher.rs` and `src/animalrancher.rs` — it removed the `increase` state (the glue rebuilds the machine each tick, so the speed addon modelled one tick late never worked in game; the bar now falls by the augment, the condensator's model since slice 1), kept `fill_milk` refusing a foreign fluid, and moved the random draws out of the tick; slice 12: `brainstorming` to take the duplicator from gap 9 and weigh the brief's "place it facing its placer" against the jar's state-free block (`MobDuplicatorBlock` has no `getRotationType`; the generated blockstate is `""`), `writing-plans` for SLICE-12-PLAN.md, `test-driven-development` for the twelve red rules and eight red glue tests (`192 passed, 14 failed`, every one `not yet implemented`) and then the in-game assertion before it was trusted, `systematic-debugging` for the four harness gates this slice cost (the 24-entity cramming limit that killed the cap counterfactual's own cows, a broken item picked into the main inventory, `ctl place --item` reaching the wrong stack, and a machine that spent its buffer during the break setup — 4,999 FE keeps it idle), and `verification-before-completion` before every claim; `rust-best-practices` for the eighth pure module, `Host::summon`, the tool's component and the item parts, `rust-review` for the after-the-fact audit of `src/duplicator.rs` and `src/mobduplicator.rs` — it shaped the pure/glue split (the random draw is an input, not a host call in the rules), the `Attempt`/`Step` types, and the no-`unwrap` saved-compound reads; slice 11: `brainstorming` to take the crusher from gap 9 and weigh the brief's per-health essence against the jar's `experience * 20`, `writing-plans` for SLICE-11-PLAN.md, `test-driven-development` for the ten red rules and the red glue/declaration tests (`173 passed, 13 failed`, every one `not yet implemented`) and then the in-game assertion before it was trusted, `systematic-debugging` for the two in-game gates this slice cost (the launcher's build lock held by another port, and the launcher's reuse of a same-version build — four `native-*` tags were removed before the rebuild) and for the creative-mode break flake in phase L, `verification-before-completion` before every claim; `rust-best-practices` for the seventh pure module, the fake-player kill and the two harvest hooks, `rust-review` for the after-the-fact audit of `src/mobcrusher.rs` and `src/crusher.rs` — it weighed clippy's `question_mark` finding on the first run, the `Candidate::blacklisted` field the pure filter correctly ignores, and the `Gain` type's needless `Copy`-by-hash (replaced with an owned dimension string); `rust-review`'s rules also shaped the code: no `unwrap` outside tests, an enum for the two kill paths (`AttackPath`) instead of a bool, and the harvest statics kept behind one module so no other machine can read them; slice 10: `brainstorming` to take the Nether leg from deviation 37 and weigh the brief's depth-0 counterfactual against the dimension arm the recipe actually names, `writing-plans` for SLICE-10-PLAN.md, `test-driven-development` for the in-game assertion written before the package was rebuilt — its red is `SELFTEST=nether`, because the family itself shipped in 0.2.8 — `systematic-debugging` for the harness flakes that cost four runs (`wait-ready` returning while the client still said "Loading terrain...", the game's `[CHAT]` log stopping while `ctl messages` answered, and a `ctl wait` loop exhausting itself before the server ticked), and `verification-before-completion` before recording; `rust-best-practices` loaded and the ladder run, no Rust change: 0.2.10 differs from 0.2.9 only in the version string; `rust-review`: none (no Rust diff); slice 9: `brainstorming` to choose the factory from deviations 19 and 21 and weigh the brief's "FE still spent" against `SlaughterFactoryTile.work()`, `writing-plans` for SLICE-9-PLAN.md, `test-driven-development` for the eight red rules and nine red glue tests (`149 passed, 17 failed`, every one `not yet implemented`), `systematic-debugging` for the chamber that stopped advancing its bar (seven probes in clean worlds, all green; the quirk and the padding fix are recorded in the slice 9 section) and for the two craft-script defects the game found (a stack of two `stacksTo(1)` items leaves the second cell empty; a chamber that has run a recipe is not ticked any more in that world), and `verification-before-completion` before recording; `rust-best-practices` for the sixth pure module and its glue, `rust-review` for the after-the-fact audit of `src/mobslaughter.rs`; slice 8: `brainstorming` to choose the fluid laser base from the port's own coverage row and weigh the brief's "a biome the ether recipe names" against the jar's empty whitelist, `writing-plans` for SLICE-8-PLAN.md, `test-driven-development` for the eight red rules and the five red glue tests, `systematic-debugging` for the two in-game gates this slice cost — the launcher's content-hash cache reporting "up to date" and the depth-band differential that replaced a biome counterfactual the artefact does not have — and `verification-before-completion` before recording; `rust-best-practices` for the fifth pure module and the glue, `rust-review` for the after-the-fact audit of `src/fluidbase.rs`; slice 7: `brainstorming` to choose the laser drill from the gap list and weigh the brief's "the ore the base sits on" against the jar's biome/depth rule, `writing-plans` for SLICE-7-PLAN.md, `test-driven-development` for the 14 red rules and the 9 red glue tests, `systematic-debugging` for the six in-game gates this slice cost — the ingredient-object decode (`recipes 0/10`), the biome zoom, the datapack/tag reload, the placement aim, the message/log window, and the loot condition shape — and `verification-before-completion` before recording; `rust-best-practices` for the new pure module and the glue, `rust-review` for the after-the-fact audit of `src/laserdrill.rs`)

`cargo fmt --package industrialforegoing --check`, `cargo clippy --all-targets -- -D warnings` and
`cargo test` were run before hand-back (slice 9: `FMT-CLEAN`, 0 warnings, **166 passed**).
`#[allow(private_interfaces, reason = "…")]` marks the injected module's own private
`Game`/`ModBlockEntity` parameters (the same exception `botanypots`, `powah`, `charginggadgets` and
`mininggadgets` record).

## Verification

**[`VALIDATION.md`](VALIDATION.md) is the ladder for the delivered 0.2.13 package** at the
campaign pin `0a875da…` (the red test run, fmt, clippy, 148 tests, two `cmp`-identical builds,
`check`, both `fits` runs, the content verifier with its selftest, and the in-game legs — green,
control and five selftests — with their exit statuses). The tables below are the earlier ladders,
kept as history.

### The SDK ladder (2026-11-18, the 0.2.0 migration; historical)

Pin **`0b14f8acfd97fa2c750e42795249dcc981178ca4`**, mixins
**`e59da9094f0c2fdda6c627fe9eff22dec6a906f0`**, launcher 0.2.78, Rust 1.97.0 (the SDK
declares 1.99.1), every step inside a `ports/tools/build-slot.sh` lease with
`CARGO_INCREMENTAL=0`. Evidence: `ports/_shared/evidence/industrialforegoing/`.

| Step | Command | Result | Evidence |
|---|---|---|---|
| New glue, red | `cargo test` with the three new helpers `todo!()` | **18 passed, 4 failed** (the four new glue tests) | `sdk-test-red.log` |
| Tests, green | `cargo test` | **22 passed**, 0 failed (18 carried runtime + 4 glue) | `sdk-test.log` |
| Formatting | `cargo fmt --check` | clean | `sdk-fmt.log` |
| Lints | `cargo clippy --all-targets -- -D warnings` | exit 0, 0 warnings | `sdk-clippy.log` |
| Package | `rm -f Cargo.lock && cargo horizon-mod build` | `target/horizon-mod/industrialforegoing.hmod`, exit 0 | `sdk-build.log` |
| Registry check | `cargo horizon-mod check industrialforegoing.hmod` | `industrialforegoing 0.2.0 (native-mod, format native-1/0b14f8a/e59da90, for 26.3)`, **28,979 B**, sha256 `c10182f3…52ed7`, **exit 0** | `sdk-check.log` |
| What it uses | `cargo horizon-mod check industrialforegoing.hmod --uses` (+ `uses.json` from the zip) | 272 surface entries, exit 0 | `sdk-uses.txt` |
| Fits the pinned build | `cargo horizon-mod fits industrialforegoing.hmod --build nightly` | `0b14f8a  made for`, exit 0 | `sdk-fits.log` |
| `runtime.rs` untouched | `cmp <(unzip -p industrialforegoing.hmod src/runtime.rs) src/runtime.rs` | identical, `7b377432…41b4d` | `sdk-sha256.txt` |
| Content untouched | `diff -r` of `assets`+`data` against the retired package's | no difference | `sdk-sha256.txt` |
| Skills line | `python3 ports/tools/check-skills.py --notes ports/industrialforegoing` | SKILLS GATE: PASS | `sdk-skills.log` |
| e2e | launcher-built game + `tools/e2e.sh` | **`PASS` + `EXIT:0`** in 0.2.1, control `EXIT:1`, selftest `EXIT:1` (`evidence/industrialforegoing-e2e/`) | `e2e-launcher*.log` |

### The retired `.hnmod` ladder (2026-11-09, kept as history)

Pin **`1d63e0a5a37a7a708eb0b32b49bf0dfeb28ed8a9`**, mixins
**`5a64af938ec86b00d53d16a408aabc0038fb3e57`** (schema 6); checkouts
`ports/_shared/pins/horizon-1d63e0a` and `.../horizon-mixins-5a64af9`. Every
build/test/e2e ran through `ports/tools/build-slot.sh` with
`CARGO_INCREMENTAL=0`; no bare cargo, no `--target-dir`.

| Step | Evidence | Result |
|---|---|---|
| runtime TDD (red) | `test-red.log` | **1 passed, 17 failed** — every body `todo!()` (the one passing test only reads struct fields) |
| runtime tests (green) | `test-green.log` | **18 passed**, 0 failed |
| fmt | `fmt.log` | `cargo fmt --all -- --check` exit 0 |
| clippy | `clippy.log` | `--all-targets --locked --offline -- -D warnings`, exit 0, `Finished` |
| stage | `stage.log` | `stage_changed: true`, 2 modules, 9 injections (`horizon-mixins plan` output: 9) |
| check | `horizon-check.log` | `cargo_exit: 0`, **0 warnings** |
| embedded test | `horizon-test-cargo.log` | `game::industrialforegoing::tests`: **18 passed**; 0 failed; 1240 filtered out |
| fast build | `horizon-build.log` | `cargo_exit: 0`, 0 warnings |
| e2e (content as a dev mod) | `e2e.log` | **PASS**, `EXIT:0` |
| e2e (one file only: `EMBEDDED=1`, no `--dev-mod`) | `e2e-embedded.log` | **PASS**, `EXIT:0`; the control leg (same binary, `.horizon-cache` unusable) shows the ids unknown |
| fail-capability | `e2e-selftest.log`, `e2e-embedded-selftest.log` | `SELFTEST=1` → **FAIL** + `EXIT:1` (`the water is 200, expected 201`) |
| log checker | `check-e2e-logs.py industrialforegoing --strict` | `logs=4 ok=4 missing-exit=0 bad-exit=0` |
| `.hmod` build/check | `package.log` | 7,890 B, `8f8e16c6…c26ff`, 18 entries, “no code: content only” |
| `.hnmod` (content embedded) | `package.log` | 18,058 B, `f28c8c42…414b`, 14 entries incl. `mixins/industrialforegoing/data/industrialforegoing-content.hmod` |
| package gate | `upstream_ready.py --include-blocked` | **READY** (plain run is BLOCKED only by the ledger row still reading `pending`; the orchestrator records it) |



### In-game transcript (quoted from `e2e.log`)

```
== A: a machine placed from its item is empty, with no sources ==
  Water Condensator at [202, 101, 0]: 0/10000 FE, water 0/16000 mB, sources 0, progress 89/100, facing west, t=147
  block industrialforegoing:water_condensator, 0/10000 FE, water 0/16000 mB, facing west
== B: two sources and 5,000 FE: 200 mB for 1,000 FE, cooldown 10 ==
  Water Condensator at [202, 101, 0]: 4000/10000 FE, water 200/16000 mB, sources 2, progress 7/100, facing west, t=190
== C: one source condenses nothing (the rule is two or more) ==
  Water Condensator at [202, 101, 0]: 5000/10000 FE, water 0/16000 mB, sources 1, progress 97/100, facing west, t=231
== D: no sources condense nothing ==
  Water Condensator at [202, 101, 0]: 5000/10000 FE, water 0/16000 mB, sources 0, progress 97/100, facing west, t=274
== E: without 1,000 FE two sources give half, for free, cooldown 50 ==
  Water Condensator at [202, 101, 0]: 999/10000 FE, water 100/16000 mB, sources 2, progress 47/100, facing west, t=316
== F: three sources condense 300 mB ==
  Water Condensator at [202, 101, 0]: 4000/10000 FE, water 300/16000 mB, sources 3, progress 7/100, facing west, t=358
== G: six sources condense 600 mB ==
  Water Condensator at [202, 101, 0]: 4000/10000 FE, water 600/16000 mB, sources 6, progress 7/100, facing west, t=399
== H: a nearly full tank stops at 16,000 mB and the FE is still spent ==
  Water Condensator at [202, 101, 0]: 4000/10000 FE, water 16000/16000 mB, sources 2, progress 7/100, facing west, t=441
== I: the tank is a real fluid handler: /drain takes water out ==
  Water Condensator at [202, 101, 0]: drained 400 mB of minecraft:water.
  Water Condensator at [202, 101, 0]: 3000/10000 FE, water 600/16000 mB, sources 0, progress 64/100, facing west, t=494
== J: left alone, the machine keeps condensing on its own bar ==
  Water Condensator at [202, 101, 0]: 4000/10000 FE, water 200/16000 mB, sources 2, progress 7/100, facing west, t=535
  Water Condensator at [202, 101, 0]: 0/10000 FE, water 1100/16000 mB, sources 2, progress 40/100, facing west, t=592
PASS: … a placed machine is empty with no sources and faces its placer; two sources condense 200 mB for exactly 1,000 FE and one condenses nothing; without 1,000 FE two sources give half for free; three and six sources give 300 and 600 mB; a nearly full tank stops at 16,000 mB while still spending the FE; the declared tank drains 400 mB of water through the fluid handler; and left alone the machine keeps condensing on its own 10-tick bar
EXIT:0
```

The run is fail-capable six ways: `SELFTEST=1` flips B's 200 mB to 201 and exits 1
(twice, with and without the embedded content); C and D are controls that must
not change a number (one source, no source); E is the free half-rate path; H
proves the tank clamps while the FE is still spent; and the embedded run's
`CONTROL=1` leg launches the same binary with `.horizon-cache` made unusable and
shows both ids unknown.

### Packaged artifacts

The current package (2026-11-25, SDK format) — one file, code and content together:

| File | Size | SHA-256 | Entries |
|---|---:|---|---:|
| `industrialforegoing.hmod` (0.2.20) | 507,683 B | `a551748585262c6cf62fe70569749666e97019bcb19f0df476ca8f844a7557ab` | 559 |
| `industrialforegoing.hmod` (0.2.19) | 494,293 B | `bf5ff409565853177ff146c67d67177a988d02ea33e7fb910e955bc18b73a05f` | 546 |
| `industrialforegoing.hmod` (0.2.18) | 480,481 B | `5696e1ec05118a4e399795a0fee8f2c732d071c9a1387a662dc4866beaed4700` | 533 |
| `industrialforegoing.hmod` (0.2.17) | 466,468 B | `b0e540b3adb98a4d3bd89e3b3bec189802505b0e02754916fc61eba2f258d115` | 521 |
| `industrialforegoing.hmod` (0.2.13) | 398,113 B | `a0c1d8cd75db5f24149f0c2362a73d79f5e8b79fa5136c34fa99ca23b35648b7` | 457 |
| `industrialforegoing.hmod` (0.2.12) | 390,790 B | `28eef176332c277538d8fc5d23bf60aac8eb226407b6a5895cfa47cbd9618826` | 457 |
| `industrialforegoing.hmod` (0.2.11) | 366,772 B | `f7154dc52f6c9a343a11d5b757b1c674bb924c92ba199f2d73a1ccc91fa962ad` | 444 |
| `industrialforegoing.hmod` (0.2.10) | 318,730 B | `d69f820c312619d9c46f2011cb7a09dc36cb5fc497c3c35e3c3906047419f37f` | 409 |
| `industrialforegoing.hmod` (0.2.9) | 318,727 B | `fa7300d371f22f81576f452d0c1994449d69ebaf0852c89a9491dcdc7479278d` | 409 |
| `industrialforegoing.hmod` (0.2.8) | 286,421 B | `f34f98ee0c57a700595160189162ee80856e962df12218d04f7ab7529fbbbfc9` | 371 |
| `industrialforegoing.hmod` (0.2.7) | 265,740 B | `68b63343357f9f9847bb5bf9be3cd44348aa0f90c98e449afbfc0af8ce5ec614` | 355 |
| `industrialforegoing.hmod` (0.2.6) | 225,305 B | `d9dbb2316b701dab2bf7877bf2361772d3f634113dd75291ac9e6e172b4869a4` | 305 |
| `industrialforegoing.hmod` (0.2.5) | 189,268 B | `0876ea235c4fd196113992cd743c116d513add5e408e723dc2ec7bf34c7b2bad` | 268 |
| `industrialforegoing.hmod` (0.2.4) | 153,549 B | `dd43090d0f7a96b01f82d842cf42cd2f59f45e9d2763c524d65187c320b9508f` | 230 |
| `industrialforegoing.hmod` (0.2.3) | 59,334 B | `819f00fc54dd6a2623406681494a3842f57331207d60e620b2f597ef66559e7c` | 41 |
| `industrialforegoing.hmod` (0.2.2) | 34,096 B | `2672a80085cb0a258239408750b625fbee497f760693e473d823c0b947404826` | 25 |
| `industrialforegoing.hmod` (0.2.1, never published) | 30,694 B | `4cc91337a2d92c023aad9d2bcfd9a83ef1c37c284bf1b33b8bbaeafebeaa1b55` | 25 |
| `industrialforegoing.hmod` (0.2.0, superseded) | 28,979 B | `c10182f32584e6522b274855f6c8331793421237112d87acf804a4fb17752ed7` | 25 |

0.2.4 holds `horizon-mod.toml`, `Cargo.toml`, `src/lib.rs`, `src/runtime.rs`, `uses.json`,
`LICENSE`, `LICENSE-NOTICE.md`, `README.md` and the **222** carried content files: the condensator's
17 and the four addon items' 9 from slices 1–3, plus slice 4's four frames (blockstate, block model,
item model, three textures, item definition, block declaration, loot table = 9 each), the 20 plain
items (texture, model, 26.3 definition, declaration = 4 each), 21 recipes, 21 advancements, the
`c:`/`industrialforegoing:` tags and the `core` creative tab.

The retired pair, kept in `../_shared/evidence/industrialforegoing/retired-hnmod-0.1.0/`:

| File | Size | SHA-256 | Entries |
|---|---:|---|---:|
| `content/industrialforegoing.hmod` | 7,890 B | `8f8e16c658be3baaa376e90b5690fac75405370cf80ebe78c350ad65205c26ff` | 18 |
| `industrialforegoing.hnmod` | 18,058 B | `f28c8c4213a568b698e557b555b64072486d29c29021f904fa48a84070f9414b` | 14 |

The `.hnmod` carried the content mod as
`mixins/industrialforegoing/data/industrialforegoing-content.hmod`
(7,890 B, the same SHA-256), which is how the retired format got one artifact per project.

## Deviations and gaps (slice 1)

1. **No GUI screen and no tooltip.** Upstream draws Titanium's tank, energy and
   progress bars in a 176-wide panel; the pin's screen helpers need a menu, and
   this machine has no slots, so slice 1 exposes the same numbers through
   `/industrialforegoing info` (precedent: `charginggadgets` draws its readouts
   as text; `/powah info`). The progress bar's client animation is absent.
2. **No redstone control modes.** Upstream's `RedstoneManager` offers
   ignore/on/once/with/without; the default action is `IGNORE`, which this port
   reproduces (the machine always runs). The modes are a gap.
3. ~~**No augments.**~~ **Closed for speed and efficiency in 0.2.3 (slice 3).** `titanium:augments`
   is registered and the machine has the parent's two augment slots, seated by right-clicking it;
   the speed augment moves the bar and the efficiency one shortens it, as Titanium's
   `IndustrialWorkingTile` does. Still open: the **processing** augment (a third type; this
   machine runs one operation a cycle, so it has nothing to multiply) and the addons' own
   dissolution-chamber recipes (gap 9's machine). The four parent items ship as `give`-only data.
4. **Titanium is mapped, not ported.** `titanium` is a `library` row; this slice
   reimplements only what the machine needs — the energy-storage arithmetic
   (capacity, unlimited IO), the drain-only tank and the progress bar's
   `workAmount` timing — against the pin's APIs. Everything else the library
   provides (tabs, config files, the container/screen framework, the augment
   system, `@Save` serialisation helpers) is a gap recorded here.
5. ~~**Breaking the machine loses its FE and water.**~~ **Closed in 0.2.2 (slice 2).** The 2026-11-21
   ruling gives a mod block's drop the vanilla route (`block_drops` + `minecraft:block_entity_data`),
   which this port now uses: a broken machine's item carries its FE, water and bar, and placing it
   restores them (clamped). Proven in game in phase L with a before/after differential.
6. ~~**The recipe cannot be crafted in this slice.**~~ **Closed in 0.2.2, and the tags are back in
   0.2.4.** The carried recipe's tag-or-item **list** ingredients were invalid at 26.3 (the loader
   logged `recipes: invalid ingredient …` for `#c:plastics`, `#c:gears/iron` and
   `#industrialforegoing:machine_frame/pity` and dropped the whole recipe), so 0.2.2 used the vanilla
   fallbacks (`minecraft:slime_ball`, `minecraft:iron_block` ×2). Slice 4 ships the items and tags
   those names refer to, so the recipe is the jar's again — `#c:plastics`, `#c:gears/iron`,
   `#industrialforegoing:machine_frame/pity`, each a **single tag** — and phase K crafts it from
   them, with a grid of the old stand-ins staying empty. The `neoforge:item_exists` gate the
   advancement carried (unknown to 26.3, so the file was left out) stays dropped.
7. **No comparator output and no block-entity update tag.** The power level and
   the tank are not exposed to comparators, and nothing is sent to clients
   (there is no client-side view to send it for).
8. **No config file.** The three values are the upstream defaults
   (`maxProgress` 100, `powerPerOperation` 1000, `maxStoredPower` 10000,
   `maxWaterTankSize` 16000); `config/` is not created.
9. ~~**One machine only.**~~ **Partly closed in 0.2.4 (slice 4) and again in 0.2.6 (slice 6).** The `ModuleCore` items and blocks
   ship now — the four machine frames, the iron/gold/diamond gears, plastic and the 16 coloured laser
   lenses — with the tags the pack's add-ons bind to. Still outside the slice: the jar's other
   blockstates and their machines (mycelial generators, the latex/plastic chain and its
   `fluid_extractor`/`latex_processing_unit`, the **dissolution chamber**, conveyors, black-hole units,
   the laser drills, …), the ranges addons, `fertilizer`/`pink_slime`/`straw`, and the patchouli
   book. **Slice 6 took the latex/plastic chain** (`fluid_extractor`, `latex_processing_unit`,
   `dryrubber`, plastic's own smelting recipe); **slice 7 the laser drill and its ore base**, and
   **slice 8 the fluid laser base** with its own fluid recipe type. `industrialforegoingsouls`'s
   blocker is closed (its one `laser_drill_ore` file loads under this package's type and runs);
   `mifa` remains `blocked(industrialforegoing:dissolution_chamber)` for the surfaces the chamber
   does not ship.
10. **The block declaration's `sounds` names a vanilla *block***, not a sound
    group id: `"sounds": "minecraft:iron"` was rejected at load
    (`industrialforegoing:water_condensator: sounds minecraft:iron is not a
    block`) and the whole content mod was dropped with it — the declaration uses
    `minecraft:iron_block`. A load-time content error is silent at the item level
    (the ids are simply unknown), so the e2e's first launch is what caught it.
11. **Not carried:** the `industrialforegoing:water`/fluid registrations (the
    machine uses `minecraft:water`), the patchouli book, the `META-INF`
    services, and any JEI/Jade integration (upstream's is Titanium-side).
12. **The in-game leg is green** — 0.2.2: `PASS` + `EXIT:0` on a launcher-built game at the
    campaign pin `0a875da` with phases A–L, control `EXIT:1`, `SELFTEST=1` `EXIT:1`,
    `SELFTEST=contents` `EXIT:1`, and the previous package failing phase L at `EXIT:1`
    (`evidence/industrialforegoing-e2e/`, `check-e2e-logs.py … --strict` green). The 0.2.1 run at
    `0b14f8a` (2026-11-20) was green for slice 1 only; 0.2.0 had no run and was refused at load,
    see [The doubled Part](#the-doubled-part-021-2026-11-20).
13. **The commands are typed now.** `run_mod_command` gets a parsed
    `CommandInvocation` (`<pos:block_pos>` resolves `~`/relative coordinates too)
    instead of the raw line, so `/industrialforegoing info 202 101 0` behaves as
    before and `/industrialforegoing info ~ ~ ~1` works as well — a widening, not
    a change. Permission levels are the same (`info` for everyone, the four
    setters at level 2).
14. **The augment slots are a saved list, not an item handler.** Upstream keeps two
    `InventoryComponent` slots; this machine has no menu (gap 1) and no item capability, so the
    two slots are the `titanium:augments` values themselves in the block entity's compound —
    what the arithmetic reads. A hopper cannot push an addon in, and the GUI's slot screen is
    absent; right-clicking the machine is the only seat. Two further small differences:
    `/industrialforegoing info` shows the scaled bar maximum as soon as an efficiency addon is
    seated, where upstream's `maxProgress` only changes after a completed operation (the
    arithmetic is identical — the in-flight cycle is counted on the old length in neither);
    and a refused second addon consumes the click (upstream falls through to the item's own
    `useOn`), which changes nothing for a plain addon.
15. **The four addon items are `give`-only.** `speed_addon_tier_1/2` and `efficiency_addon_tier_1/2`
    are the parent's own items with their `titanium:augments` defaults, but their recipes are
    dissolution-chamber recipes — that machine is a later slice — so nothing crafts them yet and
    they are not in a creative tab.
16. **The machine frames' rarities are vanilla slots, not Titanium's custom ones** (slice 4).
    `CustomRarity` registers four enum extensions (green/aqua/light-purple/gold); 26.3's declaration
    schema has `common`/`uncommon`/`rare`/`epic` only, so the four tiers map onto those **in order**
    (pity common, simple uncommon, advanced rare, supreme epic) and the item colours differ. Cosmetic
    only; recorded in [Slice 4](#slice-4--the-modulecore-item-and-block-set-024-2026-11-21).
17. ~~**Three machine frames and 16 lenses are `give`-only or craft-from-each-other**~~ **Closed in
    0.2.5 (slice 5), and `plastic` with it in 0.2.6 (slice 6).** `machine_frame_simple/advanced/
    supreme` and every lens are made by the dissolution chamber from the jar's own recipes, and the
    four addon items too (their chamber recipes were `give`-only in slice 3). `plastic` is now
    smelted from `dryrubber`, which the latex chain makes: phase AK's unit produces the rubber and
    phase AL's furnace turns it into one plastic.
18. **`c:gears` (the umbrella tag) has no consumer in this package.** It is carried whole (a pack's
    add-on may ask for "any gear"); its three sub-tags are each exercised by a craft.

## Provenance (upstream analysis)

Repository `https://github.com/Buuz135/Industrial-Foregoing`, commit
**`ce2852db4b34af3ab1b9637cff0b327d4bb561d5`** (`1.21`, 2026-07-04,
`mod_version=3.6`, `minecraft_version=1.21`); the Titanium library
(`InnovativeOnlineIndustries/Titanium`) for `ProgressBarComponent`,
`EnergyStorageComponent` and `FluidTankComponent`. Both shallow clones were
deleted after the findings were written. Files read and behaviour extracted:
[`FINDINGS.md`](FINDINGS.md). The jar stays as licence evidence in
`ports/_shared/licence-cache/industrialforegoing-1.21-3.6.39.jar` (provenance:
`ports/_shared/carry-work/industrialforegoing/SOURCE.md`). Clean-room rewrite:
no Java was copied or translated and no jar was decompiled.

Slice 3 re-read two upstream trees (shallow clones in `/tmp/opencode/`, deleted after the findings
were recorded above and in the slice section):- **Industrial Foregoing `ce2852db`** (`1.21`): `item/addon/AddonItem.java` (the `useOn` seat),
  `item/addon/SpeedAddonItem.java` / `EfficiencyAddonItem.java` (`1 + tier`, `1 - tier * 0.1`,
  `Properties().stacksTo(16)`), `block/tile/IndustrialWorkingTile.java` (the bar's
  `progressIncrease`, `maxProgress = floor(100 * efficiency)` after a work and
  `setProgress(maxProgress * workAmount)`), `block/tile/IndustrialMachineTile.java`
  (`canAcceptAugment`, the two-slot augment inventory), `module/ModuleCore.java` (tiers 1 and 2 of
  each addon).
- **Titanium `e53e8695`**: `item/AugmentWrapper.java` (the `titanium:augments` component, a
  `Map<String, Float>`, read through the stack's effective component), `api/augment/AugmentTypes.java`
  (`Speed`, `Efficiency`; the 1.21-era build also has `Processing`, not in the parent's working
  tile this machine uses), `component/progress/ProgressBarComponent.java` (the fall by
  `progressIncrease`, the finish-and-reset order).

Clean-room: the rewrite is this port's own Rust against the pin's APIs; the Java was read for
behaviour only, and where the pin cannot express something (no item handler on a menu-less machine)
the deviation is recorded above instead of faked.

Slice 6 re-read the same repository at `ce2852db` (`block/core/FluidExtractorBlock.java`,
`block/core/tile/FluidExtractorTile.java` — its `work()`, its `EXTRACTION` map,
`maxLatexTankSize`, `block/core/tile/LatexProcessingUnitTile.java` — its two tanks, its nine output
slots, `AMOUNT_LATEX`/`AMOUNT_WATER` and `canIncrease`, `config/machine/core/FluidExtractorConfig.java`,
`LatexProcessingUnitConfig.java`, `recipe/FluidExtractorRecipe.java` — its codec, `findRecipe`'s
named-before-default order and the nine `init` recipes, `block/tile/IndustrialWorkingTile.java`'s
`work()`/`onFinishWork` order and `IndustrialProcessingTile.java`'s bar). The jar's own JSON
(blockstates, models, the two machines' textures, their loot tables, the nine
`recipe/fluid_extractor/*.json`, the two shaped recipes and the plastic's smelting recipe) was the
authority for every carried file. The clone was deleted after the findings; no Java was copied or
translated.

Slice 5 re-read the same repository at `ce2852db` (`block/core/DissolutionChamberBlock.java`,
`block/core/tile/DissolutionChamberTile.java`, `recipe/DissolutionChamberRecipe.java`,
`config/machine/core/DissolutionChamberConfig.java`, `block/tile/IndustrialProcessingTile.java`,
`module/ModuleCore.java`'s `DISSOLUTION_CHAMBER`/`DISSOLUTION_SERIALIZER`/`DISSOLUTION_TYPE`) and
Titanium at `e53e869` (`component/progress/ProgressBarComponent.java`'s `tickBar`,
`component/progress/MultiProgressBarHandler.update`), plus `mifa`'s own jar for the recipe families its
add-on names. The jar's own JSON (blockstate, model, front texture, loot, 49 chamber recipe files) was
the authority for every carried file; 23 of the 49 are carried (the rest name outputs this package does
not ship). Both clones were deleted after the findings; no Java was copied or translated.

Slice 4 re-read the same repository at `ce2852db` for the `ModuleCore` set (`module/ModuleCore.java`:
the four `registerBlockWithItem` frames, `registerGeneric` gears/plastic and the `for (DyeColor value
: DyeColor.values())` lens loop; `block/MachineFrameBlock.java` for `ofFullCopy(IRON_BLOCK)` and
`droppingSelf`; `item/LaserLensItem.java` for `stacksTo(1)` and the composed name;
`utils/CustomRarity.java` for the four custom rarities; `recipe/provider/IndustrialRecipeProvider.java`
for the recolour recipes' 16-item alternative list). The jar's own JSON (blockstates, models,
textures, loot tables, recipes, advancements, tags) was the authority for every carried file; where
the jar and code disagreed the jar won (there is no inverted lens item). The clone was deleted after
the findings; no Java was copied or translated.

## Review repairs (PR #600)

1. Staging is the orchestrator's (horizon-mods#686).
2. *"Fix the upstream link in the description from relative
   `Buuz135/Industrial-Foregoing` to its absolute GitHub URL"* — done, with
   Buuz135 credited.
3. *"Neither … includes a LICENSE/copyright notice"* — `mixins/industrialforegoing/LICENSE`
   and `NOTICE.md` travel inside the `.hnmod`, and both sit at the embedded
   content archive's root.
4. *"`water_condensator.json` requires `#c:gears/iron`,
   `#industrialforegoing:machine_frame/pity` and `#c:plastics`, but the content
   contains no item tags or implementations … A standalone installation
   therefore cannot craft the sole machine"* — see **Upstream defects fixed**.
5. *"Replace the stale staging/template audits"* (`test_stage.py:30`,
   `test_template.py:43-54,62`, `audit/src/main.rs:38-39`) — `test_stage.py`
   compares the plan with this bundle's declared counts, `test_template.py` is
   documented as the synthetic fixture it is, and the audit accepts the
   cancellable embedded-content injection.

## Upstream defects fixed

The carried recipe references three ingredient **tags**: `#c:gears/iron`,
`#c:plastics` and `industrialforegoing:machine_frame/pity`. Upstream they are
supplied by Industrial Foregoing's own machine frames and by other mods; this
package carries neither, so as written the recipe can never match and the one
machine it ships is uncraftable.

**2026-11-21 (slice 2), corrected repair.** The first repair made each ingredient
a **list** — the tag or a vanilla fallback. That shape is invalid at 26.3: the
loader logs `recipes: invalid ingredient (unresolved tag or malformed input)`
for every list naming an absent tag and drops the whole recipe, so the machine
stayed uncraftable and the error only appeared in the game log. Each ingredient
is now the vanilla fallback **alone** (`minecraft:slime_ball`, `minecraft:iron_block`,
`minecraft:iron_block`), the only shape that both loads and crafts in a standalone
package; the recipe's advancement also loses the `neoforge:item_exists`
condition 26.3 does not know (`unknown load conditions … file left out`) and its
`has_item` criterion names `minecraft:slime_ball` instead of the absent
`#c:plastics`. A user notices that the Water Condensator can be made in a plain
crafting table and that its recipe advancement unlocks.

Evidence: the game's own log lines are quoted in
[Slice 2](#slice-2--contents-survive-the-break--the-recipe-crafts-022-2026-11-21);
phase K of the e2e crafts the recipe and asserts output, count, consumption and
an empty wrong grid.

### Verification after the repairs

- Artifact: `industrialforegoing.hnmod`, 20,872 B, SHA-256 `2f874866896b55efe6c1d73157666235143f462711014802a2c49ba83424a43c` (rebuilt twice, identical bytes; `tools/package.py`; the embedded content equals `content/industrialforegoing.hmod`).
- `build-slot.sh e2e --job … --port ports/industrialforegoing -- tools/e2e.sh`: PASS, log `ports/_shared/evidence/industrialforegoing/e2e-repair.log` ends `EXIT:0` (`check-e2e-logs.py industrialforegoing --strict` exit 0).
- `python3 ports/tools/upstream_ready.py industrialforegoing` and `check-skills.py --notes ports/industrialforegoing`: exit 0.
