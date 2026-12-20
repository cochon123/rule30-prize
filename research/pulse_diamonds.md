# Three-gap mixtures after a seven

This note continues [gap_diamonds.md](gap_diamonds.md) with the same
conventions. A gap counts **zeros** between isolated ones. Every gap is
7 or at least 9. Claims hold for the single seed at **every onset**.

**Theorem.** Let G be the set of distinct gaps in a proposed eventual
period. G is not contained in any of

    {7,9,10,13}  {7,9,10,16}  {7,9,11,16}  {9,10,11,12}  {9,10,11,12,15,16}

Each set allows any cyclic order and any multiplicities.

Combined with the earlier theorem:

- **With 7**, the only remaining three-length set is **{7,9,12}**. The
  sets {7,9,10}, {7,9,11} and {7,9,16} are excluded.
- **Without 7**, the only remaining four-length sets are **{9,10,12,13}**
  and **{9,10,12,14}**.

This excludes further cases of Problem 1 but does not settle it. Periods
using a gap of 8, a gap of 6 or less, or adjacent ones are outside this
note. So is the alternating center.

## The pulse graph

Start from the strip graph of gap_diamonds.md at width w. That graph
tracks the phase and w cells right of the center, with a free cell at
w+1. Keep its surviving strongly connected component. The change is to
sample it **only at the ones**.

While the center stays 0, Rule 30 gives `r(t+1) = r(t) OR x(t,2)` for the
right neighbor r. Moreover the leftmost one of the right half moves one
cell toward the center per tick. Hence after a one at time t, the
outputs over a gap of g zeros are

    0^min(k,g) 1^(g-min(k,g))

Here k is the number of leading zeros of the right half at time t+1. The
row at width w fixes k when k < w-1. Write k = w-1 when the first w-1
cells are zero. Every gap here is below w, so these capped values give
the same outputs.

A pulse vertex is a phase-0 strip vertex coloured by k. Draw an edge
u → v with label g when the strip graph has a path from u to v whose
only ones are its endpoints, with g zeros between them. The colour and
the next label then determine the output until the next one.

The split-and-rejoin lemma of gap_diamonds.md then applies to the pulse
graph unchanged. Use gap labels for phases and colours for outputs. With
no ambiguous diamond, every label-periodic path has an eventually periodic
colour sequence. That makes the output `c OR r` eventually periodic, which
is impossible for the seed. The test treats any colour difference as a
conflict, even when the outputs agree, so it errs toward failing.

## Making the pair search fit

At width 29 the {7,9,10} component has 1565700 strip vertices and 175970
pulses. Ordered pair search on that many vertices is too large. Instead
the verifier groups pulses that share a colour and labelled successor
classes, for up to four refinement rounds. It then merges forward and
backward bisimilar classes. The diamond search runs on these quotients.

These quotients preserve colours and labels. An ambiguous diamond in the
pulse graph therefore maps to one in the quotient. A clean quotient
proves the pulse graph clean. A diamond found only in the quotient proves
nothing, and the verifier then tries the next refinement or width.

| Gap set | Width | Strip SCC | Pulses |
|---|---:|---:|---:|
| 7, 9, 10 | 29 | 1565700 | 175970 |
| 7, 9, 11 | 28 | 314982 | 34125 |
| 7, 9, 16 | 25 | 74011 | 8272 |
| 7, 9, 10, 13 | 29 | 7492 and 2255451 | 756 and 248610 |
| 7, 9, 10, 16 | 29 | 1762447 | 196593 |
| 7, 9, 11, 16 | 28 | 366088 | 39337 |
| 9, 10, 11, 12 | 24 | 325428 | 29846 |
| 9, 10, 11, 12, 15, 16 | 24 | 336194 | 30655 |

Components that pass at a smaller width are dropped there. Later
components only refine the rest.

## Reproduction

Rust's standard library is the only dependency:

```sh
rustc --edition 2021 -O research/pulse_diamonds.rs -o pulse_diamonds
./pulse_diamonds all          # about 20 s
./pulse_diamonds 7,9,12 34    # one gap set up to width 34
```

`all` first runs these self-checks:

- every strip transition through width 10 matches a cellwise Rule 30 step,
  and every genuine transition is present;
- the colour formula predicts the right neighbor cellwise through a gap,
  for all rows through width 14 and both exterior fills;
- surviving component sizes for cases B to E equal those printed by
  `gap_diamonds.py`;
- the gaps {7,9} control fails at width 20 and passes at 21. This
  matches the sharpness result in gap_diamonds.md.

Then it proves every row of the table.

## What did not fall

These sets were run through width 32 without a clean quotient:
{7,9,12}, {7,9,10,11}, {7,9,10,12}, {7,9,11,12}, {7,9,11,13},
{7,9,12,16}, {9,10,12,13}, {9,10,12,14} and {9,10,11,12,13}.
An earlier version of the same method ran {7,9,12} to width 42 and all
gaps ≥ 9 to width 38, also without success. The quotients may be too
coarse there. These widths may also not suffice for the property. Neither
explanation has been checked.

A path in the free-exterior model need not come from a single infinite
Rule 30 row, so a remaining diamond is not a counterexample.
