#!/usr/bin/env python3
"""Parse a `/industrialforegoing info` line of a **magma mycelial generator** (slice 26).

Called by `tools/e2e.sh` as `eval "$(python3 tools/parse_magma.py "$LINE")"`: one
shell-quoted `NAME=value` per field and `ok=1`, or `ok=0` for another machine's line.

`--tanks <REPLY>` reads a `data get block <pos> fluids` reply and prints `IN=` as `id|amount`
for this machine's one declared tank, so the leg can assert the saved tank itself and not only
the parsed `info` readout. An empty tank entry still reports its declared id with amount 0,
because the pin writes `minecraft:empty` when the last mB were drained.
"""
import re
import shlex
import sys

PATTERN = re.compile(
    r"Magma Generator at \[(?P<x>-?\d+), (?P<y>-?\d+), (?P<z>-?\d+)\]: "
    r"(?P<energy>-?\d+)/(?P<efe>-?\d+) FE, "
    r"minecraft:lava (?P<lava_mb>-?\d+)/(?P<tank>-?\d+) mB, "
    r"progress (?P<progress>-?\d+)/(?P<bar>-?\d+), "
    r"rate (?P<rate>-?\d+) FE/t, "
    r"facing (?P<facing>\S+), "
    r"input (?P<input>\S+), t=(?P<t>-?\d+)$"
)

DECLARED = "minecraft:lava"


def tanks(reply: str) -> str:
    """The `id|amount` of the declared tank in a `data get block … fluids` reply."""
    found = []
    for entry in re.findall(r"\{[^{}]*\}", reply):
        fluid = re.search(r'Fluid: "([^"]+)"', entry)
        amount = re.search(r"Amount: (\d+)", entry)
        if fluid and amount:
            found.append((fluid.group(1), amount.group(1)))
    fluid, amount = found[0] if found else (DECLARED, "0")
    if fluid == "minecraft:empty":
        fluid = DECLARED
    return f"IN={shlex.quote(f'{fluid}|{amount}')}"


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
        print(f"MG_{key.upper()}={shlex.quote(value)}")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
