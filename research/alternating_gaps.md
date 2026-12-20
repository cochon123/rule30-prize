# Three gap languages beside an alternating center

Drive site 0 by alternating black and white ticks. Update every site
$j\ge1$ by Rule 30, $x'_j=x_{j-1}\mathbin{\mathrm{xor}}(x_j\lor x_{j+1})$.
The initial right half is arbitrary, including infinite rows.

Read site 1 on the white ticks of site 0. Call this binary sequence the
**gate** and a black reading a **pulse**. A gap is the difference of
successive pulse indices. For instance, `10001` gives a gap of 4. This
is the period-two convention of the Rule 30 Prize Kit. The gaps in
[pulse diamonds](pulse_diamonds.md) count zeros in a different column.

## Theorem

After deleting a finite prefix, the gap sequence is constant 2, 3 or 5,
or a concatenation of the blocks in **one** row below. Superscripts
mean repetition. The last column gives additional restrictions.

| Case | Blocks | Restrictions |
|---|---|---|
| A | `5`, `53` | No `3553`, `3535353`, `3535555353` or `355535355553` |
| B | `25`, `2533535555` | At least two short blocks between long blocks |
| C | $45\,2^n$ for $n\in\{3,8,9,10,12,14,16,17,18,20,21\}$, or `4525222` | |

These are necessary conditions. Realizability of arbitrary concatenations
is not asserted. In particular, 3 and 4 can never **both** occur infinitely
often. Even a tail consisting only of fours is impossible.

