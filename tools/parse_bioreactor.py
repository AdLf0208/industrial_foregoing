#!/usr/bin/env python3
"""Parse a `/industrialforegoing info` line of the **BioReactor** (slice 51).

Called by `tools/e2e.sh` as `eval "$(python3 tools/parse_bioreactor.py "$LINE")"`: one
shell-quoted `FT_<FIELD>=value` per field and `ok=1`, or `ok=0` for another machine's line.

`Bio Reactor at [820, 101, 0]: 0/10000 FE, minecraft:water 3732/16000 mB,
industrialforegoing:biofuel 268/16000 mB, progress 100/100, efficiency 2/9 (22%),
facing west, augments speed 1 efficiency 1.00, slots none, t=20412`
"""
import re
import shlex
import sys

PATTERN = re.compile(
    r"Bio Reactor at \[(?P<x>-?\d+), (?P<y>-?\d+), (?P<z>-?\d+)\]: "
    r"(?P<energy>-?\d+)/(?P<cap>-?\d+) FE, "
    r"minecraft:water (?P<water>-?\d+)/(?P<wcap>-?\d+) mB, "
    r"industrialforegoing:biofuel (?P<biofuel>-?\d+)/(?P<bcap>-?\d+) mB, "
    r"progress (?P<progress>-?\d+)/(?P<bar>-?\d+), "
    r"efficiency (?P<filled>-?\d+)/(?P<total>-?\d+) \((?P<percent>-?\d+)%\), "
    r"facing (?P<facing>\S+), "
    r"augments speed (?P<speed>-?\d+) efficiency (?P<augment>\d+\.\d+), "
    r"slots (?P<input>\S+), t=(?P<t>-?\d+)$"
)


def main() -> int:
    line = sys.argv[1] if len(sys.argv) > 1 else ""
    match = PATTERN.search(line)
    if not match:
        print("ok=0")
        return 0
    print("ok=1")
    for key, value in match.groupdict().items():
        print(f"FT_{key.upper()}={shlex.quote(value)}")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
