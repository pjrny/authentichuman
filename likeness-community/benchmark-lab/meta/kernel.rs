//! Independent Rust port of Meta's v1 benchmark/reference.py integer workload.
//! rustc --edition=2021 -O kernel.rs -o kernel
//! The sole output is the checksum. The process fails if any self-check fails.

const MOD: u64 = 1_000_000_007;
const WIDTHS: [u64; 8] = [8, 6, 5, 5, 7, 5, 2, 2];
const REGISTRY: [u64; 3] = [5, 6, 18]; // services, blog niches, themes

fn valid([section, status, stance, confidence, importance, mission, columns]: [u64; 7]) -> bool {
    columns == 21 && (1..=6).contains(&section) && (1..=4).contains(&status)
        && (1..=3).contains(&stance) && (1..=3).contains(&confidence)
        && (1..=5).contains(&importance) && (1..=3).contains(&mission)
}

fn keep(importance: u64, live: u64, counter: u64) -> bool {
    importance >= 4 || live == 1 || counter == 1
}

fn mask(tool: u64, interactive: u64) -> u64 {
    if interactive == 1 { 3 } else if tool == 1 { 2 } else { 1 }
}

fn key(importance: u64, date: u64) -> u64 {
    importance * 100_000_000 + date
}

fn checksum() -> u64 {
    let mut acc = 7_u64;
    let mut mix = |value: u64| acc = (acc * 31 + value) % MOD;
    let count: u64 = WIDTHS.iter().product();
    assert_eq!(count, 168_000);
    // Mixed-radix enumeration, with strongest-counter changing fastest.
    for mut n in 0..count {
        let mut row = [0; 8];
        for (field, width) in row.iter_mut().zip(WIDTHS).rev() {
            *field = n % width;
            n /= width;
        }
        let [s, t, a, c, i, m, live, counter] = row;
        let score = s + 2*t + 3*a + 5*c + 7*i + 11*m;
        mix(score + 100 * valid([s, t, a, c, i, m, 21]) as u64
                  + 10 * keep(i, live, counter) as u64);
    }
    for tool in 0..=1 {
        for interactive in 0..=1 { mix(mask(tool, interactive)); }
    }
    for importance in 0..=6 {
        for date in [20261030, 20261207, 20261230, 20270101] {
            mix(key(importance, date) % MOD);
        }
    }
    for value in REGISTRY { mix(value); }
    acc
}

fn main() {
    // Fixed cases from benchmark/vectors.json, outside the exhaustive loop.
    assert!(valid([1, 2, 1, 3, 5, 3, 21]));
    assert!(!valid([1, 2, 1, 3, 5, 3, 20]));
    assert!(!valid([1, 2, 1, 3, 6, 3, 21]));
    assert!(keep(5, 0, 0) && keep(2, 1, 0) && !keep(2, 0, 0));
    assert_eq!([mask(1, 0), mask(0, 1), mask(1, 1), mask(0, 0)], [2, 3, 3, 1]);
    assert!(key(5, 20261030) > key(4, 20261230));
    let answer = std::hint::black_box(checksum());
    assert_eq!(answer, 261_877_425);
    println!("{answer}");
}
