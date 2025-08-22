//! Geographic locations and related information.

use serde::{Serialize, Deserialize};
use strum_macros::{Display, EnumString};

/// Geographic locations for naval operations
#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize, Display, EnumString)]
pub enum Location {
    /// North Atlantic Ocean
    NorthAtlantic,
    /// South Atlantic Ocean
    SouthAtlantic,
    /// North Pacific Ocean
    NorthPacific,
    /// South Pacific Ocean
    SouthPacific,
    /// Arctic Ocean
    Arctic,
    /// Indian Ocean
    IndianOcean,
    /// Mediterranean Sea
    Mediterranean,
    /// Baltic Sea
    BalticSea,
    /// Black Sea
    BlackSea,
    /// South China Sea
    SouthChinaSea,
    /// East China Sea
    EastChinaSea,
    /// Sea of Japan
    SeaOfJapan,
    /// Persian Gulf
    PersianGulf,
    /// Red Sea
    RedSea,
    /// Caribbean Sea
    Caribbean,
    /// Gulf of Mexico
    GulfOfMexico,
    /// Norwegian Sea
    NorwegianSea,
    /// Barents Sea
    BarentsSea,
    /// Bering Sea
    BeringSea,
    /// Sea of Okhotsk
    SeaOfOkhotsk,
    /// Yellow Sea
    YellowSea,
    /// Java Sea
    JavaSea,
    /// Andaman Sea
    AndamanSea,
    /// Bay of Bengal
    BayOfBengal,
    /// Arabian Sea
    ArabianSea,
    /// Other location
    Other(String),
}

impl Location {
    /// Returns the typical water temperature range in Celsius
    pub fn temperature_range_celsius(&self) -> (f64, f64) {
        match self {
            Location::Arctic => (-2.0, 5.0),
            Location::NorthAtlantic => (4.0, 18.0),
            Location::SouthAtlantic => (5.0, 20.0),
            Location::NorthPacific => (4.0, 20.0),
            Location::SouthPacific => (5.0, 25.0),
            Location::IndianOcean => (15.0, 28.0),
            Location::Mediterranean => (12.0, 28.0),
            Location::BalticSea => (4.0, 17.0),
            Location::BlackSea => (8.0, 24.0),
            Location::SouthChinaSea => (23.0, 29.0),
            Location::EastChinaSea => (15.0, 28.0),
            Location::SeaOfJapan => (10.0, 25.0),
            Location::PersianGulf => (20.0, 33.0),
            Location::RedSea => (22.0, 30.0),
            Location::Caribbean => (25.0, 29.0),
            Location::GulfOfMexico => (23.0, 30.0),
            Location::NorwegianSea => (2.0, 10.0),
            Location::BarentsSea => (0.0, 8.0),
            Location::BeringSea => (0.0, 10.0),
            Location::SeaOfOkhotsk => (0.0, 15.0),
            Location::YellowSea => (10.0, 25.0),
            Location::JavaSea => (27.0, 30.0),
            Location::AndamanSea => (26.0, 30.0),
            Location::BayOfBengal => (25.0, 29.0),
            Location::ArabianSea => (23.0, 28.0),
            Location::Other(_) => (5.0, 25.0), // Default range
        }
    }
    
    /// Returns the typical salinity in parts per thousand (‰)
    pub fn typical_salinity(&self) -> f64 {
        match self {
            Location::BalticSea => 8.0,  // Very low salinity
            Location::BlackSea => 18.0,
            Location::Arctic => 30.0,
            Location::PersianGulf => 40.0, // Very high salinity
            Location::RedSea => 40.0,     // Very high salinity
            _ => 35.0,  // Average ocean salinity
        }
    }
    
