// Pulse-graph version of the split-and-rejoin test in gap_diamonds.md.
//
// Build (Rust standard library only):
//     rustc --edition 2021 -O research/pulse_diamonds.rs -o pulse_diamonds
// Run all self-tests and the claims in pulse_diamonds.md:
//     ./pulse_diamonds all
// Or test one gap set, optionally with an unbounded tail:
//     ./pulse_diamonds 7,9,12 [tail] [maxwidth]
// With "tail" the largest listed gap H means "any gap >= H".
use std::collections::{HashMap, VecDeque};
use std::time::Instant;

const NONE: u32 = u32::MAX;
type E = Vec<Vec<(u32, u32)>>; // labelled adjacency: (target, label)

// A strip vertex. bits: low 6 bits phase, then cells 1..w of the right half
// (cell i at bit i+5). edge[2b+e]: b=0 continue the gap, b=1 emit a one;
// e is the free value of cell w+1 used by the most recent extension.
#[derive(Clone, Copy)]
struct Row {
    edge: [u32; 4],
    bits: u64,
}
impl Row {
    fn phase(&self) -> usize {
        (self.bits & 63) as usize
    }
    fn output(&self) -> u64 {
        if self.phase() == 0 { 1 } else { self.bits >> 6 & 1 }
    }
}

struct Spec {
    gaps: Vec<usize>,
    tail: bool,
}
impl Spec {
    fn phases(&self) -> usize {
        self.gaps.iter().max().unwrap() + 1
    }
    fn max_gap(&self) -> usize {
        *self.gaps.iter().max().unwrap()
    }
}

fn initial(s: &Spec) -> Vec<Row> {
    let n = s.phases();
    (0..n)
        .map(|p| {
            let a = if p + 1 < n { p as u32 + 1 } else if s.tail { p as u32 } else { NONE };
            let b = if s.gaps.contains(&p) { 0 } else { NONE };
            Row { edge: [a, a, b, b], bits: p as u64 }
        })
        .collect()
}

fn extend(a: Vec<Row>, w: usize) -> Vec<Row> {
    assert!(a.len() < u32::MAX as usize / 2 && w <= 57);
    let mut r = Vec::with_capacity(a.len() * 2);
    for x in a {
        let l = if w == 1 { u32::from(x.phase() == 0) } else { (x.bits >> (w + 4) & 1) as u32 };
        for z in 0..2u32 {
            let mut edge = [NONE; 4];
            for b in 0..2 {
                let t = x.edge[2 * b + z as usize];
                if t != NONE {
                    for e in 0..2u32 {
                        edge[2 * b + e as usize] = t * 2 + (l ^ (z | e));
                    }
                }
            }
            r.push(Row { edge, bits: x.bits | ((z as u64) << (w + 5)) });
        }
    }
    r
}

// Cyclic SCCs containing a one and some phase with both outputs.
fn components(rows: &[Row]) -> Vec<Vec<u32>> {
    let n = rows.len();
    let mut found = Vec::new();
    let mut idx = vec![0u32; n];
    let mut low = vec![0u32; n];
    let (mut active, mut dfs, mut group) = (Vec::new(), Vec::new(), Vec::new());
    let mut num = 0;
    for v in 0..n {
        if idx[v] != 0 { continue }
        dfs.push((v as u32, 0));
        while let Some((i, mut k)) = dfs.pop() {
            let p = i as usize;
            if k == 0 { num += 1; idx[p] = num; low[p] = num; active.push(i); }
            let mut child = false;
            while k < 4 {
                let j = rows[p].edge[k];
                k += 1;
                if j == NONE || k % 2 == 0 && j == rows[p].edge[k - 2] { continue }
                let id = idx[j as usize];
                if id == 0 { dfs.push((i, k)); dfs.push((j, 0)); child = true; break }
                low[p] = low[p].min(id);
            }
            if child { continue }
            if low[p] == idx[p] {
                let mut mask = [0u64; 2];
                group.clear();
                loop {
                    let j = active.pop().unwrap();
                    idx[j as usize] = NONE;
                    let row = rows[j as usize];
                    mask[row.output() as usize] |= 1 << row.phase();
                    group.push(j);
                    if j == i { break }
                }
                if mask[1] & 1 == 1 && mask[0] & mask[1] != 0 { found.push(std::mem::take(&mut group)); }
            }
            if let Some(&(j, _)) = dfs.last() { let k = j as usize; low[k] = low[k].min(low[p]); }
        }
    }
    found
}

