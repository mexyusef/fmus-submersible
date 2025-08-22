//! Performance benchmarks for the FMUS Submersible library.
//!
//! These benchmarks measure the performance of critical operations
//! to ensure the library meets performance requirements.

use criterion::{black_box, criterion_group, criterion_main, Criterion, BenchmarkId};
use fmus_submersible::prelude::*;
use std::time::Duration;

fn bench_vessel_creation(c: &mut Criterion) {
    let mut group = c.benchmark_group("vessel_creation");
    
    group.bench_function("submarine_virginia_class", |b| {
        b.iter(|| {
            black_box(Submarine::virginia_class(
                "Test Sub".to_string(),
                Country::UnitedStates
            ))
        })
    });
    
    group.bench_function("ship_arleigh_burke", |b| {
        b.iter(|| {
            black_box(Ship::arleigh_burke(
                "Test Ship".to_string(),
                Country::UnitedStates
            ))
        })
    });
    
    group.bench_function("uuv_combat", |b| {
        b.iter(|| {
            black_box(UUV::combat(
                "Test UUV".to_string(),
                Country::UnitedStates
            ))
        })
    });
    
    group.bench_function("auv_research", |b| {
        b.iter(|| {
            black_box(AUV::research(
                "Test AUV".to_string(),
                Country::UnitedStates
            ))
        })
    });
    
    group.bench_function("dsrv_submarine_rescue", |b| {
        b.iter(|| {
            black_box(DSRV::submarine_rescue(
                "Test DSRV".to_string(),
                Country::UnitedStates
            ))
        })
    });
    
    group.finish();
}

fn bench_physics_calculations(c: &mut Criterion) {
    let mut group = c.benchmark_group("physics_calculations");
    
    let position1 = Position3D::new(0.0, 0.0, -100.0);
    let position2 = Position3D::new(1000.0, 500.0, -200.0);
    
    group.bench_function("position_distance", |b| {
        b.iter(|| {
            black_box(position1.distance_to(&position2))
        })
    });
    
    let velocity = Velocity3D::new(15.0, 5.0, -2.0);
    
    group.bench_function("velocity_magnitude", |b| {
        b.iter(|| {
            black_box(velocity.magnitude())
        })
    });
    
    group.bench_function("velocity_normalize", |b| {
        b.iter(|| {
            black_box(velocity.normalize())
        })
    });
    
    let hydro = HydrodynamicCoefficients::submarine(100.0, 10.0);
    
    group.bench_function("drag_force_calculation", |b| {
        b.iter(|| {
            black_box(hydro.calculate_drag_force(&velocity))
        })
    });
    
    let stability = StabilityCalculator::new(1000.0, 5.0, 2.0);
    
    group.bench_function("stability_calculation", |b| {
        b.iter(|| {
            black_box(stability.calculate_metacentric_height())
        })
    });
    
    group.finish();
}

fn bench_acoustic_calculations(c: &mut Criterion) {
    let mut group = c.benchmark_group("acoustic_calculations");
    
    let signature = AcousticSignature::submarine(15.0, 100.0);
    
    group.bench_function("noise_level_calculation", |b| {
        b.iter(|| {
            black_box(signature.calculate_noise_level(1000.0))
        })
    });
    
    group.bench_function("detection_range_calculation", |b| {
        b.iter(|| {
            black_box(signature.calculate_detection_range(120.0, 10.0))
        })
    });
    
    group.bench_function("propagation_loss", |b| {
        b.iter(|| {
            black_box(calculate_propagation_loss(5000.0, 1000.0, 100.0))
        })
    });
    
    group.finish();
}

