//! Check inverse_gaps.md. Build with rustc --edition 2021 -O -C overflow-checks=yes.
use std::collections::{BTreeSet, HashMap, HashSet};

const NONE: u32 = u32::MAX;
const LIMIT: usize = 22;
type Graph = Vec<[u32; 2]>;

// The slot of an edge is the bit at the original (later) end of a scan.
// The low two bits of the edge carry the current output label.
fn arc(target: usize, label: u32) -> u32 {
    assert!(target < (NONE / 4) as usize && label < 4);
    4 * target as u32 + label
}

fn dest(e: u32) -> usize {
    (e / 4) as usize
}

// Iterative Tarjan. A completed vertex has index NONE, so an edge to
// it cannot decrease a low link. On return, low names the component.
fn components<const N: usize>(g: &[[u32; N]]) -> Vec<u32> {
    let mut index = vec![0; g.len()];
    let mut low = vec![0; g.len()];
    let mut number = 0;
    let mut active = Vec::new();
    let mut dfs = Vec::new();
    for root in 0..g.len() {
        if index[root] != 0 { continue; }
        dfs.push((root, 0));
        'visit: while let Some((i, mut k)) = dfs.pop() {
            if k == 0 {
                number += 1;
                index[i] = number;
                low[i] = number;
                active.push(i);
            }
            while k < N {
                let e = g[i][k];
                k += 1;
                if e == NONE { continue; }
                let j = dest(e);
                if index[j] == 0 {
                    dfs.push((i, k));
                    dfs.push((j, 0));
                    continue 'visit;
                }
                low[i] = low[i].min(index[j]);
            }
            if low[i] == index[i] {
                loop {
                    let j = active.pop().unwrap();
                    low[j] = low[i];
                    index[j] = NONE;
                    if j == i { break; }
                }
            }
            if let Some(&(parent, _)) = dfs.last() {
                low[parent] = low[parent].min(low[i]);
            }
        }
    }
    low
}

// Keep only edges inside cyclic components. When a symmetry is known,
// a physical path also visits the transformed vertex in the same SCC.
fn trim(g: Graph, swap: impl Fn(usize) -> usize) -> (Graph, Vec<usize>, Vec<u32>) {
    let c = components(&g);
    let mut old = Vec::new();
    let mut id = vec![NONE; g.len()];
    for i in 0..g.len() {
        if c[i] == c[swap(i)] && g[i].iter().any(|&e| e != NONE && c[i] == c[dest(e)]) {
            id[i] = old.len() as u32;
            old.push(i);
        }
    }
    let mut out = Vec::with_capacity(old.len());
    let mut flip = Vec::with_capacity(old.len());
    for &i in &old {
        let j = id[swap(i)];
        assert_ne!(j, NONE);
        flip.push(j);
        out.push(g[i].map(|e| {
            if e == NONE || id[dest(e)] == NONE || c[i] != c[dest(e)] { NONE }
            else { arc(id[dest(e)] as usize, e % 4) }
        }));
    }
    (out, old, flip)
}

// Normalized inverse carry 00, 01, 1*. On the last lift, states 2,3,4
// distinguish positive black run lengths congruent to 1,2,0 modulo 3.
fn inverse(s: usize, image: u32, last: bool) -> Option<usize> {
    let bit = image ^ u32::from(s != 0);
    if bit == 0 {
        if last && s == 2 { return None; }
        Some(usize::from(s >= 2))
    } else if last && s >= 2 {
        Some(2 + (s - 1) % 3)
    } else {
        Some(2)
    }
}

struct Lanes {
    g: Graph,
    swap: Vec<u32>,
}

impl Lanes {
    fn start() -> Self {
        Self { g: vec![[arc(0, 0), arc(0, 3)]], swap: vec![0] }
    }

