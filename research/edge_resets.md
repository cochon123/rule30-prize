# Many inverse resets near the moving left edge

Consider Rule 30 from **any row with a leftmost black cell** at $l$.
This includes the single cell, with $l=0$. At age $t$, count depth
from the moving edge $l-t$ towards the east. A reset is a spatial
word $0\,1^{3r+1}\,0$ for $r\ge0$. One reset suffices to reconstruct
a whole western ray of the previous row without knowing anything
east of the word.

**Theorem.** Fix $0<\beta<1$, an integer $B\ge0$, and $0<\alpha<1/66$.
The set of ages $t\ge4$ at which depths $[B,\lfloor t^\beta\rfloor]$
contain at least $\alpha\log_2\log_2 t$ disjoint resets has lower
natural density at least $39/40$.

**Inverse consequence.** Fix $1\le k\le39$ and $0<c<23$. At a set of
ages of lower density at least $1-k/40$, **every** full-line $k$-step
predecessor of the row at $t$ agrees with the actual row at $t-k$
at every site

$$
i\le l-t+k+\lfloor c\log_2\log_2 t\rfloor.
$$

In particular all those predecessors have the correct leftmost black
cell. We allow the predecessors to be infinite in both directions.
The marker locations used to force this agreement can all be taken
within depth $t^\beta$ of the moving edge at their respective times.

The density is a limit inferior over initial intervals of ages.
There is no claim about every window of 40 ages. In particular these
results leave both the all-ages inverse question and the temporal
center-column problem open. The proof has a finite computation and
uses a gap theorem from the Rule 30 Prize Kit.

## 1. Clocks on the left

Write $d_j(t)=x(t,l-t+j)$ and put $d_j=0$ for $j<0$. Then $d_0=1$ and

$$
d_{j+2}(t+1)=d_j(t)\oplus(d_{j+1}(t)\lor d_{j+2}(t)).
$$

Every finite prefix evolves autonomously and reaches a cycle. Its
least eventual period starts at 1 and at each new depth either stays
fixed or doubles. Indeed if the preceding column ever reads 1 on its
cycle it overwrites the new bit independently of its old value once
per period. Otherwise the new bit accumulates the XOR of the column
two places back. In this second case the new bit flips after one
period exactly when that XOR over the period is 1.

For $P=2^e$, let $a_e+1$ be the first depth whose column does not have
eventual period $P$. These depths exist and

$$
a_e\le4^P,\qquad d_{a_e}=0,\qquad
d_{a_e+1}(t+P)=1-d_{a_e+1}(t),\qquad d_{a_e+2}=1
$$

on the eventual cycles. For existence, any ordered pair of adjacent
periodic columns determines the preceding column by the displayed
recurrence. Two equal pairs at distinct positions would therefore
give a second copy of the pair of exterior zero columns at a position
with nonnegative second index. But consecutive identically zero
columns there would force $d_0=0$. The pairs ending at depths
$0,\ldots,4^P$ cannot all have period $P$, since there are only
$4^P$ pairs of $P$-bit words. The first failure is a doubling by
the preceding argument. The column two places past $a_e$ has zero
XOR input and latches black on seeing the flipping column black.

We use the following existing spacing estimate for $e\ge2$,

$$
a_{e+1}-a_e\ge23.
$$

