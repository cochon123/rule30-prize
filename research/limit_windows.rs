// Reimplementation of rule30-open's limit-window test, used only to compare
// research/word_exclusions_22.txt with that catalog (see block_exclusions.md).
// Build: rustc --edition 2021 -O research/limit_windows.rs -o limit_windows
// Run:   ./limit_windows WORDFILE [cells]   prints the good words (default 14)
// Reimplementation of rule30-open's limit-window test (findings/columns/
// limit-windows.md): windows of W cells right of the column, a free exterior
// cell, the limit set S_i at each phase (greatest fixed point of the cyclic
// image), and "good" if at every 0 of the block all windows of S_i share cell 1.
// Reads words from a file, prints the good ones.
use std::io::Write;

fn good(word: &[u8], w: usize) -> bool {
    let p = word.len();
    let n = 1usize << w;
    let words = n / 64;
    let mask = (n - 1) as u64;
    let mut s = vec![vec![u64::MAX; words]; p];
    loop {
        let mut changed = false;
        for i in 0..p {
            let j = (i + 1) % p;
            let c = word[i] as u64;
            let mut img = vec![0u64; words];
            for (k, &blk) in s[i].iter().enumerate() {
                let mut b = blk;
                while b != 0 {
                    let x = (k * 64 + b.trailing_zeros() as usize) as u64;
                    b &= b - 1;
                    for e in 0..2u64 {
                        let full = x | (e << w);
                        let left = (x << 1) | c;
                        let y = ((left ^ (x | (full >> 1))) & mask) as usize;
                        img[y / 64] |= 1 << (y % 64);
                    }
                }
            }
            for k in 0..words {
                let v = s[j][k] & img[k];
                if v != s[j][k] { s[j][k] = v; changed = true; }
            }
        }
        if !changed { break }
    }
    // at every white phase, cell 1 (bit 0) constant over S_i
    (0..p).all(|i| {
        if word[i] == 1 { return true }
        let (mut has0, mut has1) = (false, false);
        // window x has cell 1 in bit 0, so even x read white and odd x black
        for &blk in &s[i] {
            if blk & 0x5555_5555_5555_5555 != 0 { has0 = true }
            if blk & 0xAAAA_AAAA_AAAA_AAAA != 0 { has1 = true }
            if has0 && has1 { return false }
        }
        true
    })
}

fn main() {
    let a: Vec<String> = std::env::args().collect();
    let w: usize = a.get(2).and_then(|s| s.parse().ok()).unwrap_or(14);
    let text = std::fs::read_to_string(&a[1]).unwrap();
    let mut out = std::io::stdout().lock();
    for line in text.lines() {
        let s = line.split_whitespace().next().unwrap_or("");
        if s.is_empty() || s.starts_with('#') { continue }
        let word: Vec<u8> = s.bytes().map(|b| b - b'0').collect();
        if good(&word, w) { writeln!(out, "{s}").unwrap() }
    }
}