**For a row with a leftmost black cell**, including the singleton in
Problem 1, an eventually alternating center requires a gate that is
not eventually periodic. Otherwise $c_t\lor x(t,1)$ eventually repeats,
where $c_t=x(t,0)$. Then $x(t,-1)=c_{t+1}\mathbin{\mathrm{xor}}(c_t\lor x(t,1))$
repeats with a common period with the center. Solving successively for
the left input gives identical western halves at two different ages.
The leftmost black cell moves west one site per tick. This is the
[masked Jen argument](run_period.md#4-from-one-disagreement-to-the-theorem).

Consequently the set of gaps occurring infinitely often must be exactly
$\{3,5\}$, $\{2,3,5\}$ or $\{2,4,5\}$. Every sufficiently late string of
**23 gaps contains a 5**. The longest stretch without one allowed by the
table is twenty-one 2s and the following 4.

There is also a bound on **all prefixes**, including the transient.
Let $N(n)$ count distinct gate words of length $n$ over all right halves.
For a constant $K$ independent of $n$,

$$
N(n)\le K(157/144)^n,\qquad \log_2(157/144)<1/8 .
$$

In particular, at the start of an alternating segment beginning on white
and lasting $2n$ ticks, at most $N(n)$ different words on sites
$-1,\ldots,-(2n-1)$ can occur. The gate and center give site $-1$ for
$2n-1$ ticks and each further reconstruction loses one tick. The bound
does not decide whether *one* reconstructed half can have finite support.
**Problem 1 remains open.**

## Checking the paths

Build and run from the repository root with the Rust standard library.

```sh
rustc --edition 2021 -O research/alternating_gaps.rs -o alternating_gaps
./alternating_gaps
```

The [verifier](alternating_gaps.rs) uses the same
[strip graph](strip.rs) as [pulse diamonds](pulse_diamonds.rs). This
is a written proof with finite computations. It has no Lean formalization.

1. **Pulses.** Five successive samples use just the first nine cells at
   the first sample. The function `check_pulses` checks each of the 512
   inputs by shrinking the word one cell per tick. There is at least one
   pulse, and adjacent samples cannot both be black. Thus gaps are in
   $\{2,3,4,5\}$ from the first pulse on.
2. **Graph.** At width $w$ a vertex gives phase and sites $1,\ldots,w$.
   Each edge flips the phase and updates the strip with a free bit at
   $w+1$. Every driven orbit projects to a path. To grow a strip, append a
   bit $z$ to each vertex, follow its old edge for exterior $z$, and append
   $l\mathbin{\mathrm{xor}}(z\lor e)$ to the target, for old last bit $l$
   and new exterior $e$. At width zero use the drive as $l$.
3. **Components.** An infinite path in a finite graph eventually stays
   in one strongly connected component (SCC). Both center phases and both
   readings at white ticks are necessary there by step 1. The function
   `prune` keeps all SCCs with these properties and all their internal
   edges. Growing each separately is sound. Once a projected path stays
   in an SCC, its actual next cell supplies exactly the $z$ needed at
   each tick. Wider paths can only restrict the language. An SCC already
   certified needs no further growth.
4. **Labels.** For $w\ge11$, label each pulse by its next gap using ten
   ticks or fewer of the packed update. Site 1 at tick $t$ depends only on
   initial sites through $1+t$ and the drive. A component whose pulses
   all carry the same label 2, 3 or 5 is finished. All others, including
   those with just label 4, continue to grow or face the next check.
5. **Returns.** Choose a marker gap, respectively 5, 2 or 4. Start with
   *all* vertices having that label. At label $g$, take every path of
   $2g$ ticks, checking the first pulse after the start is exactly at the
   end. Partition endpoints by label. Record a return when the marker
   reappears, excluding that final marker from the word. Continue every
   other branch. The verifier fails if an unfinished word exceeds 24
   letters. Thus even an infinite path avoiding a return would fail.
   Every vertex can be reached from a marker in the SCC, so the bound
   forces a marker even on paths starting elsewhere. The same search
   with a prescribed word checks the forbidden factors. In B a long
   block followed by `253` or `25253` is forbidden, giving the spacing.

The successful checks with more than one gap label are as follows.
Counts include both phases.

| Width | SCC vertices | Marker | Returns |
|---:|---:|---:|---|
| 30 | 1,175,760 | 5 | Both A blocks |
| 36 | 2,927 | 2 | `25` |
| 36 | 4,991,905 | 2 | Both B blocks |
| 54 | 5,844,289 | 4 | All twelve C blocks |
| 54 | 456 | 4 | $45\,2^{16}$ |

At width 54 two more components need work. One has 165 vertices. The
other has 3,442 and still allows $45\,2^{13}$. The pending component
sizes at widths 55, 56, 57 and 58 are respectively 3,065, 3,800, 4,786
and the empty list. The check makes no assumption that a path enters
a terminal component.

## Frequencies

Let $D_n$ be the fraction of pulses in the first $n$ samples. For a gate
that is not eventually periodic, **all** subsequential limits belong to
one of three disjoint intervals, as determined by the tail.

| Case | Interval for $D_n$ in the limit |
|---|---|
| A | $[1/5,4/17]$ |
| B | $[14/55,2/7]$ |
| C | $[7/22,23/51]$ |

For a complete block use the number of letters divided by their sum.
In A, between consecutive 3s there are either one or at least three 5s,
with at most two consecutive intervals of the first kind. Every three
such intervals supply at least five 5s, hence at most eight pulses per
34 samples in the limit. A final unfinished run of 5s also satisfies
the upper bound up to a bounded end correction. In B group each long
block with its two following short ones, giving 14 pulses per 55 samples.
Extra short blocks give two per seven. In C the ratios are
$(n+2)/(2n+9)$ and $7/22$. In each case a fixed initial prefix and bounded
partial blocks do not affect the limits.

## Counting all gate words

Give a binary word of length $n$ weight $q^n$ for $q=144/157$. A gap
$g$ represents a pulse and $g-1$ white samples, of weight $q^g$.
The sum of weights of complete blocks is less than one in both B and C,

$$
q^7+q^{41}<0.58,\qquad
q^{22}+\sum_{n\text{ in C}} q^{9+2n}<0.92 .
$$

Thus the sum over all concatenations converges. Factors add only finitely
many partial block choices.

In A, parse between 3s. Write a short interval as `35` and a long one
as $3\,5^j$, $j\ge3$. Group up to two short intervals with the long one
following them to form $(35)^k3\,5^j$, $0\le k\le2$. Give such a group
a value $v$ according to its type.

| Type | $v$ | Restriction on the following group |
|---|---:|---|
| $j=3$ | 24 | Cannot have $k'=1,j'=4$ |
| $j=4,k>0$ | 15 | Must have $k'=0$ |
| Other | 25 | None needed |

The first restriction follows from `355535355553`, the second from
`3535555353`. Both use the 3 starting the group after the following
one. For finite factors apply this to paths closed up inside the SCC,
as justified below.

For each type sum the weights of the possible following groups times
their values. Put $d=q^8$, $a=q^{18}$, $b=q^{23}$,
$c=q^{28}/(1-q^5)$ and $L=1+d+d^2$. The unrestricted sum is
$S=24aL+25b+15b(d+d^2)+25cL$. Direct rational substitution gives

$$
S-15bd<23.91,\qquad 24a+25b+25c<14.83,\qquad S<24.94 .
$$

Each sum is strictly below the value of its starting type. The maximum
ratio is therefore less than one. Iterating bounds the total weight
geometrically in the number of groups. A partial group has a bounded
prefix followed by a possibly unbounded string of 5s, whose weights
also sum geometrically. Partial gaps add finitely many choices. This
covers factors beginning or ending inside groups and the all-5 case.

Finally consider the *full* alternating strip of width 58 conceptually.
Any cyclic SCC projects inside a cyclic SCC at each smaller width. Its
cycles have both pulse values by step 1 at width 58, so it survives
every pruning operation until classified. Every finite internal path
can be closed up and repeated in its SCC. Its gate word is consequently
a factor of a periodic path covered by the classification. There are
only finitely many constant-gap phases, and the preceding sums bound
the total weight of all distinct factors in each case. A full path
passes through a sequence of distinct SCCs. There are finitely many
such sequences and the sums of word weights multiply under concatenation.
Singletons with no loop contribute only bounded words. Hence
$\sum_n N(n)q^n$ is finite even though the time to enter the final
component need not be bounded. Since $2q^8>1$, the claimed growth bound
follows.

## Relation to other work

The [right-channel calculation](https://github.com/lhallee/rule30-open/blob/d41a1cb/findings/period-two/right-channel-language.md)
studied the automata through width 28 and found a numerical growth
rate below one eighth of a bit per sample there. The argument above
uses small lists of blocks and rational inequalities. The
[Prize Kit](https://github.com/WolframInstitute/Rule30PrizeKit/tree/95a302d297d4915367d718ffc59ae600443080cb/lean/Ruliology/CellularAutomata)
gives local restrictions in `Rule30GatePulseReturn`, `Rule30GateTrapWords`
and `Rule30PeriodTwoGapFamilies`. The classification here does not
assume entry into the width-16 trap.

For example, the kit's `Rule30PeriodTwoSwapBlocks` constructs abstract
traces from the two gap words `53355553555` and `35355553555`.
**No alternating-driven right half can eventually read any infinite
concatenation of these two words.** Only A could support both 3 and 5
infinitely often without 2 or 4. The first block contains `33`, so it
can occur only finitely often. Two copies of the second contain
`355535355553` across their join. This does not settle the separate
question of a finite *left* seed for the abstract language.
