use criterion::criterion_main;

bench_macros::setup_up_to!(3);
//bench_macros::setup_only!(11);
criterion_main!(days);
