# A period bound from the number of runs

Write $F(x)_j=x_{j-1}\mathbin{\mathrm{xor}}(x_j\lor x_{j+1})$ on the
infinite line. At time $t$ let $c_t$ and $r_t$ be the cells at 0 and 1.
Black means 1. A run is a maximal string of one color.

**Theorem.** For any initial row with a leftmost black cell, suppose the
center eventually repeats a word of length $P>0$. Count the black runs
**cyclically**, writing $m$ for their number. Then

$$
P\le 64^m=2^{3R},\qquad R=\#\{\text{cyclic changes}\}=2m.
$$

The word need not be primitive. This applies at any onset, includes
adjacent ones and also gives $P\le 64^K$ for $K$ black dates. The constant
words are impossible, as recalled below. **Problem 1 remains open.**
For example the bound permits an alternating center.

There is also a finite statement. Suppose the leftmost initial black is at
$-W$ with $W\ge0$. On $[T,B)$ let the center agree with a nonconstant
word of period $P$ repeated from $T$. Then

$$
P>64^m \quad\Longrightarrow\quad B\le 2T+8P+W .
$$

The argument has two parts. A long delay before column 1 turns black
forces a short preceding history when measured in runs. We then work
back from a disagreement between two copies of the period. When a delay
is large, we can count several preceding runs at once.

## 1. Spatial periods in a backward history

First consider a finite sequence of full-line, spatially periodic rows,
each mapped by $F$ to the next, ending at the all-black row. Everywhere
in this section a period means the **least spatial period**. Call a mixed
row a **gain** if its immediate predecessor in the history has larger
period.

To invert a row $y=F(x)$, scan westward. The map at site $j$ sends the
pair $(x_j,x_{j+1})$ to

$$
f_{y_j}(b,c)=(y_j\mathbin{\mathrm{xor}}(b\lor c),b).
$$

The image of $f_1$ is the three-cycle on $00,10,01$. Hence a periodic
predecessor of all black is a translate of repeated `001`. All earlier
rows are mixed and their periods are multiples of three, since spatial
periods propagate forward.

For a period word of length $p$ containing a zero, let $M$ be the carry
map for one complete scan. If any letter follows a zero in scan order,
$M$ has image size at most two. Indeed $f_0$ has image $00,10,11$ and
both maps identify $10$ and $11$. Then $M^2$ lands on a cycle of
length one or two. The remaining scan orders are $1^a0$. Since
$f_1^4=f_1$, these four rows of the table suffice.

| $a$ | $M(00)$ | $M(01)$ | $M(10)$ | $M(11)$ |
|---|---|---|---|---|
| 0 | 00 | 10 | 11 | 11 |
| 1 | 11 | 00 | 10 | 10 |
| 2 | 10 | 11 | 00 | 00 |
| 3 | 00 | 10 | 11 | 11 |

Again each cycle has length at most two. Every periodic preimage
therefore has period $p$ or $2p$. The only possible noncyclic value of
$M^2$ is $11$ in the second row. We may replace it by the cyclic state
$10$ without changing the first bit or the result of any next scan.

Consequently if a physical image matches such a periodic $y$ on
$[0,L]$ with $L\ge 2p$, scan $2p$ cells starting at $L$. After the
possible replacement above, continue the cycle in both directions.
This gives a full periodic predecessor matching the physical
predecessor at least on $[0,L-2p]$.
The all-black image costs no width, since one scan already puts the
pair on the three-cycle and retains site $L$. These extensions are
compatible one step at a time. Their images are exactly the already
chosen full-line rows.

A marker `0`, then $3a+1$ black cells, then `0`, prevents a gain.
Scanning this word and one more bit on its west sends all four states
to the same pair. The copies of the marker spaced $p$ apart force the
entire predecessor to repeat with period $p$. This follows from $f_1^4=f_1$
and the four-state check in `collars`.

