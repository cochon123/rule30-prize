# Block exclusions from wide strips

The [one-run verifier](word_diamonds.rs) runs the split-and-rejoin test of
[gap_diamonds.md](gap_diamonds.md) with any periodic block as the center
drive. This note records what it excludes beyond the one-run words of
[one_run_words.md](one_run_words.md), and compares the result with the
catalogs of the [Rule 30 Prize Kit](https://github.com/WolframInstitute/Rule30PrizeKit)
and of [rule30-open](https://github.com/lhallee/rule30-open).

Each listed block is excluded as the eventual period of **any column**
of any row with a leftmost black cell, at every onset. The masked Jen
argument needs only that leftmost cell, and the rule is translation
invariant. A block not listed is not claimed possible.

## Period at most 16

Every primitive necklace of length 2 to 16 was tested, 8,798 blocks.
[word_exclusions_16.txt](word_exclusions_16.txt) lists the 263 that
fall, with their widths.

| Period | 2–7 | 8 | 9 | 10 | 11 | 12 | 13 | 14 | 15 | 16 |
|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|
| Excluded | 0 | 4 | 0 | 4 | 10 | 11 | 29 | 40 | 72 | 93 |

The comparison is with rule30-open at commit `d41a1cb` (20 December
2026), whose catalog includes the pinned kit, and with the kit's main
branch at `a7c9e3c` (23 December 2026). Their exclusions at period at
most 16 are 210 blocks: the finite game at up to 16 cells, the kit's
families, and the class, wall and local modules in Lean. All 210 are in
our list. rule30-open also excludes four more blocks by computation
only: $1\,0^5\,1\,0^9$ and the three blocks the class test closes at 17
cells.

**The other 49 blocks of our list are new.** No exclusion of them was
found in either repository. Most occur there only as reductions to entry
into a trap, which is a conditional statement. Each needs a strip of 18
to 87 cells. Each entry below gives the block and its width.

```
00111111           33 00001111111        45 00111111101        35
01011111011        51 000011111111       20 0000000010001      52
0000001011111      21 0000001101001      28 0000101111011      20
0000110111001      69 0111011111111      60 00000000110001     30
00000001101001     20 00000010111011     39 00011111110101     56
01010111111111     35 01111011111111     54 000000000110001    79
000000001010101    20 000000001111111    37 000000010010001    19
000000100101011    64 000000110111001    37 000000110111011    87
000001101111011    25 000011011111001    33 000100101111001    76
000101111111001    18 000101111111011    19 000111111110101    29
001001111111101    19 001100111111111    32 010101111111111    35
011110111111111    58 0000000000110001   28 0000000001100111   31
0000000001111111   59 0000000100011011   57 0000000100101001   33
0001001111111101   47 0001011111110111   30 0001101111111011   27
0001111111011011   34 0001111111110101   20 0010010111111111   19
0010011111111101   22 0010110111111111   62 0011011111111011   54
0101011111111111   28
```

The search compared least rotations. It looked for each block as a
binary string, an identifier or a `0b` literal in every file, and
applied the kit's families as rule30-open's `kit_blocks` writes them.
A search can miss a family stated only in words. Three of the 49 occur in
the kit inside packed certificate data, not as blocks.

## Open sparse blocks

rule30-open's `SparseRemaining` reduces a column with at most two 1s
in a period to 71 blocks $1\,0^a\,1\,0^b$, and one with at most two 0s
to 54 blocks $0\,1^a\,0\,1^b$. Its note on them lists 4 of the 71 as
excluded by computation and the other 121 as open. The test excludes
eleven of the 125.

| Block | $(a,b)$ | Width | Before |
|---|---|---:|---|
| $1\,0^3\,1\,0^8$ | (3, 8) | 52 | open |
| $1\,0^5\,1\,0^9$ | (5, 9) | 21 | computed |
| $1\,0^5\,1\,0^{12}$ | (5, 12) | 15 | computed |
| $1\,0^8\,1\,0^{11}$ | (8, 11) | 16 | computed |
| $1\,0^8\,1\,0^{13}$ | (8, 13) | 24 | open |
| $1\,0^8\,1\,0^{14}$ | (8, 14) | 18 | computed |
| $1\,0^8\,1\,0^{16}$ | (8, 16) | 29 | open |
| $0\,0\,1^6$ | (0, 6) | 33 | open |
| $0\,1^3\,0\,1^8$ | (3, 8) | 60 | open |
| $0\,1^4\,0\,1^8$ | (4, 8) | 54 | open |
| $0\,1^4\,0\,1^9$ | (4, 9) | 58 | open |

Seven were open. Four of them, $1\,0^8\,1\,0^{13}$, $1\,0^8\,1\,0^{16}$,
$0\,0\,1^6$ and $0\,1^4\,0\,1^9$, are among the five that rule30-open
names as having the smallest open components at 19 cells. The fifth,
$0\,1^4\,0\,1^{10}$, is still open here at 81 cells, where its largest
component has 82 million vertices and still grows. The other 113 open
sparse blocks each had an exact ambiguous diamond at some width.

## Periods 17 to 21

All 202,071 primitive necklaces of length 17 to 21 were swept to 58
cells, stopping at 300,000 vertices. The 45 open blocks that got past
width 35 were rerun to 122 cells with the proof limits, and 21 of them
fell, three at 103, 113 and 121 cells. [word_exclusions_21.txt](word_exclusions_21.txt)
lists the 1,725 exclusions. `check` reverifies every one with the
proof limits.

| Period | 17 | 18 | 19 | 20 | 21 |
|---|---:|---:|---:|---:|---:|
| Excluded here | 155 | 203 | 307 | 430 | 630 |
| Excluded by rule30-open in Lean | 127 | 157 | 217 | 292 | 435 |

The second row is the finite game at up to 16 cells and the class
modules, 1,228 blocks. It equals rule30-open's published counts: 261
for periods 17 and 18 by the game plus 23 class blocks, 508 and one wide
game block for 19 and 20, and 434 plus one for 21. Every one of the
1,228 is in our list. Of the other 497, rule30-open excludes two by
computation only, the sparse blocks $1\,0^5\,1\,0^{12}$ and
$1\,0^8\,1\,0^{11}$. **The remaining 495 are new.** Apart from those
two, the text search found the new blocks only in two trap test lists
and in one kit certificate's packed data. The new blocks need 8 to 121
cells, with median 22, and 123 of them fall below 18 cells. So at equal
width this test closes blocks that the game does not. The game closes a
component only if the column left of the center takes one value at each
phase there. The diamond test closes it whenever every path has
eventually periodic output, of any period.

## Period 22

All 190,557 primitive necklaces of length 22 were swept the same way.
Of the 25 open blocks that got past width 35, 14 fell on wider strips,
up to 95 cells. [word_exclusions_22.txt](word_exclusions_22.txt) lists
the **946** exclusions.

rule30-open has no game run at period 22. Its main tool there is the
[limit-window test](https://github.com/lhallee/rule30-open/blob/d41a1cb/findings/columns/limit-windows.md),
by computation only. The test takes the free 14-cell window at each phase
to its limit set and asks cell 1 to be constant at every white phase.
[limit_windows.rs](limit_windows.rs) reimplements it for this comparison.
It reproduces that note's counts exactly at every period from 8 to 16 and
gives its 511 good blocks at period 22. A block good there is excluded
here at width at most 14, since every recurrent strip component lies in
the limit set. All 511 are in our list, as are the explicit Lean and kit
blocks of period 22. Together these known blocks number 512. **The other
434 are new.** They need 6 to 95 cells, with median 18.

The kit's main branch also excludes four run categories of
`Rule30GrammarRuns`, all white runs at least 17, and all black runs at
least 9. Rule30-open's `kit_excludes` writes these out as conditions.
None of the new blocks of any period satisfies them.

## Method

The verifier grows the strip one cell at a time and applies the diamond
test to each strongly connected component. Components of up to 80,000
vertices get the exact pair test. Larger ones get quotients, which can
only prove a component clean. Strips beyond 58 cells pack into 128-bit
rows, up to 122 cells. The proof limits stop a run at eight million
surviving vertices. The sweeps used cheaper limits first. Period at most
16 ran to width 44 with a cap of one million vertices. Every open word
was then rerun to 58 cells with the proof limits, and those that passed
width 35 were run to 122 cells. Periods 17 to 21 are described above.
A block that survives a sweep may still fall with more room, as
`000000110111011` did at 87 cells.

## Reproduction

```sh
rustc --edition 2021 -O -D warnings -C overflow-checks=yes research/word_diamonds.rs -o word_diamonds
./word_diamonds check research/word_exclusions_16.txt      # 263 blocks
./word_diamonds check research/word_exclusions_21.txt      # 1,725 blocks
./word_diamonds check research/word_exclusions_22.txt      # 946 blocks
./word_diamonds check research/word_exclusions_sparse.txt  # 11 blocks
./word_diamonds batch FILE 58     # test a list of words, one per line
```

`check` reruns every listed exclusion with the proof limits, after the
self-tests of [one_run_words.md](one_run_words.md). The period 17 to 21
list takes about half an hour on one core; it splits into independent
chunks. The cross-check against the two repositories used text search
over their trees and is not part of the proof.
