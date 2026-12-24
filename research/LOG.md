# Persistent research log

Goal created 2026-09-09 21:49 UTC: find a rigorously checked solution to at
least one Rule 30 prize problem. User authorized sustained work and continued
Luna swarm. No submission or contact is authorized. Goal remains active.

## Cycle A

New verified partial theorem: center has infinitely many 0s AND 1s.
The eventually-zero case forces a nondecreasing binary right neighbor and
then an eventually constant width-2 trace. See constant_tails.md. This
repairs an overlooked step in the first report; no novelty claim.

Primary source: Kopra 2023, DOI 10.1016/j.tcs.2022.12.018, generalizes Jen's
width-2 aperiodicity theorem. No direct width-1 theorem found there yet.

New exact experiment: strip_graph.py enumerates finite-width spacetime
constraints under a periodic center. A genuine eventual periodic-center
orbit must eventually remain in a recurrent SCC at every fixed width. If
every such SCC forces a periodic neighbor, the width-2 theorem excludes it.
Outer boundary values are arbitrary, so surviving paths are NOT claimed
to extend to the single-seed global spacetime.

strip_extend.py extends only recurrent strip states, and safely removes
SCCs with a forced periodic neighbor. Self-check compares unpruned extension
to full enumeration through radius 4 for four words. The alternating word
01 still has 114,281 surviving states at radius 23, when the 100,000-state
soft cap is reached. Three residual SCCs survive. Thus this bounded-strip
test does not exclude period 2 at the explored widths.

Mahler supports: exact recurrence S_k=Inc(S_(k-1) symmetric_difference
S_(k-2) symmetric_difference OR_convolution(S_(k-1),S_(k-2))), counting
OR products with parity. Verified through k=35. Full supports grow quickly.
The next task is target-index truncation, subset-zeta acceleration, and
minimum-index/leading-bit invariants.

2-adic experiments recover known edge repetition lengths (Rowland's
sequence). No cheap center-bit extraction or lower bound follows. Coordinate
orientation and claimed row-prefix values still require final source cleanup.

## Active assignments after cycle A

- nonperiodicity agent: alternating-center sideways reconstruction and
  whether finite left support can be ruled out in the spatial limit.
- balance agent: exact truncated Mahler supports and dyadic invariants;
  correct its initial linearized formula and verify all numerical claims.
- complexity agent: disagreement evolution between x and F^2(x), with
  a periodic erasure constraint at the center, and front-speed arguments.
- root: finite-strip symbolic analysis, source audit, proof review, and
  stronger seed-specific constraints.

Files are owned separately. Agents must not overwrite root scripts. Initial
exploratory notes can contain superseded arguments; REPORT.md and this log
track the checked conclusions.

## Cycle B

Isolated-zero family `01^q`: for `q=7` and every `q>=9`, the radius-6
strip has a unique recurrent component whose left neighbor is periodic,
so Jen/Kopra exclude that eventual center. The infinite tail `q>=17` is
a finite gadget (14-state cruise plus wrap-through-zero); `9<=q<=16`
are finite graphs. Period 9 (`q=8`) is a genuine exception: an extra
last-1 prefix with bit 4 equal to 1 keeps both left bits alive.
Proof: isolated_zero_uniform.md. Certificate: isolated_zero_uniform.py,
checked through `q=40`.

Period 2: `u_{n+1}=1` iff a width-3 right vacuum; `u` has infinitely
many isolated 1s else Jen. Left reconstruction ignores the odd right
neighbor. Unreduced `F_4=u_0 u_1`, hence `x(2n,-4)=0` on legal `u`.
Onsets `T=2` and `T=4` are impossible. On-demand SAT gives finite
`L_0` lifetime for every `1<=T<=16` (longest is `T=8` for five times).
No uniform-in-`T` bound yet. See period2_neighbor.md and
period2_left_edge.md.

Periods 3–7 and the period-9 isolated zero still have residual strip
SCCs at radius 6–8; extend hits the state cap. Algebraic one-period
maps do not force a periodic neighbor word. small_periods.md.

