# A period bound of sixteen per black run

Let $c_t=x(t,0)$ and $r_t=x(t,1)$ in a Rule 30 evolution on the line,
with black represented by 1. Suppose the initial row has a leftmost
black cell. In particular this includes a single black cell at 0.

**Theorem.** If the center eventually repeats a nonconstant word of
length $P$, with $m$ cyclic runs of ones, then

$$
P\le\begin{cases}
23 & m=1,\\
16^m & m\ge2.
\end{cases}
$$

Equivalently, for $P>23$ the word must have at least
$\tfrac12\log_2 P$ cyclic changes. The period need not be least.
Constant tails are impossible by the [masked Jen argument](run_period.md#4-from-one-disagreement-to-the-theorem).
This improves the [earlier bound](run_period.md) of $64^m$. It allows,
for instance, alternation. **Problem 1 is still open.**

There is a finite form. If the leftmost initial black is at $-W$,
$W\ge0$, and such a word repeats on $[T,B)$ in violation of the
bound, then $B\le 2T+10P+W$. For $m\ge2$ one has $B\le 2T+8P+W$.

The main new step is that a black run and the white run **after** it
together permit at most two spatial period doublings in a periodic
backward history. The order matters. We use this to bound the history
that must precede a long white interval, then work back from a
disagreement between periods. The proof uses finite computations.

## 1. Three doublings cannot fit into black followed by white

Consider spatially periodic rows evolving into the all-black row.
All times in this section increase in the direction of the Rule 30 map
$F(x)_i=x_{i-1}\mathbin{\mathrm{xor}}(x_i\lor x_{i+1})$.
Recall the following [inverse facts](run_period.md#1-spatial-periods-in-a-backward-history).

* Every row before the terminal one is mixed, of least spatial period
  divisible by three. A **gain** is a mixed row whose predecessor
  in the history has larger least period. The period then doubles
  going back. Gains are at least three ticks apart.
* A gain row has no **marker**, a zero followed by $3k+1$ ones
  followed by a zero, $k\ge0$. This follows by scanning for the
  predecessor from east to west.
* A black run in a column contains at most one gain, in its last
  three ticks. A white run contains at most two. While the center is
  white, $r$ is nondecreasing. At most one gain can occur in the
  part with $r=1$.

These facts apply to subintervals as well. Suppose there are three
gains in a piece consisting of black followed by white. They must be
consecutive gains, one in black and two in white. Put them at times
$0,a,a+d$, and let $\ell$ be the first white time. Then

$$
1\le\ell\le3,\qquad a,d\ge3,\qquad
c_\ell=\cdots=c_{a+d}=0,\qquad r_a=0.
$$

### Bounding the two separations

From time $\ell$ until the end of the adjacent white pairs at 0 and
1, consider the interval of zeros containing those sites. Both
bordering ones move inward one cell per tick. The bit just west of
the western one toggles in its moving frame. At a gain it must be 1,
since otherwise there is a marker of length three.

Read 20 bits east from the eastern bordering one, nearest in the low
bit. Its moving-frame update, with two zeros just to the west, is

$$
Q(x)=((4x)\mathbin{\mathrm{xor}}(x\lor 2x))\bmod 2^{20}.
$$

At age $j=a-\ell$ start with the image under $Q^j$ of all odd
20-bit words and discard words containing a marker, including one
leading zero in the test. No word survives at age eight, which
excludes all greater ages by restarting eight ticks earlier.

There are two ways to reach the last gain.

1. If it still has $r=0$, the two gains in white have the same
   parity by the western bit. Apply $Q^d$ and test for a marker.
2. Otherwise let $h\ge1$ be the time from the middle gain until
   the eastern one reaches site 1, and $v=d-h$ the time from arrival
   to the last gain. Apply $Q^h$ followed by $v$ ordinary strip steps
   with a white left input and a free eastern bit. We have $v\le8$,
   since nine black inputs at site 1 force site 2 white, giving a
   marker at $0,1,2$. If $v\ge2$, then $h$ is odd. Indeed, at arrival
   and the following tick site $-1$ must be black for the center to
   stay white. Thus site $-2$ is white at arrival. The western one
   has reached $-1$ at arrival and its trailing bit has toggled from
   1 to 0. Again test the final strip with a leading zero.

In the second test the sets just after $Q^h$ agree for $h=26,30$,
so the subsequent sets repeat with period four, preserving parity.
No survivor of the final test occurs at $26\le h\le30$. The complete
lists of possible $d$ from both tests in `arrivals` are

| $j$ | $d$ |
|---|---|
| 0, 1 | 3, 4, 5, 6, 7, 9, 11, 13, 15, 17, 19, 21 |
| 2 | 3, 5, 7, 9, 11, 13, 15, 17, 19, 21 |
| 3 | 3, 5, 7, 9, 11, 15, 19 |
| 4 | 3, 5, 9, 11, 15, 19 |
| 5, 6, 7 | none |

In particular $3\le a\le7$. We now use both spatial period losses
between the three rows. Merely checking for markers would leave
spurious possibilities.

### The first loss restricts the middle row

Write $p$ for the least spatial period at time $a+d$. At times
$0,a,a+d$ the periods are $4p,2p,p$. Compare the time-zero row with
its translate by $2p$. The rows coincide after $a$ steps, and one
step before merging they cannot agree on **any** two consecutive
cells. In fact the common image and a common pair recover the entire
western half by left permutivity, and periodicity then gives equality
everywhere. Their distinctness just before merging follows from the
gain at $a$.

Slide a window of $2a$ cells along each of the two rows. Also remember
the residue modulo three of the run of ones just before each window.
Reject a zero closing residue one. Each step appends a cell to
each window and drops the first. On the two extended words of
length $2a+1$, compute the triples after $a-1$ steps. Check that
the western pairs differ, the eastern pairs differ and the last
single outputs agree (`merge`). Label the edge by this common bit.
The labels on a physical path read off the middle row.

Repeatedly remove vertices with no incoming edge and then repeatedly
remove those with no outgoing edge. The physical path is periodic,
so every vertex on it survives both passes. Start with all retained
vertices, and on each bit take all targets with that label. The
resulting subset automaton accepts every factor of the middle row
at every position. An empty set rejects.

### Testing the second loss

Use the same two-row comparison on the middle row and its translate
by $p$, now with $d$ steps to merger. Both rows read words of the
subset automaton just constructed. Generate all accepted words of
length $2d+1$. The first row's initial window is centered at site
zero and must have site 1 white and a white center for $d+1$ ticks
including time $a$ (`white`). If there is no such word at a given
$d$, longer white segments are impossible too, by taking a centered
subwindow.

Pair each such window with every accepted second window, checking
`merge`. Keep each window's final subset state. Move east one cell
at a time, appending allowed bits, updating both subset states,
dropping the oldest bits and checking `merge` again. The subset
states read the **entire** words seen so far. Thus a physical pair
survives at every step. At each offset $(2k+1)p$ the second window
must satisfy the initial white test. It suffices to reach a set
unchanged by one step with no such second window.

| $a$ | Single windows | Retained pairs | Subsets including empty | $d$ checked by paired search | First impossible white length in steps |
|---:|---:|---:|---:|---|---:|
| 3 | 73 | 206 | 95 | all 12 values from age 0 | |
| 4 | 209 | 1,136 | 837 | 3, 4, 5, 6, 7 | 8 |
| 5 | 601 | 4,902 | 5,898 | 3, 5, 7, 9 | 10 |
| 6 | 1,729 | 25,952 | 23,884 | 3, 5, 7 | 8 |
| 7 | 4,969 | 55,914 | 49,753 | 3, 5, 9, 11, 15, 19 | |

All stationary sets are empty except for $(a,d)=(7,3)$. There three
pairs remain after 24 shifts, none with a white second window as
required. This contradiction proves the two-gain bound.

## 2. What a large delay implies about earlier runs

Return to the physical row. At the start $s$ of a white run let $g$
count the initial ticks with $r=0$, up to the end of the run. An
observed prefix of those ticks also suffices. Let $S_k$ be the length
of the $k$ preceding pairs of runs, counting back from $s-1$.
In forward order this interval is white, black, ..., white, black.
Use the following thresholds and length bounds.

| $k$ | $G_k$ | $L_k$ |
|---:|---:|---:|
| 1 | 14 | 22 |
| 2 | 82 | 16 |
| $\ge3$ | $16^{k-1}$ | $16^{k-1}$ |

**Delay lemma.** If those pairs are present and $g>G_k$, then
$S_k\le L_k$. For $k=1$ the preceding white run itself has length
at most 14.

For $k=1$ this is the [earlier strip test](run_period.md#2-how-much-history-a-delay-forces).
Nine black inputs force the next eastern pair to be `01`. After
15 white inputs and $b=1,\ldots,8$ black ones, the first eastern 1
is preceded by at most $6,4,13,8,6,4,9,1$ zeros respectively.

For $k\ge2$ we describe the width budget explicitly. At time $s$ the
first $g$ eastern cells are zero, since any nearer 1 would travel
west to site 1 too soon. At $s-1$, sites $[0,g-1]$ are all black.
Indeed the center is black, and each white output at $j=1,\ldots,g$
says its earlier western neighbor was the OR at $j,j+1$. A zero
among the earlier sites $1,\ldots,g-1$ would propagate zeros to
its east and then back to the center.

Lift this interval one tick at a time to periodic predecessors as
in [the original proof](run_period.md#1-spatial-periods-in-a-backward-history).
The all-black terminal row costs zero width. From an interval $[0,E]$
matching a mixed row of period $p$ we can match the preceding row on
$[0,E-2p]$ when $E\ge2p$. The argument only requires matching
the center at each depth. For the big widths we charge $2p$ even
for the last row of a partial lift. Each mixed row therefore costs
at least six.

Count depth zero at $s-1$. The current pair index starts at one and
increases by one on a white-to-black transition reading backwards.
The check `early` enumerates the three possible first rows and all
periodic lifts, including translations. For every partial lift ending
in the indicated pair, the maxima are

| Pair | Depth | Period | Cumulative charge |
|---:|---:|---:|---:|
| 1 | 7 | 6 | 72 |
| 2 | 15 | 12 | 252 |
| 3 | 20 | 24 | 468 |
| 4 | 26 | 24 | 756 |
| 5 | 34 | 24 | 1,140 |

For pairs two and three use the smaller budgets in `aligned`. Start
with exactly 83 or 257 black cells respectively, ignoring any
additional cells. For each physical carry at the current right
endpoint $E$, scan west until the first agreement with a periodic
parent on $(x_i,x_i\lor x_{i+1})$. This gives equality at $i$
and determines the whole scan to its west. Try every matching parent
and use $i$ as the new endpoint. Keep the actual coordinate $E$
because a parent can have twice the image period. The program
checks $i\ge0$ at every step until
the requested pairs are exhausted. This covers all physical histories
even though we always take the first available match. The depth
bounds give $S_2\le16$ and $S_3\le21$ when the respective thresholds
are exceeded.

For $k\ge4$ the ordinary charges suffice. Entry to pair six has
period at most 24 by `early`. From there through pair $5+r$ the
added segment in forward time is contained in $r$ white-black
pairs, possibly cut short at the beginning. Group it instead as an
initial white run, $r-1$ black-white pairs and a final black run,
allowing an empty initial run. By Section 1 the number of gains is
at most $2+2(r-1)+1=2r+1$. Hence everywhere in pair $5+r$,

$$
p\le p_r=48\cdot4^r .
$$

The [run length bounds](run_period.md#one-white-run-costs-at-most-two-gains)
give length at most $p_r$ for black, $p_r/2$ for white with $r_t=0$
and $p_r$ for white with $r_t=1$. The charge for the pair is at
most $5p_r^2$. For $k\ge5$ the sum is bounded by

$$
1140+11520\sum_{r=1}^{k-5}16^r\le 16^{k-1}.
$$

For pair four use the table directly. These bounds apply **before**
each extension, including the cost of taking that extension. Thus
$g-1\ge G_k$ suffices for the entire lift. Also
$S_k\le1+G_k/6\le G_k$ for $k\ge4$. This proves the lemma.

If the preceding $m$ pairs make one period, $g\le G_m$. Otherwise
the earliest white run is a copy of the current one and has length
at least $g$, contradicting the lemma. For $m=1$ use its separate
bound on that white run.

## 3. Starting the comparison of two periods

Suppose that at some white tick $v$ two copies of the center word,
one $P$ ticks later than the other, have different values at site 1.
Use times of the earlier copy. Write $s_0$ for the start of the
current white run and $s_j$ for the start of the $j$th preceding
white run. In forward order the runs leading to $s_0$ end with

$$
\cdots\ 0^{w_2}1^{b_2}0^{w_1}1^{b_1}.
$$

Write $D_j=v-s_j$, and $g_j$ for the larger of the two delays at
$s_j$. For $j=0$ count only through $v$. Assume both copies have
at least two periods of preceding history from $s_0$, three for
$m=1$. We use $0\le j\le m$, so $g_j\le G_m$ by Section 2. Since
one copy still has $r_v=0$, $D_0<g_0$.

We use the [agreement argument](run_period.md#3-working-back-from-a-disagreement)
from the earlier proof. If a black run ends at exclusive time $e$
and a disagreement occurs at $e+D$, its length is at most
$7\lfloor D/4\rfloor+8$. If a white run ends at $e$ and in both
copies its last $n$ ticks have $r=1$, disagreement at $e+D$, $D>0$,
requires $n\le7\lfloor(D+2)/4\rfloor$. This second form compares
**any** two right halves with the same drive from the latched
suffix onward. In fact site 1 stays black through the first black
center tick and is white in both copies on the next tick. The
black-run agreement argument at site 1 then applies. In particular,
crossing a black run and then a white run backwards gives

$$
D_j\le 8D_{j-1}+26+g_j,\qquad 1\le j\le m.
\tag{1}
$$

The first two crossings admit sharper estimates. All strip
computations below are in `strips`. At width $w$ start from every
allowed assignment of sites $1,\ldots,w$ and take both choices at
$w+1$ on every update. A determined position of the nearest 1 at
$s_0$ determines all of $r$ during the current white run, by westward
motion until arrival and persistence thereafter.

* $b_1\le8$, since nine black inputs would force `01`.
* $w_1\le g_1+14$. Otherwise the last 15 white ticks are latched
  in both copies. Starting with site 1 black at the first of these
  ticks, a 12-cell check gives exactly $2,0,4,0,1,1,1,1$ initial
  eastern zeros at $s_0$ for $b_1=1,\ldots,8$.
* $b_2\le43$. If $b_2\ge44$, then $g_1\le1$, hence $w_1\le15$.
  On 16 cells, 44 black inputs followed by $1$ to $15$ white inputs
  and $1$ to $8$ black inputs always determine the nearest 1 for
  each choice of lengths. With 29 black inputs the same test gives
  at least one 1 among the 16 cells, even when its position varies.

### One black run

Here $g_1\le14$, so $w_1\le28$. In fact $w_1\le27$ since for
$w_1\ge15$ the previous copy of that white run gives $g_1\le13$
by the first strip test in Section 2. For $1\le b_1\le8$ and
$24-b_1\le w_1\le27$, drive a 14-cell strip by two copies of
$0^{w_1}1^{b_1}$, three for $(b_1,w_1)=(7,17)$. In every case the
nearest eastern 1 is determined. Thus $P\le23$.

### Two or more black runs

If $g_1>14$, then $b_2+w_2\le22$ by the delay lemma. Hence

$$
s_0-s_2\le44+g_1. \tag{2}
$$

Otherwise $w_1\le28$. Set $R=b_2+w_1+b_1\le79$. At the start of
the $b_2$ run consider a reference right half `101010...`, starting
at site 1. It is obtained by holding that checkerboard beside a white
center for as long as desired. In every one of the $43\cdot28\cdot8$
cases, driving the reference by $1^{b_2}0^{w_1}1^{b_1}$ gives a 1
among its first 14 cells. The check starts with 94 bits, enough to
discard one per tick.

Consequently at least one physical copy disagrees with this reference
at site 1 by tick $s_0+13$ and within the current white run. Indeed,
agreement by both up through the reference arrival would latch all
three, and the original disagreement would be impossible. If the run
ends earlier, use only the ticks through $v$. Compare that copy to
the reference from the last $w_2-g_2$ white ticks before $b_2$.
The white-run agreement bound gives

$$
s_0-s_2=R+w_2\le R+g_2+7\lfloor(R+15)/4\rfloor\le240+g_2 .
\tag{3}
$$

For $m=2$, $s_0-s_2=P$ and all delays are at most 82. Equation
(2) suffices if $g_1>14$. Otherwise the following cases in (3)
give $P\le256$. If $w_1\ge15$, periodicity gives $g_2\le13$ by
Section 2. If $w_1\le14$ and $b_2\ge29$, periodicity gives
$g_2\le15$ by the 16-cell test. This uses the repeated lengths
preceding $s_2$, without assuming that the right halves repeat.

| Case | $R$ at most | $g_2$ at most | $P$ at most |
|---|---:|---:|---:|
| $w_1\ge15$ | 79 | 13 | 253 |
| $w_1\le14$, $b_2\ge29$ | 65 | 15 | 220 |
| $w_1\le14$, $b_2\le28$ | 50 | 82 | 244 |

## 4. Longer periods and the finite conclusion

Let $m\ge3$. At index $j$ choose the least $k\ge0$ with
$g_j\le G_{k+1}$. Then $k\le m-1$. For $k>0$ the copy attaining the
larger delay has $g_j>G_k$, so the preceding $k$ pairs have length
at most $L_k$ in both copies. Jump to $h=\min(j+k,m)$.
For $k=0$ put $L_0=0$ and $h=j$. In all cases

$$
D_h\le D_j+L_k,\qquad
g_j+L_k\le
\begin{cases}
14 & k=0,\\
104 & k=1,\\
\tfrac32\,16^k & k\ge2 .
\end{cases} \tag{4}
$$

First reach an index $h\ge2$ as follows.

* If $g_0>82$, use (4) at zero. This gives $h=k<m$ and
  $D_h\le\tfrac32\,16^h$.
* Otherwise $D_0\le82$. If $g_1>82$, use
  $D_1\le D_0+22+g_1$ and (4) at one. Then $h=k+1\ge3$ and
  $D_h\le104+\tfrac32\,16^{h-1}\le16^h$.
* Otherwise both are at most 82. Equations (2) and (3) give
  $D_2\le322+g_2$. Apply (4) at two. For $h=2$ this gives
  $D_2\le336\le\tfrac32\,16^2$. For $h\ge3$ it gives
  $D_h\le322+\tfrac32\,16^{h-1}\le16^h$, since $k\le h-1$
  even for a shortened jump.

At each remaining stage take $j$ one greater than the last index
reached. Apply (1) and then (4). Since both $j-1$ and $k$ are at
most $h-1$ and $h\ge3$,

$$
D_h\le 12\cdot16^{h-1}+26+\tfrac32\,16^{h-1}\le16^h .
$$

Thus the last index satisfies $P\le D_m\le16^m$.

For an eventual period the required disagreements occur arbitrarily
late by masked Jen. For a finite repetition violating the bound,
there can be no white disagreement for $A\le v<B-P$, with
$A=T+3P$ for $m\ge2$ and $A=T+4P$ otherwise. Indeed $s_0>v-P$
leaves the required history in both copies, regardless of the phase
at $T$. Only the current white prefix through $v$ is needed. When
using the reference, an earlier disagreement is guaranteed by
$\min(v,s_0+13)$.

Consequently columns $-1,0$ agree with their translates throughout
$[A,B-P-1)$. If this interval contains at least $W+A+P$ ticks,
westward reconstruction gives equality at site $-(W+A+P)$ at
times $A$ and $A+P$, contradicting the moving left edge. Hence
$B\le2A+2P+W$, as claimed.

## Reproduction

Run from the repository root with Python 3 and Rust, standard libraries
only. The original proof supplies the one-step lifts, the individual
run estimates, the separation of gains, and the agreement argument.
The [new Rust check](gain_triples.rs) verifies the three-gain
obstruction. The [new Python check](gain_bounds.py) verifies the
width budgets and short comparisons. There is no Lean formalization.

```sh
python3 research/run_period.py
python3 research/gain_bounds.py
rustc --edition 2021 -O -C overflow-checks=yes research/gain_triples.rs -o gain_triples
./gain_triples
```
