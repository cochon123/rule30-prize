"""Short strip and backward-history checks for gain_triples.md."""

from functools import lru_cache

from run_period import lifts, predecessor, words


def check(test):
    if not test:
        raise AssertionError("failed a gain-bound check")


def wall(s, bit, width, ticks=1):
    # Nearest site in the low bit, arbitrary exterior at every tick.
    mask = (1 << width) - 1
    for _ in range(ticks):
        s = {((2*x + bit) ^ (x | (x >> 1) | (b << (width - 1)))) & mask
             for x in s for b in (0, 1)}
    return s


def delays(s):
    check(s and 0 not in s)
    return {(x & -x).bit_length() - 1 for x in s}


def strips():
    # Fifteen latched whites, then a short black run.
    s = wall(range(1, 1 << 12, 2), 0, 12, 15)
    for delay in (2, 0, 4, 0, 1, 1, 1, 1):
        s = wall(s, 1, 12)
        check(delays(s) == {delay})

    # A black run, a short white run, then a short black run.
    for length in (29, 44):
        s = wall(range(1 << 16), 1, 16, length)
        for _ in range(15):
            s = wall(s, 0, 16)
            t = s
            for _ in range(8):
                t = wall(t, 1, 16)
                check(len(delays(t)) == 1 or length == 29)
    print("Verified latched whites and both black-run thresholds")

    # In the reference half with a checkerboard at the start of the
    # second black run, the observation is determined within 14 ticks.
    # Leave enough cells to discard one at each update.
    count = 0
    for b in range(1, 44):
        for w in range(1, 29):
            x = sum(1 << i for i in range(0, 94, 2))
            for bit in [1]*b + [0]*w:
                x = (2*x + bit) ^ (x | (x >> 1))
            for _ in range(8):
                x = (2*x + 1) ^ (x | (x >> 1))
                check(x % (1 << 14) != 0)
                count += 1
    print("Reference checkerboard continuations:", count)

    # Only two periods of history are needed except for (7,17).
    for b in range(1, 9):
        for w in range(24-b, 28):
            s = range(1 << 14)
            for _ in range(3 if (b, w) == (7, 17) else 2):
                s = wall(wall(s, 0, 14, w), 1, 14, b)
            check(len(delays(s)) == 1)
    print("Verified the one-run bound")


def roots():
    return [(0, 0, 1), (0, 1, 0), (1, 0, 0)]


def carry(a, b):
    return a, a | b


@lru_cache(None)
def choices(y, end):
    """Return possible lifts and width losses from this right endpoint."""
    p = len(y)
    parents = list(lifts(y))
    out = set()
    for pair in words(2):
        for loss in range(2*p + 1):
            j = end - loss
            options = [x for x in parents
                       if carry(x[j % len(x)], x[(j+1) % len(x)]) == carry(*pair)]
            if options:
                out.update((x, loss) for x in options)
                break
            pair = predecessor(y[j % p], pair)
        else:
            raise AssertionError("no cyclic carry")
    return out


def aligned(k, width, depth):
    # From an all-black interval [0,width-1] the first lift costs zero.
    s = {(x, 1, width-1) for x in roots()}
    for _ in range(depth):
        check(s)
        t = set()
        for y, i, end in s:
            for x, loss in choices(y, end):
                check(loss <= end)
                j = i + int(x[0] > y[0])
                if j <= k:
                    t.add((x, j, end-loss))
        s = t
    check(not s)
    print(f"Width {width} lifts through pair {k}, last depth {depth}")


def early():
    # Include the cost of leaving even the last row of each pair.
    s = {(x, 1, 6) for x in roots()}
    maxima = [[0, 0, 0] for _ in range(5)]
    for depth in range(1, 35):
        check(s)
        t = set()
        for y, i, charge in s:
            a = maxima[i-1]
            a[:] = map(max, a, (depth, len(y), charge))
            for x in lifts(y):
                j = i + int(x[0] > y[0])
                check(len(x) <= 24)
                if j <= 5:
                    t.add((x, j, charge + 2*len(x)))
        s = t
    check(not s)
    check(maxima == [[7, 6, 72], [15, 12, 252], [20, 24, 468],
                     [26, 24, 756], [34, 24, 1140]])
    print("Depth, period, cumulative charge:", maxima)
    aligned(2, 83, 15)
    aligned(3, 257, 20)


if __name__ == "__main__":
    early()
    strips()
