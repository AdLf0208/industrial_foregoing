#!/usr/bin/env python3
"""Carry slice 55's **Sludge Refiner** (`industrialforegoing:sludge_refiner`) from the jar.

The unpacked jar (`ports/_shared/carry-work/industrialforegoing/jar/`) is the authority: its
four-variant blockstate, both models and its side/top textures (the rest comes from the shared
`base_block` model) are carried. The 26.3 block declaration, item definition, loot table,
creative-tab and pickaxe entries are written in the package's dialect, exactly as the other
machines' are.

The jar's `recipe/sludge_refiner.json` is the **block's crafting recipe** (a
`minecraft:crafting_shaped` of plastic, a bucket, furnaces, machine_frame/pity, a gold gear and
iron gears) and its advancement is carried with the 26.3-unknown `neoforge:conditions` removed.
`tags/item/sludge.json` is the completion's output pool (`IndustrialTags.Items.SLUDGE_OUTPUT`):
its members and their order are the jar's, because the draw is an index into that order.

    python3 tools/assemble_sludge.py            # write the files
    python3 tools/assemble_sludge.py --check    # exit 1 if the tree differs
"""

from __future__ import annotations

import argparse
import json
from pathlib import Path

ROOT = Path(__file__).resolve().parents[1]
JAR = ROOT.parent / "_shared/carry-work/industrialforegoing/jar"
MOD = "industrialforegoing"
BLOCK = "sludge_refiner"

COPIES = [
    f"assets/{MOD}/blockstates/{BLOCK}.json",
    f"assets/{MOD}/models/block/{BLOCK}.json",
    f"assets/{MOD}/models/item/{BLOCK}.json",
    f"assets/{MOD}/textures/block/{BLOCK}_side.png",
    f"assets/{MOD}/textures/block/{BLOCK}_top.png",
]

# `SludgeRefinerBlock` at `ce2852db`: `Properties.ofFullCopy(Blocks.IRON_BLOCK)` and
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

NAMES = [f"block.{MOD}.{BLOCK}"]


def pretty(value: object) -> bytes:
    return (json.dumps(value, indent=2, sort_keys=True) + "\n").encode()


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


def recipe() -> bytes:
    """The jar's shaped recipe in the package's string dialect, conditions removed."""
    raw = json.loads((JAR / f"data/{MOD}/recipe/{BLOCK}.json").read_text())
    key = {}
    for letter, ingredient in raw["key"].items():
        if "tag" in ingredient:
            key[letter] = f"#{ingredient['tag']}"
        else:
            key[letter] = ingredient["item"]
    return pretty(
        {
            "type": raw["type"],
            "category": raw.get("category", "misc"),
            "key": key,
            "pattern": raw["pattern"],
            "result": raw["result"],
        }
    )


def advancement() -> bytes:
    """The jar's recipe advancement without the 26.3-unknown neoforge condition."""
    raw = json.loads((JAR / f"data/{MOD}/advancement/recipes/misc/{BLOCK}.json").read_text())
    raw.pop("neoforge:conditions", None)
    return pretty(raw)


def sludge_tag() -> bytes:
    """The completion's pool, the jar's own tag: members and order kept (the draw is an index)."""
    raw = json.loads((JAR / f"data/{MOD}/tags/item/sludge.json").read_text())
    return (json.dumps(raw, indent=2) + "\n").encode()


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

    out[ROOT / f"data/{MOD}/horizon/block/{BLOCK}.json"] = pretty(MACHINE_BLOCK)
    out[ROOT / f"assets/{MOD}/items/{BLOCK}.json"] = pretty(
        {"model": {"type": "minecraft:model", "model": f"{MOD}:item/{BLOCK}"}}
    )
    out[ROOT / f"data/{MOD}/loot_table/blocks/{BLOCK}.json"] = loot_table(BLOCK)
    out[ROOT / f"data/{MOD}/recipe/{BLOCK}.json"] = recipe()
    out[ROOT / f"data/{MOD}/advancement/recipes/misc/{BLOCK}.json"] = advancement()
    out[ROOT / f"data/{MOD}/tags/item/sludge.json"] = sludge_tag()

    # The jar's own English name, read rather than retyped.
    jar_lang = json.loads((JAR / f"assets/{MOD}/lang/en_us.json").read_text())
    lang_path = ROOT / f"assets/{MOD}/lang/en_us.json"
    lang = json.loads(lang_path.read_text())
    lang.update({key: jar_lang[key] for key in NAMES})
    out[lang_path] = pretty(lang)

    # `ModuleResourceProduction.TAB_RESOURCE`: the same Resource Production tab as the rest.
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
    parser.add_argument(
        "--check",
        action="store_true",
        help="write nothing; exit 1 if any file differs",
    )
    args = parser.parse_args()
    files = planned()
    if args.check:
        stale = [
            str(path.relative_to(ROOT))
            for path, content in files.items()
            if not path.is_file() or path.read_bytes() != content
        ]
        for name in stale:
            print(f"stale: {name}")
        return 1 if stale else 0
    for path, content in files.items():
        path.parent.mkdir(parents=True, exist_ok=True)
        path.write_bytes(content)
        print(f"wrote {path.relative_to(ROOT)}")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
