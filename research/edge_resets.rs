//! Finite assertion in edge_resets.md. Build with rustc --edition 2021 -O.
//! An anchor is permanently white, with a permanently black cell two
//! places farther into the row. Two copies have opposite first bits.

type Pair = (u32, u32);
const WIDTH: usize = 19;
const MASK: u32 = (1 << WIDTH) - 1;
const FIRST: usize = 39;
const SPAN: usize = 79;
const HISTORY: usize = 110;

// Read outward from an initial zero, without assuming a final zero.
fn marker(word: u32, width: usize) -> bool {
    let mut run = 0;
    for i in 0..width {
        if word >> i & 1 != 0 {
            run += 1;
        } else if run % 3 == 1 {
            return true;
        } else {
            run = 0;
        }
    }
    false
}

// Bit zero is the cell immediately east of the anchor. The caller
// supplies its new value, and bit one is always black.
fn step(x: u32, bit: u32) -> u32 {
    (((x << 2) ^ (x | (x << 1))) & !3) | 2 | bit
}

// Lift two parallel strips. The two outgoing edges choose the new
// first bit of lane zero. Delete sources repeatedly, keeping every
// trajectory with an infinite past. We need no test for a return.
fn eastern_pairs(width: usize) -> Vec<Pair> {
    let mut rows = vec![(2, 3), (3, 2)];
    let mut edges = vec![[0u32, 1], [0, 1]];
    for i in 2..width {
        let size = 4 * rows.len();
        assert!(size < u32::MAX as usize);
        let mut degree = vec![0u32; size];
        let mut lift = Vec::with_capacity(size);
        let mut extended = Vec::with_capacity(size);
        for (&(x, y), targets) in rows.iter().zip(&edges) {
            for extra in 0..4 {
                let a = x | ((extra & 1) << i);
                let b = y | ((extra >> 1) << i);
                extended.push((a, b));
                // Each new high bit uses the old row only.
                let hi = ((step(a, 0) >> i) & 1) | (((step(b, 1) >> i) & 1) << 1);
                lift.push(targets.map(|j| {
                    let k = 4 * j + hi;
                    degree[k as usize] += 1;
                    k
                }));
            }
        }
        let mut sources: Vec<_> = (0..size).filter(|&j| degree[j] == 0).collect();
        while let Some(j) = sources.pop() {
            for k in lift[j] {
                degree[k as usize] -= 1;
                if degree[k as usize] == 0 {
                    sources.push(k as usize);
                }
            }
        }
        rows.clear();
        edges.clear();
        let mut id = vec![u32::MAX; size];
        for j in 0..size {
            if degree[j] > 0 {
                id[j] = rows.len() as u32;
                rows.push(extended[j]);
            }
        }
        for j in 0..size {
            if degree[j] > 0 {
                edges.push(lift[j].map(|k| {
                    let target = id[k as usize];
                    assert_ne!(target, u32::MAX);
                    target
                }));
            }
        }
    }
    rows
}

// The first n bits of x, earliest in bit zero, are the column just
// west of the anchor. Reconstruct the first 2n western bits at the
// initial date. Each iteration computes a whole temporal column.
fn west_clear(x: u128, n: usize) -> bool {
    let (mut a, mut b) = (0, x);
    let mut run = 0;
    for _ in 0..2 * n {
        if b & 1 == 1 {
            run += 1;
        } else if run % 3 == 1 {
            return false;
        } else {
            run = 0;
        }
        (a, b) = (b, (a >> 1) ^ (a | b));
    }
    true
}

#[derive(Default)]
struct Counts {
    pairs: usize,
    triples: usize,
    longest: usize,
}

// All three dates have already passed both eastern tests. The first
// two western tests hold up to n and the third starts empty. Explore
// every continuation. Reaching HISTORY even once would fail the proof.
fn finish(x: u128, n: usize, dates: [usize; 3], c: &mut Counts) {
    assert!(n < HISTORY, "survivor at {dates:?}, word {x:b}");
    c.longest = c.longest.max(n);
    for y in [x, x | (1 << n)] {
        if dates.iter().all(|&i| west_clear(y >> i, n + 1 - i)) {
            finish(y, n + 1, dates, c);
        }
    }
}

fn clear((x, y): Pair) -> bool {
    !marker(x, WIDTH) && !marker(y, WIDTH)
}

