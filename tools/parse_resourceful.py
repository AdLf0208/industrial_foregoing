#!/usr/bin/env python3
"""Parse a `/industrialforegoing info` line of a **resourceful furnace** (slice 54).

Called by `tools/e2e.sh` as `eval "$(python3 tools/parse_resourceful.py "$LINE")"`: one
shell-quoted `NAME=value` per field and `ok=1`, or `ok=0` for another machine's line.

Each slot reads `id|count`, or `empty|0` for an empty one.
"""
import re
import shlex
import sys

PATTERN = re.compile(
    r"Resourceful Furnace at \[(?P<x>-?\d+), (?P<y>-?\d+), (?P<z>-?\d+)\]: "
    r"(?P<energy>-?\d+)/(?P<efe>-?\d+) FE, "
    r"essence (?P<essence>-?\d+)/(?P<tank>-?\d+) mB, "
    r"capability (?P<cap>\S+) (?P<cap_mb>-?\d+) mB, "
    r"progress (?P<progress>-?\d+)/(?P<bar>-?\d+), "
    r"facing (?P<facing>\S+), "
    r"inputs (?P<inputs>.*?), outputs (?P<outputs>.*?), "
    r"augments speed (?P<speed>-?\d+) efficiency (?P<efficiency>\d+\.\d+), "
    r"t=(?P<t>-?\d+)$"
)


def slots(value: str, prefix: str) -> dict[str, str]:
    """`id xN` (or `empty`) per slot -> `RF_<PREFIX><n>=id|count`."""
    out: dict[str, str] = {}
    for index, token in enumerate(value.split(",")):
        token = token.strip()
        if token == "empty" or not token:
            out[f"{prefix}{index}"] = "empty|0"
        else:
            item, count = token.rsplit(" x", 1)
            out[f"{prefix}{index}"] = f"{item}|{count}"
    return out


def main() -> int:
    line = sys.argv[1] if len(sys.argv) > 1 else ""
    match = PATTERN.search(line)
    if not match:
        print("ok=0")
        return 0
    print("ok=1")
    fields = match.groupdict()
    inputs = slots(fields.pop("inputs"), "RF_INPUT")
    outputs = slots(fields.pop("outputs"), "RF_OUTPUT")
    for key, value in fields.items():
        print(f"RF_{key.upper()}={shlex.quote(value)}")
    for key, value in {**inputs, **outputs}.items():
        print(f"{key}={shlex.quote(value)}")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