fn prune(rows: Vec<Row>) -> Vec<Vec<Row>> {
    let mut groups = components(&rows);
    let mut m = vec![NONE; rows.len()];
    let mut result = vec![];
    for g in &mut groups {
        g.sort_unstable();
        for (i, &v) in g.iter().enumerate() { m[v as usize] = i as u32; }
        let mut s = Vec::with_capacity(g.len());
        for &v in g.iter() {
            let mut a = rows[v as usize];
            for e in &mut a.edge { if *e != NONE { *e = m[*e as usize] } }
            s.push(a);
        }
        for &v in g.iter() { m[v as usize] = NONE; }
        result.push(s);
    }
    result
}

// Colour of a one: k = number of zeros the right neighbour shows after it.
fn pulse_color(r: u64, w: usize) -> u32 {
    let next = ((r << 1) | 1) ^ (r | (r >> 1));
    next.trailing_zeros().min((w - 1) as u32)
}

// Pulse graph: vertices are phase-0 vertices, coloured by pulse_color;
// an edge u -> v labelled g means a gap of g zeros between them.
fn pulse(rows: &[Row], w: usize, s: &Spec) -> (Vec<u32>, E) {
    let mut id = vec![NONE; rows.len()];
    let mut c = vec![];
    for (i, x) in rows.iter().enumerate() {
        if x.phase() == 0 { id[i] = c.len() as u32; c.push(pulse_color(x.bits >> 6, w)); }
    }
    // Colour determines the output across a gap only while the gap fits.
    assert!(!s.tail && s.max_gap() < w, "gap {} does not fit width {w}", s.max_gap());
    let mut po = Vec::with_capacity(c.len());
    let mut visits = vec![NONE; rows.len()];
    let mut stack = vec![];
    for (i, x) in rows.iter().enumerate() {
        if x.phase() != 0 { continue }
        let mut d = vec![];
        stack.push(i);
        while let Some(j) = stack.pop() {
            let a = &rows[j];
            for k in 0..4 {
                let t = a.edge[k];
                if t == NONE || k % 2 == 1 && t == a.edge[k - 1] { continue }
                let j = t as usize;
                if id[j] != NONE { d.push((id[j], a.phase() as u32)); }
                else if visits[j] != i as u32 { visits[j] = i as u32; stack.push(j) }
            }
        }
        d.sort_unstable();
        d.dedup();
        po.push(d);
    }
    (c, po)
}

fn rev(o: &E) -> E {
    let mut r = vec![vec![]; o.len()];
    for (i, d) in o.iter().enumerate() { for &(v, t) in d { r[v as usize].push((i as u32, t)) } }
    r
}

// Coarsest colour-respecting forward bisimulation, then quotient.
fn merge(c: Vec<u32>, o: E) -> (Vec<u32>, E) {
    let n = c.len();
    let (mut a, mut b) = (c.clone(), vec![0; n]);
    let (mut prev, mut sig, mut h) = (0, vec![], HashMap::new());
    loop {
        h.clear();
        for i in 0..n {
            sig.clear();
            sig.extend(o[i].iter().map(|&(z, t)| (a[z as usize], t)));
            sig.sort_unstable();
            sig.dedup();
            sig.push((a[i], 1000));
            let k = h.len() as u32;
            b[i] = if let Some(id) = h.get(&sig) { *id } else { h.insert(sig.clone(), k); k };
        }
        std::mem::swap(&mut a, &mut b);
        if prev == h.len() { break }
        prev = h.len();
    }
    if n == prev { return (c, o) }
    let mut cc = vec![0; prev];
    let mut oo = vec![vec![]; prev];
    for i in 0..n {
        let j = a[i] as usize;
        cc[j] = c[i];
        oo[j].extend(o[i].iter().map(|&(z, t)| (a[z as usize], t)));
    }
    for d in &mut oo { d.sort_unstable(); d.dedup(); }
    (cc, oo)
}

fn contract(c: &[u32], o: &E) -> (Vec<u32>, E) {
    let (mut c, mut o) = (c.to_vec(), o.clone());
    loop {
        let old = c.len();
        (c, o) = merge(c, o);
        (c, o) = merge(c, rev(&o));
        o = rev(&o);
        if c.len() == old { return (c, o) }
    }
}

