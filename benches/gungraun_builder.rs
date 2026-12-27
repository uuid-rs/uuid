// Gungraun benchmarks require the `gungraun-runner` binary and Valgrind, which
// aren't available on wasm32 targets, so the harness is compiled out there.
#[cfg(not(target_arch = "wasm32"))]
mod bench {
    use std::hint::black_box;

    use gungraun::prelude::*;
    use uuid::{Builder, Uuid, Variant, Version};

    const BYTES: [u8; 16] = [
        0xa1, 0xa2, 0xa3, 0xa4, 0xb1, 0xb2, 0xc1, 0xc2, 0xd1, 0xd2, 0xd3, 0xd4, 0xd5, 0xd6, 0xd7,
        0xd8,
    ];
    const COUNTER_RANDOM_BYTES: [u8; 10] =
        [0x11, 0x22, 0x33, 0x44, 0x55, 0x66, 0x77, 0x88, 0x99, 0xaa];
    const FIELDS: (u32, u16, u16, [u8; 8]) = (
        0xa1a2a3a4,
        0xb1b2,
        0xc1c2,
        [0xd1, 0xd2, 0xd3, 0xd4, 0xd5, 0xd6, 0xd7, 0xd8],
    );

    #[library_benchmark]
    fn from_random_bytes() -> Uuid {
        black_box(Builder::from_random_bytes(black_box(BYTES)).into_uuid())
    }

    #[library_benchmark]
    fn from_md5_bytes() -> Uuid {
        black_box(Builder::from_md5_bytes(black_box(BYTES)).into_uuid())
    }

    #[library_benchmark]
    fn from_sha1_bytes() -> Uuid {
        black_box(Builder::from_sha1_bytes(black_box(BYTES)).into_uuid())
    }

    #[library_benchmark]
    fn from_custom_bytes() -> Uuid {
        black_box(Builder::from_custom_bytes(black_box(BYTES)).into_uuid())
    }

    #[library_benchmark]
    fn from_unix_timestamp_millis() -> Uuid {
        black_box(
            Builder::from_unix_timestamp_millis(
                black_box(0x018f_1234_5678),
                black_box(&COUNTER_RANDOM_BYTES),
            )
            .into_uuid(),
        )
    }

    #[library_benchmark]
    fn from_fields() -> Uuid {
        let (d1, d2, d3, d4) = black_box(FIELDS);
        black_box(Builder::from_fields(d1, d2, d3, &d4).into_uuid())
    }

    #[library_benchmark]
    fn from_bytes_with_variant_and_version() -> Uuid {
        black_box(
            Builder::from_bytes(black_box(BYTES))
                .with_variant(Variant::RFC4122)
                .with_version(Version::SortRand)
                .into_uuid(),
        )
    }

    library_benchmark_group!(
        name = builder,
        benchmarks = [
            from_random_bytes,
            from_md5_bytes,
            from_sha1_bytes,
            from_custom_bytes,
            from_unix_timestamp_millis,
            from_fields,
            from_bytes_with_variant_and_version
        ]
    );
}

#[cfg(not(target_arch = "wasm32"))]
use bench::builder;

#[cfg(not(target_arch = "wasm32"))]
gungraun::main!(library_benchmark_groups = builder);

#[cfg(target_arch = "wasm32")]
fn main() {}
