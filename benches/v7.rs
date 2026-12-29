#[cfg(all(
    not(any(target_arch = "wasm32", miri)),
    feature = "v7",
    feature = "std"
))]
mod bench {
    use std::time::SystemTime;

    use criterion::{criterion_group, Criterion};
    use uuid::{ContextV7, NoContext, Timestamp, Uuid};

    fn v7(c: &mut Criterion) {
        let mut group = c.benchmark_group("v7");

        group.bench_function("now_v7", |b| b.iter(Uuid::now_v7));

        group.bench_function("new_v7_no_context", |b| {
            b.iter(|| Uuid::new_v7(Timestamp::now(NoContext)))
        });

        group.bench_function("new_v7_context", |b| {
            let ctxt = ContextV7::new();

            b.iter(|| Uuid::new_v7(Timestamp::now(&ctxt)))
        });

        group.bench_function("new_v7_context_additional_precision", |b| {
            let ctxt = ContextV7::new().with_additional_precision();

            b.iter(|| Uuid::new_v7(Timestamp::now(&ctxt)))
        });

        group.bench_function("v7_raw", |b| {
            let now = SystemTime::UNIX_EPOCH.elapsed().unwrap();
            let secs = now.as_secs();
            let subsec_nanos = now.subsec_nanos();
            let mut counter = 0;

            b.iter(|| {
                Uuid::new_v7(Timestamp::from_unix_time(
                    secs,
                    subsec_nanos,
                    {
                        counter += 1;
                        counter
                    },
                    42,
                ))
            })
        });

        group.finish();
    }

    criterion_group!(benches, v7);
}

#[cfg(all(
    not(any(target_arch = "wasm32", miri)),
    feature = "v7",
    feature = "std"
))]
criterion::criterion_main!(bench::benches);

#[cfg(not(all(
    not(any(target_arch = "wasm32", miri)),
    feature = "v7",
    feature = "std"
)))]
fn main() {}
