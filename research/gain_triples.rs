//! Finite checks in gain_triples.md. No external inputs or dependencies.
use std::collections::{HashMap, HashSet};

// The moving edge uses low bit first. All other words use high bit first.
const WIDTH: usize = 20;
const MASK: u32 = (1 << WIDTH) - 1;

// A zero just west of this window is known. Ignore any unclosed run.
fn clear(x: u32) -> bool {
    let mut n = 0;
    for i in 0..WIDTH {
        if x >> i & 1 == 0 {
            if n % 3 == 1 { return false; }
            n = 0;
        } else {
            n += 1;
        }
    }
    true
}

fn uniq(mut v: Vec<u32>) -> Vec<u32> {
    v.sort_unstable();
    v.dedup();
    v
}

fn advance(v: &[u32]) -> Vec<u32> {
    uniq(v.iter().map(|&x| ((x << 2) ^ (x | (x << 1))) & MASK).collect())
}

// After arrival the window stays put. The left input is white.
fn held(v: &[u32]) -> Vec<u32> {
    let mut out = Vec::new();
    for &x in v {
        for b in 0..2 {
            out.push(((x << 1) ^ (x | (x >> 1) | (b << (WIDTH - 1)))) & MASK);
        }
    }
    uniq(out)
}

fn arrivals() -> Vec<Vec<usize>> {
    let mut all: Vec<_> = (1..=MASK).step_by(2).collect();
    let mut gaps = Vec::new();
    for j in 0..8 {
        let mut a: Vec<_> = all.iter().copied().filter(|&x| clear(x)).collect();
        let mut saved = Vec::new();
        let mut possible = Vec::new();
        for h in 1..=30 {
            a = advance(&a);
            if h == 26 { saved = a.clone(); }
            if h == 30 { assert_eq!(a, saved); }
            // The later gain can also precede arrival.
            if h >= 3 && h % 2 == 0 && a.iter().any(|&x| clear(x)) {
                assert!(j + h < 8);
                possible.push(h);
            }
            let mut b = a.clone();
            for v in 0..=8 {
                if v >= 2 && h % 2 == 0 { break; }
                if h + v >= 3 && b.iter().any(|&x| clear(x)) {
                    assert!(h < 26);
                    possible.push(h + v);
                }
                b = held(&b);
            }
        }
        possible.sort_unstable();
        possible.dedup();
        println!("age {j}: {possible:?}");
        gaps.push(possible);
        all = advance(&all);
    }
    assert!(all.into_iter().all(|x| !clear(x)));
    let bounds: Vec<_> = gaps.iter().map(|v| v.last().copied().unwrap_or(0)).collect();
    assert_eq!(bounds, [21, 21, 21, 19, 19, 0, 0, 0]);
    gaps
}

// On a word with n bits only the low n-2 output bits matter.
fn step(x: u64) -> u64 {
    (x >> 2) ^ ((x >> 1) | x)
}

fn triple(mut x: u64, d: usize) -> u64 {
    for _ in 1..d { x = step(x); }
    x & 7
}

fn merge(x: u64, y: u64) -> bool {
    x >> 1 != y >> 1 && x & 3 != y & 3 && (step(x) ^ step(y)) & 1 == 0
}

fn read(residue: u32, bit: u32) -> Option<u32> {
    if bit == 1 { Some((residue + 1) % 3) }
    else if residue == 1 { None }
    else { Some(0) }
}

const NONE: u32 = u32::MAX;

#[derive(Clone, Copy)]
struct Lane {
    next: [u32; 2],
    penultimate: [u64; 2],
}

// Each vertex records 2d cells and the length modulo 3 of the black
// run immediately to their west. Append one bit, then drop the first.
fn lanes(d: usize) -> Vec<Lane> {
    let size = 1 << (2 * d);
    let mut index = vec![[NONE; 3]; size as usize];
    let mut vertices = Vec::new();
    for x in 0..size {
        for r in 0..3 {
            let mut t = Some(r);
            for i in (0..2 * d).rev() {
                t = t.and_then(|s| read(s, (x >> i) & 1));
            }
            if let Some(s) = t {
                index[x as usize][r as usize] = vertices.len() as u32;
                vertices.push((x, r, s));
            }
        }
    }
    let mut rows = Vec::new();
    for (x, r, s) in vertices {
        let mut row = Lane { next: [NONE; 2], penultimate: [0; 2] };
        let residue = read(r, x >> (2 * d - 1)).unwrap();
        for bit in 0..2 {
            if read(s, bit).is_none() { continue; }
            let word = 2 * x + bit;
            let n = index[(word % size) as usize][residue as usize];
            assert_ne!(n, NONE);
            row.next[bit as usize] = n;
            row.penultimate[bit as usize] = triple(word as u64, d);
        }
        rows.push(row);
    }
    rows
}

// Two translates of the first gain row must agree after d steps.
// Label the edge by that common output.
fn edge(rows: &[Lane], id: u32, k: usize) -> Option<(u32, usize)> {
    let n = rows.len() as u32;
    let a = rows[(id / n) as usize];
    let b = rows[(id % n) as usize];
    let (i, j) = (k / 2, k % 2);
    let x = a.penultimate[i];
    if a.next[i] == NONE || b.next[j] == NONE || !merge(x, b.penultimate[j]) {
        return None;
    }
    Some((a.next[i] * n + b.next[j], (step(x) & 1) as usize))
}

