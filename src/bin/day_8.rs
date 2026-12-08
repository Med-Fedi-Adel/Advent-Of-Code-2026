fn main() {
    let seed = "vgbkdrqc".to_string();
    let password_start: u64 = 1279;
    let password_length: u64 = 16;

    println!("{}", day8(&seed, password_start, password_length));
    println!(
        "{}",
        day8(&seed, password_start + 100000000000000, password_length)
    );
}

fn day8(seed: &str, password_start: u64, password_length: u64) -> String {
    let seed = seed.as_bytes();

    (password_start..password_start + password_length)
        .map(|i| char_at(seed, i - 1) as char)
        .collect()
}

fn char_at(seed: &[u8], i: u64) -> u8 {
    let base = seed.len() as u64;
    if i < base {
        return seed[i as usize];
    }

    let target = i - base; // need n(n+1)/2 > target
    let mut n = ((2.0 * target as f64).sqrt() as u64)
        .saturating_sub(2)
        .max(1);
    while n * (n + 1) / 2 <= target {
        n += 1;
    }

    let block_start = base + n * (n - 1) / 2;
    let offset = i - block_start; // 0..n, position inside the reversed block
    char_at(seed, 2 * n - 2 - offset)
}
