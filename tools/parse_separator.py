#!/usr/bin/env python3
"""Parse a `/industrialforegoing info` line of an **animal baby separator** into shell variables.

Called by `tools/e2e.sh` as `eval "$(python3 tools/parse_separator.py "$LINE")"`: it prints one
`NAME=value` line per field, all shell-quoted, plus `ok=1` when the line is a separator's (and
`ok=0` with nothing else when it is not). The line is the machine's whole state:

    Animal Baby Separator at [1040, 101, 0]: 9600/10000 FE, animals 2 (babies 1, adults 1),
    moving babies, progress 25/100, facing west, augments speed 1 efficiency 1.00, t=8123
"""
import re
import shlex
import sys

PATTERN = re.compile(
    r"Animal Baby Separator at \[(?P<x>-?\d+), (?P<y>-?\d+), (?P<z>-?\d+)\]: "
    r"(?P<energy>-?\d+)/(?P<efe>-?\d+) FE, "
    r"animals (?P<animals>-?\d+) \(babies (?P<babies>-?\d+), adults (?P<adults>-?\d+)\), "
    r"moving (?P<moving>\w+), "
    r"progress (?P<progress>-?\d+)/(?P<bar>-?\d+), "
    r"facing (?P<facing>\S+), "
    r"augments speed (?P<speed>-?\d+) efficiency (?P<efficiency>\d+\.\d+), t=(?P<t>-?\d+)$"
)


def main() -> int:
    line = sys.argv[1] if len(sys.argv) > 1 else ""
    match = PATTERN.search(line)
    if not match:
        print("ok=0")
        return 0
    print("ok=1")
    for key, value in match.groupdict().items():
        print(f"SP_{key.upper()}={shlex.quote(value)}")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