fn bench_simulation_operations(c: &mut Criterion) {
    let mut group = c.benchmark_group("simulation_operations");
    
    let config = SimulationConfig {
        time_step: Duration::from_millis(100),
        max_duration: Duration::from_secs(3600),
        real_time_factor: 1.0,
        enable_physics: true,
        enable_damage: true,
        enable_detection: true,
    };
    
    group.bench_function("simulation_creation", |b| {
        b.iter(|| {
            black_box(SimulationBuilder::new(config.clone())
                .environment(Environment::default())
                .build())
        })
    });
    
    let mut simulation = SimulationBuilder::new(config.clone())
        .environment(Environment::default())
        .build();
    
    // Add some vessels for realistic benchmarking
    for i in 0..10 {
        let submarine = Submarine::virginia_class(
            format!("Sub-{}", i),
            Country::UnitedStates
        );
        simulation.add_vessel(uuid::Uuid::new_v4(), Vessel::from(submarine));
    }
    
    simulation.start();
    
    group.bench_function("simulation_step", |b| {
        b.iter(|| {
            black_box(simulation.step())
        })
    });
    
    group.finish();
}

fn bench_damage_system(c: &mut Criterion) {
    let mut group = c.benchmark_group("damage_system");
    
    let mut damage_manager = DamageManager::new();
    let vessel_ids: Vec<_> = (0..100).map(|_| uuid::Uuid::new_v4()).collect();
    
    // Initialize vessels
    for &vessel_id in &vessel_ids {
        damage_manager.initialize_vessel(vessel_id);
    }
    
    group.bench_function("apply_damage", |b| {
        b.iter(|| {
            let vessel_id = vessel_ids[black_box(0)];
            black_box(damage_manager.apply_damage(
                vessel_id,
                0.1,
                DamageType::Hull
            ))
        })
    });
    
    group.bench_function("damage_assessment", |b| {
        b.iter(|| {
            let vessel_id = vessel_ids[black_box(0)];
            black_box(damage_manager.get_damage_assessment(vessel_id))
        })
    });
    
    group.finish();
}

fn bench_detection_system(c: &mut Criterion) {
    let mut group = c.benchmark_group("detection_system");
    
    let mut detection_manager = DetectionManager::new();
    
    // Add many detections for realistic benchmarking
    for i in 0..1000 {
        let detection = Detection {
            id: uuid::Uuid::new_v4(),
            sensor_id: format!("sensor_{}", i % 10),
            target_id: Some(uuid::Uuid::new_v4()),
            position: Position3D::new(
                (i as f64) * 100.0,
                (i as f64) * 50.0,
                -100.0
            ),
            confidence: 0.8,
            signal_strength: 120.0,
            timestamp: Duration::from_secs(i as u64),
            detection_type: DetectionType::Acoustic,
        };
        detection_manager.add_detection(detection);
    }
    
    group.bench_function("add_detection", |b| {
        b.iter(|| {
            let detection = Detection {
                id: uuid::Uuid::new_v4(),
                sensor_id: "test_sensor".to_string(),
                target_id: Some(uuid::Uuid::new_v4()),
                position: Position3D::new(1000.0, 500.0, -100.0),
                confidence: 0.8,
                signal_strength: 120.0,
                timestamp: Duration::from_secs(0),
                detection_type: DetectionType::Acoustic,
            };
            black_box(detection_manager.add_detection(detection))
        })
    });
    
    group.bench_function("get_detections_by_sensor", |b| {
        b.iter(|| {
            black_box(detection_manager.get_detections_by_sensor("sensor_0"))
        })
    });
    
    group.bench_function("update_detections", |b| {
        b.iter(|| {
            black_box(detection_manager.update(Duration::from_secs(1000)))
        })
    });
    
    group.finish();
}

