// Split-and-rejoin test of gap_diamonds.md for an arbitrary periodic
// centre word. The centre repeats `word` (phase p drives word[p]); the
// right half is free, with a free exterior bit at every width.
//
// Build (Rust standard library only):
//     rustc --edition 2021 -O research/word_diamonds.rs -o word_diamonds
// Test one word up to a width:
//     ./word_diamonds 0011 [maxwidth] [quiet]
// Self-tests only:
//     ./word_diamonds selftest
// Prove the one-run classification in one_run_words.md (add "barrier" to
// also record ambiguous diamonds for every survivor):
//     ./word_diamonds onerun [barrier]
// Verify a list of exclusions such as research/word_exclusions_16.txt:
//     ./word_diamonds check research/word_exclusions_16.txt
// Environment: EXACT (exact pair-test size limit, default 20000) and CAP
// (surviving vertices at which a run stops, default 4000000).
use std::collections::{HashMap, VecDeque};
use std::time::Instant;

mod strip;
use strip::{extend_in, prune_in, Bits, Row, NONE};

type E = Vec<Vec<u32>>;

fn black_mask(word: &[u8]) -> u64 {
    word.iter().enumerate().fold(0, |m, (i, &b)| m | (u64::from(b) << i))
}

fn initial<B: Bits>(word: &[u8]) -> Vec<Row<B>> {
    let n = word.len();
    (0..n).map(|p| {
        let a = ((p + 1) % n) as u32;
        Row { edge: [a, a, NONE, NONE], bits: B::from_phase(p) }
    }).collect()
}

// Colour = (phase, centre OR site 1). Paths from a common vertex keep equal
// phases, so comparing colours of such pairs compares outputs.
fn graph<B: Bits>(rows: &[Row<B>], black: u64) -> (Vec<u32>, E) {
    let c = rows.iter().map(|r| (r.phase() as u32) * 2 + r.output_in(black) as u32).collect();
    let o = rows.iter().map(|r| {
        let mut d: Vec<u32> = r.edge.iter().copied().filter(|&t| t != NONE).collect();
        d.sort_unstable();
        d.dedup();
        d
    }).collect();
    (c, o)
}

fn rev(o: &E) -> E {
    let mut r = vec![vec![]; o.len()];
    for (i, d) in o.iter().enumerate() { for &v in d { r[v as usize].push(i as u32) } }
    r
}

fn quotient(c: &[u32], o: &E, a: &[u32], m: usize) -> (Vec<u32>, E) {
    let mut cc = vec![0; m];
    let mut oo = vec![vec![]; m];
    for i in 0..c.len() {
        let j = a[i] as usize;
        cc[j] = c[i];
        oo[j].extend(o[i].iter().map(|&z| a[z as usize]));
    }
    for d in &mut oo { d.sort_unstable(); d.dedup(); }
    (cc, oo)
}

// One round of forward refinement of partition `a` (which refines colour).
fn refine(o: &E, a: &[u32]) -> (Vec<u32>, usize) {
    let mut h: HashMap<Vec<u32>, u32> = HashMap::new();
    let mut b = vec![0; a.len()];
    let mut sig = vec![];
    for i in 0..a.len() {
        sig.clear();
        sig.extend(o[i].iter().map(|&z| a[z as usize]));
        sig.sort_unstable();
        sig.dedup();
        sig.push(u32::MAX - a[i]);
        let k = h.len() as u32;
        b[i] = *h.entry(sig.clone()).or_insert(k);
    }
    (b, h.len())
}

