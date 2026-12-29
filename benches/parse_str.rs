#[cfg(not(any(target_arch = "wasm32", miri)))]
mod bench {
    use std::hint::black_box;

    use criterion::{criterion_group, Criterion};
    use uuid::Uuid;

    fn parse_str(c: &mut Criterion) {
        let mut group = c.benchmark_group("parse_str");

        for (name, input) in [
            ("parse_nil", "00000000000000000000000000000000"),
            (
                "parse_nil_hyphenated",
                "00000000-0000-0000-0000-000000000000",
            ),
            ("parse_random", "67e5504410b1426f9247bb680e5fe0c8"),
            (
                "parse_random_hyphenated",
                "67e55044-10b1-426f-9247-bb680e5fe0c8",
            ),
            ("parse_urn", "urn:uuid:67e55044-10b1-426f-9247-bb680e5fe0c8"),
            ("parse_invalid_len", "F9168C5E-CEB2-4faa-BBF-329BF39FA1E4"),
            (
                "parse_invalid_character",
                "F9168C5E-CEB2-4faa-BGBF-329BF39FA1E4",
            ),
            (
                "parse_invalid_group_len",
                "01020304-1112-2122-3132-41424344",
            ),
            (
                "parse_invalid_groups",
                "F9168C5E-CEB2-4faa-B6BFF329BF39FA1E4",
            ),
        ] {
            group.bench_function(name, |b| b.iter(|| Uuid::parse_str(black_box(input))));
        }

        group.finish();
    }

    criterion_group!(benches, parse_str);
}

#[cfg(not(any(target_arch = "wasm32", miri)))]
criterion::criterion_main!(bench::benches);

#[cfg(any(target_arch = "wasm32", miri))]
fn main() {}