Prize status: still unsolved. Next: a `T`-independent lifetime bound
for the period-2 left edge, or a seed-specific constraint that the
strips omit.

## Cycle C (2026-09-10)

Period 2, left edge. New lemma: eventually-zero Fibonacci `u` makes
`F_k` eventually equal to `k mod 2` (16-state tail machine, absorb in
at most 9 columns), so `L_0` is impossible for those `u`. Sound onset
enumeration (variable bound `max_index(F_k) <= floor((k-1)/2)`) kills
every onset width `T=1..28`; longest extra is `R=16` at `T=20`. No
uniform-in-`T` bound. period2_vacuum.md, period2_vacuum.py.

Period 9 (`q=8`): still mixed. Unique residual SCC at radius 6–9; left
bit on the isolated 0 takes both values in one component. Constant
`sigma` is Jen-excluded; mixing is the obstruction. period9_q8.md.

Periods 3–7: injection, double-1, vacuum-triangle, and the local window
`10010` (hence `x(3n+2,-4)=0` on `001`, `x(4n,-4)=0` on `0111`). No
Jen pair. `L_0` chains for `T<=8` die by `s<=4`. period_p_left_edge.md.

Prize status: still unsolved.

## Cycle D (Astra loop, 2026-09-10)

GPT-6 Astra (high) ranked six attacks. All were run. None solves a prize
problem.

1. Period-2 ideal certificates: explicit multipliers for `T<=12`; linear
   ansatz fails at 16 and 20; shift `F_{T+3}=1+F_{T+1}(Su)` maps `L_0`
   to a bump, not a smaller `L_0`. Residual memory grows with `T`.
   period2_certificate.md.
2. q=8 `σ` transducer: 20-state graph is a full 2-shift. Depth-wrap of
   `I` can be eventually periodic without `σ` being so. period9_sigma.md.
3. Phase-mask propagation for `001`/`0111`: no closed `(d,h)` with `h<d`.
   period_p_propagate.md.
4. Inverse ancestry transducer: `L_d` DFAs grow (3,7,16,35,71,141);
   local center factors fill the 2-shift; pinning the kernel to `1` is
   the original triangle. ancestry_transducer.md.
5. Block energy: `E_m ~ N` empirically, no pairing identity. Attack
   stopped. block_energy.md.
6. Mahler dependency: `Θ(n²)` DAG, zeta cancellation is the CA.
   mahler_dependency.md.

Astra retarget: rigidity `e_p(t,0)=0 eventually ⇒ e_p(t,-1)=0 eventually`.
Proved equivalent to problem 1 given Jen/Kopra (`A_p ⇒ B_p` iff `¬A_p`).
False on a spatially 7-periodic orbit for `p=2`. Unproved on the seed.
rigidity_ep.md.

q=8 local invariant excluding vacuum quotient `I`: 1-site full shift
enters `I`; 2-/3-site closures neither enter `I` nor stabilize.
period9_invariant.md.

Astra’s third pass: **stop**. No remaining attack that is not another
finite table, not equivalent to problem 1, and not a method whose
obstruction already fired. Rigidity restates \(\neg A_p\). The q=8
closures do not prove nonexistence of a 2–3-site \(K\).

Prize status: still unsolved. Computational program stopped.

## Cycle E (creative Astra, 2026-09-10)

Human overrode the stop. Astra proposed five language-shift attacks; all
hit their kill criteria.

1. Automaton-group sections: wreath identities, Θ(n²) expansion on every
   query ray. automaton_sections.md.
2. Renewal insulation E(w)≤2|w|+C is false: E(0^m 1)=8m-14. period2_renewal.md.
3. Dual-particle C↔R pairing is exact; residual weight is D(N). dual_particles.md.
4. Cartier images of U do not close; diagonal witnesses reconstruct the
   triangle. cartier_kernel.md.
5. Relative R_m: only R_1=2, R_2=3 proved; amplification needs a free
   exterior bit. relative_complexity.md.

Prize status: still unsolved.

## Cycle F (Astra ideas5, 2026-09-10)