// Coarsest colour-respecting forward bisimulation, then quotient.
fn merge(c: Vec<u32>, o: E) -> (Vec<u32>, E) {
    let mut a = c.clone();
    let mut prev = 0;
    loop {
        let (b, m) = refine(&o, &a);
        a = b;
        if m == prev { break }
        prev = m;
    }
    if prev == c.len() { return (c, o) }
    quotient(&c, &o, &a, prev)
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

// Exact diamond test: unordered pairs forward-reachable from the diagonal
// and backward-reachable to it must have equal colours.
fn pair(c: &[u32], o: &E, limit: usize) -> Option<bool> {
    let n = c.len();
    if n > limit { return None }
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
            for &a in &e[k][i as usize] {
                for &z in &e[k][j as usize] {
                    if a == z { continue }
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
        if q[k].is_empty() {
            if q[1 - k].is_empty() || count[1 - k] == u64::MAX { return Some(true) }
            count[k] = u64::MAX;
        }
    }
}

// Quotients by k rounds of forward refinement are homomorphic images, so an
// ambiguous diamond upstairs maps to one downstairs. A clean quotient proves
// the component clean. Some(false) is returned only by the exact test.
fn test(c: &[u32], o: &E, rounds: usize, exact: usize, qlimit: usize) -> Option<bool> {
    if c.len() <= exact { return pair(c, o, exact) }
    let mut a = c.to_vec();
    let mut prev = 0;
    for _ in 0..rounds {
        let (b, m) = refine(o, &a);
        a = b;
        if m == prev { break }
        prev = m;
        let (cc, oo) = quotient(c, o, &a, m);
        let (co, eo) = contract(&cc, &oo);
        if co.len() <= qlimit && pair(&co, &eo, qlimit) == Some(true) { return Some(true) }
    }
    None
}

struct Outcome {
    excluded: Option<usize>, // width at which every component passed
    ambiguous: Option<usize>, // last width with an exact ambiguous diamond
    reached: usize,           // last width grown
    sizes: Vec<usize>,        // surviving component sizes at `reached`
}

#[derive(Clone, Copy)]
struct Limits {
    exact: usize, // components up to this size get the exact pair test
    cap: usize,   // stop once this many strip vertices survive
}

fn env_limits() -> Limits {
    let get = |k: &str, d: usize| std::env::var(k).ok().and_then(|s| s.parse().ok()).unwrap_or(d);
    Limits { exact: get("EXACT", 20_000), cap: get("CAP", 4_000_000) }
}

// The limits behind the classification in one_run_words.md and the lists of
// block_exclusions.md. Some wide exclusions pass through 3-8 million vertices.
const PROOF: Limits = Limits { exact: 80_000, cap: 8_000_000 };

// Strips up to 58 cells pack into u64, wider ones (to 122) into u128.
fn run(word: &[u8], max: usize, quiet: bool, lim: Limits) -> Outcome {
    if max <= <u64 as Bits>::CELLS { run_in::<u64>(word, max, quiet, lim) } else { run_in::<u128>(word, max, quiet, lim) }
}

fn run_in<B: Bits>(word: &[u8], max: usize, quiet: bool, lim: Limits) -> Outcome {
    let t = Instant::now();
    let black = black_mask(word);
    let mut vs = vec![initial::<B>(word)];
    let mut out = Outcome { excluded: None, ambiguous: None, reached: 0, sizes: vec![] };
    for w in 1..=max {
        let mut gs = vec![];
        for v in vs { gs.extend(prune_in(extend_in(v, w, black), black)) }
        gs.sort_unstable_by_key(|g| g.len());
        vs = vec![];
        let mut detail = vec![];
        for g in gs {
            let (c, o) = graph(&g, black);
            let ok = test(&c, &o, 8, lim.exact, 40_000);
            if ok == Some(false) { out.ambiguous = Some(w) }
            detail.push((g.len(), ok));
            if ok != Some(true) { vs.push(g) }
        }
        out.reached = w;
        out.sizes = vs.iter().map(Vec::len).collect();
        if !quiet {
            let shown: Vec<String> = detail.iter().map(|(n, k)| format!("{n}{}", match k { Some(true) => "+", Some(false) => "x", None => "?" })).collect();
            println!("  w={w} {:.1}s components [{}] left {}", t.elapsed().as_secs_f32(), shown.join(" "), out.sizes.len());
        }
        if vs.is_empty() { out.excluded = Some(w); return out }
        // Stop growing once the surviving strip is too large to be useful.
        if out.sizes.iter().sum::<usize>() > lim.cap { return out }
    }
    out
}

// After b black centre ticks, the possible (site 1, site 2) at the next tick,
// over every right half. Sites 1 and 2 after b ticks see initial sites 1..b+2.
fn after_black(b: usize) -> Vec<(u8, u8)> {
    let n = b + 2;
    let mut seen = vec![];
    for init in 0u64..1 << n {
        let mut x: Vec<u8> = (0..n + 2).map(|i| if i == 0 { 1 } else if i <= n { (init >> (i - 1) & 1) as u8 } else { 0 }).collect();
        for _ in 0..b {
            let mut y = x.clone();
            for i in 1..x.len() - 1 { y[i] = x[i - 1] ^ (x[i] | x[i + 1]); }
            x = y; // y[0] stays 1: the centre is black throughout
        }
        if !seen.contains(&(x[1], x[2])) { seen.push((x[1], x[2])) }
    }
    seen.sort_unstable();
    seen
}

fn check_nine() {
    for b in 9..=16 { assert_eq!(after_black(b), vec![(0, 1)], "b={b}") }
    assert_eq!(after_black(8), vec![(0, 1), (1, 0)]);
    assert_eq!(after_black(7), vec![(0, 0), (0, 1), (1, 0)]);
    for b in 1..=6 { assert_eq!(after_black(b).len(), 4, "b={b}") }
    println!("lemma: 9 or more black ticks leave sites 1,2 = 0,1 (checked b = 9..16); 8 leave 01 or 10");
}

fn one_run_word(b: usize, w: usize) -> Vec<u8> {
    std::iter::repeat(1).take(b).chain(std::iter::repeat(0).take(w)).collect()
}

// Survivors of the one-run sweep, as (b, white lengths). Every other word
// 1^b 0^w with b + w <= 23 is excluded by the strip test.
const SURVIVORS: [(usize, &[usize]); 8] = [
    (1, &[1, 2, 3, 4, 5, 6, 8]),
    (2, &[1, 2, 3, 4, 5, 7]),
    (3, &[1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13]),
    (4, &[1, 2, 3, 4, 5, 6]),
    (5, &[1, 2, 3, 4, 5, 6, 7]),
    (6, &[1, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13]),
    (7, &[2, 3, 5, 6, 7, 10]),
    (8, &[1, 3, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15]),
];
const SURVIVOR_COUNT: usize = 70;
// One-run words are grown to this width (1^7 0^9 needs 59, so u128 rows).
const ONE_RUN_WIDTH: usize = 64;

fn survivor(b: usize, w: usize) -> bool {
    SURVIVORS.iter().any(|&(c, ws)| c == b && ws.contains(&w))
}

fn one_run(barrier: bool) {
    selftest();
    check_nine();
    let t = Instant::now();
    let mut widths = vec![];
    for p in 2..=23 {
        for b in 1..p {
            let w = p - b;
            if survivor(b, w) { continue }
            let o = run(&one_run_word(b, w), ONE_RUN_WIDTH, true, PROOF);
            let x = o.excluded.unwrap_or_else(|| panic!("1^{b} 0^{w} was not excluded by width {ONE_RUN_WIDTH}"));
            widths.push((b, w, x));
        }
    }
    assert_eq!(SURVIVORS.iter().map(|s| s.1.len()).sum::<usize>(), SURVIVOR_COUNT);
    assert_eq!(widths.len(), 253 - SURVIVOR_COUNT);
    println!("excluded: all {} one-run words 1^b 0^w with b + w <= 23 outside the survivor list ({:.1}s)", widths.len(), t.elapsed().as_secs_f32());
    for b in 1..=8 {
        let row: Vec<String> = (1..=23 - b).map(|w| match widths.iter().find(|x| x.0 == b && x.1 == w) { Some(x) => x.2.to_string(), None => ".".into() }).collect();
        println!("  b={b}: {}", row.join(" "));
    }
    println!("  b>=9: every white length, at width {}", widths.iter().filter(|x| x.0 >= 9).map(|x| x.2).max().unwrap());
    if !barrier { return }
    // For each survivor, the widest strip at which some component has an
    // exact ambiguous diamond (so the free strip cannot exclude it there).
    for &(b, ws) in &SURVIVORS {
        for &w in ws {
            let o = run(&one_run_word(b, w), 122, true, PROOF);
            assert!(o.excluded.is_none(), "1^{b} 0^{w} is excluded after all");
            println!("survivor 1^{b} 0^{w}: ambiguous diamond through width {:?}; grown to {} with sizes {:?}", o.ambiguous, o.reached, o.sizes);
        }
    }
}

fn cells<B: Bits>(bits: B, w: usize) -> Vec<u8> {
    (1..=w).map(|i| bits.bit(i + 5) as u8).collect()
}

// Self-test: the unpruned strip graph has exactly the genuine transitions.
fn check_rule<B: Bits>(word: &[u8]) {
    let black = black_mask(word);
    let n = word.len();
    let mut g = initial::<B>(word);
    for w in 1..=10 {
        g = extend_in(g, w, black);
        assert_eq!(g.len(), n << w);
        for x in &g {
            let p = x.phase();
            let mut row = vec![word[p]];
            row.extend(cells(x.bits, w));
            assert_eq!(x.edge[2], NONE);
            assert_eq!(x.edge[3], NONE);
            for e in 0..2u8 {
                let y = &g[x.edge[e as usize] as usize];
                assert_eq!(y.phase(), (p + 1) % n);
                let mut ext = row.clone();
                ext.push(e);
                let want: Vec<u8> = (1..=w).map(|i| ext[i - 1] ^ (ext[i] | ext[i + 1])).collect();
                assert_eq!(cells(y.bits, w), want, "w={w}");
                assert_eq!(x.output_in(black) as u8, row[0] | row[1]);
            }
        }
    }
}

fn parse(s: &str) -> Vec<u8> {
    let w: Vec<u8> = s.bytes().map(|b| match b { b'0' => 0, b'1' => 1, _ => panic!("word must be binary") }).collect();
    assert!(!w.is_empty() && w.len() <= 63);
    w
}

fn selftest() {
    for s in ["01", "001", "0110100", "0111111110"] { check_rule::<u64>(&parse(s)); check_rule::<u128>(&parse(s)); }
    println!("self-test: strip transitions agree with Rule 30 cellwise (widths 1-10, both packings)");
    // Known exclusions: isolated zero q=7 (isolated_zero_uniform.md) and a
    // single isolated-one gap of 7 (gap_diamonds.md). q=8 is the known exception.
    for s in ["01111111", "10000000"] {
        let o = run(&parse(s), 20, true, PROOF);
        assert!(o.excluded.is_some(), "{s}");
        println!("control: {s} excluded at width {}", o.excluded.unwrap());
    }
    // The wide packing must reproduce a narrow result exactly.
    let (n, x) = (run_in::<u64>(&parse("11111100"), 58, true, PROOF), run_in::<u128>(&parse("11111100"), 58, true, PROOF));
    assert_eq!((n.excluded, n.ambiguous), (x.excluded, x.ambiguous));
    println!("control: both packings exclude 11111100 at width {}", x.excluded.unwrap());
}

// Verify every exclusion listed in a file of "word width" lines ('#' starts
// a comment): the word must be excluded at that width or earlier.
fn check(path: &str) {
    selftest();
    let text = std::fs::read_to_string(path).expect("cannot read the word list");
    let t = Instant::now();
    let mut n = 0;
    for line in text.lines().map(str::trim).filter(|l| !l.is_empty() && !l.starts_with('#')) {
        let mut f = line.split_whitespace();
        let (s, w) = (f.next().unwrap(), f.next().unwrap().parse::<usize>().unwrap());
        let o = run(&parse(s), w, true, PROOF);
        assert!(o.excluded.is_some_and(|x| x <= w), "{s} was not excluded by width {w}");
        n += 1;
    }
    println!("excluded: all {n} words listed in {path} ({:.1}s)", t.elapsed().as_secs_f32());
}

// Test every word of a file (one per line) up to a width, printing one line
// per word: "word excluded W" or "word open R" (R = last width grown).
fn batch(path: &str, max: usize) {
    use std::io::Write;
    let text = std::fs::read_to_string(path).expect("cannot read the word list");
    let lim = env_limits();
    let mut out = std::io::stdout().lock();
    for s in text.lines().map(str::trim).filter(|l| !l.is_empty()) {
        let o = run(&parse(s), max, true, lim);
        match o.excluded {
            Some(w) => writeln!(out, "{s} excluded {w}"),
            None => writeln!(out, "{s} open {}", o.reached),
        }.unwrap();
        out.flush().unwrap();
    }
}

fn main() {
    let a: Vec<String> = std::env::args().collect();
    if a.len() < 2 || a[1] == "selftest" { return selftest() }
    if a[1] == "onerun" { return one_run(a.iter().any(|x| x == "barrier")) }
    if a[1] == "check" { return check(&a[2]) }
    if a[1] == "batch" { return batch(&a[2], a.get(3).and_then(|x| x.parse().ok()).unwrap_or(58)) }
    let max = a.get(2).and_then(|x| x.parse().ok()).unwrap_or(30);
    let word = parse(&a[1]);
    let quiet = a.iter().any(|x| x == "quiet");
    if !quiet { println!("word {}", a[1]); }
    let t = Instant::now();
    let o = run(&word, max, quiet, env_limits());
    match o.excluded {
        Some(w) => println!("{} excluded at width {w} ({:.1}s)", a[1], t.elapsed().as_secs_f32()),
        None => println!("{} open: reached {} sizes {:?} ambiguous {:?} ({:.1}s)", a[1], o.reached, o.sizes, o.ambiguous, t.elapsed().as_secs_f32()),
    }
}
