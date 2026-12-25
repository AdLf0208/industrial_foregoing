#!/usr/bin/env python3
"""Parse a `/industrialforegoing info` line of a **sludge refiner** (slice 55).

Called by `tools/e2e.sh` as `eval "$(python3 tools/parse_sludge.py "$LINE")"`: one
shell-quoted `NAME=value` per field and `ok=1`, or `ok=0` for another machine's line.

Each output slot reads `id|count`, or `empty|0` for an empty one.
"""
import re
import shlex
import sys

PATTERN = re.compile(
    r"Sludge Refiner at \[(?P<x>-?\d+), (?P<y>-?\d+), (?P<z>-?\d+)\]: "
    r"(?P<energy>-?\d+)/(?P<efe>-?\d+) FE, "
    r"sludge (?P<sludge>-?\d+)/(?P<tank>-?\d+) mB, "
    r"capability (?P<cap>\S+) (?P<cap_mb>-?\d+) mB, "
    r"progress (?P<progress>-?\d+)/(?P<bar>-?\d+), "
    r"facing (?P<facing>\S+), "
    r"outputs (?P<outputs>.*?), "
    r"augments speed (?P<speed>-?\d+) efficiency (?P<efficiency>\d+\.\d+), "
    r"t=(?P<t>-?\d+)$"
)


def slots(value: str, prefix: str) -> dict[str, str]:
    """`id xN` (or `empty`) per slot -> `SL_<PREFIX><n>=id|count`."""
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
    outputs = slots(fields.pop("outputs"), "SL_OUTPUT")
    for key, value in fields.items():
        print(f"SL_{key.upper()}={shlex.quote(value)}")
    for key, value in outputs.items():
        print(f"{key}={shlex.quote(value)}")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