    // Read east to west. Both lanes start at the common image. They
    // disagree at every normalized carry in the layer just before it.
    fn lift(&self, first: bool, last: bool) -> Self {
        let n = if last { 5 } else { 3 };
        let mut g = Vec::with_capacity(self.g.len() * n * n);
        for es in &self.g {
            for s in 0..n {
                for t in 0..n {
                    g.push(es.map(|e| {
                        if e == NONE || (first && s == t) { return NONE; }
                        let Some(x) = inverse(s, e / 2 % 2, last) else { return NONE; };
                        let Some(y) = inverse(t, e % 2, last) else { return NONE; };
                        if first && x == y { return NONE; }
                        arc((dest(e) * n + x) * n + y, 2 * u32::from(x >= 2) + u32::from(y >= 2))
                    }));
                }
            }
        }
        let (g, _, swap) = trim(g, |i| {
            self.swap[i / n / n] as usize * n * n + (i % n) * n + i / n % n
        });
        Self { g, swap }
    }

    // Start at the middle gain, the common image of these two lanes.
    fn middle(&self) -> Self {
        let mut g = self.g.clone();
        for es in &mut g {
            for (bit, e) in es.iter_mut().enumerate() {
                if *e != NONE { *e = arc(dest(*e), bit as u32); }
            }
        }
        Self { g, swap: self.swap.clone() }
    }

    // Emit one forward step by remembering the two bits already read
    // to the east. At the very last step also check the output runs.
    fn forward(&self, last: bool) -> (Self, Vec<u8>) {
        let n = if last { 9 } else { 3 };
        let mut g = Vec::with_capacity(self.g.len() * n);
        for es in &self.g {
            for i in 0..n {
                let (s, r) = (i % 3, i / 3);
                g.push(es.map(|e| {
                    if e == NONE { return NONE; }
                    let b = e as usize % 2;
                    let z = b ^ usize::from(s != 0);
                    if r == 1 && z == 0 { return NONE; }
                    let run = if last && z == 1 { (r + 1) % 3 } else { 0 };
                    let t = if b == 1 { 2 } else { usize::from(s == 2) };
                    arc(dest(e) * n + 3 * run + t, z as u32)
                }));
            }
        }
        let (g, old, swap) = trim(g, |i| self.swap[i / n] as usize * n + i % n);
        let carry = old.iter().map(|i| (i % 3) as u8).collect();
        (Self { g, swap }, carry)
    }
}

// A single earlier lane appended to a later pair. Remember the vertex
// of the original pair and the carry just before the middle merger.
struct Earlier {
    g: Graph,
    base: Vec<u32>,
    carry: Vec<u8>,
}

impl Earlier {
    fn start(pair: &Lanes) -> Self {
        Self { g: pair.g.clone(), base: (0..pair.g.len() as u32).collect(), carry: vec![] }
    }

    fn lift(&self, last: bool) -> Self {
        let n = if last { 5 } else { 3 };
        let mut g = Vec::with_capacity(self.g.len() * n);
        for es in &self.g {
            for s in 0..n {
                g.push(es.map(|e| {
                    if e == NONE { return NONE; }
                    let Some(t) = inverse(s, e % 2, last) else { return NONE; };
                    arc(dest(e) * n + t, u32::from(t >= 2))
                }));
            }
        }
        let (g, old, _) = trim(g, |i| i);
        let base = old.iter().map(|&i| self.base[i / n]).collect();
        let carry = old.iter().map(|&i| {
            if self.carry.is_empty() { (i % n) as u8 } else { self.carry[i / n] }
        }).collect();
        Self { g, base, carry }
    }
}

// Both joins require the two paths to read identical bits, with
// different incoming carries at the tick before a period drop.
// In the backward join they must also project to the same base node.
enum Join<'a> {
    Forward(&'a Lanes),
    Backward(&'a Earlier, &'a Lanes),
}

