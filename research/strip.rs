pub(crate) const NONE: u32 = u32::MAX;

// A strip vertex. bits: low 6 bits phase, then cells 1..w of the right half
// (cell i at bit i+5). edge[2b+e] uses drive transition b and
// exterior bit e at cell w+1. A phase drives black when its bit is set in
// the `black` mask of extend_in/prune_in; extend/prune use phase 0 only.
#[derive(Clone, Copy)]
pub(crate) struct Row {
    pub(crate) edge: [u32; 4],
    pub(crate) bits: u64,
}
impl Row {
    pub(crate) fn phase(&self) -> usize {
        (self.bits & 63) as usize
    }
    // Centre OR site 1.
    pub(crate) fn output_in(&self, black: u64) -> u64 {
        if black >> self.phase() & 1 == 1 { 1 } else { self.bits >> 6 & 1 }
    }
}

#[allow(dead_code)]
pub(crate) fn extend(a: Vec<Row>, w: usize) -> Vec<Row> {
    extend_in(a, w, 1)
}

pub(crate) fn extend_in(a: Vec<Row>, w: usize, black: u64) -> Vec<Row> {
    assert!(a.len() < u32::MAX as usize / 2 && w <= 58);
    let mut r = Vec::with_capacity(a.len() * 2);
    for x in a {
        let l = if w == 1 { (black >> x.phase() & 1) as u32 } else { (x.bits >> (w + 4) & 1) as u32 };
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

// Iterative Tarjan. Keep SCCs that visit black and admit both values
// of (centre OR site 1) at some fixed phase. A missing edge points to
// NONE. On popping a vertex, setting its index to NONE makes edges to
// completed components irrelevant to every later low-link minimum.
fn components(rows: &[Row], black: u64) -> Vec<Vec<u32>> {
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
                    mask[row.output_in(black) as usize] |= 1 << row.phase();
                    group.push(j);
                    if j == i { break }
                }
                if mask[1] & black != 0 && mask[0] & mask[1] != 0 { found.push(std::mem::take(&mut group)); }
            }
            if let Some(&(j, _)) = dfs.last() { let k = j as usize; low[k] = low[k].min(low[p]); }
        }
    }
    found
}

#[allow(dead_code)]
pub(crate) fn prune(rows: Vec<Row>) -> Vec<Vec<Row>> {
    prune_in(rows, 1)
}

pub(crate) fn prune_in(rows: Vec<Row>, black: u64) -> Vec<Vec<Row>> {
    let mut groups = components(&rows, black);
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