### Gains are separated by at least three ticks

Here is the finite argument behind `lanes`, a small version of the
paired-row argument in the kit. If two consecutive gains are $d=1$ or
$2$ apart, let $z$ be the earlier gain row in forward time and $p$ the
period of $F^d z$. Then $z$ has period $2p$ and avoids `010`. Compare it
with its translate by $p$. At time $d$ they coincide. At time $d-1$
they differ and cannot agree at two adjacent sites, since the common
image would then recover identical western halves and periodicity
would give identical rows.

Slide two windows of length $2d+1$ over these two rows. Keep a pair of
windows if both avoid `010`, their final single bits agree after $d$
steps, and neither adjacent pair in the penultimate triples agrees.
Each gives an edge from the two prefixes of length $2d$ to the two
suffixes of that length, labeled by the common bit. Each visited
vertex can reach its lane swap after $p$ shifts, and every used edge
has a return path. For $d=1$ no vertex survives. For $d=2$ the eight
surviving vertices have forced continuations whose labels repeat
after four shifts. This would give the image period four, impossible
for a row with least period divisible by three.

### One black run costs at most one gain

At the first tick of $n$ consecutive black readings in a column, the
$n$ cells from that column westward alternate, starting with black.
Indeed, consecutive black readings force white immediately west, and
the inverse rule then produces the alternating triangle by induction.
Four such cells contain `010`. Only the last three ticks of a run can
be gains. By separation at most one is.

Also $n\le p$ for the period $p$ of that first row. Any longer
alternation would either contradict odd $p$ or make the entire row a
fixed checkerboard, which cannot evolve into all black.

### One white run costs at most two gains

During a white run, $r_{t+1}=r_t\lor x_{t,2}$. Split the run into an
initial part with $r=0$ and a final part with $r=1$. Either can be
empty. In the final part, three consecutive white center ticks force
the first row to have `010` on $-2,-1,0$. In fact site $-1$ must be
black on the first two ticks. Thus at most one gain can occur in this
part, among its last two ticks.

In the initial part consider the maximal zero interval containing
sites 0 and 1. Its adjacent black cells advance inward one site per tick
as long as the pair stays white. A run of $a$ such pairs therefore
requires at least $2a$ initial zeros, so $2a<p$ for the initial period.
The final part has length at most its starting period by the black
triangle at site 1.

The following two observations control **both** ends of the zero interval.

* At the western end let $u$ be the black cell next to the interval.
  The bit immediately west of $u$ toggles in the moving frame, since
  the new value at $u$ is the complement of the old bit at $u-1$.
  At a gain that bit must be 1 to avoid `010`. Thus gains during this
  part have the same parity.
* At the eastern end, read eight cells starting at the bordering black
  cell, packed nearest first in the low bit of $n$. Their next value
  is $Q(n)=((4n)\mathbin{\mathrm{xor}}(n\lor 2n))\bmod 256$, by the two
  zeros to their west. Include one leading zero when testing for a
  marker. From all 128 odd inputs the counts of distinct marker-free
  words at ages 0 through 8 are $30,30,10,6,6,3,1,1,0$. Age eight
  suffices for every later age by restarting eight steps earlier.

So there are at most two gains during the initial part. They are at
least four ticks apart by parity and separation, and both occur within
the first eight ticks. It remains to exclude a third gain after arrival.

Suppose there were two gains before arrival. The gap between them is
four or six. Starting from any marker-free odd word at the first gain,
the only marker-free words reachable at the second are $59,187,251$.
The whole continuation follows from

$$
59\to147\to251\to19\to123\to19,\qquad 187\to19 .
$$

Let $h\ge1$ be the number of steps from the second gain to arrival of
the eastern black cell at site 1, still with white center.

* For odd $h$, the arriving word is $19$ or $147$. It starts `110010`
  and contains `010` on sites 4 through 6. One step later it starts
  `101`, which persists under the white center and gives `010` at
  sites 0 through 2.
