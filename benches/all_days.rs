use criterion::criterion_main;

//bench_macros::setup_up_to!(4);
bench_macros::setup_only!(8);
criterion_main!(days);
