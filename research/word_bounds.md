# Counting what a fixed center can hear

Let $c_t=x(t,0)$ be any center word, with observation
$o_t=c_t\lor x(t,1)$. Rule 30 gives

$$
x(t,-1)=c_{t+1}\mathbin{\mathrm{xor}}o_t .
$$

The observation records exactly the information from the right used
in that equation. No seed restriction is needed for the two estimates
below. The first even allows an external drive at site 0.

* **Fixed center.** For any prescribed $n$ bits $c_0,\ldots,c_{n-1}$
  there are at most $27(2333/2000)^n$ different observation words.
  The exponent in bits per tick is strictly below $2/9$.
* **Free center.** Over all initial rows, two adjacent columns read
  for $n+1$ ticks give at most $124(47/21)^n$ different words.
  The exponent is strictly below $7/6$.

The proof is a finite computation with integer inequalities. It adapts
the strip method of the [Rule 30 Prize Kit](https://github.com/WolframInstitute/Rule30PrizeKit/tree/95a302d297d4915367d718ffc59ae600443080cb/lean/Ruliology/CellularAutomata).
The earlier bases are $63/53$ in `Rule30SevenCellChannel` and $148/65$
in `Rule30TwoColumnEntropy`. The bounds here improve the exponential
rates. The earlier constants can be better at short lengths.

## Consequences for Problem 1

Let $H(n)$ count the distinct words on $0,-1,\ldots,-n$ across all
ages of the single seed. If the center repeats a period $P$ from $T$,

$$
H(n)\le T+27 P(2333/2000)^n .
$$

Indeed, the center through tick $n$ is given by the starting phase.
An observation word of length $n$ then determines the first western
column for $n$ ticks. Repeating the displayed reconstruction loses one
tick per column and gives the whole horizontal word at its first tick.
Only $T$ earlier ages remain. The same proof with the number of
different $(n+1)$-tick center words in place of $P$ and no $T$ holds
without periodicity.

Consequently **$H(n)\ge C 2^{2n/9}$ at arbitrarily large $n$ for any
fixed $C>0$ would prove Problem 1**. A sufficient condition is
$H(n+9)\ge4H(n)$ for all large $n$. Another is the kit's
`PairDensity 1 9`. The previous threshold in `Rule30SevenCellChannel`
was `PairDensity 1 8`.
Here is the counting argument for that condition.

At width $s$ use ages below $N$. For each $0\le r<s$ choose disjoint
pairs of ages $(a,b)$ with $a+r,b+r<N$ that agree on sites
$0,\ldots,-(s-1)$, differ on $-s$, and still agree at the center for
the next $r$ ticks. Pairs for different $r$ may reuse ages. The
condition asks for at least $sN/9$ pairs in total at arbitrarily large
$s$, for some $N>0$ depending on $s$.

By left permutivity, at ages $a+r,b+r$ the first difference has
advanced to depth $s-r$. For each of the $N$ ages keep the number of
words among the $H(s)$ still matching as the prefix is exposed from
the center. Start with product $H(s)^N$. At each depth $s-r$ the
shifted pairs are still disjoint. The two members of a pair go from
the same pool of size $m$ to disjoint pools with sizes summing to
at most $m$, decreasing their product by a factor of at least four.
All pools end nonempty, so $H(s)^N\ge4^{sN/9}$.

The required lower bound on $H$ is open. These implications leave
the prize question undecided.

## The eight-cell graph

A strip state $x$ is an eight-bit row with site 1 in the low bit.
Given the next drive bit $c$ and a free exterior bit $e$ at site 9,
the new row is

$$
((2x+c)\mathbin{\mathrm{xor}}
(x\lor(\lfloor x/2\rfloor+128e)))\bmod 256 .
$$

Start with all 256 rows. From a subset collect successors separately
under the three labels $(c,o)=00,01,11$, taking the union over both
exterior choices for each label. This is deterministic on labels.
A physical orbit gives a path and never takes the empty subset.
Extra paths are harmless for upper bounds.

The function `observer` in [the verifier](word_bounds.rs) reaches
996,043 nonempty subsets. The function `quotient` merges these to
390,692 states. It checks the quotient map on every original state
and label, including the empty state 0. State 1 is the initial state.
Thus the label language is preserved. Write $a_i,b_i,d_i$ for the
three targets from state $i$ in label order.

For the free-center count, start with weight one on every nonempty
state and zero at 0. Replace each weight by the sum over its three
targets 60 times to obtain $v$. The program verifies

$$
21(v_{a_i}+v_{b_i}+v_{d_i})\le47v_i,\qquad
v_1\le31\min_{i>0}v_i,\qquad \min_{i>0}v_i>0 .
$$

The minimum and initial entries are 122656058251002160981 and
3691235743466192865873. The sum of endpoint weights over all length-$n$
label words is at most $v_1(47/21)^n$. Divide by the minimum and
supply the final two bits on $-1,0$. The center reconstruction now
recovers all $n+1$ ticks of these two columns. This proves the second
estimate since $47^6<128\cdot21^6$.

In particular the same exponent bounds the topological entropy of
Rule 30 in bits per tick. In any fixed wider window, the rightmost
two columns and one last bit for each further column determine the
entire window history by the same reconstruction. The extra factor is
constant in time.

## A variable amount of lookahead for the fixed center

For center 0, both possible observations must continue with the
**same** remaining center word. Maximizing independently over the
two continuations loses this constraint. To retain it, look ahead
in the center word before estimating the number of observation words.
A fixed depth of 25 would need over 33 million contexts per state.
Here 2,853 suffice, the longest of length 25.

Take every contiguous factor of the [349 binary strings](wall_factors.txt),
including the empty word, as an internal node of a binary prefix tree.
Give each internal node both children. The leaves partition all
infinite binary strings by their first matching prefix. This list
chooses how far to look ahead. **Every possible center is covered.**

For a leaf $p$, delete its first bit and let $J(p)$ contain all leaves
compatible with the remainder, meaning that one is a prefix of the
other. If a center has context $p$ now, its next context belongs to
$J(p)$. Given a table $W$ indexed by states and leaves, put

$$
B(W)_{i,p}=
\begin{cases}
\max_{q\in J(p)}(W_{a_i,q}+W_{b_i,q}) & p\text{ starts in }0,\\
\max_{q\in J(p)}W_{d_i,q} & p\text{ starts in }1.
\end{cases}
$$

For any fixed infinite center, the sum of successor weights for the
actual next context is bounded by this expression. Both terms in
the first line use the same $q$.

The verifier constructs nonnegative weights, zero on the empty state,
and checks all 1,114,647,129 inequalities

$$
2000 B(W)_{i,p}\le2333 W_{i,p}.
$$

To regenerate the table, start with 2,000,000 on all nonempty states
and iterate $\lfloor(6B(W)+3W+5)/10\rfloor$ entrywise 200 times.
Only the final inequalities are used in the proof. There is no
assumption about convergence or floating-point accuracy.

The finite center word may be extended arbitrarily after its last
bit. Choose a common continuation beginning with `111110`.
For this terminal context the minimum weight of a nonempty state is
315968. The initial state's maximum over all contexts is 8473691.
Thus the sum of endpoint weights after $n$ steps is at most
$8473691(2333/2000)^n$, and each surviving observation word contributes
at least 315968. Dividing proves the first estimate, since
$8473691\le 27\cdot 315968$ and $2333^9<4\cdot2000^9$.

The choice of tree was experimental. Starting with short words and
factors of periodic drives with many observations, I repeatedly split
leaves frequently visited when following maximizing transitions,
closing the internal nodes under factors. The file retains only maximal
internal words under containment. The check works from those words
alone and does not depend on the search.

## Reproduction

Use a 64-bit Rust toolchain with the standard library. The full check
uses eight worker threads, about 9 GB of memory, and takes a few
minutes on the test machine. The pair-only and test modes are smaller.

```sh
rustc --edition 2021 -O research/word_bounds.rs -o word_bounds
./word_bounds --pairs
./word_bounds
rustc --edition 2021 -O --test research/word_bounds.rs -o word_bounds_test
./word_bounds_test
```

The regression test compares the observer against direct cellwise
simulation of every past light cone for two adjacent columns through
nine ticks. The respective counts are 4, 12, 32, 80, 200, 496, 1208,
2916 and 6964. At those lengths the strip contains every required
right ancestor. The general estimates are computer-assisted proofs
with no Lean formalization.
