"""Check periodic isolated-one exclusions. See gap_diamonds.md for the proof.

A gap alphabet is a tuple of exact lengths with the last one a lower bound.
Only the standard library and the repo's Kosaraju implementation are used.
"""

from collections import deque
from itertools import product

from strip_graph import components


def successors(row, center, width):
    """Bits 0..width-1 are sites 1..width. Allow either exterior bit."""
    mask = (1 << width) - 1
    base = ((row << 1) | center) ^ (row | (row >> 1))
    yield base & mask
    top = 1 << (width - 1)
    if not row & top:
        yield (base ^ top) & mask


def graph(states, width, gaps):
    # Phase 0 is a pulse. Count zeros since the last pulse up to the cap.
    cap = gaps[-1]
    phases = {t: [min(t + 1, cap)] for t in range(cap + 1)}
    for t in gaps:
        phases[t].append(0)
    index = {v: i for i, v in enumerate(states)}
    out = [[] for _ in states]
    rev = [[] for _ in states]
    for i, (t, row) in enumerate(states):
        for y in successors(row, int(t == 0), width):
            for u in phases[t]:
                j = index.get((u, y))
                if j is not None:
                    out[i].append(j)
                    rev[j].append(i)
    return out, rev


def unresolved(states, width, gaps):
    """Keep cyclic components with pulses and nonconstant output at some phase."""
    out, rev = graph(states, width, gaps)
    for group in components(out, rev)[1]:
        if len(group) == 1 and group[0] not in out[group[0]]:
            continue
        colors = {}
        for i in group:
            t, x = states[i]
            colors.setdefault(t, set()).add(x & 1)
        if 0 in colors and any(t and len(bits) > 1 for t, bits in colors.items()):
            yield [states[i] for i in group]


def refine(gaps, limit, *, include_cap=True):
    # Omitting the capped phase leaves just the exact gaps before it.
    groups = [[(phase, 0) for phase in range(gaps[-1] + int(include_cap))]]
    for width in range(1, limit + 1):
        remaining = []
        for group in groups:
            states = [(t, x | (z << (width - 1))) for t, x in group for z in (0, 1)]
            remaining.extend(unresolved(states, width, gaps))
        groups = remaining
        if not groups:
            break
    return sorted(groups, key=len)


def diamond_counts(states, out, rev):
    """Return counts (split, rejoin, both) of off-diagonal unordered pairs.

    Return None if paths can disagree at a zero between a split and a rejoin.
    States must be sorted by phase. Each byte stores two reachability flags.
    """
    phases = [t for t, x in states]
    outputs = [x & 1 if t else 1 for t, x in states]
    end = {t: i + 1 for i, t in enumerate(phases)}
    flags = [bytearray(end[t] - i) for i, t in enumerate(phases)]
    counts = []
    both = 0
    for direction, edges in ((1, out), (2, rev)):
        queue = deque((i, i) for i in range(len(states)))
        count = 0
        while queue:
            u, v = queue.popleft()
            for a in edges[u]:
                for b in edges[v]:
                    if a == b or phases[a] != phases[b]:
                        continue
                    i, j = (a, b) if a < b else (b, a)
                    mark = flags[i][j - i]
                    if mark & direction:
                        continue
                    if mark:
                        if outputs[i] != outputs[j]:
                            return None
                        both += 1
                    flags[i][j - i] = mark | direction
                    queue.append((i, j))
                    count += 1
        counts.append(count)
    return (*counts, both)


def check(gaps, width):
    results = []
    for group in refine(gaps, width):
        group.sort()
        counts = diamond_counts(group, *graph(group, width, gaps))
        if counts is None:
            raise ValueError(f"ambiguous diamond for {gaps}, width {width}")
        results.append((len(group), *counts))
    print(f"gaps {gaps}, width {width}: {results}", flush=True)
    return results


def self_check():
    # Literal local rule including the exterior, independent of packed shifts.
    for width in range(1, 9):
        for c, x in product(range(2), range(1 << width)):
            expected = set()
            for z in (0, 1):
                bits = [c] + [(x >> i) & 1 for i in range(width)] + [z]
                y = sum((bits[i] ^ (bits[i+1] | bits[i+2])) << i for i in range(width))
                expected.add(y)
            assert set(successors(x, c, width)) == expected
    # A fork can disagree if it cannot rejoin on the same input. Adding
    # a common destination creates an ambiguous diamond.
    states = [(0, 0), (1, 0), (1, 1)]
    assert diamond_counts(states, [[1, 2], [], []], [[], [0], [0]]) == (1, 0, 0)
    assert diamond_counts(states, [[1, 2], [0], [0]], [[1, 2], [0], [0]]) is None


def check_lower_bound():
    # Omit phase 10, so only the exact gaps 7 and 9 are available.
    gaps = (7, 9, 10)
    for states in refine(gaps, 20, include_cap=False):
        states.sort()
        if diamond_counts(states, *graph(states, 20, gaps)) is None:
            print("Exact gaps 7 and 9, width 20: ambiguous diamond", len(states))
            return
    raise AssertionError("expected an ambiguous diamond at width 20")


if __name__ == "__main__":
    self_check()
    check_lower_bound()
    check((7, 10), 13)
    check((9, 11), 13)
    check((9, 10, 11, 13), 19)
    check((9, 10, 12, 15), 20)
    check((7, 9, 13, 14, 15, 17), 21)
