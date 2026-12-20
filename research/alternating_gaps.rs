// Finite checks for alternating_gaps.md. Rust standard library only.
// rustc --edition 2021 -O research/alternating_gaps.rs -o alternating_gaps
mod strip;
use strip::{extend, prune, Row, NONE};
use std::collections::BTreeSet;

fn initial() -> Vec<Row> {
    // The drive has just one transition in each phase. Its input at site 0
    // is black in phase 0, white in phase 1, independent of the exterior.
    vec![
        Row { edge: [1, 1, NONE, NONE], bits: 0 },
        Row { edge: [0, 0, NONE, NONE], bits: 1 },
    ]
}

fn successors(r: &Row) -> impl Iterator<Item = u32> + '_ {
    r.edge[..2].iter().copied().filter(|&j| j != NONE)
}

fn pulse(r: &Row) -> bool {
    r.phase() == 1 && (r.bits >> 6) & 1 != 0
}

// Even paths with a transient prefix must have infinitely many pulses
// and infinitely many intervening zeros. Check the full light cone of
// five white samples before discarding components with constant output.
fn check_pulses() {
    for seed in 0..512 {
        let mut x: Vec<_> = (0..9).map(|j| (seed >> j) & 1).collect();
        let mut samples = vec![];
        for tick in 0..=8 {
            if tick % 2 == 0 { samples.push(x[0]) }
            let mut row = vec![tick % 2];
            row.extend(x);
            x = row.windows(3).map(|v| v[0] ^ (v[1] | v[2])).collect();
        }
        assert!(samples.contains(&1));
        assert!(!samples.windows(2).any(|p| p == [1, 1]));
    }
}

// At width >= 11, the next five samples of site 1 are independent of
// every exterior input. A zero label denotes a non-pulse vertex.
fn gap(r: &Row) -> u8 {
    if !pulse(r) { return 0 }
    let mut x = r.bits >> 6;
    for g in 1..=5 {
        x = (x << 1) ^ (x | (x >> 1));
        x = ((x << 1) | 1) ^ (x | (x >> 1));
        if x & 1 == 1 {
            assert!(g >= 2);
            return g;
        }
    }
    panic!("pulse with no return in five samples");
}

struct Search<'a> {
    rows: &'a [Row],
    label: Vec<u8>,
    marked: Vec<bool>,
}

impl Search<'_> {
    fn starts(&self, g: u8) -> Vec<u32> {
        (0..self.rows.len()).filter(|&i| self.label[i] == g).map(|i| i as u32).collect()
    }

    // Advance every path to its next pulse. Deduplicate only vertices
    // reached at the same tick after the same word.
    fn advance(&mut self, mut set: Vec<u32>, g: u8) -> Vec<u32> {
        assert!(set.iter().all(|&i| self.label[i as usize] == g));
        let mut next = vec![];
        for tick in 1..=2*g {
            next.clear();
            for &i in &set {
                for j in successors(&self.rows[i as usize]) {
                    if !self.marked[j as usize] {
                        self.marked[j as usize] = true;
                        next.push(j);
                    }
                }
            }
            for &j in &next {
                self.marked[j as usize] = false;
                assert_eq!(self.label[j as usize] != 0, tick == 2*g);
            }
            std::mem::swap(&mut set, &mut next);
        }
        assert!(!set.is_empty());
        set
    }

    // Start with every occurrence of 'marker'. Split the frontier by the
    // next label, stopping just before the next copy of the marker.
    fn returns(&mut self, marker: u8) -> BTreeSet<String> {
        let mut found = BTreeSet::new();
        let start = self.starts(marker);
        assert!(!start.is_empty());
        let mut stack = vec![(marker.to_string(), self.advance(start, marker))];
        while let Some((word, set)) = stack.pop() {
            // A longer path or a loop avoiding the marker fails the proof.
            assert!(word.len() <= 24, "unresolved return starting {word}");
            let mut parts: [Vec<u32>; 6] = Default::default();
            for i in set { parts[self.label[i as usize] as usize].push(i) }
            for (g, part) in parts.into_iter().enumerate() {
                if part.is_empty() { continue }
                if g as u8 == marker {
                    found.insert(word.clone());
                } else {
                    stack.push((format!("{word}{g}"), self.advance(part, g as u8)));
                }
            }
        }
        found
    }

    fn reads(&mut self, word: &str) -> bool {
        let mut letters = word.bytes().map(|b| b - b'0');
        let mut g = letters.next().unwrap();
        let mut set = self.starts(g);
        for h in letters {
            if set.is_empty() { return false }
            set = self.advance(set, g);
            set.retain(|&i| self.label[i as usize] == h);
            g = h;
        }
        !set.is_empty()
    }
}

fn check(rows: &[Row], w: usize) -> bool {
    if w < 11 { return false }
    let label: Vec<_> = rows.iter().map(gap).collect();
    // These three constant gap sequences need no further analysis.
    // A component with gap 4 alone is still extended.
    for g in [2, 3, 5] {
        if label.iter().all(|&h| h == 0 || h == g) {
            assert!(label.contains(&g));
            println!("constant {g} at width {w}, {} vertices", rows.len());
            return true;
        }
    }
    let has_four = label.contains(&4);
    let has_two = label.contains(&2);
    let mut s = Search { rows, label, marked: vec![false; rows.len()] };
    let (case, marker, words) = match w {
        30 if !has_two && !has_four && !s.reads("33") => {
            for word in ["3553", "3535353", "3535555353", "355535355553"] {
                assert!(!s.reads(word), "unexpected word {word}");
            }
            ("A", 5, vec!["5".to_string(), "53".to_string()])
        }
        36 if has_two && !has_four => {
            assert!(!s.reads("2533535555253"));
            assert!(!s.reads("253353555525253"));
            ("B", 2, vec!["25".to_string(), "2533535555".to_string()])
        }
        54 if has_four => {
            let mut words = vec!["4525222".to_string()];
            for n in [3, 8, 9, 10, 12, 14, 16, 17, 18, 20, 21] {
                words.push(format!("45{}", "2".repeat(n)));
            }
            ("C", 4, words)
        }
        _ => return false,
    };
    let found = s.returns(marker);
    // An unclassified component goes back into the extension queue.
    // In particular one small component at width 54 still admits 45 2^13.
    if !found.is_subset(&words.into_iter().collect()) { return false }
    println!("{case} at width {w}, {} vertices, returns {found:?}", rows.len());
    true
}

fn main() {
    check_pulses();
    let mut active = vec![initial()];
    for w in 1..=58 {
        let mut next = vec![];
        for rows in active {
            for component in prune(extend(rows, w)) {
                if !check(&component, w) { next.push(component) }
            }
        }
        let sizes: Vec<_> = next.iter().map(Vec::len).collect();
        println!("width {w}, pending {sizes:?}");
        active = next;
    }
    assert!(active.is_empty());
}
