#!/usr/bin/env python3
"""Parse a `/industrialforegoing info` line of a **washing factory** (slice 24).

Called by `tools/e2e.sh` as `eval "$(python3 tools/parse_washing.py "$LINE")"`: one
shell-quoted `NAME=value` per field and `ok=1`, or `ok=0` for another machine's line.

`--tanks <REPLY>` reads a `data get block <pos> fluids` reply and prints `IN=<id>|<mb>` and
`OUT=<id>|<mb>` for this machine's two declared fluids, so the leg can assert the saved tanks
themselves and not only the parsed `info` readout.
"""
import re
import shlex
import sys

PATTERN = re.compile(
    r"Washing Factory at \[(?P<x>-?\d+), (?P<y>-?\d+), (?P<z>-?\d+)\]: "
    r"(?P<energy>-?\d+)/(?P<efe>-?\d+) FE, "
    r"industrialforegoing:meat (?P<input_mb>-?\d+)/(?P<tank>-?\d+) mB, "
    r"industrialforegoing:raw_ore_meat (?P<output_mb>-?\d+)/(?P<otank>-?\d+) mB, "
    r"progress (?P<progress>-?\d+)/(?P<bar>-?\d+), "
    r"facing (?P<facing>\S+), "
    r"input (?P<input_item>\S+), "
    r"augments speed (?P<speed>-?\d+) efficiency (?P<efficiency>\d+\.\d+), t=(?P<t>-?\d+)$"
)

INPUT = "industrialforegoing:meat"
OUTPUT = "industrialforegoing:raw_ore_meat"


def tanks(reply: str) -> str:
    """The `id|amount` of each declared tank in a `data get block … fluids` reply."""
    found: dict[str, str] = {}
    for entry in re.findall(r"\{[^{}]*\}", reply):
        fluid = re.search(r'Fluid: "([^"]+)"', entry)
        amount = re.search(r"Amount: (\d+)", entry)
        if fluid and amount:
            found[fluid.group(1)] = amount.group(1)
    input_value = shlex.quote(f"{INPUT}|{found.get(INPUT, 'none|0')}")
    output_value = shlex.quote(f"{OUTPUT}|{found.get(OUTPUT, 'none|0')}")
    return f"IN={input_value}\nOUT={output_value}"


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
        print(f"WF_{key.upper()}={shlex.quote(value)}")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