* For even $h$, arrival is in state $123$ or $251$. The former already
  has a marker with the leading zero. The latter requires $h=2$, too
  soon for a gain. The next tick has `010` at sites 0 through 2 since
  the arriving word starts `11`. There cannot be three white center
  ticks starting at arrival. Otherwise site $-1$ is black on the first
  two, so site $-2$ is white at arrival. The western bordering black
  must have advanced to $-1$ at arrival, since the center is still
  white and the next center is white too. Its trailing bit is 1 by
  even parity from the second gain, a contradiction.

This proves the two-gain bound even for a subinterval of a white run.
Only the finite word checks use `collars`.

## 2. How much history a delay forces

Return to the physical orbit. At the start $s$ of a white run let $g$
be the number of initial ticks with $r=0$, capped at the run length.
Any observed prefix of those $g$ ticks works in what follows.
Look backward from $t=s-1$, the last black tick. Count a **pair of runs**
as a black run and the white run immediately **before** it. Write $S_k$
for the combined length of the first $k$ such pairs, including tick $t$.
Use this notation when the indicated runs are present.

Use the thresholds

$$
G_1=14,\qquad G_k=4\cdot64^{k-1}\quad(k\ge2).
$$

**Delay lemma.** If $g>G_1$, the previous white run has length at most
14 and $S_1\le22$. For $k\ge2$, if $g>G_k$, then $S_k\le G_k$.

For the first claim, nine consecutive black inputs at a site force the
next row to have `01` at the two sites immediately east. Thus after a
black run of length at least nine the delay is exactly one. After 15
white inputs and then $b=1,\ldots,8$ black inputs, the maximum numbers
of initial zeros on the right are bounded respectively by
$6,4,13,8,6,4,9,1$. These checks in `walls` take all starting strips
of widths 5 and 14 respectively and both choices of the next exterior
bit at every tick. For a longer white run use its final 15 ticks.

For the second claim, the first $g$ eastern cells are zero at time $s$.
Otherwise the nearest black would reach site 1 too early, moving one
site west each tick under the white center. The inverse scan gives
black throughout $[0,g-1]$ at time $t$, because
$x_{t,j-1}=x_{t,j}\lor x_{t,j+1}$ for $1\le j\le g$ and $x_{t,0}=1$.

Match this interval to the all-black row and lift one predecessor at
a time by Section 1. Each row matches the physical row at the center
as long as the width budget lasts. The terminal row costs zero.
Charge $2p$ for each mixed row of period $p$ from which we need
another step. We will bound even the sum including the last row of
any partial lift within the $k$ pairs. Thus a bound of $G_k$ suffices
to complete the lift when $g-1\ge G_k$. This argument never assumes
that a longer lift already exists.

Here are the small starting bounds from `early_history`. Depth zero is
the all-black row. The pair index starts at one and increases on
crossing from white to black while reading backwards. In a partial
history it counts the pair currently being read.

| Pair index | Maximum depth | Maximum period | Maximum cumulative charge |
|---|---:|---:|---:|
| 1 | 7 | 6 | 72 |
| 2 | 15 | 12 | 252 |
| 3 | 20 | 24 | 468 |

The check starts from all three translates of `001`. For each mixed
row it tries all four starting pairs, scans two spatial periods,
and keeps exactly the returning pairs. It retains the center position
and the running charge. All rows at depth 21 have reached pair four
or later, and all periods through depth 21 are at most 24. The pair
index never decreases, so the table holds at every depth.

At entry to the fourth pair the period is therefore at most 24.
In any pair there are at most three gains, one in black and two in
white. Include a gain from its last row into the next pair in the
charge to the pair being left. Hence an upper bound anywhere in
pair $i\ge4$ is

$$
p_i=24\cdot8^{i-3}.
$$

