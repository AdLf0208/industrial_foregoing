# Industrial Foregoing — Horizon port (the Water Condensator, the Dissolution Chamber, the Core set and the animal and sewage machines)

A Horizon mod for **Industrial Foregoing 1.21-3.6.39**
(`Buuz135/Industrial-Foregoing`, **MIT**): the Water Condensator, a machine
with a 10,000 FE buffer and a 16,000 mB tank that condenses water out of the
air when at least two of its six sides are water source blocks; the
**Dissolution Chamber**, which runs its own recipe type (23 carried recipes:
the three higher machine frames, the 16 lenses and the four addon items) from
eight input slots, three output slots, two tanks of the mod's own fluids and a
10,000 FE buffer at 90 FE a tick; and the `ModuleCore` item and block set — the
four machine frames, the iron, gold and diamond gears, plastic and the 16
coloured laser lenses, with the tags the pack's add-ons bind to.

**LOCAL-ONLY** until the maintainer approves publishing (ARCHITECTURE.md §8).
MIT is licence rank 0 (permissive); approval is still required.

Industrial Foregoing is a framework-sized tech mod (~60 machines on the
Titanium library, plus add-ons); this port ships **one machine family with its
FE buffer** and the second machine its own add-ons depend on, not a framework. Provenance and hashes are in
`ports/_shared/carry-work/industrialforegoing/SOURCE.md`; the behaviour reading
and the slice boundary are in `FINDINGS.md`; the ladder, deviations and gaps are
in `notes.md`; the content decisions are in `CONTENT.md`.

## What it does

