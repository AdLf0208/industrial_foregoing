#!/usr/bin/env python3
"""Parse a `/industrialforegoing info` line of a **fermentation station** (slice 25).

Called by `tools/e2e.sh` as `eval "$(python3 tools/parse_fermentation.py "$LINE")"`: one
shell-quoted `NAME=value` per field and `ok=1`, or `ok=0` for another machine's line.

`--tanks <REPLY>` reads a `data get block <pos> fluids` reply and prints `IN=`, `OUT=` and `CAT=`
as `id|amount` for this machine's three declared tanks, so the leg can assert the saved tanks
themselves and not only the parsed `info` readout. An empty tank entry still reports its declared
id with amount 0, because the pin writes `minecraft:empty` when the last mB were drained.
"""
import re
import shlex
import sys

PATTERN = re.compile(
    r"Fermentation Station at \[(?P<x>-?\d+), (?P<y>-?\d+), (?P<z>-?\d+)\]: "
    r"(?P<energy>-?\d+)/(?P<efe>-?\d+) FE, "
    r"industrialforegoing:raw_ore_meat (?P<input_mb>-?\d+)/(?P<tank>-?\d+) mB, "
    r"industrialforegoing:fermented_ore_meat (?P<output_mb>-?\d+)/(?P<otank>-?\d+) mB, "
    r"catalyst (?P<catalyst_fluid>\S+) (?P<catalyst_mb>-?\d+)/(?P<ctank>-?\d+) mB, "
    r"progress (?P<progress>-?\d+)/(?P<bar>-?\d+), "
    r"production (?P<production>-?\d+) x(?P<amount>-?\d+) \((?P<ticks>-?\d+)t\), "
    r"seal (?P<seal>-?\d+), "
    r"facing (?P<facing>\S+), "
    r"augments speed (?P<speed>-?\d+) efficiency (?P<efficiency>\d+\.\d+), t=(?P<t>-?\d+)$"
)

DECLARED = [
    "industrialforegoing:raw_ore_meat",
    "industrialforegoing:fermented_ore_meat",
    "industrialforegoing:pink_slime",
]


def tanks(reply: str) -> str:
    """The `id|amount` of each declared tank in a `data get block … fluids` reply."""
    found = []
    for entry in re.findall(r"\{[^{}]*\}", reply):
        fluid = re.search(r'Fluid: "([^"]+)"', entry)
        amount = re.search(r"Amount: (\d+)", entry)
        if fluid and amount:
            found.append((fluid.group(1), amount.group(1)))
    lines = []
    for index, name in enumerate(("IN", "OUT", "CAT")):
        fluid, amount = found[index] if index < len(found) else (DECLARED[index], "0")
        if fluid == "minecraft:empty":
            fluid = DECLARED[index]
        lines.append(f"{name}={shlex.quote(f'{fluid}|{amount}')}")
    return "\n".join(lines)


def main() -> int:
    if len(sys.argv) > 1 and sys.argv[1] == "--tanks":
        print(tanks(sys.argv[2] if len(sys.argv) > 2 else ""))
        return 0
    line = sys.argv[1] if len(sys.argv) > 1 else ""
    match = PATTERN.search(line)
    if not match:
        print("ok=0")
        return 0
    print("ok=1")
    for key, value in match.groupdict().items():
        print(f"FM_{key.upper()}={shlex.quote(value)}")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