That pair, even if only partly lifted, has length at most
$p_i+p_i/2+p_i$ by the black triangle, the interval of zeros and
the black triangle at site 1. Its charge is at most $5p_i^2$.
For $k=2$ the table gives $252\le G_2$. For $k\ge3$ the total charge
is at most

$$
468+2880\sum_{j=1}^{k-3}64^j\le 4\cdot64^{k-1}=G_k .
$$

This proves that the lift reaches all $S_k$ rows. Each mixed row
costs at least six in the inclusive sum, and there is one terminal
row, so $S_k\le1+G_k/6\le G_k$.

In particular if the preceding $m$ pairs make one period and the
earliest white run is a copy of the present one, then $g\le G_m$.
Otherwise that copy alone has length at least $g$, contradicting the
lemma. For $m=1$ use the bound on the white run itself.

## 3. Working back from a disagreement

Compare two copies, one $P$ ticks later than the other. Their centers
agree over the interval used below. Suppose at a white tick $v$ the
two values at site 1 differ. All times here refer to the earlier copy.

We first recall a propagation argument. If the copies agree at sites
$1,\ldots,a$ now, they agree through $a-1$ next tick. They keep all
$a$ sites if the last is black, since the eastern input there is
irrelevant. If the site at $a$ was black in both copies on $n\ge9$
ticks ending just before time $e$, the nine-input check forces `01`
at $a+1,a+2$ at time $e$. The latter stays black at $e+1$. In fact it
is black for $n-7$ ticks ending just before $e+2$, by sliding the
nine-input check and using the extra tick.

Thus given agreement through $a$ at $e$ (vacuous for $a=0$) and
$n\ge7q+2$ black inputs at $a$, agreement at site 1 holds for offsets
$0\le d<a+4q$ from $e$. For each of $q$ stages, extend the equal prefix
by two at the current time and retain it for the next two ticks.
Then spend the remaining width $a+2q$ at one site per tick. All claims
can be stopped as soon as the desired offset is reached. Only equal
center inputs up to that offset are used.

Let $D=v-e$ be the distance to a run's exclusive end.

* For a black run of length $b$ ending at $e\le v$, take $a=0$ and
  $q=\lfloor D/4\rfloor+1$. A disagreement requires
  $b\le 7\lfloor D/4\rfloor+8$.
* For a white run of length $w$ ending at a black tick $e<v$, let
  $g$ be the larger delay of the copies. If $w>g$, site 1 is black
  in both for $w-g+1$ ticks through $e$ inclusive. At $e+1$ it is
  white in both. Use $a=1$ there with $q=\lfloor(D+2)/4\rfloor$.
  Since $D-1<1+4q$, disagreement requires
  $w\le g+7\lfloor(D+2)/4\rfloor$. This also holds if $w=g$.

Index the white runs backwards, beginning with the one containing
$v$. Write $s_j$ for their starts, $D_j=v-s_j$, and $g_j$ for the
larger delay there. In the current run measure the delays only
through $v$. Since a latched 1 stays black, $D_0\le g_0$.
For $1\le j\le m$ the two preceding bullet points give, crossing a
black run and then a white run,

$$
D_j\le (11/4)^2D_{j-1}+22+7/2+g_j
     \le 8D_{j-1}+26+g_j .
$$

Here $s_m=s_0-P$, so $P\le D_m$. Suppose there is at least one full
period of prior runs at each $s_j$ in both copies. Then $g_j\le G_m$
by Section 2. For $m=1$, a black run of length at least nine would
give identical delays and preclude the disagreement. Otherwise $b\le8$,
$D_0\le14$, and the preceding white run has length at most
$14+7\lfloor(14+8+2)/4\rfloor=56$. Hence $P\le64$.

