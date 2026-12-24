# Rule 30 prize research

Sustained attempt at the [Rule 30 prizes](https://rule30prize.org/).
**No prize problem is solved.** Do not submit or contact the committee
from this repo.

![Rule 30 spacetime from one live cell, with the center column in red](docs/figures/spacetime.png)

*Rule 30 from the single-cell seed, times 0 through 191. White is 0,
black is 1, and red is the center column `c_t = x(t, 0)`. The right
panel enlarges columns `j = -16` through `16` for the first 32 steps.
Same local rule as `experiment.py`.*

![Swarm of three agents plus a coordinating agent](docs/figures/swarm.png)

*How this repository was produced. Three agents took the three prize
problems; the coordinating agent checked the arguments and ran the
experiments. Cycles A-H are the follow-ups in
[research/LOG.md](research/LOG.md). The outcome is the one recorded in
[REPORT.md](REPORT.md): no prize problem solved.*

## Continue on another machine

```sh
git clone git@github.com:cochon123/rule30-prize.git
cd rule30-prize
python3 experiment.py --bits 1000
```

Read in this order:

1. [REPORT.md](REPORT.md) — checked conclusions and cycle summaries
2. [research/LOG.md](research/LOG.md) — what was tried and what died
3. The notes those files cite under `research/`

## December 2026 update

[One black run](research/one_run_words.md): if the center is eventually
periodic and its period word has a single cyclic run of ones, the word
is one of 70 explicit words $1^b0^w$, all with $b\le8$ and $w\le15$.
The strip test now takes any center word. It excludes 183 of the 253
words left by the run bound, 62 of them new. The survivors include
period two and the period-nine isolated zero. Each survivor admits an
ambiguous diamond in the free right strip, so the rest needs the
finite left half.

[Block exclusions](research/block_exclusions.md): the same test on strips of
up to 122 cells excludes 263 primitive blocks of period at most 16,
1,725 of period 17 to 21 and 946 of period 22, at every onset. These lists
contain every block that [rule30-open](https://github.com/lhallee/rule30-open),
which also tracks the [Prize Kit](https://github.com/WolframInstitute/Rule30PrizeKit),
excludes in those ranges. 49, 495 and 434 of them respectively, **978** in all,
are excluded in neither repository. Neither excludes 7 of rule30-open's 121 open
sparse blocks $1\,0^a\,1\,0^b$ and $0\,1^a\,0\,1^b$ either; this test does.

[Resets near the moving edge](research/edge_resets.md) occur in
growing numbers on a set of ages of lower density at least $39/40$.
This holds within the first $t^\beta$ cells for every fixed
$0<\beta<1$. For $1\le k\le39$, all $k$-step predecessors agree
on a growing western region at a set of ages of lower density at
least $1-k/40$. These are partial results for every initial row with
a leftmost black cell.

[Inverse spatial periods](research/inverse_gaps.md) grow by at most
a factor of four in 14 backward steps from any nonconstant periodic
row. This is sharp. If its least period differs from 3, the bound
holds for 23 steps. The proof also bounds white intervals in
ancestors. The center-column problem remains open.

[Word counts](research/word_bounds.md) give a sufficient condition for
Problem 1 at every period. It would suffice to see at least $2^{2n/9}$
distinct words on sites $0,-1,\ldots,-n$ at arbitrarily large widths.
Proving that much diversity from the single seed is still open.

[Alternating centers](research/alternating_gaps.md) force the right
neighbor, sampled on white ticks, into one of three gap languages or
a constant gap. For the single seed, every 23 sufficiently late gaps
would include a 5. The number of possible length-$n$ sample words,
including transients, grows more slowly than $2^{n/8}$.

[The improved run bound](research/gain_triples.md) gives $P\le16^m$
for any eventual period with $m\ge2$ cyclic runs of ones, and
$P\le23$ for one run. It also bounds the duration of finite
repetitions. The proof strengthens the [earlier bound](research/run_period.md)
for every initial row with a leftmost black cell.

[Gap exclusions](research/gap_diamonds.md) rule out **every repeating
ordering** of one or two distinct zero-gap lengths between isolated ones
when each length is 7 or at least 9. This includes arbitrary mixtures of
7 and 9. The argument works at any onset. Some larger alphabets are
excluded as well. [Pulse diamonds](research/pulse_diamonds.md) extend this
to every three-length set containing 7 except {7,9,12}, and to
{9,10,11,12}.

[Neighbor checks](research/neighbor_checks.md) prove the exact growth
law conjectured in the period-two renewal notes, correct a realizability
claim on the Cycle Q branch, and forbid a neighbor pattern for period 9.
The alternating center and the full prize remain open.

```sh
python3 research/run_period.py
python3 research/gain_bounds.py
rustc --edition 2021 -O -C overflow-checks=yes research/gain_triples.rs -o gain_triples && ./gain_triples
rustc --edition 2021 -O -C overflow-checks=yes research/inverse_gaps.rs -o inverse_gaps && ./inverse_gaps
rustc --edition 2021 -O -C overflow-checks=yes research/edge_resets.rs -o edge_resets && ./edge_resets
python3 research/gap_diamonds.py
python3 research/neighbor_checks.py
rustc --edition 2021 -O research/alternating_gaps.rs -o alternating_gaps && ./alternating_gaps
rustc --edition 2021 -O research/pulse_diamonds.rs -o pulse_diamonds && ./pulse_diamonds all
rustc --edition 2021 -O research/word_bounds.rs -o word_bounds && ./word_bounds
rustc --edition 2021 -O -C overflow-checks=yes research/word_diamonds.rs -o word_diamonds && ./word_diamonds onerun
./word_diamonds check research/word_exclusions_16.txt    # also _21, _22 and _sparse
```

The full word-count check uses about 9 GB of memory. Use
`./word_bounds --pairs` for the smaller two-column calculation.

The earlier cycle summaries on main end at **H** (Astra ideas7). Time-digit matrices, noise
susceptibility, coarse-graining, and the algebraic bitstream screen all
hit their kill criteria. The CFG parse-parity attack (ideas7 item 4) was
not run.

Do not overwrite `experiment.py`, `research/strip_graph.py`, or
`research/strip_extend.py`.

## Constraints that still hold

- Official site still open; width-1 center periodicity is the gap after
  Jen/Kopra (width-2 aperiodicity).
- Infinitely many 0s and 1s in the center are proved.
- Isolated-zero periods `01^q` are excluded except `q ∈ {1,2,3,4,5,6,8}`.
- Period 2 has no uniform-in-onset bound. Periods 3–7 and `q=8` remain.
- Density and linear-time computation are untouched by a proof.

![Center bits, running frequency, and signed discrepancy](docs/figures/center_statistics.png)

*Center column of the 100,000-bit run reported in [REPORT.md](REPORT.md).
The grid is `c_0` through `c_99`. Its first row is the 20-bit self-check
in `experiment.py`, and 52 of the 100 bits are 1. The curves are the
running frequency of ones and `D(N)`, ones minus zeros. Marked points are
the published checkpoints. The frequency axis runs from 0.46 to 0.60.
These prefixes are not a proof that the density is 1/2.*

![Linear complexity, dyadic imbalance, period mismatches, and edge periods](docs/figures/finite_checks.png)

*Finite checks from `experiment.py` on that same prefix. `L(N)` is the
shortest binary recurrence fitted to the first N bits. Circled points are
the four training lengths in REPORT.md. The dashed line is `N/2`, drawn
only as a scale. Each dyadic annulus is `[2^m, 2^(m+1))`; the panel shows
the maximum absolute partial imbalance divided by the annulus length.
Every period `p = 1` through `4096` still has a mismatch at or after time
95,902. The vertical axis starts at 95,400, and the measured mismatch
stays within 15 steps of the last time a mismatch can occur. The last
panel is the measured period of each fixed right-edge offset `k = 0`
through `12`; each period divides `2^k`. None of this proves
aperiodicity, `D(N) = o(N)`, or a superlinear cost.*

Helper scripts live in `research/`. Dumps are the matching `.json` files.
Astra briefs and idea lists are `research/_astra_brief*.md` and
`research/_astra_ideas*.md`.
The figures above are written by
[scripts/make_figures.py](scripts/make_figures.py).
