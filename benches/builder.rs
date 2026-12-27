#![feature(test)]
extern crate test;

use std::hint::black_box;
use test::Bencher;
use uuid::{Builder, Variant, Version};

const BYTES: [u8; 16] = [
    0xa1, 0xa2, 0xa3, 0xa4, 0xb1, 0xb2, 0xc1, 0xc2, 0xd1, 0xd2, 0xd3, 0xd4, 0xd5, 0xd6, 0xd7, 0xd8,
];
const COUNTER_RANDOM_BYTES: [u8; 10] = [0x11, 0x22, 0x33, 0x44, 0x55, 0x66, 0x77, 0x88, 0x99, 0xaa];
const FIELDS: (u32, u16, u16, [u8; 8]) = (
    0xa1a2a3a4,
    0xb1b2,
    0xc1c2,
    [0xd1, 0xd2, 0xd3, 0xd4, 0xd5, 0xd6, 0xd7, 0xd8],
);

#[bench]
fn from_random_bytes(b: &mut Bencher) {
    b.iter(|| Builder::from_random_bytes(black_box(BYTES)).into_uuid());
}

#[bench]
fn from_md5_bytes(b: &mut Bencher) {
    b.iter(|| Builder::from_md5_bytes(black_box(BYTES)).into_uuid());
}

#[bench]
fn from_sha1_bytes(b: &mut Bencher) {
    b.iter(|| Builder::from_sha1_bytes(black_box(BYTES)).into_uuid());
}

#[bench]
fn from_custom_bytes(b: &mut Bencher) {
    b.iter(|| Builder::from_custom_bytes(black_box(BYTES)).into_uuid());
}

#[bench]
fn from_unix_timestamp_millis(b: &mut Bencher) {
    b.iter(|| {
        Builder::from_unix_timestamp_millis(
            black_box(0x018f_1234_5678),
            black_box(&COUNTER_RANDOM_BYTES),
        )
        .into_uuid()
    });
}

#[bench]
fn from_fields(b: &mut Bencher) {
    b.iter(|| {
        let (d1, d2, d3, d4) = black_box(FIELDS);
        Builder::from_fields(d1, d2, d3, &d4).into_uuid()
    });
}

#[bench]
fn from_bytes_with_variant_and_version(b: &mut Bencher) {
    b.iter(|| {
        Builder::from_bytes(black_box(BYTES))
            .with_variant(Variant::RFC4122)
            .with_version(Version::SortRand)
            .into_uuid()
    });
}
