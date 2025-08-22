use criterion::{black_box, criterion_group, criterion_main, Criterion};
use fmus_submersible::systems::sensors::{SensorSuite, Sonar, SonarType};

fn benchmark_sensor_suite_creation(c: &mut Criterion) {
    c.bench_function("sensor_suite_basic", |b| {
        b.iter(|| black_box(SensorSuite::basic()))
    });
}

fn benchmark_sonar_operations(c: &mut Criterion) {
    let suite = SensorSuite::basic();
    
    c.bench_function("active_sonars_filter", |b| {
        b.iter(|| black_box(suite.active_sonars()))
    });
    
    c.bench_function("passive_sonars_filter", |b| {
        b.iter(|| black_box(suite.passive_sonars()))
    });
}

fn benchmark_sonar_creation(c: &mut Criterion) {
    c.bench_function("passive_hull_sonar", |b| {
        b.iter(|| black_box(Sonar::passive_hull("Test Sonar", 5000.0, 100.0)))
    });
    
    c.bench_function("active_sonar", |b| {
        b.iter(|| black_box(Sonar::active_sonar("Test Active", 1000.0, 8000.0)))
    });
}

criterion_group!(benches, benchmark_sensor_suite_creation, benchmark_sonar_operations, benchmark_sonar_creation);
criterion_main!(benches);
