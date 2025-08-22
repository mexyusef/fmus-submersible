//! Integration tests for the FMUS Submersible library.
//!
//! These tests verify that different components work together correctly
//! and that the overall system behaves as expected.

use fmus_submersible::prelude::*;
use std::time::Duration;

#[test]
fn test_submarine_creation_and_basic_operations() {
    let submarine = Submarine::virginia_class("USS Virginia".to_string(), Country::UnitedStates);
    
    assert_eq!(submarine.vessel.name, "USS Virginia");
    assert_eq!(submarine.vessel.country, Country::UnitedStates);
    assert_eq!(submarine.submarine_type, SubmarineType::AttackNuclear);
    assert!(submarine.max_depth_m > 0);
    assert!(submarine.torpedo_tubes > 0);
}

#[test]
fn test_ship_creation_and_basic_operations() {
    let destroyer = Ship::arleigh_burke("USS Arleigh Burke".to_string(), Country::UnitedStates);
    
    assert_eq!(destroyer.vessel.name, "USS Arleigh Burke");
    assert_eq!(destroyer.vessel.country, Country::UnitedStates);
    assert_eq!(destroyer.ship_type, ShipType::Destroyer);
    assert!(destroyer.main_guns > 0);
    assert!(destroyer.missile_cells > 0);
}

#[test]
fn test_uuv_creation_and_capabilities() {
    let uuv = UUV::combat("Combat UUV-1".to_string(), Country::UnitedStates);
    
    assert_eq!(uuv.vessel.name, "Combat UUV-1");
    assert_eq!(uuv.uuv_type, UUVType::Combat);
    assert!(uuv.autonomous_operation);
    assert!(uuv.can_operate_at_depth(200.0));
    assert!(uuv.can_carry_payload(150.0));
}

#[test]
fn test_auv_creation_and_capabilities() {
    let auv = AUV::research("Research AUV-1".to_string(), Country::UnitedStates);
    
    assert_eq!(auv.vessel.name, "Research AUV-1");
    assert_eq!(auv.auv_type, AUVType::Research);
    assert!(auv.can_operate_at_depth(5000.0));
    assert!(auv.has_instrument(&ScientificInstrument::CTD));
}

#[test]
fn test_dsrv_creation_and_capabilities() {
    let dsrv = DSRV::submarine_rescue("Rescue DSRV-1".to_string(), Country::UnitedStates);
    
    assert_eq!(dsrv.vessel.name, "Rescue DSRV-1");
    assert_eq!(dsrv.dsrv_type, DSRVType::SubmarineRescue);
    assert!(dsrv.can_operate_at_depth(1000.0));
    assert!(dsrv.can_rescue(20));
    assert!(dsrv.has_equipment(&EmergencyEquipment::Medical));
}

#[test]
fn test_simulation_creation_and_basic_operations() {
    let config = SimulationConfig {
        time_step: Duration::from_secs(1),
        max_duration: Duration::from_secs(3600),
        real_time_factor: 1.0,
        enable_physics: true,
        enable_damage: true,
        enable_detection: true,
    };
    
    let environment = Environment::default();
    
    let simulation = SimulationBuilder::new(config)
        .environment(environment)
        .build();
    
    assert_eq!(simulation.state, SimulationState::NotStarted);
    assert_eq!(simulation.current_time, Duration::from_secs(0));
}

#[test]
fn test_physics_calculations() {
    let position1 = Position3D::new(0.0, 0.0, -100.0);
    let position2 = Position3D::new(1000.0, 0.0, -100.0);
    
    let distance = position1.distance_to(&position2);
    assert!((distance - 1000.0).abs() < 0.1);
    
    let velocity = Velocity3D::new(10.0, 0.0, 0.0);
    let speed = velocity.magnitude();
    assert!((speed - 10.0).abs() < 0.1);
    
    let normalized = velocity.normalize();
    assert!((normalized.magnitude() - 1.0).abs() < 0.1);
}

