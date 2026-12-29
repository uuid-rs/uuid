#[cfg(not(any(target_arch = "wasm32", miri)))]
mod bench {
    use std::io::Write;

    use criterion::{criterion_group, Criterion};
    use uuid::Uuid;

    fn format_str(c: &mut Criterion) {
        let uuid = Uuid::parse_str("F9168C5E-CEB2-4faa-B6BF-329BF39FA1E4").unwrap();

        let mut group = c.benchmark_group("format_str");

        group.bench_function("hyphenated", |b| {
            b.iter(|| {
                let mut buffer = [0_u8; 36];
                write!(&mut buffer as &mut [_], "{:x}", uuid.hyphenated()).unwrap();
                buffer
            })
        });

        group.bench_function("simple", |b| {
            b.iter(|| {
                let mut buffer = [0_u8; 32];
                write!(&mut buffer as &mut [_], "{:x}", uuid.simple()).unwrap();
                buffer
            })
        });

        group.bench_function("urn", |b| {
            b.iter(|| {
                let mut buffer = [0_u8; 36 + 9];
                write!(&mut buffer as &mut [_], "{:x}", uuid.urn()).unwrap();
                buffer
            })
        });

        group.bench_function("encode_hyphen", |b| {
            b.iter(|| {
                let mut buffer = [0_u8; 36];
                uuid.hyphenated().encode_lower(&mut buffer);
                buffer
            })
        });

        group.bench_function("encode_simple", |b| {
            b.iter(|| {
                let mut buffer = [0_u8; 32];
                uuid.simple().encode_lower(&mut buffer);
                buffer
            })
        });

        group.bench_function("encode_urn", |b| {
            b.iter(|| {
                let mut buffer = [0_u8; 36 + 9];
                uuid.urn().encode_lower(&mut buffer);
                buffer
            })
        });

        group.finish();
    }

    criterion_group!(benches, format_str);
}

#[cfg(not(any(target_arch = "wasm32", miri)))]
criterion::criterion_main!(bench::benches);

#[cfg(any(target_arch = "wasm32", miri))]
fn main() {}
