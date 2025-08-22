use criterion::{black_box, criterion_group, criterion_main, Criterion};
use fmus_submersible::prelude::*;

fn benchmark_vessel_creation(c: &mut Criterion) {
    c.bench_function("submarine_creation", |b| {
        b.iter(|| {
            black_box(Submarine::ssn("Test Sub", Country::UnitedStates, "Test Class"))
        })
    });
    
    c.bench_function("ship_creation", |b| {
        b.iter(|| {
            black_box(Ship::destroyer("Test Ship", Country::UnitedStates, "Test Class"))
        })
    });
}

fn benchmark_multiple_vessels(c: &mut Criterion) {
    c.bench_function("create_10_submarines", |b| {
        b.iter(|| {
            let mut vessels = Vec::new();
            for i in 0..10 {
                vessels.push(Submarine::ssn(
                    &format!("Sub {}", i),
                    Country::UnitedStates,
                    "Virginia"
                ));
            }
            black_box(vessels)
        })
    });
    
    c.bench_function("create_100_vessels_mixed", |b| {
        b.iter(|| {
            let mut vessels = Vec::new();
            for i in 0..50 {
                vessels.push(Submarine::ssn(
                    &format!("Sub {}", i),
                    Country::UnitedStates,
                    "Virginia"
                ));
            }
            for i in 0..50 {
                vessels.push(Ship::destroyer(
                    &format!("Ship {}", i),
                    Country::UnitedStates,
                    "Arleigh Burke"
                ));
            }
            black_box(vessels)
        })
    });
}

criterion_group!(benches, benchmark_vessel_creation, benchmark_multiple_vessels);
criterion_main!(benches);