#[test]
fn test_hydrodynamics_calculations() {
    let hydro = HydrodynamicCoefficients::submarine(100.0, 10.0);
    
    let velocity = Velocity3D::new(10.0, 0.0, 0.0);
    let drag_force = hydro.calculate_drag_force(&velocity);
    
    assert!(drag_force.x < 0.0); // Drag opposes motion
    assert!(drag_force.y.abs() < 0.1); // Minimal side force
    assert!(drag_force.z.abs() < 0.1); // Minimal vertical force
}

#[test]
fn test_acoustic_calculations() {
    let signature = AcousticSignature::submarine(15.0, 100.0);
    
    let noise_level = signature.calculate_noise_level(1000.0);
    assert!(noise_level > 0.0);
    assert!(noise_level < 200.0); // Reasonable noise level
    
    let detection_range = signature.calculate_detection_range(120.0, 10.0);
    assert!(detection_range > 0.0);
    assert!(detection_range < 50000.0); // Reasonable detection range
}

#[test]
fn test_damage_system() {
    let mut damage_manager = DamageManager::new();
    let vessel_id = uuid::Uuid::new_v4();
    
    damage_manager.initialize_vessel(vessel_id);
    assert!(damage_manager.is_vessel_operational(vessel_id));
    
    damage_manager.apply_damage(vessel_id, 0.3, DamageType::Hull);
    let assessment = damage_manager.get_damage_assessment(vessel_id).unwrap();
    assert_eq!(assessment.hull_integrity, 0.7);
    
    damage_manager.apply_damage(vessel_id, 0.6, DamageType::System("Propulsion".to_string()));
    let assessment = damage_manager.get_damage_assessment(vessel_id).unwrap();
    let propulsion_damage = assessment.system_damage.get("Propulsion").unwrap();
    assert_eq!(propulsion_damage.damage_level, 0.6);
    assert!(!propulsion_damage.operational);
}

#[test]
fn test_detection_system() {
    let mut detection_manager = DetectionManager::new();
    
    let detection = Detection {
        id: uuid::Uuid::new_v4(),
        sensor_id: "sonar_1".to_string(),
        target_id: Some(uuid::Uuid::new_v4()),
        position: Position3D::new(1000.0, 500.0, -100.0),
        confidence: 0.8,
        signal_strength: 120.0,
        timestamp: Duration::from_secs(0),
        detection_type: DetectionType::Acoustic,
    };
    
    detection_manager.add_detection(detection.clone());
    assert_eq!(detection_manager.detections.len(), 1);
    
    let sensor_detections = detection_manager.get_detections_by_sensor("sonar_1");
    assert_eq!(sensor_detections.len(), 1);
    assert_eq!(sensor_detections[0].id, detection.id);
}

#[test]
fn test_mission_system() {
    let mut mission_manager = MissionManager::new();
    
    let patrol_area = vec![
        Position3D::new(0.0, 0.0, -50.0),
        Position3D::new(1000.0, 0.0, -50.0),
        Position3D::new(1000.0, 1000.0, -50.0),
        Position3D::new(0.0, 1000.0, -50.0),
    ];
    
    let mission = Mission::patrol("Test Patrol".to_string(), patrol_area);
    let mission_id = mission.id;
    
    mission_manager.add_mission(mission);
    mission_manager.start_mission(mission_id, Duration::from_secs(0));
    
    assert_eq!(mission_manager.active_missions.len(), 1);
    assert_eq!(mission_manager.get_active_missions().len(), 1);
    
    // Test mission progress
    let vessel_position = Position3D::new(50.0, 50.0, -50.0);
    mission_manager.update_mission_progress(mission_id, vessel_position);
    
    let mission = mission_manager.missions.iter().find(|m| m.id == mission_id).unwrap();
    assert!(mission.waypoints.iter().any(|w| w.reached));
}

#[test]
fn test_manufacturer_database() {
    let db = ManufacturerDatabase::new();
    
    assert!(!db.get_all().is_empty());
    
    let us_manufacturers = db.get_by_country(Country::UnitedStates);
    assert!(!us_manufacturers.is_empty());
    
    let shipyards = db.get_by_type(ManufacturerType::Shipyard);
    assert!(!shipyards.is_empty());
    
    let nuclear_sub_builders = db.get_by_specialization(Specialization::NuclearSubmarines);
    assert!(!nuclear_sub_builders.is_empty());
    
    let electric_boat = db.find_by_name("Electric Boat");
    assert!(electric_boat.is_some());
    assert_eq!(electric_boat.unwrap().country, Country::UnitedStates);
}

