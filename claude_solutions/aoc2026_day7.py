"""AoC 2026 Day 7: find SHOVEL (part 1) and X (part 2) from relative position clues.

Every line is a linear equation, and x and y never mix, so they share one system:
    N is at x,y           ->  N         = (x, y)
    N is +dx,+dy from M   ->  N - M     = (dx, dy)
    N is between A and B  ->  2N - A - B = (0, 0)

Solving one clue at a time ("if both ends are known, fill in the middle") stalls,
because some names only get pinned down by *combining* clues. Example from the
input:
    WGD is between X and TDWW
    WGD is between TDWW and RHD
WGD and TDWW are never pinned down, but (X+TDWW)/2 = (TDWW+RHD)/2 gives X = RHD.

So we just run Gauss-Jordan elimination with exact fractions over sparse rows
(dict of name -> coefficient). A name is located once its fully reduced row has
no other names left in it.

Usage: python3 claude_solutions/aoc2026_day7.py [input.txt]
"""
from __future__ import annotations

import re
import sys
from fractions import Fraction
from typing import Dict, List, Tuple

Row = Dict[str, Fraction]
Equation = Tuple[Row, Fraction, Fraction]  # coefficients, right-hand x, right-hand y

FROM_RE = re.compile(r"([+-]?\d+),([+-]?\d+) from (\w+)$")


def add_coef(row: Row, name: str, value: int) -> None:
    row[name] = row.get(name, Fraction(0)) + value


def parse(text: str) -> list[Equation]:
    eqs: list[Equation] = []
    for line in text.splitlines():
        if not line.strip():
            continue
        name, rest = line.split(" is ", 1)
        row: Row = {}
        if rest.startswith("at "):
            x, y = map(int, rest[3:].split(","))
            add_coef(row, name, 1)
        elif rest.startswith("between "):
            a, b = rest[len("between "):].split(" and ")
            add_coef(row, name, 2)
            add_coef(row, a, -1)
            add_coef(row, b, -1)
            x = y = 0
        else:
            m = FROM_RE.match(rest)
            if not m:
                raise ValueError(f"cannot parse: {line}")
            x, y = int(m[1]), int(m[2])
            add_coef(row, name, 1)
            add_coef(row, m[3], -1)
        eqs.append(({k: v for k, v in row.items() if v}, Fraction(x), Fraction(y)))
    return eqs


def solve(eqs: list[Equation]) -> dict[str, Equation]:
    """Gauss-Jordan: every pivot row is kept reduced against all other pivots."""
    pivots: dict[str, Equation] = {}
    for row, x, y in eqs:
        row = dict(row)
        # Eliminate every name that already owns a pivot row.
        while True:
            name = next((n for n in row if n in pivots), None)
            if name is None:
                break
            c = row[name]
            prow, px, py = pivots[name]
            for n, v in prow.items():
                row[n] = row.get(n, Fraction(0)) - c * v
            x, y = x - c * px, y - c * py
            row = {n: v for n, v in row.items() if v}
        if not row:
            if x or y:
                raise ValueError("clues contradict each other")
            continue  # redundant clue
        # New pivot: normalise and substitute it into existing pivot rows.
        name = next(iter(row))
        c = row[name]
        row = {n: v / c for n, v in row.items()}
        x, y = x / c, y / c
        for pname, (prow, px, py) in list(pivots.items()):
            if name in prow:
                k = prow[name]
                new = dict(prow)
                for n, v in row.items():
                    new[n] = new.get(n, Fraction(0)) - k * v
                pivots[pname] = ({n: v for n, v in new.items() if v}, px - k * x, py - k * y)
        pivots[name] = (row, x, y)
    return pivots


def locate(pivots: dict[str, Equation], name: str) -> tuple[Fraction, Fraction]:
    if name not in pivots or len(pivots[name][0]) != 1:
        raise ValueError(f"{name} is not determined by the clues")
    _, x, y = pivots[name]
    return x, y


def fmt(p: tuple[Fraction, Fraction]) -> str:
    return ",".join(str(v) for v in p)


def main() -> None:
    path = sys.argv[1] if len(sys.argv) > 1 else "input.txt"
    eqs = parse(open(path).read())
    pivots = solve(eqs)
    print("Part 1 (SHOVEL):", fmt(locate(pivots, "SHOVEL")))
    try:
        print("Part 2 (X):", fmt(locate(pivots, "X")))
    except ValueError as e:
        print("Part 2:", e)


if __name__ == "__main__":
    main()
