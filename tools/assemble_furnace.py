#!/usr/bin/env python3
"""Carry slice 27's **Furnace Mycelial Generator** (`industrialforegoing:mycelial_furnace`).

The unpacked jar (`ports/_shared/carry-work/industrialforegoing/jar/`) is the authority: its
four-variant blockstate, both block models (the tier's and the shared `mycelial_generator`
parent), the item model, the `furnace` front/side textures and the parent's side texture, its
shaped recipe (`BBB/BCB/RMR`) and its advancement are carried. The 26.3 block declaration, item
definition, loot table, creative-tab and pickaxe entries are written in the package's dialect,
exactly as the other machines' are. All four recipe ingredients (`#c:storage_blocks/coal`,
a furnace, `#industrialforegoing:machine_frame/simple`, redstone) ship here or in vanilla, so
this recipe is carried (unlike the washing factory's). The `#c:storage_blocks/coal` item tag
has no member in this package yet, so the one in vanilla's convention set is declared here
(`minecraft:coal_block`), in the same shape as the existing `storage_blocks/redstone` tag.

The jar's `neoforge:conditions` load gate is unknown to 26.3 and is dropped; object ingredients
are respelled as 26.3 strings (`"#tag"` / `"id"`).

    python3 tools/assemble_furnace.py            # write the files
    python3 tools/assemble_furnace.py --check    # exit 1 if the tree differs
"""

from __future__ import annotations

import argparse
import json
from pathlib import Path
import sys

ROOT = Path(__file__).resolve().parents[1]
JAR = ROOT.parent / "_shared/carry-work/industrialforegoing/jar"
MOD = "industrialforegoing"
BLOCK = "mycelial_furnace"

COPIES = [
    f"assets/{MOD}/blockstates/{BLOCK}.json",
    f"assets/{MOD}/models/block/{BLOCK}.json",
    "assets/industrialforegoing/models/block/mycelial_generator.json",
    f"assets/{MOD}/models/item/{BLOCK}.json",
    "assets/industrialforegoing/textures/block/generators/generator_front_furnace.png",
    "assets/industrialforegoing/textures/block/generators/generator_side_furnace.png",
    "assets/industrialforegoing/textures/block/generators/generator_side.png",
]

# `MycelialGeneratorBlock` at `ce2852db`: `Properties.ofFullCopy(IRON_BLOCK)` and
# `RotationType.FOUR_WAY`, the jar's four `subfacing` variants carried unchanged.
MACHINE_BLOCK = {
    "template": "minecraft:iron_block",
    "properties": {
        "hardness": 5.0,
        "explosion_resistance": 6.0,
        "requires_tool": True,
        "sounds": "minecraft:iron_block",
    },
    "default_state": {"subfacing": "north"},
    "state_properties": {
        "subfacing": {
            "type": "enum",
            "values": ["north", "south", "east", "west"],
        }
    },
}

# The recipe's B ingredient (`Tags.Items.STORAGE_BLOCKS_COAL`): vanilla's one member.
COAL_TAG = {"values": ["minecraft:coal_block"]}

NAMES = [f"block.{MOD}.{BLOCK}"]


def pretty(value: object) -> bytes:
    return (json.dumps(value, indent=2, sort_keys=True) + "\n").encode()


def upgrade_ingredient(value: object) -> object:
    if isinstance(value, list):
        raise SystemExit(f"an ingredient list this slice cannot carry: {value!r}")
    if isinstance(value, dict) and "tag" in value:
        return f"#{value['tag']}"
    if isinstance(value, dict) and "item" in value:
        return value["item"]
    return value


def upgraded_recipe(path: Path) -> bytes:
    value = json.loads(path.read_text())
    value.pop("neoforge:conditions", None)
    for key, ingredient in list(value.get("key", {}).items()):
        value["key"][key] = upgrade_ingredient(ingredient)
    return pretty(value)


def conditionless(path: Path) -> bytes:
    value = json.loads(path.read_text())
    value.pop("neoforge:conditions", None)
    return pretty(value)


def loot_table(name: str) -> bytes:
    return pretty(
        {
            "type": "minecraft:block",
            "pools": [
                {
                    "bonus_rolls": 0.0,
                    "entries": [{"type": "minecraft:item", "name": f"{MOD}:{name}"}],
                    "rolls": 1.0,
                    "condition": {"type": "minecraft:survives_explosion"},
                }
            ],
            "random_sequence": f"{MOD}:blocks/{name}",
        }
    )


def merged(path: Path, values: list[str], key: str = "values") -> bytes:
    value = json.loads(path.read_text())
    for wanted in values:
        if wanted not in value[key]:
            value[key].append(wanted)
    value[key].sort()
    return pretty(value)


def planned() -> dict[Path, bytes]:
    out: dict[Path, bytes] = {}
    for name in COPIES:
        out[ROOT / name] = (JAR / name).read_bytes()

    out[ROOT / f"data/{MOD}/recipe/{BLOCK}.json"] = upgraded_recipe(
        JAR / f"data/{MOD}/recipe/{BLOCK}.json"
    )
    out[ROOT / f"data/{MOD}/advancement/recipes/misc/{BLOCK}.json"] = conditionless(
        JAR / f"data/{MOD}/advancement/recipes/misc/{BLOCK}.json"
    )
    out[ROOT / f"data/{MOD}/horizon/block/{BLOCK}.json"] = pretty(MACHINE_BLOCK)
    out[ROOT / f"assets/{MOD}/items/{BLOCK}.json"] = pretty(
        {"model": {"type": "minecraft:model", "model": f"{MOD}:item/{BLOCK}"}}
    )
    out[ROOT / f"data/{MOD}/loot_table/blocks/{BLOCK}.json"] = loot_table(BLOCK)
    out[ROOT / "data/c/tags/item/storage_blocks/coal.json"] = pretty(COAL_TAG)

    jar_lang = json.loads((JAR / f"assets/{MOD}/lang/en_us.json").read_text())
    lang_path = ROOT / f"assets/{MOD}/lang/en_us.json"
    lang = json.loads(lang_path.read_text())
    lang.update({key: jar_lang[key] for key in NAMES})
    out[lang_path] = pretty(lang)

    out[ROOT / f"data/{MOD}/horizon/creative_tab/resource_production.json"] = merged(
        ROOT / f"data/{MOD}/horizon/creative_tab/resource_production.json",
        [f"{MOD}:{BLOCK}"],
        "items",
    )
    out[ROOT / "data/minecraft/tags/block/mineable/pickaxe.json"] = merged(
        ROOT / "data/minecraft/tags/block/mineable/pickaxe.json",
        [f"{MOD}:{BLOCK}"],
    )
    return out


def main() -> int:
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--check", action="store_true", help="exit 1 if the tree differs")
    args = parser.parse_args()
    if not JAR.is_dir():
        print(f"missing the unpacked jar: {JAR}", file=sys.stderr)
        return 2
    files = planned()
    differences = 0
    for path, content in files.items():
        if args.check:
            if not path.is_file() or path.read_bytes() != content:
                print(f"differs: {path.relative_to(ROOT)}")
                differences += 1
            continue
        path.parent.mkdir(parents=True, exist_ok=True)
        path.write_bytes(content)
    if args.check:
        print(
            f"checked {len(files)} furnace files: "
            + ("identical" if differences == 0 else f"{differences} differ")
        )
        return 0 if differences == 0 else 1
    print(f"wrote {len(files)} furnace files")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
