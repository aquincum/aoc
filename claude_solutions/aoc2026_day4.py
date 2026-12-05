"""AoC 2026 Day 4: Perilous Pier — brute-force over periods.

Idea: the printer repeats an instruction list of length p, so position i of the
barcode is printed by instruction i % p. A period p works iff, for every
residue r in 0..p, all *known* colours at positions r, r+p, r+2p, ... agree
(the '?' positions can be anything). The answer for a barcode is the smallest
such p; p = len(s) always works, so a result is guaranteed.

Usage: python3 claude_solutions/aoc2026_day4.py [input.txt]
"""
import sys


def min_period(s: str) -> int:
    for p in range(1, len(s) + 1):
        # s[r::p] is every p-th char starting at r: one residue class
        if all(len({c for c in s[r::p] if c != "?"}) <= 1 for r in range(p)):
            return p
    return len(s)


def main() -> None:
    path = sys.argv[1] if len(sys.argv) > 1 else "input.txt"
    with open(path) as f:
        lines = [line.strip() for line in f if line.strip()]
    print(sum(min_period(line) for line in lines))
    print(min_period("".join(lines)))


if __name__ == "__main__":
    main()
