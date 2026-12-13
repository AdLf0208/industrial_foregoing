#!/usr/bin/env python3
"""Parse a `/industrialforegoing info` line of a **fluid sieving machine** (slice 23).

Called by `tools/e2e.sh` as `eval "$(python3 tools/parse_fluidsieving.py "$LINE")"`: one
shell-quoted `NAME=value` per field and `ok=1`, or `ok=0` for another machine's line.

`--slot0 <ITEMS>` reads a `data get block <pos> Items` reply and prints `id|count` for the entry
whose `Slot` is 0, so the in-game leg can assert exactly one dust in `container.0`.
"""
import re
import shlex
import sys

PATTERN = re.compile(
    r"Fluid Sieving Machine at \[(?P<x>-?\d+), (?P<y>-?\d+), (?P<z>-?\d+)\]: "
    r"(?P<energy>-?\d+)/(?P<efe>-?\d+) FE, "
    r"(?P<fluid>\S+) (?P<mb>-?\d+)/(?P<tank>-?\d+) mB, "
    r"progress (?P<progress>-?\d+)/(?P<bar>-?\d+), "
    r"facing (?P<facing>\S+), "
    r"sand (?P<sand>-?\d+), "
    r"output (?P<output>.*), "
    r"augments speed (?P<speed>-?\d+) efficiency (?P<efficiency>\d+\.\d+), t=(?P<t>-?\d+)$"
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
        print(f"FS_{key.upper()}={shlex.quote(value)}")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