For $m\ge2$, applying the same worst-case delay at each step would
lose another exponential factor. Instead, whenever we reach index
$j$, choose the **least** $k\ge0$ with $g_j\le G_{k+1}$. Thus
$k\le m-1$. If $k>0$, the copy attaining the larger delay has
$g_j>G_k$. Its preceding $k$ pairs have combined length at most
$64^k$ by the delay lemma. The centers agree, so both copies have
those lengths. We can jump to $h=\min(j+k,m)$ with

$$
D_h\le D_j+64^k,\qquad g_j+64^k\le5\cdot64^k
\quad (k>0).
$$

Start at $j=0$. If $k=0$ we get $D_0\le14$. Otherwise we get
$D_h\le5\cdot64^h$ with $h=k<m$. Continue at the index following
the last one reached. At each subsequent stage $j\ge1$ we have

$$
D_h\le8D_{j-1}+26+
\begin{cases}14&k=0,\\5\cdot64^k&k>0.\end{cases}
$$

If $h=1$, this is at most $8\cdot14+40=152\le5\cdot64$.
For $h\ge2$, both $j-1$ and $k$ are at most $h-1$, **even if the
jump was cut short**. By induction $D_{j-1}\le5\cdot64^{h-1}$
(also true if $j-1=0$). Hence

$$
D_h\le45\cdot64^{h-1}+26\le64^h .
$$

The initial jump cannot finish the scan. Every subsequent stage
advances at least one index, so we finish with $P\le D_m\le64^m$.

## 4. From one disagreement to the theorem

For an eventual period, white disagreements at site 1 must occur
arbitrarily late. Otherwise $c_t\lor r_t$ would also repeat. The formula
$x_{t,-1}=c_{t+1}\mathbin{\mathrm{xor}}(c_t\lor r_t)$ then gives equal
infinite futures on sites $-1,0$ at two ages separated by $P$.
Solving repeatedly for the left input recovers identical western halves.
The later row's leftmost black cell is $P$ sites farther west, a
contradiction. This is the masked form of Jen's argument. It also
rules out constant centers, since a white center makes $r$ nondecreasing
and a black center fixes the mask. Apply Section 3 at a sufficiently
late disagreement.

For the finite version assume $P>64^m$. No white disagreement is
possible at $T+3P\le v<B-P$. Indeed $s_0>v-P$ and the earliest
required history begins at $s_m-P=s_0-2P>T$. For either copy
the preceding $m$ pairs are available. The initial white run needs
only its prefix through the disagreement, so no future extension
past the segment was assumed.

Put $a=T+3P$. Columns $-1,0$ consequently agree with their translates
on $[a,B-P-1)$. If this interval contains at least $W+a+P$ ticks,
the same sideways reconstruction gives agreement at time $a$ through
site $-(W+a+P)$, the left edge at time $a+P$. That is impossible.
Rearranging the strict integer inequality gives $B\le2T+8P+W$.

## Verification and context

Run `python3 research/run_period.py` with the standard library.
The program checks the finite claims, including the four-state carry
maps, using exact integer and tuple operations. The rest is a written
proof. It has not been formalized in Lean.

The [official kit at 95a302d](https://github.com/WolframInstitute/Rule30PrizeKit/tree/95a302d297d4915367d718ffc59ae600443080cb/lean/Ruliology/CellularAutomata)
includes Dusty Galindo's [MarkedPeriods](https://github.com/WolframInstitute/Rule30PrizeKit/blob/95a302d297d4915367d718ffc59ae600443080cb/lean/Ruliology/CellularAutomata/Rule30MarkedPeriods.lean),
which proves $P\le2^{76R+81}$ for the singleton and supplies the
strategy of lifting a black interval and then scanning back from a
disagreement. Other ingredients come from `InverseDoublingPause`,
`PreimageResetLanguage`, `VacuumGapPeriodLocks`, `PulseRelay` and
`SparseWhitePeriods` in that directory (file names start with `Rule30`).
The improvements here use both moving edges during a white run, keep
the width budget separately for successive pairs, and use a large
delay to skip the history it bounds.
