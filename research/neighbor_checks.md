# What the neighboring columns can actually do

Run `python3 research/neighbor_checks.py` from the repository root. These
are three checks on different models. None excludes an arbitrary onset
of the alternating center or the period-nine center.

## Exact reconstruction distance for finite period-two words

Take `c(2n)=0, c(2n+1)=1` and let `u(n)=x(2n,1)`. The [two-step
rule](period2_neighbor.md) forbids consecutive ones in u. As in
[period2_renewal.md](period2_renewal.md), prescribe u by a finite word w
followed by zeros and reconstruct `F(k)=x(0,-k)` algebraically. This
prescription need not be physically realizable. Let E be the last depth
k at which F differs from `k mod 2`, with E = -1 for no difference.

**Theorem.** Delete trailing zeros from w and call the remaining length L.
For every word with no consecutive ones and L ≥ 5,

- E = 8L − 14 if the word ends in `0101`.
- E = 8L − 22 otherwise.

For L = 0, 1, 2, 3 the values are −1, 2, 5, 10 respectively. For L = 4
the answer is 18 on `0101` and 13 otherwise. Thus the proposed maximum
8L − 14 is exact for every L ≥ 4, including when trailing zeros are
permitted in a length-L input. In particular E on `0^m 1` is 8m − 14
for every m ≥ 4. This proves the finite-word growth seen in the earlier
scan.

**Proof.** Given a later row C, the row a one step earlier, read leftward
from the center, satisfies

    a[k+1] = C[k] XOR (a[k] OR a[k-1]),    k ≥ 1.

Prepending b to the word applies this operation twice, with the initial
pairs `(a[0],a[1])` first `(1,1)`, then `(0,1 XOR b)`. These pairs follow
from the center update, first at an odd time, then an even time. The
all-zero word gives the alternating F, so trailing zeros change nothing.
For the finite base calculations the program represents the infinite
alternating tail implicitly. Two consecutive output matches there force
all later matches by the displayed recurrence.

Take A = `0011110001` and B = `0101110001`. Suppose C has last difference
at even m ≥ 10 and `C[m−9..m]` is A or B. Feed that suffix and the next
six alternating bits `101010` into the recurrence. The initial pair
`a[m−10],a[m−9]` is arbitrary. The eight cases give

| Input suffix | Initial pair | Output at m−5 through m+7 |
|---|---|---|
| A | 00 | A followed by 101 |
| A | 01, 10, 11 | B followed by 101 |
| B | any | A followed by 101 |

The bit at m+4 is 1, a difference. From m+5 on the output is alternating.
The new last difference has advanced exactly four cells and the suffix
condition is preserved. Two steps advance it eight cells independently
of b. This local mechanism is related to the official kit's
[checkerboard lock](https://github.com/WolframInstitute/Rule30PrizeKit/blob/95a302d297d4915367d718ffc59ae600443080cb/lean/Ruliology/CellularAutomata/Rule30CheckerboardLock.lean).

In lexicographic order on legal words ending in 1, the length-five E
values are `18,26,18,18,26`. At length six they are
`26,34,26,26,34,26,34,26`, all with suffix A or B. These finite cases
and the table are checked directly. Induction by prepending proves the
formula, since the last four bits do not change.

**Limit.** A prefix of u of length L determines only the first 2L+1
entries of F by the [variable bound](period2_vacuum.md). At larger depths
the unknown continuation can matter. An infinite u cannot generally be
replaced by its zero-padded prefix to infer the position of a left edge.

## A correction to the period-two search on the research branch

[Cycle Q, section 2](https://github.com/cochon123/rule30-prize/blob/fc7c36361d64424c67389fbb9ef76147a2a81b0e/research/cycle_q.md)
claims that all 43 length-eight words avoiding `11` and `00000` arise
under the alternating drive. Its search permits free outer input at
repeated steps. That relaxation can supply inconsistent histories.

For an arbitrary right half driven by `01` from time zero, **36** words
occur at sample zero. Starting at sample one the exact count is **33**.
Those 33 are precisely the candidates avoiding `100101`, `101001` and
`10010001`. They form an upper bound at every later start, by restarting
one sample before the desired window.

For samples k through k+7 the last read is at time 2(k+7). Its farthest
possible right ancestor is site 2(k+7)+1. Enumerating all 15-bit and
17-bit initial right halves for k = 0 and 1 is therefore exhaustive.
Each finite input can be extended with zeros. These are exact statements
for the driven half-line, without imposing a left half or the single seed.
All three of Cycle Q's listed length-18 survivors for T=20, R=16 end in
`10010001`, so none passes this test. The larger language still gives
valid exclusions whenever even that relaxation has no solution. See also
the kit's [period-two language results](https://github.com/WolframInstitute/Rule30PrizeKit/blob/95a302d297d4915367d718ffc59ae600443080cb/lean/Ruliology/CellularAutomata/Rule30PeriodTwoGapFamilies.lean).

## A forbidden word for the period-nine exception

Under the drive `011111111`, write σ(n) for the left neighbor at the
nth zero, indexed from n=0. At these times σ is the complement of the
first right bit. **The word 0010 cannot start at any n ≥ 1.**

Start with all 256 eight-cell right rows one period before the first
read. Allow either exterior bit at each tick. One block leaves 69 rows.
Filtering by successive σ values 0, 0, 1, 0 with a whole block between
reads leaves 15, 7, 15, 0 rows. This strictly improves the
[width-six full-shift relaxation](period9_sigma.md). It also illustrates
why free-boundary mixing at one width does not establish realizability.