Indeed, [Rule30FirstLossBounds.firstLoss_gap_ge_23_of_two_le](https://github.com/WolframInstitute/Rule30PrizeKit/blob/95a302d297d4915367d718ffc59ae600443080cb/lean/Ruliology/CellularAutomata/Rule30FirstLossBounds.lean)
puts the next permanently white column at least 23 places after
$a_e$, and $a_{e+1}$ is such a column. To apply this to an orbit with
transients, continue each eventual cycle periodically to all times,
keeping its original time alignment. Every finite collection of
these extensions obeys the recurrence by shifting to a sufficiently
late time by a common period. This gives the required recurrent
strip with black edge, prefix clocks, and first losses. The argument
below would also work just with $a_{e+1}>a_e$, with $1/1440$ in
place of $1/66$ and $1$ in place of $23$ in the inverse consequence.

### A settling bound

For later use, if the prefix through $j$ has eventual period dividing
$Q$, it agrees with its cycle from time $jQ$ on. Induct from the
black edge. After the previous columns have settled, a black overwrite
occurs within $Q$ steps or the two copies of the new bit (actual
and cyclic) have constant XOR. In the latter case the XOR is zero
since they eventually agree.

Through $a_e+19$ we may take $Q=2^{19}P$, allowing a doubling per
new cell. In particular time $(4^P+19)2^{19}P$ suffices for all those
columns. Nothing has to settle all the way to the center.

## 2. A finite obstruction at a doubling

Put $a=a_e\ge220$ and $I_e=[a-220,a+19]$. Call a time clear if
there is **no** reset entirely inside $I_e$. The following statement
concerns the periodic extensions of the columns.

**Triple test.** Take any $1\le u\le39$ and $u<v\le79$. For any
two times $t,t'$ whose difference is an odd multiple of $P=2^e$,
the six times

$$
t,\ t+u,\ t+v,\quad t',\ t'+u,\ t'+v
$$

cannot all be clear. The same holds for the two dates $0,u$ alone
when $u\in\{1,2,8\}$, with both copies understood.

Here is the calculation in [edge_resets.rs](edge_resets.rs).
The two copies have the same columns up to $a$, opposite bits at
$a+1$ at every tick, and a permanent 1 at $a+2$. Swap them so the
first copy starts with 0 at $a+1$. Depth $a$ itself is zero, so a
reset cannot straddle it in its interior. We can test each side
separately, including this zero at the start of both tests.

### East of the zero

Pack the next 19 cells of either copy in $z$ with $a+1$ in the low
bit. Under a free choice $b$ of the next low bit, compute
$(4z)\mathbin{\mathrm{xor}}(z\lor 2z)$, keep 19 bits and replace
the two lowest bits by $b$ and 1 respectively. The other copy
uses $1-b$. All higher bits depend only on the previous row.

Start at width two with the two ordered pairs of rows allowed by
these constraints. For each added position append all four pairs
of bits to each state. Lift both outgoing edges using the old
transition and the two new high output bits. Repeatedly delete
vertices with no incoming edge. No trajectory with an infinite
past can lose a vertex this way. All successors of surviving
vertices survive, so both edges remain available. At width 19,
$4,452,936$ states survive. After fixing the order of the two
copies and testing both for resets, $8,973$ starting states remain.

### West of the zero

Let $x$ be the time sequence at $a-1$ in either copy, with origin
at the first selected time. Put $B_0=0$, $B_1=x$ and reconstruct
the column at $a-j$ as $B_j$ by

$$
B_{j+2}(s)=B_j(s+1)\oplus(B_{j+1}(s)\lor B_j(s)).
$$

The first $n$ bits of $x$ determine $B_1(0),\ldots,B_{2n}(0)$.
In fact $B_{2i-1}(s)$ and $B_{2i}(s)$ use only
$x(s),\ldots,x(s+i-1)$, by induction in the formula. Thus
`west_clear` can pack the known bits in an integer and ignore
all bits above them. A suffix of $x$ tests the corresponding
later date. The bit at $a+1$ in the first copy after $n$ steps is
the parity of the first $n$ bits of $x$, since $d_a=0$.

### Enumerating the dates

Branch on each next bit of $x$. Test the western part of date zero
and, when selected, date $u$. Advance every retained eastern pair
with the parity just computed. Merge identical pairs within this
branch only. At each allowed new date try both skipping the date
and selecting it with both eastern rows clear. Each physical
trajectory satisfying the proposed tests remains present on the
branch with its actual $x$ and the specified choices of dates.

The search found 49,343 prefixes with a second date. There are
46,973 choices of $(u,v,x[0,v))$ still possible at a third date.
For each of these, continue trying both bits and now require the
western test at all three dates. No eastern test is needed after
the third date. The longest surviving prefix has 109 bits. Reaching
110 would fail the verifier. The earlier bound of $2n$ places is
why 220 cells on the west suffice. The pair-only claim uses the
same search, checking the absence of any second date at 1, 2 or 8.

## 3. From two copies to a density estimate

Fix $u,v$ in the triple test. For any finite nonempty set $J$ of
exponents $e\ge2$ with $a_e\ge220$, write $m=|J|$. For each $e$
score one at a time $t$ if at least one of $t,t+u,t+v$ has a reset
in $I_e$. Score zero otherwise.

The triple test says that among times with any fixed residue modulo
$2^e$, at least one of the two choices of binary digit $e$ forces a
score of one. Otherwise choose a zero-score time from each half.
Their difference is an odd multiple of $2^e$, a contradiction.
This argument does not require that the score itself be determined
by the low bits.

Choose one forcing digit for each residue. In any $2^H$ consecutive
ages with $H>\max J$, the number of matches to the chosen digits
has exactly the $\operatorname{Binomial}(m,1/2)$ distribution.
Indeed, process the digits from low to high, replacing each selected
digit by its match indicator and leaving all other digits unchanged.
This is invertible one digit at a time. Scores dominate matches.
For fixed $\eta>0$, the fraction of starts scoring below
$(1/2-\eta)m$ is at most $1/(4\eta^2m)$ by the variance bound.
In particular at most a fraction $2^{-m}$ score zero.

Suppose the exponents in $J$ are spaced by at least 11. Then the
regions $I_e$ are disjoint, since $11\cdot23>240$. Call a date
poor if it has fewer than $(1/2-\eta)m/3$ disjoint resets in
these regions. If all three dates are poor, the total score is
below $(1/2-\eta)m$. Over all $\sum_{u=1}^{39}(79-u)=2301$
choices, the fraction of starts of any such poor triple is at
most $2301/(4\eta^2m)$.

Delete these starts from the poor dates in the interval. Among
remaining dates, whenever a gap is below 40 and there is a next
gap, the two gaps sum to at least 80. Group gaps from left to
right, taking a single gap if at least 40, otherwise taking it
with the next one. At most one short final gap is left over.
Thus an interval of length $2^H$ has at most

$$
2^H\left(\frac1{40}+\frac{2301}{4\eta^2m}\right)+2
$$

poor dates. For the simpler definition of poor as **no** reset in
the regions, the error $2301/(4\eta^2m)$ can be replaced by
$2301\cdot2^{-m}$, without a spacing condition.

## 4. Applying the count to actual ages

Work in a dyadic block $[X,2X)$ with $X$ a large power of two.
Take

$$
H=\lfloor\log_2\log_2 X\rfloor-C,
$$

where the fixed positive integer $C$ satisfies $2^{-C}<\beta/2$.
For $e<H$, $2P\le2^H\le2^{-C}\log_2 X$. Hence $4^P\le X^{\beta/2}$.
All regions used are within depth $X^\beta$, and Section 1 gives
settling before $X$ since $(X^{\beta/2}+19)2^{19}\log_2 X=o(X)$.
This also covers dates after the end of a counting interval.

Take every eleventh exponent from a fixed lower cutoff through
$H-1$, starting far enough that $a_e-220\ge B$. Then
$m=H/11+O(1)$. Choose $\eta>0$ with $(1/2-\eta)/33>\alpha$.
At a date which is not poor the number of disjoint resets exceeds
$\alpha\log_2\log_2 t$ for large $X$. The fraction of poor dates
is at most $1/40+o(1)$ by Section 3. For an arbitrary prefix of the
dyadic block, divide it into intervals of length $2^H$, leaving
fewer than $2^H=o(X)$ dates. Summing the bounds for completed
blocks and the last partial block proves the lower density claim.

## 5. Matching every predecessor

Keep $H$ as above. Choose $c/23<\lambda<1$ and use the exponents
from $\lceil\lambda H\rceil$ through $H-1$. Their regions start
past depth $c\log_2\log_2 t+2$ for large $X$, by the spacing
estimate. Take every eleventh exponent and divide the list into
$k$ consecutive groups of as nearly equal sizes as possible.
Each size tends to infinity. At time $t$ use the deepest group,
at $t-1$ the next deepest, and so on. For each group the fraction
of times with no reset in that group is at most $1/40+o(1)$ by
Section 3. The counts apply equally to time-shifted intervals,
and settling holds by $X-k$ for large $X$. The union bound leaves
at least $1-k/40-o(1)$ of the dates with all $k$ resets.

To see why these suffice, recover a predecessor $z$ of $y$ by
scanning from east to west with
$z_{i-1}=y_i\oplus(z_i\lor z_{i+1})$. Normalize the carry
$(z_i,z_{i+1})$ to $00,01,1*$. A zero input leaves only $00,1*$.
A one input cycles $00\to1*\to01\to00$. After $3r+1$ ones
the final zero takes either possible carry to $1*$. Thus a reset
with western zero at depth $b$ fixes all predecessor bits through
the site one place west of that zero, which has depth $b-2$ in
the preceding moving frame. This works for any initial eastern
carry, even with agreement of the images only through the reset.
Consecutive groups are separated by more than two sites. Induction
fixes the western ray through the claimed depth at $t-k$.
The same partial-block argument proves the inverse consequence.

## Reproduction and scope

Run from the repository root with a 64-bit Rust toolchain.

```sh
rustc --edition 2021 -O -D warnings -C overflow-checks=yes research/edge_resets.rs -o edge_resets
./edge_resets
rustc --edition 2021 -O -D warnings -C overflow-checks=yes --test research/edge_resets.rs -o edge_resets_test
./edge_resets_test
```

The tests use the literal Rule 30 truth table, a shrinking triangle
of known bits, direct iteration of the eastern image set at small
widths, and an exhaustive small version of the gap count. The finite
obstruction here has no Lean formalization.

The clock setup follows [Rule30RootedWhiteReturns](https://github.com/WolframInstitute/Rule30PrizeKit/blob/95a302d297d4915367d718ffc59ae600443080cb/lean/Ruliology/CellularAutomata/Rule30RootedWhiteReturns.lean)
and [Rule30RecurrentStrip](https://github.com/WolframInstitute/Rule30PrizeKit/blob/95a302d297d4915367d718ffc59ae600443080cb/lean/Ruliology/CellularAutomata/Rule30RecurrentStrip.lean).
The reset schedule follows [Rule30EveryKCascade](https://github.com/WolframInstitute/Rule30PrizeKit/blob/95a302d297d4915367d718ffc59ae600443080cb/lean/Ruliology/CellularAutomata/Rule30EveryKCascade.lean).
The missing step for the stronger all-ages question is control
of a single specified phase. A sparse set of dates could still miss
every distant reset. Moreover the growing recovered prefix is
measured from the left edge, while the singleton center lies at
depth $t$.