// A periodic path has an incoming and an outgoing edge at each
// vertex. Delete sources first, then sinks. Neither pass can remove
// a vertex on the path, even when the period is very long.
fn trim(rows: &[Lane]) -> Vec<u32> {
    let n = rows.len() as u32;
    let total = n.checked_mul(n).unwrap();
    let mut incoming = vec![0u32; total as usize];
    for i in 0..total {
        for b in 0..4 {
            if let Some((j, _)) = edge(rows, i, b) {
                incoming[j as usize] += 1;
            }
        }
    }
    let mut sources: Vec<_> = (0..total).filter(|&i| incoming[i as usize] == 0).collect();
    while let Some(i) = sources.pop() {
        for b in 0..4 {
            if let Some((j, _)) = edge(rows, i, b) {
                incoming[j as usize] -= 1;
                if incoming[j as usize] == 0 { sources.push(j); }
            }
        }
    }
    // The remaining vertices have positive in-degree. Use zero as
    // the deletion flag from now on.
    let mut keep: Vec<_> = (0..total).filter(|&i| incoming[i as usize] != 0).collect();
    loop {
        let before = keep.len();
        keep.retain(|&i| {
            let alive = (0..4).any(|b| {
                edge(rows, i, b).is_some_and(|(j, _)| incoming[j as usize] != 0)
            });
            if !alive { incoming[i as usize] = 0; }
            alive
        });
        if keep.len() == before { return keep; }
    }
}

// Determinize from the set of all surviving vertices. State zero is
// the empty set, state one allows a word starting at any position.
fn observer(rows: &[Lane], vertices: &[u32]) -> Vec<[usize; 2]> {
    let names: HashMap<_, _> = vertices.iter().enumerate()
        .map(|(i, &v)| (v, i as u32)).collect();
    let mut graph = Vec::new();
    for &u in vertices {
        let mut arcs = Vec::new();
        for k in 0..4 {
            if let Some((v, b)) = edge(rows, u, k) {
                if let Some(&j) = names.get(&v) { arcs.push((j, b)); }
            }
        }
        graph.push(arcs);
    }
    let full: Vec<_> = (0..vertices.len() as u32).collect();
    let mut sets = vec![vec![], full.clone()];
    let mut number = HashMap::from([(vec![], 0), (full, 1)]);
    let mut out = Vec::new();
    while out.len() < sets.len() {
        let mut successors = [vec![], vec![]];
        for &i in &sets[out.len()] {
            for &(j, b) in &graph[i as usize] { successors[b].push(j); }
        }
        out.push(successors.map(|v| {
            let s = uniq(v);
            *number.entry(s.clone()).or_insert_with(|| {
                sets.push(s);
                sets.len() - 1
            })
        }));
    }
    out
}

// The middle row starts with 00 at sites 0,1. Along this vertical
// segment the center must be white through the third gain inclusive.
fn white(mut x: u64, d: usize) -> bool {
    if (x >> (d - 1)) & 1 != 0 { return false; }
    for i in (0..=d).rev() {
        if (x >> i) & 1 != 0 { return false; }
        x = step(x);
    }
    true
}

type Word = (u64, usize);

fn append((x, i): Word, dfa: &[[usize; 2]], mask: u64) -> impl Iterator<Item = Word> {
    dfa[i].into_iter().enumerate().filter_map(move |(b, j)| {
        (j != 0).then_some((((x << 1) | b as u64) & mask, j))
    })
}

// At the second merger the two translates must BOTH be output
// words of the first graph. A path must return, with lanes exchanged,
// arbitrarily far to the east.
fn second(d: usize, words: &[Word], sources: &[Word], dfa: &[[usize; 2]]) {
    let mask = (1 << (2 * d + 1)) - 1;
    let mut paths = HashSet::new();
    for &x in sources {
        let u = triple(x.0, d);
        for &y in words {
            if merge(u, triple(y.0, d)) { paths.insert((x, y)); }
        }
    }
    let initial = paths.len();
    for k in 0..=100 {
        let mut next = HashSet::new();
        for &(x, y) in &paths {
            for p in append(x, dfa, mask) {
                for q in append(y, dfa, mask) {
                    if merge(triple(p.0, d), triple(q.0, d)) { next.insert((p, q)); }
                }
            }
        }
        if next == paths {
            assert!(paths.iter().all(|&(_, y)| !white(y.0, d)));
            println!("  d={d}: {} words, {} sources, {initial} pairs, {} after {k}",
                     words.len(), sources.len(), paths.len());
            return;
        }
        paths = next;
    }
    panic!("no stationary set at d={d}");
}

fn main() {
    let gaps = arrivals();
    for a in 3..=7 {
        let rows = lanes(a);
        let vertices = trim(&rows);
        println!("a={a}: {} lane vertices, {} retained pairs", rows.len(), vertices.len());
        let dfa = observer(&rows, &vertices);
        println!("{} subsets", dfa.len());
        let mut words = vec![(0, 1)];
        for n in 1..=43 {
            words = words.into_iter().flat_map(|x| append(x, &dfa, u64::MAX)).collect();
            if n < 7 || n % 2 == 0 { continue; }
            let d = n / 2;
            let sources: Vec<_> = words.iter().copied().filter(|x| white(x.0, d)).collect();
            if sources.is_empty() {
                println!("  no white segment from d={d} on");
                break;
            }
            if (1..=3).any(|l| gaps[a-l].contains(&d)) {
                second(d, &words, &sources, &dfa);
            }
            if (1..=3).all(|l| gaps[a-l].iter().all(|&g| g <= d)) { break; }
        }
    }
}
