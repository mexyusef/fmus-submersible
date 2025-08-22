//! Country definitions and related information.

use serde::{Serialize, Deserialize};
use strum_macros::{Display, EnumString, EnumIter};

/// Countries that operate underwater vessels
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize, Display, EnumString, EnumIter)]
pub enum Country {
    /// United States of America
    UnitedStates,
    /// Russian Federation
    Russia,
    /// People's Republic of China
    China,
    /// United Kingdom
    UnitedKingdom,
    /// French Republic
    France,
    /// India
    India,
    /// Japan
    Japan,
    /// Federal Republic of Germany
    Germany,
    /// Republic of Korea (South Korea)
    SouthKorea,
    /// Democratic People's Republic of Korea (North Korea)
    NorthKorea,
    /// Australia
    Australia,
    /// State of Israel
    Israel,
    /// Islamic Republic of Iran
    Iran,
    /// Republic of Italy
    Italy,
    /// Kingdom of Sweden
    Sweden,
    /// Kingdom of Norway
    Norway,
    /// Kingdom of Spain
    Spain,
    /// Republic of Turkey
    Turkey,
    /// Republic of Singapore
    Singapore,
    /// Taiwan
    Taiwan,
    /// Federative Republic of Brazil
    Brazil,
    /// Argentine Republic
    Argentina,
    /// Islamic Republic of Pakistan
    Pakistan,
    /// Other country not listed
    Other,
}

impl Country {
    /// Returns whether the country is a NATO member
    pub fn is_nato(&self) -> bool {
        matches!(
            self,
            Country::UnitedStates 
            | Country::UnitedKingdom 
            | Country::France 
            | Country::Germany 
            | Country::Italy 
            | Country::Norway 
            | Country::Spain 
            | Country::Turkey
        )
    }
    
    /// Returns whether the country has nuclear submarines
    pub fn has_nuclear_submarines(&self) -> bool {
        matches!(
            self,
            Country::UnitedStates 
            | Country::Russia 
            | Country::China 
            | Country::UnitedKingdom 
            | Country::France 
            | Country::India
        )
    }
    
    /// Returns whether the country has ballistic missile submarines
    pub fn has_ballistic_missile_submarines(&self) -> bool {
        matches!(
            self,
            Country::UnitedStates 
            | Country::Russia 
            | Country::China 
            | Country::UnitedKingdom 
            | Country::France 
            | Country::India
            | Country::NorthKorea
        )
    }
    
    /// Returns the standard prefix for military vessels from this country
    pub fn vessel_prefix(&self) -> &'static str {
        match self {
            Country::UnitedStates => "USS",
            Country::Russia => "", // Russian vessels generally don't use prefixes
            Country::UnitedKingdom => "HMS",
            Country::France => "FS",
            Country::Germany => "FGS",
            Country::Australia => "HMAS",
            Country::Israel => "INS",
            Country::India => "INS",
            Country::Italy => "ITS",
            Country::Japan => "JDS",
            Country::SouthKorea => "ROKS",
            _ => "",
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    
    #[test]
    fn test_country_properties() {
        assert!(Country::UnitedStates.is_nato());
        assert!(!Country::Russia.is_nato());
        
        assert!(Country::UnitedStates.has_nuclear_submarines());
        assert!(!Country::Australia.has_nuclear_submarines());
        
        assert!(Country::UnitedStates.has_ballistic_missile_submarines());
        assert!(!Country::Australia.has_ballistic_missile_submarines());
        
        assert_eq!(Country::UnitedStates.vessel_prefix(), "USS");
        assert_eq!(Country::UnitedKingdom.vessel_prefix(), "HMS");
    }
} 