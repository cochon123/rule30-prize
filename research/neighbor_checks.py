"""Finite base cases, induction step, and driven-neighbor checks for neighbor_checks.md."""

from itertools import product

from gap_diamonds import successors


SUFFIXES = ("0011110001", "0101110001")


def inverse(pair, inputs):
    row = list(pair)
    for bit in inputs:
        row.append(bit ^ (row[-1] | row[-2]))
    return row


def previous(prefix, pair):
    """Input and output are alternating beyond the represented prefix."""
    stop = len(prefix) + 8
    row = inverse(pair, (prefix[k] if k < len(prefix) else k % 2
                         for k in range(1, stop)))
    # Two matching output bits in the alternating region imply the rest.
    assert row[-2:] == [(stop - 1) % 2, stop % 2]
    while row and row[-1] == (len(row) - 1) % 2:
        row.pop()
    return row


def reconstruct(word):
    row = []
    for bit in reversed(word):
        row = previous(row, (1, 1))
        row = previous(row, (0, 1 ^ int(bit)))
    return row


def words(n):
    for bits in product("01", repeat=n):
        word = "".join(bits)
        if "11" not in word:
            yield word


def check_front():
    assert reconstruct("0") == []
    for n in range(1, 7):
        values = []
        for word in words(n):
            if word.endswith("0"):
                continue
            row = reconstruct(word)
            e = len(row) - 1
            values.append(e)
            if n >= 5:
                assert e == 8*n - (14 if word.endswith("0101") else 22)
            if n == 6:
                assert "".join(map(str, row[-10:])) in SUFFIXES
        print("Length", n, "last disagreements", values)
    # Output starts at depth m-10. Read inputs at m-9 through m+6.
    for suffix in SUFFIXES:
        for pair in product((0, 1), repeat=2):
            row = inverse(pair, map(int, suffix + "101010"))
            result = "".join(map(str, row[5:]))
            assert result[:10] in SUFFIXES and result[10:] == "101"
            print(suffix, pair, result)


def alternating_words(skip):
    # The last sample is at time 2*(skip+7), with one new ancestor per step.
    seen = set()
    for x in range(1 << (2*(skip + 7) + 1)):
        bits = []
        for n in range(skip + 8):
            if n >= skip:
                bits.append(str(x & 1))
            for c in (0, 1):
                x = ((x << 1) | c) ^ (x | (x >> 1))
        seen.add("".join(bits))
    return seen


def check_alternating():
    candidates = {s for s in words(8) if "00000" not in s}
    initial = alternating_words(0)
    later = alternating_words(1)
    forbidden = ("100101", "101001", "10010001")
    assert (len(candidates), len(initial), len(later)) == (43, 36, 33)
    assert later < initial < candidates
    assert later == {s for s in candidates if not any(p in s for p in forbidden)}
    print("Eight-bit counts", len(candidates), len(initial), len(later))
    for s in ("001000010010010001", "010100010010010001", "101000010010010001"):
        assert s[-8:] not in later


def check_period_nine():
    def block(rows):
        for c in (0,) + (1,)*8:
            rows = {y for x in rows for y in successors(x, c, 8)}
        return rows

    rows = block(range(256))
    counts = [len(rows)]
    for bit in (0, 0, 1, 0):
        rows = {x for x in rows if (x & 1) != bit}
        counts.append(len(rows))
        rows = block(rows)
    assert counts == [69, 15, 7, 15, 0]
    print("Period-nine filter", counts)


if __name__ == "__main__":
    if not __debug__:
        raise SystemExit("Run without -O to enable certificate assertions")
    check_front()
    check_alternating()
    check_period_nine()
