#!/usr/bin/env python3
"""Parse a `/industrialforegoing info` line of a **disenchantment mycelial generator** (slice 40).

Called by `tools/e2e.sh` as `eval "$(python3 tools/parse_culinary.py "$LINE")"`: one
shell-quoted `NAME=value` per field and `ok=1`, or `ok=0` for another machine's line.

`--slot0 <ITEMS>` reads a `data get block <pos> Items` reply and prints `id|count` for the
entry whose `Slot` is 0, so the leg can assert the saved fuel count itself and not only the
parsed `info` readout (which names the item but not its count). The entry is found by brace
matching, so a saved stack carrying a nested `components` compound still reads as one entry.
"""
import re
import shlex
import sys

PATTERN = re.compile(
    r"Disenchantment Generator at \[(?P<x>-?\d+), (?P<y>-?\d+), (?P<z>-?\d+)\]: "
    r"(?P<energy>-?\d+)/(?P<efe>-?\d+) FE, "
    r"progress (?P<progress>-?\d+)/(?P<bar>-?\d+), "
    r"rate (?P<rate>-?\d+) FE/t, "
    r"facing (?P<facing>\S+), "
    r"input (?P<input>\S+), output (?P<output>\S+), t=(?P<t>-?\d+)$"
)


def slot0(items: str, slot: int = 0) -> str:
    """The `id|count` of the stack in the given slot of a `data get block … Items` reply."""
    for match in re.finditer(rf"Slot: {slot}b", items):
        # The entry brace is the one still open at the Slot field: a stack
        # carrying nested compounds (a potion's `components`) has closed
        # inner braces before `Slot`, so the nearest `{` is not the entry.
        stack = []
        for index, char in enumerate(items[: match.start()]):
            if char == "{":
                stack.append(index)
            elif char == "}" and stack:
                stack.pop()
        if not stack:
            continue
        start = stack[-1]
        depth = 0
        end = start
        while end < len(items):
            if items[end] == "{":
                depth += 1
            elif items[end] == "}":
                depth -= 1
                if depth == 0:
                    break
            end += 1
        entry = items[start : end + 1]
        ident = re.search(r'id: "([^"]+)"', entry)
        count = re.search(r"count: (\d+)", entry)
        return f"{ident.group(1) if ident else 'none'}|{count.group(1) if count else '0'}"
    return "none|0"


def main() -> int:
    if len(sys.argv) > 1 and sys.argv[1] in ("--slot0", "--slot1"):
        slot = int(sys.argv[1][-1])
        print(slot0(sys.argv[2] if len(sys.argv) > 2 else "", slot))
        return 0
    line = sys.argv[1] if len(sys.argv) > 1 else ""
    match = PATTERN.search(line)
    if not match:
        print("ok=0")
        return 0
    print("ok=1")
    for key, value in match.groupdict().items():
        print(f"DE_{key.upper()}={shlex.quote(value)}")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
