//! Two stdin bytes select count (0..=200) and initial seed. Empty stdin
//! preserves Meta v1. Chain the output so all requested passes contribute.
//! With --cfg mixed, only the row enumeration changes to the earlier
//! mixed-radix traversal. Both modes share the scoring and I/O code.
use std::io::{self, Read};

const MOD: u64 = 1_000_000_007;

fn mix(acc: u64, value: u64) -> u64 {
    (acc * 31 + value) % MOD
}

#[inline(always)]
fn score([s, t, a, c, i, m, live, counter]: [u64; 8]) -> u64 {
    // The exhaustive fixture always uses 21 columns.
    let valid = (1..=6).contains(&s) && (1..=4).contains(&t)
        && (1..=3).contains(&a) && (1..=3).contains(&c)
        && (1..=5).contains(&i) && (1..=3).contains(&m);
    let keep = i >= 4 || live == 1 || counter == 1;
    s + 2*t + 3*a + 5*c + 7*i + 11*m + 100 * valid as u64 + 10 * keep as u64
}

#[cfg(not(mixed))]
fn rows(mut acc: u64) -> u64 {
    for s in 0..8 {
        for t in 0..6 {
            for a in 0..5 {
                for c in 0..5 {
                    for i in 0..7 {
                        for m in 0..5 {
                            for live in 0..2 {
                                for counter in 0..2 {
                                    acc = mix(acc, score([s,t,a,c,i,m,live,counter]));
                                }
                            }
                        }
                    }
                }
            }
        }
    }
    acc
}

#[cfg(mixed)]
fn rows(mut acc: u64) -> u64 {
    const WIDTHS: [u64; 8] = [8, 6, 5, 5, 7, 5, 2, 2];
    for mut n in 0..WIDTHS.iter().product::<u64>() {
        let mut row = [0; 8];
        for (field, width) in row.iter_mut().zip(WIDTHS).rev() {
            *field = n % width;
            n /= width;
        }
        acc = mix(acc, score(row));
    }
    acc
}

fn checksum(seed: u64) -> u64 {
    let mut acc = rows(seed);
    for tool in 0..2 {
        for interactive in 0..2 {
            let mask = if interactive == 1 { 3 } else if tool == 1 { 2 } else { 1 };
            acc = mix(acc, mask);
        }
    }
    for importance in 0..7 {
        for date in [20261030, 20261207, 20261230, 20270101] {
            acc = mix(acc, (importance * 100_000_000 + date) % MOD);
        }
    }
    for registry_value in [5, 6, 18] {
        acc = mix(acc, registry_value);
    }
    acc
}

fn main() -> io::Result<()> {
    let mut input = Vec::with_capacity(3);
    io::stdin().lock().take(3).read_to_end(&mut input)?;
    let (count, mut acc) = match input.as_slice() {
        [] => (1, 7),
        [count, seed] if *count <= 200 => (*count, u64::from(*seed)),
        _ => std::process::exit(2),
    };
    for _ in 0..count {
        acc = checksum(acc);
    }
    println!("{acc}");
    Ok(())
}
