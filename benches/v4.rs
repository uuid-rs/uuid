#[cfg(all(not(any(target_arch = "wasm32", miri)), feature = "v4"))]
mod bench {
    use criterion::{criterion_group, Criterion};
    use uuid::Uuid;

    fn v4(c: &mut Criterion) {
        let mut group = c.benchmark_group("v4");

        group.bench_function("new_v4", |b| b.iter(Uuid::new_v4));

        group.finish();
    }

    criterion_group!(benches, v4);
}

#[cfg(all(not(any(target_arch = "wasm32", miri)), feature = "v4"))]
criterion::criterion_main!(bench::benches);

#[cfg(not(all(not(any(target_arch = "wasm32", miri)), feature = "v4")))]
fn main() {}
