use criterion::{black_box, criterion_group, criterion_main, Criterion};
use fmus_submersible::physics::{Position3D, Velocity3D, Orientation};

fn benchmark_position_calculations(c: &mut Criterion) {
    let pos1 = Position3D::new(0.0, 0.0, -100.0);
    let pos2 = Position3D::new(1000.0, 1000.0, -200.0);
    
    c.bench_function("position_distance", |b| {
        b.iter(|| black_box(pos1.distance_to(&pos2)))
    });
    
    c.bench_function("position_horizontal_distance", |b| {
        b.iter(|| black_box(pos1.horizontal_distance_to(&pos2)))
    });
}

fn benchmark_velocity_calculations(c: &mut Criterion) {
    let vel = Velocity3D::new(10.0, 5.0, -2.0);
    
    c.bench_function("velocity_magnitude", |b| {
        b.iter(|| black_box(vel.magnitude()))
    });
    
    c.bench_function("velocity_normalize", |b| {
        b.iter(|| black_box(vel.normalize()))
    });
}

criterion_group!(benches, benchmark_position_calculations, benchmark_velocity_calculations);
criterion_main!(benches);