impl Join<'_> {
    fn base(&self, i: usize) -> u32 {
        match self {
            Self::Forward(_) => 0,
            Self::Backward(u, _) => u.base[i],
        }
    }

    fn label(&self, slot: usize, edge: u32) -> u32 {
        match self {
            Self::Forward(_) => edge % 2,
            Self::Backward(_, _) => slot as u32,
        }
    }

    fn twist(&self, (i, j): (u32, u32)) -> (u32, u32) {
        match self {
            Self::Forward(t) => (j, t.swap[i as usize]),
            Self::Backward(_, _) => (j, i),
        }
    }

    // A 16-bit lookahead is only a filter. Group vertices that can
    // read a common word. For each pair keep the actual graph edges.
    fn candidates(&self, g: &Graph, carry: &[u8]) -> Vec<(u32, u32)> {
        let c = components(g);
        let mut words = vec![vec![0u16]; g.len()];
        for _ in 0..16 {
            let mut next = vec![vec![]; g.len()];
            for (i, es) in g.iter().enumerate() {
                for (k, &e) in es.iter().enumerate() {
                    if e == NONE { continue; }
                    let b = self.label(k, e) as u16;
                    for &w in &words[dest(e)] { next[i].push(2 * w + b); }
                }
                next[i].sort_unstable();
                next[i].dedup();
            }
            words = next;
        }
        let mut buckets = HashMap::<_, Vec<u32>>::new();
        for (i, ws) in words.into_iter().enumerate() {
            for word in ws {
                buckets.entry((c[i], self.base(i), word)).or_default().push(i as u32);
            }
        }
        let mut pairs = Vec::new();
        for v in buckets.values() {
            for &i in v {
                for &j in v {
                    if carry[i as usize] != carry[j as usize] { pairs.push((i, j)); }
                }
            }
        }
        pairs.sort_unstable();
        pairs.dedup();
        pairs
    }

    fn check(&self, g: &Graph, carry: &[u8], a: usize, b: usize) {
        let pairs = self.candidates(g, carry);
        let ids: HashMap<_, _> = pairs.iter().enumerate().map(|(k, &p)| (p, k)).collect();
        let mut graph = Vec::with_capacity(pairs.len());
        for &(i, j) in &pairs {
            let mut row = [NONE; 4];
            for (k, &x) in g[i as usize].iter().enumerate() {
                if x == NONE { continue; }
                let bit = self.label(k, x);
                for (l, &y) in g[j as usize].iter().enumerate() {
                    if y == NONE || self.label(l, y) != bit { continue; }
                    if let Some(&v) = ids.get(&(x / 4, y / 4)) {
                        row[2 * k + l] = arc(v, bit);
                    }
                }
            }
            graph.push(row);
        }
        let c = components(&graph);
        let mut retained = Vec::new();
        let mut have = HashSet::new();
        for (i, &p) in pairs.iter().enumerate() {
            if c[i] == c[ids[&self.twist(p)]] &&
                graph[i].iter().any(|&e| e != NONE && c[dest(e)] == c[i]) {
                retained.push(i);
                have.insert((c[i], self.base(p.0 as usize)));
            }
        }
        if let Self::Backward(u, t) = self {
            // A shift by half the middle period also exchanges the
            // two later lanes. Its lift need not be unique.
            retained.retain(|&i| {
                let v = u.base[pairs[i].0 as usize];
                have.contains(&(c[i], t.swap[v as usize]))
            });
        }
        let expected = match (a, b) {
            (7, 7) | (8, 6) => "011",
            (3, 15) => "00011111",
            (6, 15) => "00011",
            _ => "",
        };
        println!("{a:2} {b:2} {:8} {:8} {:5}", g.len(), pairs.len(), retained.len());
        assert_eq!(retained.is_empty(), expected.is_empty(), "gaps {a}, {b}");
        // In a surviving component every internal edge is forced,
        // and the output all the way around is the specified word.
        for &start in &retained {
            let mut i = start;
            let mut word = Vec::new();
            loop {
                let mut edges = graph[i].iter().copied()
                    .filter(|&e| e != NONE && c[dest(e)] == c[start]);
                let e = edges.next().unwrap();
                assert!(edges.next().is_none());
                word.push((e % 2) as u8);
                i = dest(e);
                if i == start { break; }
                assert!(word.len() < graph.len());
            }
            word.reverse(); // scanned from east to west
            assert_eq!(canonical(word), bits(expected));
        }
    }
}

fn bits(s: &str) -> Vec<u8> {
    s.bytes().map(|c| c - b'0').collect()
}