    /// Returns the average depth in meters
    pub fn average_depth_meters(&self) -> f64 {
        match self {
            Location::Arctic => 1205.0,
            Location::NorthAtlantic => 3646.0,
            Location::SouthAtlantic => 3736.0,
            Location::NorthPacific => 4028.0,
            Location::SouthPacific => 4188.0,
            Location::IndianOcean => 3741.0,
            Location::Mediterranean => 1500.0,
            Location::BalticSea => 55.0,
            Location::BlackSea => 1253.0,
            Location::SouthChinaSea => 1212.0,
            Location::EastChinaSea => 370.0,
            Location::SeaOfJapan => 1350.0,
            Location::PersianGulf => 50.0,
            Location::RedSea => 490.0,
            Location::Caribbean => 2200.0,
            Location::GulfOfMexico => 1615.0,
            Location::NorwegianSea => 1700.0,
            Location::BarentsSea => 230.0,
            Location::BeringSea => 1547.0,
            Location::SeaOfOkhotsk => 838.0,
            Location::YellowSea => 44.0,
            Location::JavaSea => 46.0,
            Location::AndamanSea => 1096.0,
            Location::BayOfBengal => 2600.0,
            Location::ArabianSea => 2734.0,
            Location::Other(_) => 2000.0, // Default average depth
        }
    }
    
    /// Returns the maximum depth in meters
    pub fn maximum_depth_meters(&self) -> f64 {
        match self {
            Location::Arctic => 5450.0,
            Location::NorthAtlantic => 8376.0,
            Location::SouthAtlantic => 8240.0,
            Location::NorthPacific => 10911.0, // Mariana Trench
            Location::SouthPacific => 10800.0,
            Location::IndianOcean => 7906.0,
            Location::Mediterranean => 5267.0,
            Location::BalticSea => 459.0,
            Location::BlackSea => 2212.0,
            Location::SouthChinaSea => 5559.0,
            Location::EastChinaSea => 2719.0,
            Location::SeaOfJapan => 3742.0,
            Location::PersianGulf => 90.0,
            Location::RedSea => 2211.0,
            Location::Caribbean => 7686.0,
            Location::GulfOfMexico => 4384.0,
            Location::NorwegianSea => 3970.0,
            Location::BarentsSea => 600.0,
            Location::BeringSea => 4773.0,
            Location::SeaOfOkhotsk => 3372.0,
            Location::YellowSea => 152.0,
            Location::JavaSea => 1272.0,
            Location::AndamanSea => 4400.0,
            Location::BayOfBengal => 4694.0,
            Location::ArabianSea => 4652.0,
            Location::Other(_) => 4000.0, // Default max depth
        }
    }
    
    /// Returns whether this location is typically covered by ice during winter
    pub fn has_ice_coverage(&self) -> bool {
        matches!(
            self,
            Location::Arctic 
            | Location::BalticSea 
            | Location::BarentsSea 
            | Location::BeringSea 
            | Location::SeaOfOkhotsk
        )
    }
    
    /// Returns the average sound velocity in meters per second
    pub fn average_sound_velocity(&self) -> f64 {
        // Sound velocity is primarily affected by temperature, salinity, and pressure
        // This is a simplified model
        let (min_temp, max_temp) = self.temperature_range_celsius();
        let avg_temp = (min_temp + max_temp) / 2.0;
        let salinity = self.typical_salinity();
        
        // Simplified formula: v = 1449.2 + 4.6*T - 0.055*T^2 + 0.00029*T^3 + (1.34 - 0.01*T)*(S - 35) + 0.016*D
        // Where T is temperature in C, S is salinity in ppt, and D is depth in meters
        // We'll use 50m as a default depth for this calculation
        let depth = 50.0;
        
        1449.2 + 4.6 * avg_temp - 0.055 * avg_temp.powi(2) + 0.00029 * avg_temp.powi(3) 
            + (1.34 - 0.01 * avg_temp) * (salinity - 35.0) + 0.016 * depth
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    
    #[test]
    fn test_location_properties() {
        let location = Location::NorthAtlantic;
        let (min_temp, max_temp) = location.temperature_range_celsius();
        
        assert!(min_temp < max_temp);
        assert!(location.typical_salinity() > 0.0);
        assert!(location.average_depth_meters() > 0.0);
        assert!(location.maximum_depth_meters() > location.average_depth_meters());
        assert!(!location.has_ice_coverage());
        
        let arctic = Location::Arctic;
        assert!(arctic.has_ice_coverage());
        
        assert!(location.average_sound_velocity() > 1400.0 && location.average_sound_velocity() < 1600.0);
    }
} 