#!/usr/bin/env python3
"""Parse a `/industrialforegoing info` line of the **Pitiful Generator** (slice 53).

Called by `tools/e2e.sh` as `eval "$(python3 tools/parse_pitiful.py "$LINE")"`: one
shell-quoted `FV_<FIELD>=value` per field and `ok=1`, or `ok=0` for another machine's line.

`--slot0 <ITEMS>` reads a `data get block <pos> Items` reply and prints `id|count` for the
entry whose `Slot` is 0, so the leg can assert the saved fuel count itself and not only the
parsed `info` readout (which names the item but not its count).

`Pitiful Generator at [900, 101, 0]: 30/100000 FE, progress 1599/1600, rate 30 FE/t,
facing west, input minecraft:coal, t=21012`
"""
import re
import shlex
import sys

PATTERN = re.compile(
    r"Pitiful Generator at \[(?P<x>-?\d+), (?P<y>-?\d+), (?P<z>-?\d+)\]: "
    r"(?P<energy>-?\d+)/(?P<cap>-?\d+) FE, "
    r"progress (?P<progress>-?\d+)/(?P<bar>-?\d+), "
    r"rate (?P<rate>-?\d+) FE/t, "
    r"facing (?P<facing>\S+), "
    r"input (?P<input>\S+), t=(?P<t>-?\d+)$"
)


def slot0(items: str) -> str:
    """The `id|count` of the stack in slot 0 of a `data get block … Items` reply."""
    for entry in re.findall(r"\{[^{}]*\}", items):
        if not re.search(r"Slot: 0b", entry):
            continue
        ident = re.search(r'id: "([^"]+)"', entry)
        count = re.search(r"count: (\d+)", entry)
        return f"{ident.group(1) if ident else 'none'}|{count.group(1) if count else '0'}"
    return "none|0"


def main() -> int:
    if len(sys.argv) > 1 and sys.argv[1] == "--slot0":
        print(slot0(sys.argv[2] if len(sys.argv) > 2 else ""))
        return 0
    line = sys.argv[1] if len(sys.argv) > 1 else ""
    match = PATTERN.search(line)
    if not match:
        print("ok=0")
        return 0
    print("ok=1")
    for key, value in match.groupdict().items():
        print(f"FV_{key.upper()}={shlex.quote(value)}")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
