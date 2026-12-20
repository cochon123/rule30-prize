// Eight-cell observer for the two counting bounds in word_bounds.md.
// Build with rustc --edition 2021 -O research/word_bounds.rs -o word_bounds
// Run with --pairs for the short check, or without arguments for both.
use std::collections::{BTreeSet, HashMap};

// Outgoing edges, indexed by (center, center OR site 1) = 00, 01, 11.
// Vertex 0 is the empty subset, vertex 1 is the initial full subset.
type Graph = Vec<[usize; 3]>;

fn observer() -> Graph {
    // Sets of 8-bit rows. Bit 0 of each row is site 1.
    let all = [u64::MAX; 4];
    let mut sets = vec![[0; 4], all];
    let mut index = HashMap::from([([0; 4], 0), (all, 1)]);
    let mut graph = vec![[0; 3]];
    while graph.len() < sets.len() {
        let mut out = [[0u64; 4]; 3];
        for (block, mut bits) in sets[graph.len()].into_iter().enumerate() {
            while bits != 0 {
                let x = 64 * block + bits.trailing_zeros() as usize;
                bits &= bits - 1;
                for e in 0..2 {
                    let right = (x >> 1) | (e << 7);
                    for c in 0..2 {
                        let y = (((x << 1) | c) ^ (x | right)) & 255;
                        let label = c + (c | (x & 1));
                        out[label][y / 64] |= 1 << (y % 64);
                    }
                }
            }
        }
        graph.push(out.map(|set| *index.entry(set).or_insert_with(|| {
            sets.push(set);
            sets.len() - 1
        })));
    }
    assert_eq!(graph.len(), 996_044);
    graph
}

// Refine by the three successor classes. Verify the final quotient map
// directly, so no minimality claim is needed for the estimates.
fn quotient(graph: Graph) -> Graph {
    let mut class = vec![1; graph.len()];
    class[0] = 0;
    let mut count = 2;
    loop {
        let mut q = vec![[0; 3]];
        let mut index = HashMap::new();
        let mut next = vec![0; graph.len()];
        for (i, row) in graph.iter().enumerate().skip(1) {
            let key = row.map(|j| class[j]);
            next[i] = *index.entry(key).or_insert_with(|| {
                q.push(key);
                q.len() - 1
            });
        }
        if q.len() == count {
            assert_eq!(next[0], 0);
            assert_eq!(next[1], 1);
            for (i, row) in graph.iter().enumerate() {
                assert_eq!(next[i] == 0, i == 0);
                assert_eq!(q[next[i]], row.map(|j| next[j]));
            }
            assert_eq!(count, 390_693);
            return q;
        }
        class = next;
        count = q.len();
    }
}

fn pairs(g: &Graph) {
    let mut v = vec![1u128; g.len()];
    v[0] = 0;
    // No entry exceeds 3^60.
    for _ in 0..60 {
        v = g.iter().map(|&[a, b, c]| v[a] + v[b] + v[c]).collect();
    }
    let low = *v[1..].iter().min().unwrap();
    assert!(low > 0 && v[1] <= 31 * low);
    for (i, &[a, b, c]) in g.iter().enumerate() {
        assert!(21 * (v[a] + v[b] + v[c]) <= 47 * v[i]);
    }
    assert!(47u64.pow(6) < 128 * 21u64.pow(6));
    println!("pairs passed, minimum {low}, initial {}", v[1]);
}

// Finite complete prefix code. The internal nodes are all factors of the
// supplied binary words. The bound never excludes any center word.
fn contexts() -> Vec<String> {
    let mut inner = BTreeSet::new();
    for s in include_str!("wall_factors.txt").split_whitespace() {
        assert!(s.bytes().all(|x| x == b'0' || x == b'1'));
        for i in 0..=s.len() {
            for j in i..=s.len() {
                inner.insert(&s[i..j]);
            }
        }
    }
    assert!(inner.contains(""));
    let mut leaves = vec![];
    for &s in &inner {
        for bit in ['0', '1'] {
            let w = format!("{s}{bit}");
            if !inner.contains(w.as_str()) { leaves.push(w) }
        }
    }
    leaves.sort();
    assert_eq!(leaves.len(), inner.len() + 1);
    leaves
}

// After dropping one bit, a new prefix is possible iff it is compatible
// with what remains of the old prefix. These indices form an interval.
fn ranges(v: &[String]) -> Vec<(usize, usize)> {
    v.iter().map(|p| {
        let tail = &p[1..];
        let fits = |q: &String| tail.starts_with(q) || q.starts_with(tail);
        let lo = v.iter().position(fits).unwrap();
        let hi = v.iter().rposition(fits).unwrap() + 1;
        assert!(v[lo..hi].iter().all(fits));
        (lo, hi)
    }).collect()
}

struct Table {
    ranges: Vec<(usize, usize)>,
    first_one: usize,
}

