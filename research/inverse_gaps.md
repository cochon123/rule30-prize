# How fast spatial periods can grow under inverse Rule 30

Write $F(x)_i=x_{i-1}\oplus(x_i\lor x_{i+1})$ on the whole line. Suppose
$F^n x$ is **nonconstant** and spatially periodic with least period $p$.
We impose no periodicity assumption on $x$.

**Theorem.** The least period of $x$ divides $4p$ in each of these cases.

* $n\le14$, for every $p$.
* $n\le23$, for every $p\ne3$.

The universal 14 is sharp. For example, repeat the first word below
in space and apply Rule 30 fifteen times.

| Initial period word | Ticks when the least period drops | Final period word up to rotation |
|---|---|---|
| `000001010000111010001101` | 1, 8, 15 | `011` |
| `000001001000111100100101` | 1, 9, 15 | `011` |

The periods are $24,12,6,3$ in both cases. No sharpness claim is made
for 23. This is a computer-assisted improvement to the nine-step bound
in [Rule30NineStepQuadruple](https://github.com/WolframInstitute/Rule30PrizeKit/blob/95a302d297d4915367d718ffc59ae600443080cb/lean/Ruliology/CellularAutomata/Rule30NineStepQuadruple.lean).
It concerns spatial periods in a backward history. **The temporal
center-column question in Problem 1 remains open.**

There is a uniform iterated form. For $k\ge1$ the period divides
$4^k p$ when

$$
n\le23k-9,\qquad\text{or when}\qquad p\ne3\text{ and } n\le23k.
$$

The exceptional loss of nine ticks occurs at most once. Below we also
give a bound on white intervals, with coefficient 23 per doubling.

## Periods and inverse scans

For $y=Fx$, reading from east to west gives
$x_{i-1}=y_i\oplus(x_i\lor x_{i+1})$. Keep the pair at $i,i+1$ in
one of three states $00,01,1*$, numbered 0, 1, 2. The next emitted
bit is the input bit XOR the indicator of a nonzero state. With a
black emission the new state is 2. With a white emission it is 1 if
the old state was 2, and 0 otherwise.

For a mixed image of least period $q$, the transition over $q$ sites
has rank at most two, since a white input alone has rank two.
Along a bi-infinite preimage the carry at a fixed cut is in the image
of every power of this transition. It is therefore on a cycle of
length one or two. This holds at each cut, proving that $x$ has
period $2q$. Its least period is a multiple of $q$ since periods pass
forward. Thus a least period stays the same or doubles in reverse.
All earlier rows are mixed, since constant rows have constant images.

A **gain** is an image whose immediate predecessor in the history has
twice its least period. In forward time this is the tick of the drop.
A gain has no factor $0\,1^{3j+1}\,0$, $j\ge0$, called a marker.
Indeed input 0 leaves the states in $\{0,2\}$. Input 1 cycles
$0\to2\to1\to0$, and the closing zero takes both 2 and 1 to 2.
The periodically repeated marker would thus give identical carries
one period apart.

If a gain has period $q$, the normalized carries in its predecessor
at distance $q$ differ **at every cut**. One equal pair of carries
would give identical emitted bits forever to the west. Periodicity
would then give equality everywhere, a contradiction. We will test
this condition at two different drops.

## The finite assertion

Consider three consecutive gains in forward time at $0,a,a+b$. Let
the three gain rows be $U,V,W$ respectively. Write $p_*$ for the
least period of $W$. The periods of $U,V,W$ are $4p_*,2p_*,p_*$,
and all three rows avoid markers.

**Claim.** If $a+b\le22$ then $(a,b)$ is $(7,7)$ or $(8,6)$, and
$W$ is `011` repeated up to rotation.

First handle a gap of one or two between consecutive gains. In the
paired scan described below, one step gives no vertices. Two give
eight vertices with forced edges, and from each vertex the next
eight common image labels repeat after four. Hence a gap of two
forces a later gain row of period dividing four. All subsequent
rows have period dividing four. The direct small-period check below
rules out three gains in 23 ticks ending at a mixed such row.

For $a,b\ge3$, the [verifier](inverse_gaps.rs) checks all 153 ordered
pairs with $a+b\le22$. The following are the only nonempty results
**before** checking that the first marker-free row really is a gain.

| $a$ | $b$ | Vertices before joining | Candidate pairs | Retained | Forced $W$ up to rotation |
|---:|---:|---:|---:|---:|---|
| 3 | 15 | 52 | 64 | 64 | `00011111` |
| 6 | 15 | 9,440 | 71,112 | 40 | `00011` |
| 7 | 7 | 18 | 24 | 24 | `011` |
| 8 | 6 | 11,845 | 14,482 | 12 | `011` |

At every retained start the verifier follows the unique internal edge
at each step until returning to the start. It checks uniqueness,
return and the primitive root of the labels, reversed to read from
west to east. The first two rows in the table are spurious.

To see this, `parents` enumerates all physical predecessors of a
primitive mixed word $w$. Start with each of four literal pairs,
scan two copies of $w$ westward, and keep the returning pairs.
The period bound $2|w|$ proved above makes this exhaustive. The
verifier checks each returned word forward, reduces to the primitive
root and identifies rotations. Rotations commute with $F$, so it
suffices to continue from a single representative. Up to depth 23
the first depths with period greater than $4|w|$ are as follows.

| $w$ | First excess |
|---|---|
| `01`, `0001`, `0011`, `0111` | None |
| `00011111`, `00011` | None |
| `011` | 15 |
| `001` | 16 |

The first line covers every nonconstant row of period dividing
four. For a triple the predecessor immediately before $U$ would
have period $8p_*$ at depth $1+a+b\le23$ from $W$. This excludes
the two spurious rows and proves the claim given the graph check.

## Why the graph check covers every triple

Every path below runs **east to west** in space. It is enough to retain
paths coming from actual periodic histories. All vertex data are local
bits and residues of finite runs in periodic mixed rows. A physical path
is closed, so it stays in a cyclic strongly connected component (SCC).
If shifting in space transforms a vertex by a known permutation, that
transformed vertex lies in the same SCC. Removing edges across components
and vertices failing these tests therefore preserves the whole path.

### The paired inverse scan

For two consecutive gains $d$ ticks apart let the later one have
period $q$. Read its common image bit in two copies separated by $q$.
Start with one vertex on which either common bit loops. Append one
inverse scan per copy per tick, retaining the original common bit as
the edge slot. The two emitted bits become the inputs to the next
layer. An inverse scan shifts its emitted site one place west. This
shift is the same in both copies, and the graph reads an entire
spatial cycle with arbitrary start.

* At the first lift require different normalized carries, by the
  drop at the later gain. At the last lift reject a marker in either
  earlier row. States 2, 3 and 4 then distinguish positive trailing
  black lengths congruent to 1, 2 and 0 modulo three. A zero closing
  state 2 is forbidden. The added distinction cannot remove a
  physical path even when first and last coincide.
* At each lift, the spatial shift by $q$ swaps the two lanes,
  including all older carry coordinates. Apply the SCC test for
  this swap. Call the resulting graph $G_d$.

The number of vertices of $G_d$ for $d=1,\ldots,11$ is

$$
0,\ 8,\ 20,\ 298,\ 1098,\ 3288,\ 8168,\ 21972,\
59818,\ 182464,\ 468092 .
$$

To construct each $G_d$, the unfiltered intermediate layers use three
states per lane. The five-state last lift is a separate branch, so its
marker restriction is never imposed on an intermediate row.

### When $a\le b$

Build $G_a$ on $U\to V$. Its edge slots read $V$. Advance this
single label stream $b$ ticks forward. On reading a bit $x_j$,
remember $x_{j+1},x_{j+2}$ as a normalized carry $s$. Emit
$x_j\oplus[s\ne0]$ at site $j+1$ and store the normalized pair
starting at $j$. At the last tick check the emitted $W$ for markers.
Keep the incoming carry of this last tick for the join.

A shift of $2p_*$ swaps the original two lanes and fixes the added
forward coordinates. Apply this symmetry at each SCC test. Denote
the resulting action by $S$. Join this graph with itself at a
separation of $p_*$. The two copies emit equal $W$ bits and have
different last incoming carries. Shifting by $p_*$ acts on the
joined vertices by $(i,j)\mapsto(j,S i)$, so require these two
vertices to be in the same SCC of the joined graph.

### When $b<a$

Build $G_b$ on $V\to W$. Read one of its two $V$ streams and
append $a$ single inverse layers to get $U$. Check for markers in
$U$ at the last layer. Keep each vertex's base vertex in $G_b$
and its carry from the first added layer.

Join two copies at distance $2p_*$. The base vertices coincide, the
original edge slots ($W$) coincide, and the saved first carries
differ by the gain at $V$. The shift by $2p_*$ exchanges the joined
vertices, giving the SCC test $(i,j)\mapsto(j,i)$. A shift of $p_*$
also visits some joined vertex above the swapped base in $G_b$.
Require one such vertex in the same joined component, without
prescribing its other coordinates.

### Implementing the two joins

Both vertices first lie in the same component of the unjoined graph.
Their two $W$ streams admit a common 16-bit continuation. The function
`candidates` builds all continuation sets one bit at a time and
uses them to group candidate pairs, also checking the carry and
base requirements. The number 16 only saves work. The joined graph
checks the actual common bit on every edge, retaining all four
combinations of slots when applicable. Each physical pair and each
of its successors survive this construction. The filters need not
characterize all realizable paths.

## From triples to the bounds

Count gains in reverse starting from the terminal row. If there are
three, the first and third differ in depth by at least 14 by the
claim, so the third is at depth at least 15. This proves the universal
14-step result. A separation less than 23 requires the latest gain
in forward time to have least period 3. Any subsequent nonconstant
image then also has least period 3. Hence for $p\ne3$, every three
successive gains span at least 23 ticks. This proves the 23-step
result. For arbitrary $p$ only the **first** such triple in reverse
can have the exception, since after a single gain the period is even.
Thus gain number $2k+1$ cannot occur before depth $15+23(k-1)$,
or before $1+23k$ when $p\ne3$. This proves the iterated bound.

## A white interval in an ancestor

Let $Y_m$ be the row $m$ steps before the mixed terminal row, and
let $r$ be the inverse depth of gain number $g\ge1$. In this numbering
$Y_{r-1}$ is the gain row, and $Y_r$ its larger-period predecessor.
For $m\ge r+7$, every interval of $Z$ consecutive white cells in
$Y_m$ satisfies

$$
Z+23g\le 2m+41 .
$$

Enlarge the interval up to its eastern black neighbor. If its length
were at least $2n$ for $n=m-r+1\ge8$, that black cell would move
west $n$ ticks with two white inputs on its western side at each
step. Its first eight cells to the east, including the black cell
in the low bit, update autonomously by
$Q(x)=(4x)\oplus(x\lor 2x)\pmod {256}$. All 128 odd inputs have an
internal marker after eight steps (`white_intervals`). For larger
$n$ use the last eight steps. This puts a marker in $Y_{r-1}$,
impossible at a gain. Hence $2m-Z\ge2r-1$.

For $g=2k+1\ge3$ we have $r\ge15+23(k-1)$. For $g=2k$ we have
$r\ge3+23(k-1)$, since even the second gain requires at least three
ticks, and all subsequent two-gap spans starting there cost at
least 23. With $r\ge1$ for $g=1$, these give $2r-1\ge23g-41$.
This uses the moving-edge method of
[Rule30VacuumGapPeriodLocks](https://github.com/WolframInstitute/Rule30PrizeKit/blob/95a302d297d4915367d718ffc59ae600443080cb/lean/Ruliology/CellularAutomata/Rule30VacuumGapPeriodLocks.lean).

In particular, for $Z\ge4p$ we have
$Z+23\log_2(Z/p)<2m+87$. Indeed, at most two gains occur in the
last seven inverse steps. If $g$ counts gains through depth $m-7$
(take zero for $m<7$), the period at $m$ is at most $4p\,2^g$,
strictly greater than $Z$. Thus $g\ge1$ and the preceding estimate
applies.

## Reproduction

Run from the repository root with 64-bit Rust and the standard library.

```sh
rustc --edition 2021 -O -D warnings -C overflow-checks=yes research/inverse_gaps.rs -o inverse_gaps
./inverse_gaps
rustc --edition 2021 -O -D warnings -C overflow-checks=yes --test research/inverse_gaps.rs -o inverse_gaps_test
./inverse_gaps_test
```

The full check takes about 80 seconds on the test machine. Tests compare
SCCs with reachability on every four-vertex digraph, compare predecessor
enumeration with the Rule 30 truth table on rings through 16 cells,
check run residues and exercise both join directions on overlapping
cases. This is a written proof with executable checks, without a Lean
formalization.
