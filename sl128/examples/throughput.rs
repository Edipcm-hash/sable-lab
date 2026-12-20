//! Small SL-128 v0.2 block throughput probe (research only, not a security claim).
//!
//! Run from `sl128/`:
//!     cargo run --release --offline --example throughput -- 1000000

use std::hint::black_box;
use std::time::Instant;

use sl128::{
    block_from_bytes, decrypt_block, decrypt_block_with_schedule, encrypt_block,
    encrypt_block_with_schedule, expand_key, key_from_bytes, BLOCK_BYTES,
};

fn main() {
    let blocks: u64 = std::env::args()
        .nth(1)
        .and_then(|value| value.parse().ok())
        .unwrap_or(1_000_000)
        .max(1);
    let key = key_from_bytes(&[
        0x00, 0x01, 0x02, 0x03, 0x04, 0x05, 0x06, 0x07, 0x08, 0x09, 0x0A, 0x0B, 0x0C, 0x0D, 0x0E,
        0x0F, 0x10, 0x11, 0x12, 0x13, 0x14, 0x15, 0x16, 0x17, 0x18, 0x19, 0x1A, 0x1B, 0x1C, 0x1D,
        0x1E, 0x1F,
    ]);
    let base_block = block_from_bytes(&[0u8; BLOCK_BYTES]);

    let mut accumulator = 0u64;
    let start = Instant::now();
    for i in 0..blocks {
        let mut input = base_block;
        input[0] ^= i as u32;
        let output = encrypt_block(black_box(input), &key);
        accumulator ^= u64::from(output[0]);
    }
    let encrypt_seconds = start.elapsed().as_secs_f64();
    black_box(accumulator);

    let cipher_base = encrypt_block(base_block, &key);
    let mut accumulator = 0u64;
    let start = Instant::now();
    for i in 0..blocks {
        let mut cipher = cipher_base;
        cipher[0] ^= i as u32;
        let output = decrypt_block(black_box(cipher), &key);
        accumulator ^= u64::from(output[0]);
    }
    let decrypt_seconds = start.elapsed().as_secs_f64();
    black_box(accumulator);

    let schedule = expand_key(&key);
    let mut accumulator = 0u64;
    let start = Instant::now();
    for i in 0..blocks {
        let mut input = base_block;
        input[0] ^= i as u32;
        let output = encrypt_block_with_schedule(black_box(input), &schedule);
        accumulator ^= u64::from(output[0]);
    }
    let encrypt_scheduled_seconds = start.elapsed().as_secs_f64();
    black_box(accumulator);

    let cipher_base = encrypt_block_with_schedule(base_block, &schedule);
    let mut accumulator = 0u64;
    let start = Instant::now();
    for i in 0..blocks {
        let mut cipher = cipher_base;
        cipher[0] ^= i as u32;
        let output = decrypt_block_with_schedule(black_box(cipher), &schedule);
        accumulator ^= u64::from(output[0]);
    }
    let decrypt_scheduled_seconds = start.elapsed().as_secs_f64();
    black_box(accumulator);

    let bytes = blocks as f64 * BLOCK_BYTES as f64;
    let mib = bytes / (1024.0 * 1024.0);
    println!("SL-128 v0.2 | {blocks} blocks");
    println!(
        "  one-shot (key schedule per call): encrypt {:.2} MiB/s | decrypt {:.2} MiB/s",
        mib / encrypt_seconds,
        mib / decrypt_seconds
    );
    println!(
        "  precomputed schedule: encrypt {:.2} MiB/s | decrypt {:.2} MiB/s",
        mib / encrypt_scheduled_seconds,
        mib / decrypt_scheduled_seconds
    );
}
