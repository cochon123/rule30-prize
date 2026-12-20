"""Finite lemmas for run_period.md. All words run from west to east."""

from itertools import product


def check(condition):
    if not condition:
        raise AssertionError("failed a run-period certificate")


def words(n):
    return product((0, 1), repeat=n)


def step(x):
    """Discard the two output sites with a missing input."""
    return tuple(a ^ (b | c) for a, b, c in zip(x, x[1:], x[2:]))


def strip(rows, boundary):
    return {step((boundary,) + x + (e,)) for x in rows for e in (0, 1)}


def walls():
    s = set(words(5))
    for _ in range(9):
        s = strip(s, 1)
    check({x[:2] for x in s} == {(0, 1)})

    s = set(words(14))
    for _ in range(15):
        s = strip(s, 0)
    delays = []
    for _ in range(8):
        s = strip(s, 1)
        check((0,) * 14 not in s)
        delays.append(max(x.index(1) for x in s))
    check(delays == [6, 4, 13, 8, 6, 4, 9, 1])
    print("Nine black inputs force 01. Delays after 15 whites:", delays)


def predecessor(bit, pair):
    b, c = pair
    return bit ^ (b | c), b


def scan(image, pair):
    for bit in reversed(image):
        pair = predecessor(bit, pair)
    return pair


def carry_maps():
    # Generate the semigroup, remembering whether a zero has been scanned.
    pairs = tuple(words(2))
    todo = [(pairs, False)]
    seen = set(todo)
    while todo:
        states, zero = todo.pop()
        for b in (0, 1):
            entry = (tuple(predecessor(b, s) for s in states), zero or b == 0)
            if entry not in seen:
                seen.add(entry)
                todo.append(entry)
        if not zero:
            continue
        f = dict(zip(pairs, states))
        cyclic = {s for s in pairs if f[f[s]] == s}
        for s in pairs:
            y = f[f[s]]
            if y not in cyclic:
                check(y == (1, 1) and (1, 0) in cyclic)
                for b in (0, 1):
                    check(predecessor(b, y) == predecessor(b, (1, 0)))
            # Every periodic point on four states returns by step four.
            x = s
            for _ in range(4):
                x = f[x]
                check(x != s or s in cyclic)
    print("Distinct carry maps for words containing zero:", sum(z for _, z in seen))


def reset_free(x):
    # The extra bit to the west of the marker can have either value.
    return not any(len(run) % 3 == 1 for run in
                   "".join(map(str, x)).split("0")[1:-1])


def edge(x):
    # Eight cells starting at the first black move one cell west.
    return step((0, 0) + x)


def packed(x):
    return sum(b << i for i, b in enumerate(x))


def collars():
    for length in (1, 4, 7):
        for west in (0, 1):
            block = (west, 0) + (1,) * length + (0,)
            check(len({scan(block, a) for a in words(2)}) == 1)

    def possible(x):
        return reset_free((0,) + x)

    all_rows = {(1,) + x for x in words(7)}
    candidates = {x for x in all_rows if possible(x)}
    after_two = set()
    counts = []
    for age in range(9):
        counts.append(sum(map(possible, all_rows)))
        if age in (4, 6):
            after_two.update(x for x in candidates if possible(x))
        all_rows = {edge(x) for x in all_rows}
        candidates = {edge(x) for x in candidates}
    check(counts == [30, 30, 10, 6, 6, 3, 1, 1, 0])
    check(set(map(packed, after_two)) == {59, 187, 251})
    next_word = {packed(x): packed(edge(x)) for x in words(8)}
    check([next_word[i] for i in (59, 187, 251, 147, 19, 123)]
          == [147, 19, 19, 251, 123, 19])
    print("Reset-free eastern collars by age:", counts)
    print("After two possible gains:", sorted(map(packed, after_two)))


def lanes(d):
    """Overlapping chunks from a row and its spatial translate."""
    chunks = []
    for x in words(2 * d + 1):
        if "010" in "".join(map(str, x)):
            continue
        u = x
        for _ in range(d - 1):
            u = step(u)
        chunks.append((x, u, step(u)[0]))

    graph = {}
    for x, u, b in chunks:
        for y, v, c in chunks:
            if b != c or u[:2] == v[:2] or u[1:] == v[1:]:
                continue
            graph.setdefault((x[:-1], y[:-1]), []).append(((x[1:], y[1:]), b))

    def reachable(start):
        seen = {start}
        todo = [start]
        while todo:
            for nxt, _ in graph.get(todo.pop(), ()):
                if nxt not in seen:
                    seen.add(nxt)
                    todo.append(nxt)
        return seen

    # A spatial period of the image swaps the two lanes. Every edge used
    # by a periodic pair also has a path from its end back to its start.
    reach = {v: reachable(v) for v in graph}
    cycles = {v: [(w, b) for w, b in edges if w in reach and v in reach[w]]
              for v, edges in graph.items() if v[::-1] in reach[v]}
    if d == 1:
        check(not cycles)
    else:
        check(len(cycles) == 8)
        for start in cycles:
            v = start
            labels = []
            for _ in range(8):
                check(len(cycles[v]) == 1)
                (v, b), = cycles[v]
                labels.append(b)
            check(v == start and labels[:4] == labels[4:])
    print(f"Gain separation {d}: {len(cycles)} possible paired vertices")


def lifts(y):
    """All rooted periodic predecessors of a mixed primitive word."""
    for a in words(2):
        x = a
        for bit in reversed(y + y):
            x = (predecessor(bit, x[:2])[0],) + x
        if x[:2] != a:
            continue
        check(step(x) == y + y)
        z = x[1:-1]  # root at site 0, not site -1
        p = len(y)
        yield z[:p] if z[:p] == z[p:] else z


def early_history():
    # (spatial period word, index of the current black/white pair,
    #  cumulative conservative cost of scanning the mixed rows)
    histories = {((0, 0, 1), 1, 6), ((0, 1, 0), 1, 6), ((1, 0, 0), 1, 6)}
    maxima = [[0, 0, 0] for _ in range(3)]
    for depth in range(1, 22):
        check(bool(histories))
        following = set()
        for y, index, cost in histories:
            if index <= 3:
                a = maxima[index - 1]
                a[:] = map(max, a, (depth, len(y), cost))
            check(depth < 21 or index >= 4)
            check(len(y) <= 24)
            for z in lifts(y):
                following.add((z, index + int(z[0] > y[0]), cost + 2 * len(z)))
        histories = following
    check(maxima == [[7, 6, 72], [15, 12, 252], [20, 24, 468]])
    print("First three pairs (depth, period, cost):", maxima)


if __name__ == "__main__":
    walls()
    carry_maps()
    collars()
    lanes(1)
    lanes(2)
    early_history()
