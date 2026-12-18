#!/usr/bin/env python3
"""Parse a `/industrialforegoing info` line of the **Biofuel Generator** (slice 52).

Called by `tools/e2e.sh` as `eval "$(python3 tools/parse_biofuel.py "$LINE")"`: one
shell-quoted `FU_<FIELD>=value` per field and `ok=1`, or `ok=0` for another machine's line.

`Biofuel Generator at [880, 101, 0]: 0/1000000 FE, industrialforegoing:biofuel 1/4000 mB,
progress 0/100, rate 160 FE/t, facing west, t=21012`
"""
import re
import shlex
import sys

PATTERN = re.compile(
    r"Biofuel Generator at \[(?P<x>-?\d+), (?P<y>-?\d+), (?P<z>-?\d+)\]: "
    r"(?P<energy>-?\d+)/(?P<cap>-?\d+) FE, "
    r"industrialforegoing:biofuel (?P<tank>-?\d+)/(?P<tcap>-?\d+) mB, "
    r"progress (?P<progress>-?\d+)/(?P<bar>-?\d+), "
    r"rate (?P<rate>-?\d+) FE/t, "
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
        print(f"FU_{key.upper()}={shlex.quote(value)}")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
