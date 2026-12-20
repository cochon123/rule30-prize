# Eventual periods with isolated ones and variable gaps

Write a proposed eventual period as a cyclic list of blocks `1 0^q`.
Here a gap counts **zeros**, so a gap of 7 gives a block of length 8.
The following exclusions hold for the single seed at **every onset**.

**Theorem.** Suppose every gap is 7 or at least 9. Then the list must
contain 9. Moreover,

- if 7 occurs, at least one of 10, 11, 12, 16 must also occur.
- if 7 is absent, both 10 and 12 must occur, and so must at least one of
  11, 13, 14.

In particular **no choice of one or two distinct allowed gaps works**,
in any order or with any multiplicities. Without a 7, even three
distinct lengths are impossible. A constant zero tail is treated
[separately](constant_tails.md).

For example, arbitrary cyclic mixtures of 7 and 9 are excluded, including
`7,7,7,9,7,9`. The theorem makes no claim about `7,9,10`, about a gap of
8, or about period two (gap 1). It does not settle Problem 1.
[pulse_diamonds.md](pulse_diamonds.md) later excludes `7,9,10` and
several larger sets.

## The five checks

In each row, the entire gap list may use any subset of that row's alphabet.
The final interval is unbounded. Width counts only the cells **right** of
the center.

| Case | Gap alphabet excluded | Width | Remaining component sizes at that width |
|---|---|---:|---|
| A | 7, ≥10 | 13 | none |
| B | 9, ≥11 | 13 | 1466 |
| C | 9, 10, 11, ≥13 | 19 | 12602 |
| D | 9, 10, 12, ≥15 | 20 | 40053 |
| E | 7, 9, 13, 14, 15, ≥17 | 21 | 18, 29, 320, 1138, 40131 |

A forces 9. With 7 present, E gives the first alternative. Without 7,
B forces 10, C forces 12, and D forces one more length as stated.

## Why finite strips suffice for these exclusions

Set `c(t)=x(t,0)`, `r(t)=x(t,1)`, `l(t)=x(t,-1)`. The output we track is
`o(t)=c(t) OR r(t)`. Rule 30 gives `l(t)=c(t+1) XOR o(t)`. Thus if the
output becomes periodic under a periodic center, two neighboring columns
are eventually periodic. For the single seed this contradicts Jen's
theorem. An elementary version for this seed follows by taking two late
times `s<s+p` with identical infinite futures on columns -1 and 0.
Solving the rule for the left input repeatedly gives identical left
halves at both times. At site `-(s+p)` the later row has its leftmost
one, while the earlier row has zero.

Let H be the smallest gap in the unbounded interval. A graph vertex is
`(t,x)` where t is the number of zeros since the last one, capped at H,
and x is the current w-bit row to the right, nearest cell first in the
low bit. Phase 0 is the one itself. From t we may go to `min(t+1,H)`,
and may also go to 0 exactly when t is an allowed gap. Thus a periodic
block list produces a periodic phase sequence, including during arbitrarily
long gaps. In the row update, take the center bit from the phase and
allow either bit at site w+1. This gives all genuine transitions. The
phase fixes the output on a one. At a zero the output is the low bit of x.

Every infinite path in a finite graph eventually stays in one strongly
connected component (SCC). Discard noncyclic components, components
without a pulse, and components on which each phase has just one output.
The last kind already gives periodic output. At the next width extend
each remaining component separately by both values of the new bit and
recompute the edges. Projection of a wider path is a narrower path, so
this discards no possible counterexample. Starting with all phases and
zero remembered bits proves the reduction by induction.

## The split and rejoin test

Within a remaining SCC, consider a pair of paths with the same phase at
each tick. A **diamond** consists of two such paths starting at the same
vertex and ending at the same vertex. The end need not equal the start.
A diamond is ambiguous if the outputs differ anywhere.

**Lemma.** If no ambiguous diamond exists, every path with periodic phases
in this component has eventually periodic output.