// The lanes start with first bits 0 and 1. Both toggle at time n
// precisely when bit n of the western column is black. "second" is
// zero until a second marker-free date has been selected.
fn search(x: u128, n: usize, second: usize, states: &[Pair], c: &mut Counts) {
    if n == SPAN || (second == 0 && n == FIRST) {
        return;
    }
    for y in [x, x | (1 << n)] {
        if !west_clear(y, n + 1) || (second > 0 && !west_clear(y >> second, n + 1 - second)) {
            continue;
        }
        let bit = y.count_ones() & 1;
        let mut next: Vec<_> = states.iter().map(|&(a, b)| {
            (step(a, bit) & MASK, step(b, bit ^ 1) & MASK)
        }).collect();
        next.sort_unstable();
        next.dedup();
        let selected: Vec<_> = next.iter().copied().filter(|&p| clear(p)).collect();
        if !selected.is_empty() {
            if second == 0 {
                assert!(!matches!(n + 1, 1 | 2 | 8));
                c.pairs += 1;
                search(y, n + 1, n + 1, &selected, c);
            } else {
                c.triples += 1;
                finish(y, n + 1, [0, second, n + 1], c);
            }
        }
        // The date need not be selected, even if it passes the tests.
        search(y, n + 1, second, &next, c);
    }
}

fn main() {
    let mut starts = eastern_pairs(WIDTH);
    println!("Eastern states: {}", starts.len());
    assert_eq!(starts.len(), 4_452_936);
    starts.retain(|&p| p.0 & 1 == 0 && clear(p));
    println!("Initial states after swapping and testing: {}", starts.len());
    assert_eq!(starts.len(), 8_973);
    let mut c = Counts::default();
    search(0, 0, 0, &starts, &mut c);
    println!("Second dates: {}, third dates: {}", c.pairs, c.triples);
    println!("Longest surviving western prefix: {}", c.longest);
    assert_eq!((c.pairs, c.triples, c.longest), (49_343, 46_973, 109));
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::BTreeSet;

    fn literal_marker(bits: &[u8]) -> bool {
        (0..bits.len()).any(|i| {
            bits[i] == 0 && (i + 2..bits.len()).step_by(3).any(|j| {
                bits[j] == 0 && bits[i + 1..j].iter().all(|&b| b == 1)
            })
        })
    }

    #[test]
    fn western_triangle() {
        for n in 1..=13 {
            for x in 0..1u128 << n {
                // No padding. Each new column uses only the known part
                // of each of the two columns immediately to its east.
                let mut a = vec![0u8; n + 1];
                let mut b: Vec<_> = (0..n).map(|i| ((x >> i) & 1) as u8).collect();
                let mut row = vec![0];
                while !b.is_empty() {
                    row.push(b[0]);
                    let new = (0..(a.len() - 1).min(b.len()))
                        .map(|j| a[j + 1] ^ (b[j] | a[j])).collect();
                    (a, b) = (b, new);
                }
                assert_eq!(row.len(), 2 * n + 1);
                assert_eq!(west_clear(x, n), !literal_marker(&row));
            }
        }
    }

    fn cell_step(x: u32, bit: u32, w: usize) -> u32 {
        let mut y = bit | 2;
        for j in 2..w {
            let triple = 4 * (x >> (j - 2) & 1) + 2 * (x >> (j - 1) & 1) + (x >> j & 1);
            y |= ((30 >> triple) & 1) << j;
        }
        y
    }

    #[test]
    fn eastern_truth_table() {
        for x in 0..=MASK {
            let mut row = vec![0];
            row.extend((0..WIDTH).map(|i| ((x >> i) & 1) as u8));
            assert_eq!(marker(x, WIDTH), literal_marker(&row));
            for bit in 0..=1 {
                assert_eq!(step(x, bit) & MASK, cell_step(x, bit, WIDTH));
            }
        }
    }

    #[test]
    fn direct_image_intersection() {
        for w in 2..=8 {
            let mut all = BTreeSet::new();
            for x in 0..1 << w {
                for y in 0..1 << w {
                    if x & 2 != 0 && y & 2 != 0 && (x ^ y) & 1 == 1 {
                        all.insert((x, y));
                    }
                }
            }
            loop {
                let mut image = BTreeSet::new();
                for &(x, y) in &all {
                    for bit in 0..=1 {
                        image.insert((cell_step(x, bit, w), cell_step(y, bit ^ 1, w)));
                    }
                }
                if image == all { break; }
                all = image;
            }
            let lifted: BTreeSet<_> = eastern_pairs(w).into_iter().collect();
            assert_eq!(all, lifted);
        }
    }

    #[test]
    fn gap_counting() {
        // A small exhaustive instance of the counting argument with
        // threshold 3, maximal short gap 2 and maximal forbidden span 5.
        for mask in 0u32..1 << 16 {
            let dates: Vec<_> = (0..16).filter(|&i| mask >> i & 1 == 1).collect();
            let bad = dates.windows(3).filter(|s| s[1] - s[0] < 3 && s[2] - s[0] < 6).count();
            let mut kept = dates.clone();
            kept.retain(|&a| {
                !dates.windows(3).any(|s| s[0] == a && s[1] - a < 3 && s[2] - a < 6)
            });
            assert_eq!(kept.len() + bad, dates.len());
            assert!(kept.windows(3).all(|s| s[1] - s[0] >= 3 || s[2] - s[0] >= 6));
            assert!(3 * kept.len() <= 15 + 6);
        }
    }
}
