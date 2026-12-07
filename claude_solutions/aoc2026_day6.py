"""AoC 2026 Day 6: Obscured Airfield — recover an n x n grid graph's layout.

The input is an undirected n x n grid graph with scrambled labels.

Key fact: in a grid graph, BFS distance is Manhattan distance. So if corner
A sits at (0, 0) and an *adjacent* corner B sits at (n-1, 0):
    dA = x + y
    dB = (n-1 - x) + y
  =>  x = (dA - dB + n-1) / 2,   y = (dA + dB - (n-1)) / 2
Two BFS runs give every light's coordinates; no walking or bookkeeping.

Part 1: the middle light is at ((n-1)/2, (n-1)/2).
Part 2: our layout differs from the target by one of the 8 symmetries of the
square plus a translation. Try all 8, pin the translation with light 1,
keep the one that also puts lights 2 and 3 where required.

Usage: python3 claude_solutions/aoc2026_day6.py [input.txt] [--example]
"""
from __future__ import annotations

import sys
from collections import defaultdict, deque
from itertools import product

TARGETS = {1: (47, 30), 2: (29, 59), 3: (56, 35)}
EXAMPLE_TARGETS = {1: (11, 20), 2: (10, 22), 3: (12, 20)}


def parse(text: str) -> dict[int, set[int]]:
    adj: dict[int, set[int]] = defaultdict(set)
    for line in text.split():
        a, rest = line.split("-")
        for b in rest.split(","):
            adj[int(a)].add(int(b))
            adj[int(b)].add(int(a))
    return adj


def bfs(adj: dict[int, set[int]], start: int) -> dict[int, int]:
    dist = {start: 0}
    q = deque([start])
    while q:
        u = q.popleft()
        for v in adj[u]:
            if v not in dist:
                dist[v] = dist[u] + 1
                q.append(v)
    return dist


def layout(adj: dict[int, set[int]]) -> tuple[int, dict[int, tuple[int, int]]]:
    n = round(len(adj) ** 0.5)
    assert n * n == len(adj), "not a square grid"
    corners = [v for v in adj if len(adj[v]) == 2]
    a = corners[0]
    dA = bfs(adj, a)
    b = next(c for c in corners if dA[c] == n - 1)  # an adjacent corner
    dB = bfs(adj, b)
    pos = {v: ((dA[v] - dB[v] + n - 1) // 2, (dA[v] + dB[v] - n + 1) // 2) for v in adj}
    return n, pos


SYMMETRIES = [  # (swap axes?, sign x, sign y): all 8 elements of D4
    (swap, sx, sy) for swap, sx, sy in product((False, True), (1, -1), (1, -1))
]


def apply(sym, p):
    swap, sx, sy = sym
    x, y = (p[1], p[0]) if swap else p
    return sx * x, sy * y


def orient(pos, targets):
    for sym in SYMMETRIES:
        r1 = apply(sym, pos[1])
        tx, ty = targets[1][0] - r1[0], targets[1][1] - r1[1]

        def place(v, sym=sym, tx=tx, ty=ty):
            rx, ry = apply(sym, pos[v])
            return rx + tx, ry + ty

        if all(place(k) == t for k, t in targets.items()):
            return place
    raise ValueError("no symmetry matches the target placement")


def main() -> None:
    args = [a for a in sys.argv[1:] if a != "--example"]
    if "--example" in sys.argv:
        text, targets, query = "7-8 6-9,8 1-4,6 5-7,6,2 9-2,4 3-1 8-3", EXAMPLE_TARGETS, 7
    else:
        text = open(args[0] if args else "input.txt").read()
        targets, query = TARGETS, 2026

    adj = parse(text)
    n, pos = layout(adj)
    mid = ((n - 1) // 2, (n - 1) // 2)
    print(next(v for v, p in pos.items() if p == mid))
    x, y = orient(pos, targets)(query)
    print(f"{x},{y}")


if __name__ == "__main__":
    main()
