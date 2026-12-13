#!/usr/bin/env python3
"""Parse a `/industrialforegoing info` line of a **fluid collector** (slice 22).

Called by `tools/e2e.sh` as `eval "$(python3 tools/parse_fluidcollector.py "$LINE")"`: one
shell-quoted `NAME=value` per field and `ok=1`, or `ok=0` for another machine's line.

`--tank <REPLY>` reads a `data get block <pos> fluids` reply and prints `fluid|mb`, so the leg can
assert the block entity's own `fluids` list as well as the parsed `info` readout.
"""
import re
import shlex
import sys

PATTERN = re.compile(
    r"Fluid Collector at \[(?P<x>-?\d+), (?P<y>-?\d+), (?P<z>-?\d+)\]: "
    r"(?P<energy>-?\d+)/(?P<efe>-?\d+) FE, "
    r"(?P<fluid>\S+) (?P<mb>-?\d+)/(?P<tank>-?\d+) mB, "
    r"progress (?P<progress>-?\d+)/(?P<bar>-?\d+), "
    r"pointing \[(?P<px>-?\d+), (?P<py>-?\d+), (?P<pz>-?\d+)\], "
    r"facing (?P<facing>\S+), "
    r"augments speed (?P<speed>-?\d+) efficiency (?P<efficiency>\d+\.\d+), t=(?P<t>-?\d+)$"
)


def tank(reply: str) -> str:
    amount = re.search(r"Amount: (\d+)", reply)
    fluid = re.search(r'Fluid: "([^"]+)"', reply)
    return f"{fluid.group(1) if fluid else 'none'}|{amount.group(1) if amount else '0'}"


def main() -> int:
    if len(sys.argv) > 1 and sys.argv[1] == "--tank":
        print(tank(sys.argv[2] if len(sys.argv) > 2 else ""))
        return 0
    line = sys.argv[1] if len(sys.argv) > 1 else ""
    match = PATTERN.search(line)
    if not match:
        print("ok=0")
        return 0
    print("ok=1")
    for key, value in match.groupdict().items():
        print(f"FC_{key.upper()}={shlex.quote(value)}")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