// Exact diamond test: pairs forward-reachable from the diagonal and
// backward-reachable to it, under equal labels, must have equal colours.
fn pair(c: &[u32], o: &E) -> Option<bool> {
    let n = c.len();
    if n > 100_000 { return None }
    let mut marked = vec![0u8; n * (n + 1) / 2];
    let mut q = [VecDeque::new(), VecDeque::new()];
    for i in 0..n as u32 { for a in &mut q { a.push_back((i, i)) } }
    let e = [o.clone(), rev(o)];
    let mut count = [0u64; 2];
    loop {
        let k = if count[0] <= count[1] { 0 } else { 1 };
        let bit = 1 << k;
        for _ in 0..q[k].len() {
            let (i, j) = q[k].pop_front().unwrap();
            for &(a, y) in &e[k][i as usize] {
                for &(z, t) in &e[k][j as usize] {
                    if a == z || y != t { continue }
                    let (u, v) = (a.max(z), a.min(z));
                    let h = u as usize;
                    let m = &mut marked[h * (h + 1) / 2 + v as usize];
                    if *m & bit != 0 { continue }
                    if *m != 0 && c[h] != c[v as usize] { return Some(false) }
                    *m |= bit;
                    q[k].push_back((u, v));
                    count[k] += 1;
                }
            }
        }
        if count[k] > 500_000_000 { return None }
        if q[k].is_empty() {
            if q[1 - k].is_empty() || count[1 - k] == u64::MAX { return Some(true) }
            count[k] = u64::MAX;
        }
    }
}

// Quotient by k rounds of forward refinement (a homomorphic image, so an
// ambiguous diamond upstairs maps to one downstairs), then run pair().
fn test(c: &[u32], o: &E) -> Option<bool> {
    if c.len() <= 10 { return pair(c, o) }
    let n = c.len();
    let mut a = c.to_vec();
    let (mut sig, mut h, mut prev) = (vec![], HashMap::new(), 0);
    for _ in 1..=4 {
        h.clear();
        let mut b = vec![0; n];
        for i in 0..n {
            sig.clear();
            sig.extend(o[i].iter().map(|&(z, t)| (a[z as usize], t)));
            sig.sort_unstable();
            sig.dedup();
            sig.push((a[i], 1000));
            let id = h.len() as u32;
            b[i] = if let Some(id) = h.get(&sig) { *id } else { h.insert(sig.clone(), id); id };
        }
        a = b;
        let m = h.len();
        if prev == m { break }
        prev = m;
        let mut cc = vec![0; m];
        let mut oo = vec![vec![]; m];
        for i in 0..n {
            let j = a[i] as usize;
            cc[j] = c[i];
            oo[j].extend(o[i].iter().map(|&(z, t)| (a[z as usize], t)));
        }
        for d in &mut oo { d.sort_unstable(); d.dedup(); }
        let (co, eo) = contract(&cc, &oo);
        if co.len() < 18000 && pair(&co, &eo) == Some(true) { return Some(true) }
    }
    None
}

// Returns the width at which every component passed, or None.
// With `start` > max, only reports surviving component sizes.
fn run(s: &Spec, max: usize, start: usize, quiet: bool) -> (Option<usize>, Vec<usize>) {
    let t = Instant::now();
    let mut vs = vec![initial(s)];
    let mut sizes = vec![];
    for w in 1..=max {
        let mut gs = vec![];
        for v in vs { gs.extend(prune(extend(v, w))) }
        gs.sort_unstable_by_key(|g| g.len());
        vs = vec![];
        let mut detail = vec![];
        for g in gs {
            if w < start { vs.push(g); continue }
            let (c, o) = pulse(&g, w, s);
            let ok = test(&c, &o);
            detail.push((g.len(), c.len(), ok == Some(true)));
            if ok != Some(true) { vs.push(g) }
        }
        sizes = vs.iter().map(Vec::len).collect();
        if !quiet && w >= start {
            println!("  w={w} {:.1}s tested(strip,pulses,ok)={detail:?} left={sizes:?}", t.elapsed().as_secs_f32());
        }
        if vs.is_empty() { return (Some(w), sizes) }
    }
    (None, sizes)
}

fn cells(bits: u64, w: usize) -> Vec<u8> {
    (1..=w).map(|i| (bits >> (i + 5) & 1) as u8).collect()
}

