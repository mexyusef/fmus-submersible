use fmus_submersible::prelude::*;

fn main() {
    println!("FMUS Submersible - Vessel Comparison Example");
    println!("============================================\n");
    
    // Create various submarines
    let virginia = Submarine::ssn("Virginia", Country::UnitedStates, "Virginia");
    let ohio = Submarine::ssbn("Ohio", Country::UnitedStates, "Ohio");
    let kilo = Submarine::ssk("Kilo", Country::Russia, "Kilo");
    
    // Create various surface ships
    let nimitz = Ship::carrier("Nimitz", Country::UnitedStates, "Nimitz");
    let arleigh_burke = Ship::destroyer("Arleigh Burke", Country::UnitedStates, "Arleigh Burke");
    let oliver_hazard_perry = Ship::frigate("Oliver Hazard Perry", Country::UnitedStates, "Oliver Hazard Perry");
    let ticonderoga = Ship::cruiser("Ticonderoga", Country::UnitedStates, "Ticonderoga");
    
    // Print submarine information
    println!("== Submarines ==");
    print_submarine_info(&virginia);
    print_submarine_info(&ohio);
    print_submarine_info(&kilo);
    
    // Print ship information
    println!("\n== Surface Ships ==");
    print_ship_info(&nimitz);
    print_ship_info(&arleigh_burke);
    print_ship_info(&oliver_hazard_perry);
    print_ship_info(&ticonderoga);
    
    // Compare submarines
    println!("\n== Submarine Comparison ==");
    compare_submarines(&virginia, &kilo);
    
    // Compare ships
    println!("\n== Ship Comparison ==");
    compare_ships(&arleigh_burke, &oliver_hazard_perry);
}

fn print_submarine_info(sub: &Submarine) {
    println!("\n{} ({})", sub.full_name(), sub.type_name());
    println!("  Dimensions: {}m length, {} tons displacement", 
        sub.vessel.length_m, sub.vessel.displacement_tons);
    println!("  Max Speed: {:.1} knots (submerged), {:.1} knots (surface)", 
        sub.max_submerged_speed(), sub.max_surface_speed());
    println!("  Max Depth: {} meters", sub.max_depth().unwrap_or(0));
    println!("  Propulsion: {}", if sub.has_nuclear_propulsion { "Nuclear" } 
        else if sub.has_air_independent_propulsion { "Air-Independent" } 
        else { "Diesel-Electric" });
    println!("  Armament: {} torpedo tubes, {} torpedoes, {} missile tubes", 
        sub.torpedo_tubes, sub.max_torpedoes, sub.missile_tubes);
    println!("  Endurance: {} days patrol, {} days submerged", 
        sub.calculate_max_endurance(), sub.max_submerged_endurance());
    println!("  Acoustic Signature: {:.3}", sub.acoustic_signature());
}

fn print_ship_info(ship: &Ship) {
    println!("\n{} ({})", ship.full_name(), ship.type_name());
    println!("  Dimensions: {}m length, {}m beam, {} tons displacement", 
        ship.vessel.length_m, ship.beam_m, ship.vessel.displacement_tons);
    println!("  Max Speed: {:.1} knots", ship.max_speed());
    println!("  Propulsion: {}", if ship.has_nuclear_propulsion { "Nuclear" } else { "Conventional" });
    println!("  Armament: {} main guns ({}mm), {} missile cells", 
        ship.main_guns, ship.main_gun_caliber_mm, ship.missile_cells);
    if ship.has_flight_deck {
        println!("  Aircraft: {} fixed-wing, {} helicopters", 
            ship.aircraft_capacity, ship.helicopter_capacity);
    }
    println!("  Radar Cross-Section: {:.1} m²", ship.radar_cross_section());
}

fn compare_submarines(sub1: &Submarine, sub2: &Submarine) {
    println!("Comparing {} vs {}", sub1.vessel.name, sub2.vessel.name);
    
    // Speed comparison
    let speed_diff = sub1.max_submerged_speed() - sub2.max_submerged_speed();
    println!("  Speed: {:.1} knots vs {:.1} knots ({:+.1} knots)", 
        sub1.max_submerged_speed(), sub2.max_submerged_speed(), speed_diff);
    
    // Depth comparison
    let depth1 = sub1.max_depth().unwrap_or(0);
    let depth2 = sub2.max_depth().unwrap_or(0);
    let depth_diff = depth1 as i32 - depth2 as i32;
    println!("  Depth: {} meters vs {} meters ({:+} meters)", 
        depth1, depth2, depth_diff);
    
    // Endurance comparison
    let endurance_diff = sub1.max_submerged_endurance() as i32 - sub2.max_submerged_endurance() as i32;
    println!("  Submerged Endurance: {} days vs {} days ({:+} days)", 
        sub1.max_submerged_endurance(), sub2.max_submerged_endurance(), endurance_diff);
    
    // Acoustic signature comparison (lower is better/quieter)
    let sig_diff = sub1.acoustic_signature() - sub2.acoustic_signature();
    println!("  Acoustic Signature: {:.3} vs {:.3} ({:+.3})", 
        sub1.acoustic_signature(), sub2.acoustic_signature(), sig_diff);
    if sig_diff < 0.0 {
        println!("    {} is quieter", sub1.vessel.name);
    } else if sig_diff > 0.0 {
        println!("    {} is quieter", sub2.vessel.name);
    } else {
        println!("    Equal acoustic signature");
    }
}

fn compare_ships(ship1: &Ship, ship2: &Ship) {
    println!("Comparing {} vs {}", ship1.vessel.name, ship2.vessel.name);
    
    // Speed comparison
    let speed_diff = ship1.max_speed() - ship2.max_speed();
    println!("  Speed: {:.1} knots vs {:.1} knots ({:+.1} knots)", 
        ship1.max_speed(), ship2.max_speed(), speed_diff);
    
    // Displacement comparison
    let disp_diff = ship1.vessel.displacement_tons as i32 - ship2.vessel.displacement_tons as i32;
    println!("  Displacement: {} tons vs {} tons ({:+} tons)", 
        ship1.vessel.displacement_tons, ship2.vessel.displacement_tons, disp_diff);
    
    // Armament comparison
    println!("  Missile Cells: {} vs {} ({:+})", 
        ship1.missile_cells, ship2.missile_cells, 
        ship1.missile_cells as i32 - ship2.missile_cells as i32);
    
    // Stealth comparison (lower RCS is better/stealthier)
    let rcs_diff = ship1.radar_cross_section() - ship2.radar_cross_section();
    println!("  Radar Cross-Section: {:.1} m² vs {:.1} m² ({:+.1} m²)", 
        ship1.radar_cross_section(), ship2.radar_cross_section(), rcs_diff);
    if rcs_diff < 0.0 {
        println!("    {} is stealthier", ship1.vessel.name);
    } else if rcs_diff > 0.0 {
        println!("    {} is stealthier", ship2.vessel.name);
    } else {
        println!("    Equal stealth characteristics");
    }
} 