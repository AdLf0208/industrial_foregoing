#!/usr/bin/env python3
"""Parse a `/industrialforegoing info` line of the **Mycelial Reactor** (slice 50).

Called by `tools/e2e.sh` as `eval "$(python3 tools/parse_reactor.py "$LINE")"`: one
shell-quoted `FS_<FIELD>=value` per field and `ok=1`, or `ok=0` for another machine's line.

`Mycelial Reactor at [760, 101, 0]: 0/100000000 FE, progress 0/100, rate 25000000 FE/t,
running 14/15, available 0/15, noted 14, newest 20340, worked false, facing north, t=20343`
"""
import re
import shlex
import sys

PATTERN = re.compile(
    r"Mycelial Reactor at \[(?P<x>-?\d+), (?P<y>-?\d+), (?P<z>-?\d+)\]: "
    r"(?P<energy>-?\d+)/(?P<cap>-?\d+) FE, "
    r"progress (?P<progress>-?\d+)/(?P<bar>-?\d+), "
    r"rate (?P<rate>-?\d+) FE/t, "
    r"running (?P<running>-?\d+)/(?P<required>-?\d+), "
    r"available (?P<available>-?\d+)/(?P<required2>-?\d+), "
    r"noted (?P<noted>-?\d+), newest (?P<newest>-?\d+), "
    r"worked (?P<worked>true|false), "
    r"facing (?P<facing>\S+), t=(?P<t>-?\d+)$"
)


def main() -> int:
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