#[test]
fn test_vessel_catalog() {
    let catalog = VesselCatalog::new();
    
    assert!(!catalog.get_all().is_empty());
    
    let virginia_class = catalog.get_all().iter()
        .find(|entry| entry.name.contains("Virginia"));
    assert!(virginia_class.is_some());
}

#[test]
fn test_weapons_database() {
    let db = WeaponsDatabase::new();
    
    assert!(!db.get_all().is_empty());
    
    let mk48 = db.get_all().iter()
        .find(|weapon| weapon.name.contains("Mk 48"));
    assert!(mk48.is_some());
}

#[test]
fn test_sonar_database() {
    let db = SonarDatabase::new();
    
    assert!(!db.get_all().is_empty());
    
    let bqq10 = db.get_all().iter()
        .find(|sonar| sonar.name.contains("BQQ-10"));
    assert!(bqq10.is_some());
}

#[test]
fn test_utility_functions() {
    // Test metric conversions
    let knots = 20.0;
    let ms = knots_to_ms(knots);
    let back_to_knots = ms_to_knots(ms);
    assert!((back_to_knots - knots).abs() < 0.1);
    
    let nm = 10.0;
    let meters = nautical_miles_to_meters(nm);
    let back_to_nm = meters_to_nautical_miles(meters);
    assert!((back_to_nm - nm).abs() < 0.1);
    
    // Test temperature conversions
    let celsius = 20.0;
    let fahrenheit = celsius_to_fahrenheit(celsius);
    let back_to_celsius = fahrenheit_to_celsius(fahrenheit);
    assert!((back_to_celsius - celsius).abs() < 0.1);
    
    // Test distance conversions
    let feet = 100.0;
    let meters = feet_to_meters(feet);
    let back_to_feet = meters_to_feet(meters);
    assert!((back_to_feet - feet).abs() < 0.1);
}

#[test]
fn test_serialization() {
    let submarine = Submarine::virginia_class("Test Sub".to_string(), Country::UnitedStates);
    
    // Test JSON serialization
    let json = to_json(&submarine).unwrap();
    assert!(!json.is_empty());
    
    let deserialized: Submarine = from_json(&json).unwrap();
    assert_eq!(deserialized.vessel.name, submarine.vessel.name);
    assert_eq!(deserialized.submarine_type, submarine.submarine_type);
}

#[test]
fn test_complex_scenario() {
    // Create a complex scenario with multiple vessels and systems
    let mut simulation = SimulationBuilder::new(SimulationConfig {
        time_step: Duration::from_secs(1),
        max_duration: Duration::from_secs(3600),
        real_time_factor: 1.0,
        enable_physics: true,
        enable_damage: true,
        enable_detection: true,
    })
    .environment(Environment::default())
    .build();
    
    // Add vessels
    let submarine = Submarine::virginia_class("USS Virginia".to_string(), Country::UnitedStates);
    let destroyer = Ship::arleigh_burke("USS Burke".to_string(), Country::UnitedStates);
    let uuv = UUV::combat("UUV-1".to_string(), Country::UnitedStates);
    
    let sub_id = uuid::Uuid::new_v4();
    let destroyer_id = uuid::Uuid::new_v4();
    let uuv_id = uuid::Uuid::new_v4();
    
    simulation.add_vessel(sub_id, Vessel::from(submarine));
    simulation.add_vessel(destroyer_id, Vessel::from(destroyer));
    simulation.add_vessel(uuv_id, Vessel::from(uuv));
    
    assert_eq!(simulation.vessels.len(), 3);
    
    // Start simulation
    simulation.start();
    assert_eq!(simulation.state, SimulationState::Running);
    
    // Run a few steps
    for _ in 0..10 {
        simulation.step();
    }
    
    assert!(simulation.current_time > Duration::from_secs(0));
    
    // Stop simulation
    simulation.stop();
    assert_eq!(simulation.state, SimulationState::Stopped);
}