| | |
|---|---|
| Buffer | 10,000 FE (`WaterCondensatorConfig.maxStoredPower`), in and out on every side |
| Tank | 16,000 mB, water only, drain-only (the machine fills it) |
| Rule | fewer than 2 water source blocks beside it: nothing; 2 or more and ≥ 1,000 FE: `sources × 100` mB for 1,000 FE; 2 or more and < 1,000 FE: `sources × 50` mB for free |
| Bar | starts full (100), counts down a tick; after an attempt the next value is 10 (powered), 50 (unpowered) or 100 (idle), as Titanium's `workAmount` sets it |
| Placement | `subfacing` (Titanium's `FOUR_WAY`), the face turning toward the placer |
| Broken | the item carries the machine's FE, water and bar (vanilla `minecraft:block_entity_data`), and placing it restores them |
| Recipe | craftable in a plain crafting table from `#c:plastics`, `#c:gears/iron` and `#industrialforegoing:machine_frame/pity` |
| Core set | four machine frames (placed, pickaxe-mined, they drop themselves), three gears, plastic and 16 recolourable lenses, with `industrialforegoing:machine_frame/*`, `c:gears`, `c:gears/*` and `c:plastics` |
| Lenses | any lens plus the colour's dye (`#c:dyes/<colour>`) makes that colour's lens |
| Chamber buffer | 10,000 FE (`DissolutionChamberConfig.maxStoredPower`), 90 FE a tick (`powerPerTick`) |
| Chamber tanks | 8,000 mB in, 16,000 mB out, `industrialforegoing:latex`/`:pink_slime`/`:ether_gas` — declared fluid keys; `/industrialforegoing fluid` fills the tank (the pin's fluid insert takes only water and lava) |
| Chamber recipe | its own type, `industrialforegoing:dissolution_chamber`: 0–8 item ingredients, an input fluid, a `processingTime`, an item output — matched only when the input slots hold **exactly** the recipe's item set |
| Chamber products | `machine_frame_simple/advanced/supreme`, the 16 lenses, `speed_addon_tier_1/2`, `efficiency_addon_tier_1/2` |

## The sewage chain (0.2.14)

The **Sewer** (`industrialforegoing:sewer`) is a 100-tick `RangeType.TOP` machine: it counts the
animals in the block above, fills its drain-only 8,000 mB `industrialforegoing:sewage` tank with
**50 mB an animal**, and spends 10 FE × (animals + 1) from its 10,000 FE buffer (the jar's own
`++amount`). The **Sewage Composter** (`industrialforegoing:sewage_composter`) takes 1,000 mB of
sewage in a fill-only 8,000 mB tank and, over a 100-tick bar at 40 FE a tick, inserts one
`industrialforegoing:fertilizer` into its 12-slot output-only container. `/industrialforegoing
sewage <pos> <mB>` writes the composter's tank (mod fluids have no insert path at this pin);
`info` reads the tank back through the declared capability. The jar's second sewer tank (essence,
fed by XP orbs and players) is not in this slice.

## The Plant Gatherer (0.2.16)

The **Plant Gatherer** (`industrialforegoing:plant_gatherer`) is an input-free machine with a
10,000 FE buffer, a 40-tick bar and a 15-slot output container. At range 0 it works the single cell
behind its `subfacing`: a mature crop is harvested for its own block drops (rolled from the crop's
loot table), the cell becomes air, and the operation spends 400 FE and rests `floor(40 × 0.3) = 12`
ticks. An immature crop, a full output or an empty buffer spends nothing and rests the full bar.
The sludge/ether tanks and the ether-bar replant path are not in this slice. Its shaped recipe is
carried from the jar and names `#c:plastics`, `#c:gears/gold` and `machine_frame/pity`.

## The Plant Sower (0.2.17)

The **Plant Sower** (`industrialforegoing:plant_sower`) is the planting half of the agriculture
family: a 9-slot input container, a 10,000 FE buffer and a 40-tick bar. Its artefact's
`RangeType.TOP_UP` works the cell **two blocks above** the machine, with the soil one above.
With a seed whose block can live on that soil, one operation plants the seed's default state
(`minecraft:wheat_seeds` → `minecraft:wheat[age=0]` on farmland), consumes one item and spends
1,000 FE, resting `floor(40 × 0.2) = 8` ticks. A powered miss still spends
`powerPerOperation / 50 = 20` FE and rests 16 ticks; an uncharged buffer spends nothing and rests
the full bar. The 9-slot GUI filter, the sludge/ether tanks and the `SpecialPlantable` branch are
not in this slice. Its shaped recipe (`PBP/LML/GRG`) is carried from the jar and names
`#c:plastics`, `#c:gears/iron`, `machine_frame/pity`, a flower pot, two pistons and redstone.

## The Fluid Placer (0.2.18)

The **Fluid Placer** (`industrialforegoing:fluid_placer`) writes one bucket of fluid into the cell
opposite its six-way `facing`. Its artefact's 100-tick bar, 10,000 FE buffer and externally
fill-only 16,000 mB tank spend **1,000 FE and 1,000 mB** per operation, resting `floor(100 × 1) =
100` ticks; a waterloggable target is waterlogged instead. An empty tank, a source-fluid cell or an
uncharged buffer writes nothing and spends nothing. The two config comments that said 400 FE and
8,000 mB are stale — the fields (1,000 and 16,000) are the behaviour. Its shaped recipe
(`PBP/BMB/SRS`) is carried from the jar and names `#c:plastics`, water buckets, `machine_frame/pity`,
redstone and `#c:gears/iron`.

## The Block Placer (0.2.19)

The **Block Placer** (`industrialforegoing:block_placer`) is the fluid placer's sibling: a
six-way machine with an **18-slot input container**, a 10,000 FE buffer and a 100-tick bar. Its
artefact's `RangeType.BEHIND` places the first block item in the input into the single cell
opposite its `facing`, consuming one, for exactly **1,000 FE** and a `floor(100 × 1) = 100`-tick
rest. An empty input, an occupied cell or an uncharged buffer writes nothing and spends nothing.
The stale "400FE" comment is rejected in favour of the 1,000 field (as in slices 16–19); the
Next-slice prose's "9-slot" is rejected in favour of the tile's `3 * 6 = 18`. Its shaped recipe
(`PDP/DMD/PRP`) is carried from the jar and names `#c:plastics`, **droppers**, `machine_frame/pity`
and redstone.

## The Rocket Mycelial Generator (0.2.44)

The Rocket Mycelial Generator (`industrialforegoing:mycelial_rocket`) burns firework rockets for
their computed burn (`(int) (80 * power)` ticks at `60 * flight` FE/t) into a 100,000 FE
extract-only buffer. Its `onTick` **levitation aura** (deviation 132, closed in 0.2.44) runs every
fifth game tick while the smart gate passes and it can start or is burning: every living entity in
its ±3 box gains Levitation for 10 ticks at amplifier 2.

## The mycelial generators' neighbour FE push (0.2.46)

Every mycelial generator now pushes its buffer into the machines beside it every tick, exactly as
Titanium's `GeneratorTile.serverTick` does: in `Direction.values()` order, each neighbour that
answers an energy capability takes up to `getExtractingEnergy()` (100,000 FE), and the generator
loses exactly what was accepted. The push runs after the level's tick, when the generator is back
in the world and its own energy capability is readable. Proven in game: one primed gunpowder tick
leaves the explosive generator at **0 FE** while a Water Condensator beside it reads the **160 FE**
it generated, and the same burning generator with the neighbour removed keeps the next tick's
160 FE.

## The Mycelial Reactor (0.2.47)

The Mycelial Reactor (`industrialforegoing:mycelial_reactor`) is the controller of the **mycelial
network**: it is not a structural multiblock, but a single block that counts one running instance
of every generator type. Each generator records itself every fifth game tick while its bar can
increase and is burning or able to start; the reactor's scan accepts a type when a reactor last
counted it at least five ticks ago and the generator ran within the last five ticks (`lastTracked`
/ `lastRun`). When every type this package ships answers, the scan consumes the network and the
reactor's five-tick bar adds **25,000,000 FE** a tick to a **100,000,000 FE** buffer whose extract
limit is the capacity, so the shared neighbour push serves it too. Deviation from upstream: the
network is keyed by level instead of the placer's UUID, and it counts the **fifteen** types this
package ships (`mycelial_slimey` is still `blocked(declared-fluid-key:minecraft:milk)`) instead of
all sixteen, so the controller is usable rather than permanently inert. Proven in game: fourteen
running generator types leave it unlatched at 0 FE; the fifteenth latches it and one bar tick
makes exactly 25,000,000 FE.

## The BioReactor (0.2.48)

The BioReactor (`industrialforegoing:bioreactor`) is a working machine: a 10,000 FE buffer, a
fill-only 16,000 mB water tank, a drain-only 16,000 mB biofuel tank and a 3x3 input container. Its
100-tick bar counts down; on completion it spends **400 FE** and, when the water and the biofuel
room allow, drains and produces `((slots - 1) * 40 + 93) * slots + 2` mB, shrinking every filled
slot by one. A slot counts only when its item is in one of the seven input tags
(`industrialforegoing:bioreactor` plus `c:crops`, `c:dyes`, `minecraft:skulls`, `c:mushrooms`,
`c:seeds`, `minecraft:saplings`). The `industrialforegoing:bioreactor` recipe type is a JEI display
grouping upstream and the tile never consults a recipe; the port registers it as such. Proven in
game: two tagged inputs turn 268 mB of water into 268 mB of biofuel for exactly 400 FE; an
unlisted input fills a slot but does nothing; a listed input without water is not consumed; one
slot makes 95 mB.

## The Biofuel Generator (0.2.49)

The Biofuel Generator (`industrialforegoing:biofuel_generator`) burns the biofuel the BioReactor
makes. It is a generator like the mycelial ones: a **1,000,000 FE** buffer with no external insert
and a **500 FE/t** extract limit (it pushes to its neighbours every tick), a fill-only **4,000 mB**
biofuel tank, and a bar that counts down. Its `consumeFuel` drains **1 mB** and returns **4**, so
one mB burns four ticks at **160 FE/t** — **640 FE a mB**; `canStart` needs biofuel and buffer
room, and the smart gate pauses the burn when the buffer cannot take another rate. The 100-tick
constructor bar only delays the first start. Proven in game: an empty tank burns nothing (bar
untouched); one mB makes exactly 640 FE over four ticks, the tank falls to 0 and the bar resets to
4; two dry steps change nothing.

## The Pitiful Generator (0.2.50)

The Pitiful Generator (`industrialforegoing:pitiful_generator`) is a furnace-fuel generator: one
fuel slot takes any item with a positive smelting burn time (coal burns 1,600 ticks), into a
**100,000 FE** buffer with no external insert and a **1,000 FE/t** extract limit (it pushes to its
neighbours every tick), on a bar that counts down from the fuel's burn time. Every generating tick
adds **30 FE**; one item (keeping any crafting remainder) is taken when the bar starts. Unlike the
mycelial generators it is **not smart**: the bar burns even at a full buffer, so the FE is wasted
at the capacity clamp. Proven in game: one primed coal tick raises the buffer by exactly 30 FE and
reads 1599/1600; a full buffer still consumes the coal; a neighbour pulls exactly 1,000 FE from a
5,000 FE buffer; an empty or non-fuel slot collapses the bar and changes nothing.

## The Resourceful Furnace (0.2.51)

The Resourceful Furnace (`industrialforegoing:resourceful_furnace`) is a three-slot furnace: three
one-item input slots, three output slots, a **drain-only 16,000 mB essence tank** and a **10,000 FE**
buffer, on one shared **100-tick** bar that costs **40 FE a tick** and runs the level's own
`minecraft:smelting` recipes (a data pack's too). A completion smelts every input slot whose
product fits an output slot, in slot order, and adds `(int)(experience × 20)` mB of essence per
smelted item. Speed and efficiency augments move the bar as on every machine. Proven in game: one
iron ore becomes one iron ingot and 14 mB of essence for exactly 40 FE; three ores smelt on one
tick into 48 mB; an empty input does nothing; a full output keeps the input.

## The Sludge Refiner (0.2.52)

The Sludge Refiner (`industrialforegoing:sludge_refiner`) turns sludge into random "earth-like"
items: a **fill-only 8,000 mB** sludge tank, a **15-slot output-only** container and a **10,000 FE**
buffer, on the shared **100-tick** bar that costs **40 FE a tick**. A completion needs at least
**500 mB** of sludge in the tank; it draws one item from the `industrialforegoing:sludge` item tag
(the jar's `SLUDGE_OUTPUT`: dirt, clay, gravel, sand, red sand, soul sand) with the level's random,
and only when the output can take it does it drain exactly **500 mB** and insert one. Speed and
efficiency augments move the bar as on every machine. Proven in game: 500 mB makes one tag item
for 40 FE; 499 mB makes nothing and spends nothing; a full output drains nothing but the working
tick still spends its FE; a pinned second tag index draws a different member.

## The Animal Baby Separator (0.2.53)

The Animal Baby Separator (`industrialforegoing:animal_baby_separator`) splits a pen by age: a
four-way machine with a **10,000 FE** buffer and a **100-tick counting-down** bar that, at zero and
with **400 FE**, moves the first animal in the **single block behind** it that matches the mode to
the block **in front** of it. The mode is the saved `movingAdults` boolean: babies by default, adults
after the toggle (upstream's GUI button; here `/industrialforegoing mode <x> <y> <z> <0|1>`). A move
spends 400 FE and rests the bar at `floor(bar × 0.25)`; nothing matching, or a short buffer, spends
nothing and rests it full. Speed and efficiency augments move the bar as on every machine. Proven
in game: one adult and one baby behind it move the baby out and leave the adult for exactly 400 FE;
an empty buffer moves nobody; the toggle moves the adult instead.

## The Animal Feeder (0.2.54)

The Animal Feeder (`industrialforegoing:animal_feeder`) pairs a pen: a four-way machine with an
**18-slot input**, a **10,000 FE** buffer and a **100-tick counting-down** bar that, at zero and
with **400 FE**, scans the **single block behind** it and feeds the first two adults of the **same
class** that can fall in love, one item from its input to each. Both then enter love. A pair spends
400 FE and rests the bar at `floor(bar × 0.5)`; no animal, more than **35**, no pair, or a short
buffer spends nothing and rests it full. Speed and efficiency augments move the bar as on every
machine. The food each animal takes is the vanilla 26.3 `*_food` item tag (carried as a table: the
pin has no food query). Proven in game: two cows behind it with wheat in the input both read
`InLove` for exactly 400 FE; one cow alone changes nothing; an area over 35 animals refuses.

## Layout

```
horizon-mod.toml                   the only manifest and the only identity (api 0.2, [native] pins)
Cargo.toml                         one crate; its only dependency is horizon-mod-api from .horizon/sdk/
src/lib.rs                         the one #[mod_api::horizon_mod] impl Hooks, the Machine Part,
                                   the block entity type, the energy/fluid declarations, the commands
src/runtime.rs                     pure: the bar, the attempt, the buffer, the augments (26 tests),
                                   byte-identical to the retired .hnmod port's runtime.rs
src/biofuel.rs                     pure: the Biofuel Generator's burn, bar and tank (15 tests)
src/biofuelnet.rs                  the generator's game side: declarations, tick, readout
src/pitiful.rs                     pure: the Pitiful Generator's burn and bar (10 tests)
src/pitifulnet.rs                  its game side: declarations, tick, readout
src/resourceful.rs                 pure: the Resourceful Furnace's bar and slots (15 tests)
src/resourcefulnet.rs              its game side: declarations, the smelting table, tick, readout
src/chamber.rs                     pure: the dissolution chamber's rules (20 tests) — tanks,
                                   the exact-set matcher, the bar, 90 FE a tick, the augments
src/dissolution.rs                 the chamber's game side: its declarations, the recipe table
                                   read through recipes_of_type, the tick, the readout
assets/industrialforegoing/        the carried blockstate, models, textures, item definition, lang
data/industrialforegoing/          the block/tab declarations, loot table, recipe, advancement;
data/minecraft/tags/block/         the pickaxe tag
industrialforegoing.hmod           the built package (code + content in one flat file)
CONTENT.md                         what is carried and what is written
FINDINGS.md                        jar inventory, upstream behaviour, slice boundary
notes.md                           the record: the SDK migration, deviations, gaps, verification
tools/assemble_content.py          the jar → assets/data carry pipeline
tools/assemble_biofuel.py          the Biofuel Generator's jar → package carry (--check)
tools/assemble_pitiful.py          the Pitiful Generator's jar → package carry (--check)
tools/assemble_resourceful.py     the Resourceful Furnace's jar → package carry (--check)
tools/verify_content.py            the cross-reference of the carried content (--selftest, --package)
tools/craft_recipe.py              crafts every shaped recipe in game (the tags, the frame, the gears)
tools/recolor.py                   crafts the 16 lens recolours in the player's 2x2, counts before/after
tools/parse_biofuel.py             parses a Biofuel Generator `info` line into shell variables
tools/parse_pitiful.py             parses a Pitiful Generator `info` line into shell variables
tools/parse_resourceful.py         parses a Resourceful Furnace `info` line into shell variables
tools/parse_chamber.py             parses a chamber `info` line into shell variables
tools/parse_blockplacer.py         parses a block placer `info` line into shell variables
tools/e2e.sh                       the in-game scenario (needs a launcher-built game; see notes.md)
```

## Commands (harness controls)

```
/industrialforegoing info <x> <y> <z>                 FE, tanks, bar, recipe (both machines)
/industrialforegoing energy <x> <y> <z> <amount>      set the buffer
/industrialforegoing water <x> <y> <z> <amount>       set the tank
/industrialforegoing progress <x> <y> <z> <ticks>     set the bar (either machine)
/industrialforegoing drain <x> <y> <z> <amount>       drain through the tank capability
/industrialforegoing fluid <x> <y> <z> <fluid> <amt>  set the chamber's input tank (latex, pink_slime, …)
/industrialforegoing biofuel <x> <y> <z> <amount>     set the biofuel tank (BioReactor out, Biofuel Generator in)
/industrialforegoing sludge <x> <y> <z> <amount>     set the sludge refiner's tank
/industrialforegoing pick <x> <y> <z> <index>        pin the sludge refiner's next tag draw
/industrialforegoing mode <x> <y> <z> <0|1>          the separator's movingAdults toggle
```

Upstream ships no commands; these exist so the harness can read and set a
machine without a GUI (precedent `/powah info|set`, `/charginggadgets energy`).

## Build and checks

Everything builds and runs hosted (Tier G primary) through
`ports/tools/gh-slice.sh` on `test/github-actions-industrialforegoing`; the
workflow runs fmt/clippy/test, the package build twice (byte-identical),
check/fits and the full e2e with the inverted SELFTEST leg, and uploads the
`.hmod` artifact that `gh-slice.sh mirror` verifies and deploys:

```sh
ports/tools/gh-slice.sh prepare industrialforegoing
ports/tools/gh-slice.sh dispatch industrialforegoing --kind full
ports/tools/gh-slice.sh watch-bg industrialforegoing <run-id>
ports/tools/gh-slice.sh await industrialforegoing <run-id>
ports/tools/gh-slice.sh mirror industrialforegoing <run-id>
```

The dev host does not compile a slice; `ports/_shared/github-actions-pipeline.md`
is the canonical procedure and `ports/tools/LOCAL-BUILD-GUARD.md` explains the
owner-licensed exceptions. The `.hmod` is the deliverable: `mirror` deploys it to
the port root.