// Primitive root, then least rotation. This part uses literal bits
// in the standard west-to-east order, independently of graph carries.
fn canonical(mut x: Vec<u8>) -> Vec<u8> {
    let n = (1..=x.len()).find(|&n| (0..x.len()).all(|i| x[i] == x[(i+n) % x.len()])).unwrap();
    x.truncate(n);
    let mut best = x.clone();
    for _ in 1..n {
        x.rotate_left(1);
        if x < best { best.clone_from(&x); }
    }
    best
}

fn step(x: &[u8]) -> Vec<u8> {
    let n = x.len();
    (0..n).map(|i| x[(i+n-1) % n] ^ (x[i] | x[(i+1) % n])).collect()
}

fn parents(y: &[u8]) -> BTreeSet<Vec<u8>> {
    let mut out = BTreeSet::new();
    for west in 0..2 {
        for east in 0..2 {
            let (mut a, mut b) = (west, east);
            let mut x = vec![0; 2*y.len()];
            for j in (0..x.len()).rev() {
                x[j] = a;
                (a, b) = (y[j % y.len()] ^ (a | b), a);
            }
            if (west, east) == (a, b) {
                assert_eq!(step(&x), y.repeat(2));
                out.insert(canonical(x));
            }
        }
    }
    out
}

fn small_images() {
    for s in ["01", "0001", "0011", "0111", "00011111", "00011", "001", "011"] {
        let mut rows = BTreeSet::from([bits(s)]);
        let mut first = None;
        for d in 1..=LIMIT + 1 {
            rows = rows.iter().flat_map(|y| parents(y)).collect();
            assert!(!rows.is_empty());
            if rows.iter().any(|x| x.len() > 4 * s.len()) {
                first = Some(d);
                break;
            }
        }
        println!("{s} first excess: {first:?}");
        assert_eq!(first, match s { "011" => Some(15), "001" => Some(16), _ => None });
    }
    for (s, middle) in [("000001010000111010001101", 8), ("000001001000111100100101", 9)] {
        let mut x = bits(s);
        for t in 0..=15 {
            let p = if t == 0 { 24 } else if t < middle { 12 } else if t < 15 { 6 } else { 3 };
            assert_eq!(canonical(x.clone()).len(), p);
            if t == 15 { assert_eq!(canonical(x.clone()), bits("011")); }
            x = step(&x);
        }
    }
}

fn short_gaps() {
    let start = Lanes::start();
    assert!(start.lift(true, true).g.is_empty());
    let two = start.lift(true, false).lift(false, true);
    assert_eq!(two.g.len(), 8);
    for i in 0..8 {
        let mut v = i;
        let mut labels = Vec::new();
        for _ in 0..8 {
            let [x, y] = two.g[v];
            assert_ne!(x == NONE, y == NONE);
            labels.push(x == NONE);
            v = dest(x.min(y));
        }
        assert_eq!(v, i);
        assert_eq!(labels[..4], labels[4..]);
    }
}

// With a long white interval to the west, the first eight cells from
// its eastern black endpoint evolve autonomously in the moving frame.
fn white_intervals() {
    for seed in (1u32..256).step_by(2) {
        let mut row = seed;
        for _ in 0..8 { row = ((row << 2) ^ (row | (row << 1))) & 255; }
        let word = format!("{row:08b}");
        let runs: Vec<_> = word.split('0').collect();
        assert!(runs.len() >= 3 && runs[1..runs.len()-1].iter().any(|s| s.len() % 3 == 1));
    }
}

