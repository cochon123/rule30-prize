# Periods with one black run

Write $c_t=x(t,0)$ and $r_t=x(t,1)$ for Rule 30 started from **any row
with a leftmost black cell**, including the single cell. A period word
has one black run if, read cyclically, its ones are consecutive.

**Theorem.** Suppose the center is eventually periodic and its least
period word has one black run. Then, up to rotation, the word is
$1^b0^w$ with $(b,w)$ among the following 71 pairs.

| $b$ | $w$ |
|---:|---|
| 1 | 1–6, 8 |
| 2 | 1–5, 7 |
| 3 | 1–13 |
| 4 | 1–6 |
| 5 | 1–7 |
| 6 | 1, 3–13 |
| 7 | 2, 3, 5, 6, 7, 9, 10 |
| 8 | 1, 3, 5–15 |

In particular $b\le8$, $w\le15$ and $P=b+w\le23$. The list still contains
the alternating center $(1,1)$ and the period-nine isolated zero $(8,1)$.
**Problem 1 remains open.**

The [run bound](gain_triples.md) already gives $P\le23$ for one run,
leaving 253 words. The new step excludes 182 of them, at every onset,
with one finite strip test per word. The [constant tails](constant_tails.md)
are excluded separately.

## The test for a fixed word

This is the [split-and-rejoin test](gap_diamonds.md#the-split-and-rejoin-test)
with an arbitrary drive. A vertex at width $w$ is a phase $p$ of the word
and cells $1,\ldots,w$ of the right half. The center is the word's letter
at $p$. Each vertex has an edge for both values of the exterior cell
$w+1$, so every right half, finite or infinite, projects to a path. The
output is $o_t=c_t\lor r_t$.

The steps are those of [gap_diamonds.md](gap_diamonds.md).

1. An infinite path stays in one strongly connected component after a
   finite time. Components on which each phase has one output already
   give periodic output, and are dropped. So are components without a
   cycle.
2. Each remaining component is grown separately to the next width. A
   wider path projects to a narrower one, so nothing is lost.
3. A component with no **ambiguous diamond** (two equal-length paths
   from a common start to a common end whose outputs differ) has
   eventually periodic output on every path.
4. If $o$ is eventually periodic, so is $x(t,-1)=c_{t+1}\oplus o_t$. Two
   adjacent periodic columns contradict the moving leftmost black cell
   by the [masked Jen argument](run_period.md#4-from-one-disagreement-to-the-theorem).

A word is excluded at width $w$ when no component survives step 3 there.

The diamond test is exact for components of at most 80,000 vertices: all
unordered pairs reachable forwards from the diagonal and backwards to it,
under the common phase, must agree on the output. Larger components are
first quotiented. The partition is one to eight rounds of forward
refinement of (phase, output), followed by repeated forward and backward
bisimulation merges. A quotient map is a graph homomorphism preserving
the colours. It sends an ambiguous diamond to an ambiguous diamond, so a
clean quotient proves the component clean. An ambiguous quotient proves
nothing and the component is kept.

## Exclusion widths

The width at which each word falls. A dot is a survivor.

| $b$ | $w=1,2,3,\ldots$ |
|---:|---|
| 1 | `. . . . . . 12 . 12 6 6 6 6 6 6 6 6 6 6 6 6 6` |
| 2 | `. . . . . 6 . 6 6 6 6 6 6 6 6 6 6 6 6 6 6` |
| 3 | `. . . . . . . . . . . . . 50 14 15 11 11 11 11` |
| 4 | `. . . . . . 6 6 6 6 6 6 6 6 6 6 6 6 6` |
| 5 | `. . . . . . . 8 8 8 8 8 8 8 8 8 8 8` |
| 6 | `. 33 . . . . . . . . . . . 8 8 8 8` |
| 7 | `5 . . 45 . . . 37 . . 33 14 11 14 11 11` |
| 8 | `. 8 . 20 . . . . . . . . . . .` |
| $\ge9$ | width 5 for every $w$ |

Three rows reproduce earlier theorems from independent code.

* $w=1$ is the isolated zero $01^q$, $q=b$. Exactly $q=7$ and $q\ge9$
  fall, as in [isolated_zero_uniform.md](isolated_zero_uniform.md).
* $b=1$ is a single isolated-one gap of $w$ zeros. Exactly 7 and
  $w\ge9$ fall, as in [gap_diamonds.md](gap_diamonds.md).
* $b\ge9$ follows from the nine-input lemma in [run_period.md](run_period.md).
  After nine black ticks, sites 1 and 2 read `01` for every right half,
  so each white run outputs $0\,1^{w-1}$. This holds for words with any
  number of runs: **if every black run has length at least 9, the word
  is excluded.** The [2026-09-12 review](REVIEW_2026-09-12.md) states
  the case of isolated zeros. The verifier rechecks the lemma for
  $b=9,\ldots,16$ over all right halves.

Thus 30 of the 182 exclusions were stated before, and 91 more ($b\ge9$,
$w\ge2$) follow at once from the lemma. The other 61 are new. Five of
them need wide strips. For $1^60^2$, $1^70^8$ and $1^70^{11}$ the
widths are 33, 37 and 33. For $1^70^4$ an ambiguous diamond persists
through width 44 and the component is clean at 45. For $1^30^{14}$ the
corresponding widths are 42 and 50.

## What survives

For every survivor the free strip has an exact ambiguous diamond, at
some width from 17 to 30 for 70 of them. The diamond projects to every
narrower width, so this test cannot exclude the word there. Those 70
components then grow about 1.5 times per added cell and pass three
million vertices by width 26–36. The exception is $1^70^9$, whose
single component of 44,345 vertices is still exactly ambiguous at width
58, the limit of the packed representation.

As $1^70^4$ shows, an ambiguous diamond at one width does not prove the
word possible. Nor is it a counterexample, since a path in the
free-exterior model need not come from one infinite row. Direct
simulation suggests genuine right halves do carry information for some
survivors. Drive the center by the word and start sites $1,\ldots,6004$
from a pseudorandom row and run 6,000 ticks. Call a trial settled if
the output on the last 3,000 ticks has a period $kP<750$ with
$k\le64$. Of 100 trials, 2 settled for $(1,1)$ and 59 for $(8,15)$.
Each of the seven excluded words tried, including the five wide ones,
settled with period $P$ in all 100. This is evidence, not part of the
proof.

So the remaining one-run words need the finite **left** half. That half
is a deterministic system driven by $c$ alone, since the update at site
$-1$ reads only sites $-2,-1,0$. On a white run of length $w$ the output
is $0^k1^{w-k}$, with $k$ the delay to the nearest black cell on the
right. Then column $-1$ is fixed through each period except for that one
parameter. For $b=8$ the delay takes only two values, as in the
[period-nine analysis](period9_sigma.md): after eight black ticks sites
1 and 2 read `01` or `10`. A left strip with a free western cell adds no
constraint, since left permutivity lets that cell steer column $-1$.

## All primitive words through period 16

The same test was run on one representative of every primitive necklace
of length 2 to 16, 8,798 words, to width 44 with smaller limits.
[word_exclusions_16.txt](word_exclusions_16.txt) lists the 245 that fall,
with their widths. Each listed word is excluded at every onset. The
others are not claimed possible, only not excluded under those limits.

| Period | 2–7 | 8 | 9 | 10 | 11 | 12 | 13 | 14 | 15 | 16 |
|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|
| Excluded | 0 | 4 | 0 | 4 | 8 | 11 | 26 | 38 | 67 | 87 |

By cyclic black runs the counts are 59, 114, 69 and 3 for one to four
runs. Period 8 adds `00111111` to the three exclusions in
[small_periods.md](small_periods.md). All but four of the 114 two-run
exclusions contain a white run of at least seven or a black run of at
least eight. Words made of several short runs almost always survive.
So this method alone does not reduce the two-run case, where the run
bound allows $P\le256$. A long second black run does not help either:
$1^30^51^{12}0^5$ survives with an exact ambiguous diamond at width 13.

## Reproduction

Run from the repository root with a 64-bit Rust toolchain and the
standard library only.

```sh
rustc --edition 2021 -O -D warnings -C overflow-checks=yes research/word_diamonds.rs -o word_diamonds
./word_diamonds onerun           # about 35 s
./word_diamonds onerun barrier   # also every survivor, about 30 min
./word_diamonds check research/word_exclusions_16.txt   # about 25 s
./word_diamonds 0011 30          # any binary word, optional width
```

`onerun` first runs these self-tests:

* every strip transition through width 10 matches a cellwise Rule 30
  step for four words, and every genuine transition is present;
* the known exclusions `01111111` and `10000000`;
* the nine-input lemma for $b=9,\ldots,16$, and the possible pairs
  after seven and eight black ticks.

Then it proves the 182 exclusions to width 58, checks the survivor count,
and prints the width table. The program shares [strip.rs](strip.rs) with
[pulse_diamonds.rs](pulse_diamonds.rs) and [alternating_gaps.rs](alternating_gaps.rs).
That module now takes the set of black phases as a mask; the old entry
points pass phase 0 as before.

This is a computer-assisted proof without Lean verification. The
argument applies to every row with a leftmost black cell.