// Self-test 1: the unpruned strip graph has exactly the genuine transitions.
fn check_rule() {
    let s = Spec { gaps: vec![2, 3, 5], tail: true };
    let mut g = initial(&s);
    let n = s.phases();
    for w in 1..=10 {
        g = extend(g, w);
        for x in &g {
            let p = x.phase();
            let mut row = vec![u8::from(p == 0)];
            row.extend(cells(x.bits, w));
            for b in 0..2 {
                let to = if b == 1 { s.gaps.contains(&p).then_some(0) } else if p + 1 < n { Some(p + 1) } else { Some(p) };
                for e in 0..2u8 {
                    let t = x.edge[2 * b + e as usize];
                    match to {
                        None => assert_eq!(t, NONE),
                        Some(q) => {
                            let y = &g[t as usize];
                            assert_eq!(y.phase(), q);
                            let mut ext = row.clone();
                            ext.push(e);
                            let want: Vec<u8> = (1..=w).map(|i| ext[i - 1] ^ (ext[i] | ext[i + 1])).collect();
                            assert_eq!(cells(y.bits, w), want, "w={w}");
                        }
                    }
                }
            }
        }
    }
}

// Self-test 2: the colour predicts the right neighbour cellwise through a gap.
fn check_color() {
    for w in 2..=14 {
        for r in 0..1u64 << w {
            let k = pulse_color(r, w) as usize;
            for fill in 0..2u8 {
                // cells 0..=w+w with centre 1 now, then centre held at 0
                let mut x: Vec<u8> = (0..=2 * w).map(|i| if i == 0 { 1 } else if i <= w { (r >> (i - 1) & 1) as u8 } else { fill }).collect();
                for j in 0..w - 1 {
                    let mut y = x.clone();
                    for i in 1..x.len() - 1 { y[i] = x[i - 1] ^ (x[i] | x[i + 1]); }
                    y[0] = 0;
                    x = y;
                    assert_eq!(x[1], u8::from(j >= k), "w={w} r={r:b} j={j}");
                }
            }
        }
    }
}

fn spec(gaps: &str, tail: bool) -> Spec {
    Spec { gaps: gaps.split(',').map(|s| s.parse().unwrap()).collect(), tail }
}

fn all() {
    check_rule();
    println!("self-test: strip transitions agree with Rule 30 cellwise (widths 1-10)");
    check_color();
    println!("self-test: pulse colour predicts the right neighbour (widths 2-14)");
    // Surviving components agree with gap_diamonds.py (cases B-E).
    for (g, w, want) in [("9,11", 13, vec![1466]), ("9,10,11,13", 19, vec![12602]),
                         ("9,10,12,15", 20, vec![40053]), ("7,9,13,14,15,17", 21, vec![18, 29, 320, 1138, 40131])] {
        let (_, got) = run(&spec(g, true), w, 99, true);
        assert_eq!(got, want);
        println!("self-test: tail {g} at width {w} leaves {got:?} as in gap_diamonds.md");
    }
    let s = spec("7,9", false);
    assert_eq!(run(&s, 20, 20, true).0, None);
    assert_eq!(run(&s, 21, 21, true).0, Some(21));
    println!("control: gaps 7,9 fail at width 20 and pass at 21");
    for (g, w) in [("7,9,10", 29), ("7,9,11", 28), ("7,9,16", 25), ("7,9,10,13", 29), ("7,9,10,16", 29),
                   ("7,9,11,16", 28), ("9,10,11,12", 24), ("9,10,11,12,15,16", 24)] {
        let t = Instant::now();
        let s = spec(g, false);
        let (ok, _) = run(&s, w, s.max_gap() + 1, true);
        assert_eq!(ok, Some(w), "{g}");
        println!("excluded: every cyclic mixture of gaps {{{g}}} at width {w} ({:.1}s)", t.elapsed().as_secs_f32());
    }
}

fn main() {
    let a: Vec<String> = std::env::args().collect();
    if a.len() < 2 || a[1] == "all" { return all() }
    let tail = a.iter().any(|x| x == "tail");
    let max = a.iter().skip(2).find_map(|x| x.parse().ok()).unwrap_or(40);
    let s = spec(&a[1], tail);
    println!("gaps {:?} tail={tail}", s.gaps);
    let start = if tail { 99 } else { s.max_gap() + 1 };
    match run(&s, max, start, false).0 {
        Some(w) => println!("excluded at width {w}"),
        None => println!("not excluded up to width {max}"),
    }
}