fn main() {
    white_intervals();
    short_gaps();
    small_images();
    let mut prefix = Lanes::start();
    let mut done = BTreeSet::new();
    println!(" a  b    nodes    pairs  kept");
    for d in 1..=LIMIT/2 {
        if d >= 3 {
            let pair = prefix.lift(false, true);
            println!("gap {d}: {} paired inverse states", pair.g.len());
            // Use the smaller gap to build the initial pair of lanes.
            let mut forward = pair.middle();
            for b in 1..=LIMIT-d {
                if b >= d {
                    let (t, carry) = forward.forward(true);
                    Join::Forward(&t).check(&t.g, &carry, d, b);
                    assert!(done.insert((d, b)));
                }
                if b < LIMIT-d { forward = forward.forward(false).0; }
            }
            if d < LIMIT-d {
                let mut earlier = Earlier::start(&pair);
                for a in 1..=LIMIT-d {
                    if a > d {
                        let u = earlier.lift(true);
                        Join::Backward(&u, &pair).check(&u.g, &u.carry, a, d);
                        assert!(done.insert((a, d)));
                    }
                    if a < LIMIT-d { earlier = earlier.lift(false); }
                }
            }
        }
        if d < LIMIT/2 { prefix = prefix.lift(d == 1, false); }
    }
    let required: BTreeSet<_> = (3..=LIMIT-3).flat_map(|a| (3..=LIMIT-a).map(move |b| (a,b))).collect();
    assert_eq!(done, required);
    println!("Verified {} ordered gap pairs.", done.len());
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn components_by_reachability() {
        // All four-node directed graphs, including sinks and loops.
        for mask in 0..65536u32 {
            let mut g = [[NONE; 4]; 4];
            let mut reach = [1u32, 2, 4, 8];
            for i in 0..4 {
                for j in 0..4 {
                    if mask & (1 << (4 * i + j)) != 0 {
                        g[i][j] = arc(j, 0);
                        reach[i] |= 1 << j;
                    }
                }
            }
            for k in 0..4 {
                for i in 0..4 {
                    if reach[i] & (1 << k) != 0 { reach[i] |= reach[k]; }
                }
            }
            let c = components(&g);
            for i in 0..4 {
                for j in 0..4 {
                    let both = reach[i] & (1 << j) != 0 && reach[j] & (1 << i) != 0;
                    assert_eq!(c[i] == c[j], both);
                }
            }
        }
    }

    #[test]
    fn inverse_matches_ring_enumeration() {
        // Direct truth-table evolution of every ring of length 2p.
        for p in 2..=8 {
            let n = 2 * p;
            let mut by_image = HashMap::<Vec<u8>, BTreeSet<Vec<u8>>>::new();
            for mask in 0..1u32 << n {
                let x: Vec<_> = (0..n).map(|i| ((mask >> i) & 1) as u8).collect();
                let y: Vec<_> = (0..n).map(|i| {
                    let triple = 4*x[(i+n-1)%n] + 2*x[i] + x[(i+1)%n];
                    (30u8 >> triple) & 1
                }).collect();
                if y[..p] == y[p..] {
                    let key = canonical(y);
                    if key.len() == p { by_image.entry(key).or_default().insert(canonical(x)); }
                }
            }
            for (y, preimages) in by_image { assert_eq!(parents(&y), preimages); }
        }
    }

    #[test]
    fn inverse_run_filter() {
        for w in 1..=12 {
            for mask in 0..1u32 << w {
                let mut state = Some(0);
                let mut ones = 0;
                let mut allowed = true;
                for i in 0..=w {
                    let bit = (mask >> i) & 1;
                    let image = bit ^ u32::from(state.unwrap_or(0) != 0);
                    state = state.and_then(|s| inverse(s, image, true));
                    if bit == 1 { ones += 1; }
                    else {
                        allowed &= ones % 3 != 1;
                        ones = 0;
                    }
                    assert_eq!(state.is_some(), allowed);
                }
            }
        }
    }

    #[test]
    fn both_join_directions() {
        let mut p = Lanes::start();
        // Test the direction not used by main, including both genuine
        // survivors. The other two entries are empty after the join.
        for d in 1..=8 {
            if d == 7 || d == 8 {
                let pair = p.lift(false, true);
                let mut u = Earlier::start(&pair);
                for _ in 1..7 { u = u.lift(false); }
                let t = u.lift(true);
                Join::Backward(&t, &pair).check(&t.g, &t.carry, 7, d);

                let mut forward = pair.middle();
                for _ in 1..6 { forward = forward.forward(false).0; }
                let (t, carry) = forward.forward(true);
                Join::Forward(&t).check(&t.g, &carry, d, 6);
            }
            if d < 8 { p = p.lift(d == 1, false); }
        }
    }
}
