"""AoC 2026 Day 5: Rhythmic Factory — BFS over screen values.

Each button is a function int -> int. The reachable values form a graph
starting at 0, so both parts are a breadth-first search:
  Part 1: expand the frontier exactly 3 times (no limit on value size).
  Part 2: expand until the frontier is empty, dropping any transition whose
          result has more than 4 digits (the button "does nothing", i.e. a
          self-loop, which adds nothing new). At most 10_000 states.

Digit operations go through str() so multi-digit [A] / [A->B] work too,
and leading zeros vanish naturally via int().

Usage: python3 claude_solutions/aoc2026_day5.py [input.txt]
"""
from __future__ import annotations

import sys
from typing import Callable


def parse_button(tok: str) -> Callable[[int], int]:
    s = tok.strip("[]")
    if s == "oct":
        return lambda n: int(oct(n)[2:])
    if s == "bksp":
        return lambda n: n // 10
    if "->" in s:
        a, b = s.split("->")
        return lambda n: int(str(n).replace(a, b))
    if s[0] == "*":
        k = int(s[1:])
        return lambda n: n * k
    if s[0] == "/":
        k = int(s[1:])
        return lambda n: n // k
    return lambda n: int(str(n) + s)  # "0" + "3" -> 3, so the 0 rule is free


def reachable(buttons, max_presses=None, limit=None) -> set[int]:
    seen = {0}
    frontier = [0]
    presses = 0
    while frontier and (max_presses is None or presses < max_presses):
        nxt = []
        for n in frontier:
            for b in buttons:
                m = b(n)
                if limit is not None and m >= limit:
                    continue
                if m not in seen:
                    seen.add(m)
                    nxt.append(m)
        frontier = nxt
        presses += 1
    return seen


def main() -> None:
    path = sys.argv[1] if len(sys.argv) > 1 else "input.txt"
    with open(path) as f:
        buttons = [parse_button(t) for t in f.read().split()]
    print(sum(reachable(buttons, max_presses=3)))
    print(sum(reachable(buttons, limit=10_000)))


if __name__ == "__main__":
    main()