fn bench_database_operations(c: &mut Criterion) {
    let mut group = c.benchmark_group("database_operations");
    
    let manufacturer_db = ManufacturerDatabase::new();
    
    group.bench_function("manufacturer_db_creation", |b| {
        b.iter(|| {
            black_box(ManufacturerDatabase::new())
        })
    });
    
    group.bench_function("manufacturer_search_by_country", |b| {
        b.iter(|| {
            black_box(manufacturer_db.get_by_country(Country::UnitedStates))
        })
    });
    
    group.bench_function("manufacturer_search_by_name", |b| {
        b.iter(|| {
            black_box(manufacturer_db.find_by_name("Electric Boat"))
        })
    });
    
    let weapons_db = WeaponsDatabase::new();
    
    group.bench_function("weapons_db_access", |b| {
        b.iter(|| {
            black_box(weapons_db.get_all())
        })
    });
    
    let sonar_db = SonarDatabase::new();
    
    group.bench_function("sonar_db_access", |b| {
        b.iter(|| {
            black_box(sonar_db.get_all())
        })
    });
    
    group.finish();
}

fn bench_serialization(c: &mut Criterion) {
    let mut group = c.benchmark_group("serialization");
    
    let submarine = Submarine::virginia_class("Test Sub".to_string(), Country::UnitedStates);
    let ship = Ship::arleigh_burke("Test Ship".to_string(), Country::UnitedStates);
    
    group.bench_function("submarine_to_json", |b| {
        b.iter(|| {
            black_box(to_json(&submarine).unwrap())
        })
    });
    
    let submarine_json = to_json(&submarine).unwrap();
    
    group.bench_function("submarine_from_json", |b| {
        b.iter(|| {
            black_box(from_json::<Submarine>(&submarine_json).unwrap())
        })
    });
    
    group.bench_function("ship_to_json", |b| {
        b.iter(|| {
            black_box(to_json(&ship).unwrap())
        })
    });
    
    let ship_json = to_json(&ship).unwrap();
    
    group.bench_function("ship_from_json", |b| {
        b.iter(|| {
            black_box(from_json::<Ship>(&ship_json).unwrap())
        })
    });
    
    group.finish();
}

fn bench_large_scale_operations(c: &mut Criterion) {
    let mut group = c.benchmark_group("large_scale_operations");
    
    // Benchmark creating many vessels
    for vessel_count in [10, 100, 1000].iter() {
        group.bench_with_input(
            BenchmarkId::new("create_submarines", vessel_count),
            vessel_count,
            |b, &vessel_count| {
                b.iter(|| {
                    let submarines: Vec<_> = (0..vessel_count)
                        .map(|i| {
                            Submarine::virginia_class(
                                format!("Sub-{}", i),
                                Country::UnitedStates
                            )
                        })
                        .collect();
                    black_box(submarines)
                })
            },
        );
    }
    
    // Benchmark simulation with many vessels
    for vessel_count in [10, 50, 100].iter() {
        group.bench_with_input(
            BenchmarkId::new("simulation_with_vessels", vessel_count),
            vessel_count,
            |b, &vessel_count| {
                b.iter(|| {
                    let mut simulation = SimulationBuilder::new(SimulationConfig {
                        time_step: Duration::from_millis(100),
                        max_duration: Duration::from_secs(3600),
                        real_time_factor: 1.0,
                        enable_physics: true,
                        enable_damage: false, // Disable for performance
                        enable_detection: false, // Disable for performance
                    })
                    .environment(Environment::default())
                    .build();
                    
                    for i in 0..vessel_count {
                        let submarine = Submarine::virginia_class(
                            format!("Sub-{}", i),
                            Country::UnitedStates
                        );
                        simulation.add_vessel(uuid::Uuid::new_v4(), Vessel::from(submarine));
                    }
                    
                    simulation.start();
                    
                    // Run 10 simulation steps
                    for _ in 0..10 {
                        simulation.step();
                    }
                    
                    black_box(simulation)
                })
            },
        );
    }
    
    group.finish();
}

criterion_group!(
    benches,
    bench_vessel_creation,
    bench_physics_calculations,
    bench_acoustic_calculations,
    bench_simulation_operations,
    bench_damage_system,
    bench_detection_system,
    bench_database_operations,
    bench_serialization,
    bench_large_scale_operations
);

criterion_main!(benches);