Human still overrode stop. Astra’s second creative set of five was run.
Items 1–3 had already been certified; items 4–5 were completed in this
pass. All five hit their kill criteria.

1. Stern–Brocot row coordinates: bidegree-(2,2) fit on rows 0–63 has
   rank 18, kernel 0. Empty family. stern_brocot.md.
2. Matchgates: no GL(2) holographic transform makes the complete tensor
   family into matchgates in either prescribed drawing. matchgate.md.
3. Adaptive certificates: C(128)≥6438 and C(256)≥27139, both >0.1 n².
   No subquadratic evaluator. adaptive_certificate.md.
4. Lax pairs: 36 constant GL(2,F2) solutions under M(0,0,0)=I; six are
   configuration-blind; the rest have at most a 1-bit monodromy trace.
   Affine L0+λ L1 screen empty. Restricted GL(3) catalog: 252 solutions,
   same obstruction. Isolated traces do not reconstruct the seed.
   lax_pair.md.
5. Dilation disjointness: C_{p,q}(2^14)/N is O(10^{-2}) for primes
   through 13, but the (2,3) symbolic pass yields only independently
   growing cones (speeds 4 and 6). Bounded edges do not determine
   s_{2n}s_{3n}. No estimate stronger than |C|≤N. dilation_disjointness.md.

Prize status: still unsolved.

## Cycle G (Astra ideas6, 2026-09-10)

Astra’s third creative set of five was run. All five died.

1. Communication rank of the apex \(f_h\): GF(2) rank exceeds \(8h\) on
   the left-of-centre split at \(h=9\) (79>72) and \(h=10\) (104>80).
   Central features are high-degree truth tables, not a recursive rule.
   communication_rank.md.
2. Hashlife block reuse: central cache hits dominate, but \(W(n)\) stays
   superlinear (\(W(2^{14})/W(2^{13})=3.61\)), no closed recurrence, and
   \(n=2^{15}\) did not complete. Not \(O(n)\). hashlife_reuse.md.
3. Nonuniform substitutions: all four binary digrams occur in the first
   1024 centre bits, saturating four letters at the finest length-2
   level; no two-morphism S-adic parse to a short seed.
   substitution_tiling.md.
4. Signed ×7 corrections: \(Z_{t+1}=7Z_t-2Q_t\) holds, but
   \(S(n)/n^2\approx 0.19>0.05\) at \(n=256\) and \(512\). signed_carry.md.
5. Invasion fronts for `001`/`0111`: finite pulses exist; repeating the
   putative wake destroys the travelling match; Astra drift is infeasible
   on a left-moving defect outside an 8-zero window. invasion_front.md.

Prize status: still unsolved.

## Cycle H (Astra ideas7, 2026-09-10)

Astra ranked five more attacks. Time-digit matrices, noise, and
coarse-graining were run first; the algebraic bitstream screen was run
as well.

1. Time-digit concatenations over F_3: rank \(H_5=32>16\), then full
   rank \(2^\ell\). No 16-dimensional digit evaluator. time_digit_matrices.md.