Indeed, sample the path at multiples of one phase period. Some vertex
appears infinitely often. Each segment between successive appearances
is a loop at that vertex reading a positive integral number of phase
periods. Fix one such loop with nonempty output word U. For any other
such loop with output V, traversing them in the two orders gives paths
with identical phases and endpoints. Consequently UV = VU. It follows
that V followed by infinite copies of U equals infinite copies of U
(move V past any finite number of copies). Applying this to successive
loops shows that the entire output from the first chosen visit is
`UUU...`. Its period need not equal the input period.

Conversely, inside an SCC an ambiguous diamond can be closed by the same
return path on both sides. Choosing between these two equal-length loops
according to a non-eventually-periodic binary sequence gives periodic
phases and non-eventually-periodic output, by reading a differing offset
on each lap. This converse concerns the **finite model**. Such paths
may depend on incompatible choices of the exterior bit in a wider strip.

To check the lemma, start with all pairs of identical vertices and move
both coordinates forward under the same next phase. Do the same backwards
under the same preceding phase. The intersection comprises exactly the
pairs that can occur inside a diamond. Swapping coordinates preserves
both searches, so it suffices to keep unordered pairs. All pairs in
the intersection must agree on the output.

## Reproduction and sharpness

Run `python3 research/gap_diamonds.py` from the repository root, with
Python 3 and no external packages. The script regenerates all graphs,
checks the packed rule against cellwise updates through width 8, tests
both outcomes of the diamond test, and rejects any ambiguous component
in A–E. It uses the existing SCC routine in [strip_graph.py](strip_graph.py).
The following counts exclude equal pairs.

| Case | SCC size | Split pairs | Rejoin pairs | Both | Disagree in both |
|---|---:|---:|---:|---:|---:|
| B | 1466 | 41232 | 30490 | 16229 | 0 |
| C | 12602 | 1019772 | 363978 | 160318 | 0 |
| D | 40053 | 14970800 | 6389983 | 2211777 | 0 |
| E | 18 | 0 | 0 | 0 | 0 |
| E | 29 | 12 | 12 | 12 | 0 |
| E | 320 | 1535 | 1535 | 1535 | 0 |
| E | 1138 | 7243 | 5928 | 4136 | 0 |
| E | 40131 | 14166235 | 5709968 | 3269288 | 0 |

For just gaps 7 and 9, the script removes phase 10 and finds an
ambiguous diamond in a 17019-vertex SCC at width 20. The converse above
and projection give obstructions at all smaller widths. Case E succeeds
at 21. Thus 21 is the minimum width for this universal periodic-output
property in the right strip with a freely chosen exterior bit at each
tick. Other proof methods could require fewer cells.

## Context

The [official kit](https://github.com/WolframInstitute/Rule30PrizeKit/tree/95a302d297d4915367d718ffc59ae600443080cb/lean/Ruliology/CellularAutomata)
contains related Lean proofs, including
[MixedGapClocks](https://github.com/WolframInstitute/Rule30PrizeKit/blob/95a302d297d4915367d718ffc59ae600443080cb/lean/Ruliology/CellularAutomata/Rule30MixedGapClocks.lean),
[SevenNineReset](https://github.com/WolframInstitute/Rule30PrizeKit/blob/95a302d297d4915367d718ffc59ae600443080cb/lean/Ruliology/CellularAutomata/Rule30SevenNineReset.lean)
and [SevenNineLanguage](https://github.com/WolframInstitute/Rule30PrizeKit/blob/95a302d297d4915367d718ffc59ae600443080cb/lean/Ruliology/CellularAutomata/Rule30SevenNineLanguage.lean).
The latter treats 7 and 9 while avoiding two patterns. Its same-start
path comparison motivates the two-direction check here. Requiring a
common endpoint allows some forks to disagree. The loop argument handles
the resulting output periods. This is a computer-assisted proof in
Python, without Lean verification or a claim of priority.