impl Table {
    // All branches in a sum see the same future center. Maximize over
    // the next context *after* adding the two possible masked outputs.
    fn image(&self, row: [usize; 3], w: &[u32], dest: &mut [u32]) {
        let n = self.ranges.len();
        let [x, y, z] = row.map(|i| &w[i*n..(i+1)*n]);
        for k in 0..self.first_one {
            let (lo, hi) = self.ranges[k];
            let mut best = x[lo] + y[lo];
            for j in lo+1..hi { best = best.max(x[j] + y[j]) }
            dest[k] = best;
        }
        for k in self.first_one..n {
            let (lo, hi) = self.ranges[k];
            dest[k] = *z[lo..hi].iter().max().unwrap();
        }
    }

    fn pass(&self, g: &Graph, w: &[u32], out: &mut [u32], check: bool) {
        let n = self.ranges.len();
        assert_eq!(w.len(), g.len() * n);
        assert_eq!(out.len(), w.len());
        // With this bound both sums and the update below fit in u32.
        assert!(w.iter().all(|&a| a <= 250_000_000));
        let chunk = g.len().div_ceil(8) * n;
        std::thread::scope(|scope| {
            for (k, part) in out.chunks_mut(chunk).enumerate() {
                scope.spawn(move || {
                    for (j, dest) in part.chunks_exact_mut(n).enumerate() {
                        let i = k * (chunk / n) + j;
                        self.image(g[i], w, dest);
                        let old = &w[i*n..(i+1)*n];
                        if check {
                            for (&a, &b) in dest.iter().zip(old) {
                                assert!(2000 * u64::from(a) <= 2333 * u64::from(b),
                                        "failed at state {i}: {a} / {b}");
                            }
                        } else {
                            for (a, &b) in dest.iter_mut().zip(old) {
                                *a = (6 * *a + 3 * b + 5) / 10;
                            }
                        }
                    }
                });
            }
        });
    }
}

fn masked(g: &Graph) {
    let words = contexts();
    let n = words.len();
    assert_eq!(n, 2853);
    let table = Table {
        ranges: ranges(&words),
        first_one: words.iter().position(|p| p.starts_with('1')).unwrap(),
    };
    println!("{} contexts, {} weight entries", n, g.len() * n);
    let mut v = vec![2_000_000u32; g.len() * n];
    v[..n].fill(0);
    let mut next = vec![0; v.len()];
    // Only a recipe for finding the weights. The final pass checks every
    // inequality directly and requires no convergence assumption.
    for step in 1..=200 {
        table.pass(g, &v, &mut next, false);
        std::mem::swap(&mut v, &mut next);
        if step % 20 == 0 { println!("iteration {step}") }
    }
    // A prescribed finite word can be followed by any common center
    // suffix. Maximize the minimum over states for one such suffix.
    let mut terminal = vec![u32::MAX; n];
    for row in v[n..].chunks_exact(n) {
        for (a, &b) in terminal.iter_mut().zip(row) { *a = (*a).min(b); }
    }
    let (index, &low) = terminal.iter().enumerate().max_by_key(|&(_, &x)| x).unwrap();
    let high = *v[n..2*n].iter().max().unwrap();
    println!("terminal {}, minimum {low}, maximum initial {high}", words[index]);
    assert!(low > 0 && u64::from(high) <= 27 * u64::from(low));
    assert_eq!((words[index].as_str(), low, high), ("111110", 315_968, 8_473_691));
    assert!(v[..n].iter().all(|&a| a == 0));
    assert!(2333u128.pow(9) < 4 * 2000u128.pow(9));
    table.pass(g, &v, &mut next, true);
    println!("masked bound passed");
}

fn main() {
    let g = quotient(observer());
    pairs(&g);
    if std::env::args().nth(1).as_deref() != Some("--pairs") { masked(&g) }
}

#[test]
fn small_light_cones() {
    // Through eight steps the observer sees every right ancestor it
    // needs. Compare with an independent enumeration of full initial
    // words and cell-by-cell updates, with no imposed center drive.
    let g = quotient(observer());
    let mut v = vec![1usize; g.len()];
    v[0] = 0;
    for n in 1..=9 {
        let mut seen = vec![false; 1 << (2*n)];
        for seed in 0..seen.len() {
            let mut row = [0usize; 18];
            for (i, b) in row.iter_mut().enumerate() { *b = (seed >> i) & 1 }
            let mut word = 0;
            for k in (1..=n).rev() {
                word = 4 * word + 2 * row[k-1] + row[k];
                for j in 0..2*k-2 { row[j] = row[j] ^ (row[j+1] | row[j+2]); }
            }
            seen[word] = true;
        }
        assert_eq!(seen.iter().filter(|&&x| x).count(), 4 * v[1], "n={n}");
        v = g.iter().map(|&[a, b, c]| v[a] + v[b] + v[c]).collect();
    }
}