2. Noise susceptibility: \(B_N'(0)=O(N)\) below \(8N^{3/2}\); noisy
   means unresolved vs the exponential envelope; pair faults uncontrolled.
   Route abandoned. noise_susceptibility.md.
3. Bias-preserving coarse-graining: zero factor diagrams for linear P
   and additive radius-1 G. coarse_bias.md.
5. Algebraic \(\alpha=\sum c_t 2^{-t-1}\): LLL finds no degree-2..6
   height-\(\le 2^{16}\) polynomial with a root in \(I_{256}\).
   algebraic_bitstream.md.

(CFG parse-parity of bin(n), item 4, not required in the first three.)

Prize status: still unsolved.




## December 2026 continuation on main

- [Word counts](word_bounds.md). A variable-length prefix of the
  prescribed center lets both possible observations share the same
  continuation. The [integer check](word_bounds.rs) uses 2,853 such
  prefixes and 390,692 nonempty states. The resulting growth exponent
  is less than 2/9 bits per tick. With a free center the two-column
  exponent is less than 7/6. Neither estimate proves a lower bound
  for the horizontal words of the singleton.
- [Alternating center](alternating_gaps.md). Checked every surviving
  strongly connected component to classification or disappearance.
  Widths 30, 36 and 54 give the three lists of return words. One small
  component still permits an extra return at width 54 and vanishes at
  width 58. This rules out every alternating-driven realization of the
  kit's swap blocks. The [verifier](alternating_gaps.rs) shares the
  [strip graph](strip.rs) with the pulse calculation.
- [Run bound](run_period.md). A white run allows at most two inverse
  period doublings in a spatially periodic history ending in all black.
  A long delay at site 1 bounds the preceding runs, giving $P\le64^m$
  with $m$ cyclic black runs. For words exceeding the bound, the
  singleton's finite repetitions satisfy $B\le2T+8P$ on $[T,B)$.
  The [verifier](run_period.py) checks the finite parts of the argument.
- [Gap diamonds](gap_diamonds.md). Five infinite families of isolated-one
  periods excluded at arbitrary onset. Exact 7/9 mixtures need 21 right
  cells for the universal periodic-output test. Width 20 admits a split
  and rejoin with different outputs.
- [Neighbor checks](neighbor_checks.md). Exact finite reconstruction
  distance for period two. Only 33 of Cycle Q's 43 candidates survive
  one period of prior drive. For period nine, σ avoids 0010 after the
  first period.
- [Pulse diamonds](pulse_diamonds.md). Sampling the strip only at ones
  excludes gap sets {7,9,10}, {7,9,11}, {7,9,16}, three four-gap sets
  with 7, and {9,10,11,12}. With 7 the only three-gap set left is
  {7,9,12}. Without 7 the four-gap sets left are {9,10,12,13} and
  {9,10,12,14}. These survive to width 32 or more.
- The gap and pulse tests leave gaps of 8 or less outside their common
  range except for 7. The general run bound still permits alternating
  centers. No prize claim.
- [One black run](one_run_words.md). The [strip module](strip.rs) now
  takes a mask of black phases, and the [verifier](word_diamonds.rs)
  runs the diamond test for any word. Of the 253 one-run words with
  $P\le23$, 182 are excluded and 71 survive, all with $b\le8$. Thirty
  of the exclusions were known and 91 follow from the nine-input lemma.
  $1^70^4$ is ambiguous through width 44 and clean at 45. $1^30^{14}$
  falls at 50. Every survivor has an exact ambiguous diamond; `001`
  and `0111` are ambiguous at every width 1–18. A two-run probe found
  survivors with a long second black run, such as $1^30^51^{12}0^5$, so
  a two-run sweep to $P=256$ would not give a short list.
- [Wide strips](block_exclusions.md). The strip module is generic over
  its packed word, so rows reach 122 cells. $1^70^9$ falls at 59,
  leaving 70 one-run survivors. Compared with rule30-open `d41a1cb` and
  the kit `a7c9e3c`, the period ≤ 16 list contains all 210 blocks they
  exclude, and 49 more that neither excludes. Of rule30-open's 125
  open sparse blocks, 11 fall, 7 of them not even computed there before.
  A sweep of all 202,071 blocks of period 17 to 21 excludes 1,725,
  containing all 1,228 that rule30-open excludes in Lean, with 495 new.
  Three need 103, 113 and 121 cells. Simulated right halves never
  settle for 47 of the 70 one-run survivors and always settle for 11,
  among them the three words of period four. $0\,1^4\,0\,1^{10}$ is open
  at 81 cells with 82 million vertices. A long black run forces a
  checkerboard beside the center, about two cells per eight ticks, but
  that gives a weaker tail family than rule30-open's `WideWall`.
- Period 22 sweep: 946 of 190,557 blocks excluded. rule30-open's
  limit-window test, reimplemented in [limit_windows.rs](limit_windows.rs)
  and matching its counts at periods 8 to 16, gives 511 good blocks
  there, all in our list. With the kit's blocks, 512 are known and 434
  are new. No new block of any period meets the kit main branch's run
  categories.
