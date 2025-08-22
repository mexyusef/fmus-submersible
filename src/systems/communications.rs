//! Communication systems for underwater vessels.
//!
//! This module defines the various communication systems used by underwater vessels,
//! including radio, acoustic, satellite, and data link systems.

use serde::{Serialize, Deserialize};
use strum_macros::{Display, EnumString};

/// Complete communication system for a vessel
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct CommunicationSystem {
    /// Radio communication systems
    pub radio_systems: Vec<RadioSystem>,
    
    /// Acoustic communication systems
    pub acoustic_systems: Vec<AcousticCommunication>,
    
    /// Satellite communication systems
    pub satellite_systems: Option<Vec<SatelliteSystem>>,
    
    /// Data link systems
    pub data_links: Vec<DataLink>,
    
    /// Emergency communication systems
    pub emergency_systems: Vec<EmergencyComm>,
    
    /// Current communication status
    pub status: CommunicationStatus,
}

/// Radio communication system
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct RadioSystem {
    /// System designation
    pub designation: String,
    
    /// Radio type
    pub radio_type: RadioType,
    
    /// Operating frequency range in MHz
    pub frequency_range_mhz: FrequencyRange,
    
    /// Transmission power in watts
    pub power_watts: f64,
    
    /// Maximum range in kilometers
    pub max_range_km: f64,
    
    /// Encryption capability
    pub encryption: Option<EncryptionType>,
    
    /// Current status
    pub status: SystemStatus,
}

/// Types of radio systems
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, Display, EnumString)]
pub enum RadioType {
    /// Very High Frequency
    VHF,
    
    /// Ultra High Frequency
    UHF,
    
    /// High Frequency
    HF,
    
    /// Extremely Low Frequency
    ELF,
    
    /// Very Low Frequency
    VLF,
    
    /// Custom radio type
    Custom(String),
}

/// Frequency range specification
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct FrequencyRange {
    /// Minimum frequency
    pub min: f64,
    
    /// Maximum frequency
    pub max: f64,
}

/// Acoustic communication system
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct AcousticCommunication {
    /// System designation
    pub designation: String,
    
    /// Acoustic communication type
    pub comm_type: AcousticCommType,
    
    /// Operating frequency in Hz
    pub frequency_hz: f64,
    
    /// Maximum range in meters
    pub max_range_m: f64,
    
    /// Data transmission rate in bits per second
    pub data_rate_bps: u32,
    
    /// Current status
    pub status: SystemStatus,
}

/// Types of acoustic communication
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, Display, EnumString)]
pub enum AcousticCommType {
    /// Underwater telephone
    UnderwaterTelephone,
    
    /// Acoustic modem
    AcousticModem,
    
    /// Sonar communication
    SonarComm,
    
    /// Emergency acoustic beacon
    EmergencyBeacon,
    
    /// Custom acoustic communication
    Custom(String),
}

/// Satellite communication system
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct SatelliteSystem {
    /// System designation
    pub designation: String,
    
    /// Satellite system type
    pub system_type: SatelliteType,
    
    /// Operating frequency band
    pub frequency_band: SatelliteFrequencyBand,
    
    /// Data transmission rate in Mbps
    pub data_rate_mbps: f64,
    
    /// Antenna type
    pub antenna_type: AntennaType,
    
    /// Encryption capability
    pub encryption: Option<EncryptionType>,
    
    /// Current status
    pub status: SystemStatus,
}

/// Types of satellite systems
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, Display, EnumString)]
pub enum SatelliteType {
    /// Military satellite communication
    MILSATCOM,
    
    /// Commercial satellite communication
    COMSATCOM,
    
    /// Global Positioning System
    GPS,
    
    /// Iridium satellite network
    Iridium,
    
    /// Custom satellite system
    Custom(String),
}

/// Satellite frequency bands
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, Display, EnumString)]
pub enum SatelliteFrequencyBand {
    /// L-band (1-2 GHz)
    LBand,
    
    /// S-band (2-4 GHz)
    SBand,
    
    /// C-band (4-8 GHz)
    CBand,
    
    /// X-band (8-12 GHz)
    XBand,
    
    /// Ku-band (12-18 GHz)
    KuBand,
    
    /// Ka-band (26.5-40 GHz)
    KaBand,
}

/// Antenna types
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, Display, EnumString)]
pub enum AntennaType {
    /// Fixed antenna
    Fixed,
    
    /// Retractable antenna
    Retractable,
    
    /// Phased array antenna
    PhasedArray,
    
    /// Dish antenna
    Dish,
    
    /// Custom antenna type
    Custom(String),
}

/// Data link systems
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct DataLink {
    /// Data link designation
    pub designation: String,
    
    /// Data link type
    pub link_type: DataLinkType,
    
    /// Data transmission rate in Mbps
    pub data_rate_mbps: f64,
    
    /// Maximum range in kilometers
    pub max_range_km: f64,
    
    /// Encryption capability
    pub encryption: Option<EncryptionType>,
    
    /// Network capability
    pub network_capable: bool,
    
    /// Current status
    pub status: SystemStatus,
}

/// Types of data links
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, Display, EnumString)]
pub enum DataLinkType {
    /// Link 11 (TADIL-A)
    Link11,
    
    /// Link 16 (TADIL-J)
    Link16,
    
    /// Link 22 (NILE)
    Link22,
    
    /// Common Data Link (CDL)
    CommonDataLink,
    
    /// Tactical Data Link
    TacticalDataLink,
    
    /// Custom data link
    Custom(String),
}

/// Emergency communication systems
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct EmergencyComm {
    /// System designation
    pub designation: String,
    
    /// Emergency communication type
    pub comm_type: EmergencyCommType,
    
    /// Activation method
    pub activation: ActivationMethod,
    
    /// Battery life in hours
    pub battery_life_hours: f64,
    
    /// Transmission range in kilometers
    pub range_km: f64,
    
    /// Current status
    pub status: SystemStatus,
}

/// Types of emergency communication
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, Display, EnumString)]
pub enum EmergencyCommType {
    /// Emergency Position Indicating Radio Beacon
    EPIRB,
    
    /// Personal Locator Beacon
    PLB,
    
    /// Emergency Locator Transmitter
    ELT,
    
    /// Submarine Emergency Communication Buoy
    SECB,
    
    /// Custom emergency communication
    Custom(String),
}

/// Activation methods for emergency systems
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, Display, EnumString)]
pub enum ActivationMethod {
    /// Manual activation
    Manual,
    
    /// Automatic activation on water contact
    WaterActivated,
    
    /// Automatic activation on impact
    ImpactActivated,
    
    /// Remote activation
    RemoteActivated,
    
    /// Custom activation method
    Custom(String),
}

/// Encryption types
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, Display, EnumString)]
pub enum EncryptionType {
    /// Advanced Encryption Standard
    AES,
    
    /// Data Encryption Standard
    DES,
    
    /// Triple DES
    TripleDES,
    
    /// RSA encryption
    RSA,
    
    /// Elliptic Curve Cryptography
    ECC,
    
    /// Military-grade encryption
    MilitaryGrade,
    
    /// Custom encryption
    Custom(String),
}

/// System operational status
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize, Display, EnumString)]
pub enum SystemStatus {
    /// System is operational
    Operational,
    
    /// System is in standby mode
    Standby,
    
    /// System is transmitting
    Transmitting,
    
    /// System is receiving
    Receiving,
    
    /// System is offline for maintenance
    Maintenance,
    
    /// System has failed
    Failed,
}

/// Overall communication system status
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize, Display, EnumString)]
pub enum CommunicationStatus {
    /// All systems operational
    FullyOperational,
    
    /// Partial communication capability
    PartialCapability,
    
    /// Emergency communications only
    EmergencyOnly,
    
    /// Communication blackout
    Blackout,
    
    /// Radio silence (intentional)
    RadioSilence,
}

impl CommunicationSystem {
    /// Create a basic communication system
    pub fn basic() -> Self {
        Self {
            radio_systems: vec![
                RadioSystem::vhf("AN/WRC-1", 30.0, 300.0, 100.0, 50.0),
                RadioSystem::hf("AN/WSC-3", 2.0, 30.0, 1000.0, 500.0),
            ],
            acoustic_systems: vec![
                AcousticCommunication::underwater_telephone("UQC-2", 8000.0, 5000.0, 1200),
            ],
            satellite_systems: Some(vec![
                SatelliteSystem::gps("AN/PSN-11", SatelliteFrequencyBand::LBand),
            ]),
            data_links: vec![
                DataLink::link16("MIDS-LVT", 1.0, 300.0),
            ],
            emergency_systems: vec![
                EmergencyComm::epirb("EPIRB-406", 24.0, 2000.0),
            ],
            status: CommunicationStatus::FullyOperational,
        }
    }
    
    /// Get operational radio systems
    pub fn operational_radios(&self) -> Vec<&RadioSystem> {
        self.radio_systems.iter()
            .filter(|radio| radio.status == SystemStatus::Operational)
            .collect()
    }
    
    /// Check if emergency communications are available
    pub fn has_emergency_comms(&self) -> bool {
        self.emergency_systems.iter()
            .any(|sys| sys.status == SystemStatus::Operational)
    }
    
    /// Get maximum communication range
    pub fn max_communication_range_km(&self) -> f64 {
        let radio_max = self.radio_systems.iter()
            .filter(|r| r.status == SystemStatus::Operational)
            .map(|r| r.max_range_km)
            .fold(0.0, f64::max);
            
        let sat_range = if self.satellite_systems.is_some() { f64::INFINITY } else { 0.0 };
        
        radio_max.max(sat_range)
    }
}

impl RadioSystem {
    /// Create a VHF radio system
    pub fn vhf(designation: &str, min_freq: f64, max_freq: f64, power_watts: f64, range_km: f64) -> Self {
        Self {
            designation: designation.to_string(),
            radio_type: RadioType::VHF,
            frequency_range_mhz: FrequencyRange { min: min_freq, max: max_freq },
            power_watts,
            max_range_km: range_km,
            encryption: Some(EncryptionType::AES),
            status: SystemStatus::Operational,
        }
    }
    
    /// Create an HF radio system
    pub fn hf(designation: &str, min_freq: f64, max_freq: f64, power_watts: f64, range_km: f64) -> Self {
        Self {
            designation: designation.to_string(),
            radio_type: RadioType::HF,
            frequency_range_mhz: FrequencyRange { min: min_freq, max: max_freq },
            power_watts,
            max_range_km: range_km,
            encryption: Some(EncryptionType::MilitaryGrade),
            status: SystemStatus::Operational,
        }
    }
}

impl AcousticCommunication {
    /// Create an underwater telephone system
    pub fn underwater_telephone(designation: &str, frequency_hz: f64, range_m: f64, data_rate_bps: u32) -> Self {
        Self {
            designation: designation.to_string(),
            comm_type: AcousticCommType::UnderwaterTelephone,
            frequency_hz,
            max_range_m: range_m,
            data_rate_bps,
            status: SystemStatus::Operational,
        }
    }
}

impl SatelliteSystem {
    /// Create a GPS system
    pub fn gps(designation: &str, frequency_band: SatelliteFrequencyBand) -> Self {
        Self {
            designation: designation.to_string(),
            system_type: SatelliteType::GPS,
            frequency_band,
            data_rate_mbps: 0.05, // GPS data rate
            antenna_type: AntennaType::Fixed,
            encryption: Some(EncryptionType::MilitaryGrade),
            status: SystemStatus::Operational,
        }
    }
}

impl DataLink {
    /// Create a Link 16 data link
    pub fn link16(designation: &str, data_rate_mbps: f64, range_km: f64) -> Self {
        Self {
            designation: designation.to_string(),
            link_type: DataLinkType::Link16,
            data_rate_mbps,
            max_range_km: range_km,
            encryption: Some(EncryptionType::MilitaryGrade),
            network_capable: true,
            status: SystemStatus::Operational,
        }
    }
}

impl EmergencyComm {
    /// Create an EPIRB system
    pub fn epirb(designation: &str, battery_life_hours: f64, range_km: f64) -> Self {
        Self {
            designation: designation.to_string(),
            comm_type: EmergencyCommType::EPIRB,
            activation: ActivationMethod::WaterActivated,
            battery_life_hours,
            range_km,
            status: SystemStatus::Standby,
        }
    }
}

impl Default for CommunicationSystem {
    fn default() -> Self {
        Self::basic()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    
    #[test]
    fn test_communication_system_creation() {
        let comms = CommunicationSystem::basic();
        assert!(!comms.radio_systems.is_empty());
        assert!(!comms.acoustic_systems.is_empty());
        assert!(comms.satellite_systems.is_some());
    }
    
    #[test]
    fn test_operational_radios() {
        let comms = CommunicationSystem::basic();
        let operational = comms.operational_radios();
        assert!(!operational.is_empty());
    }
    
    #[test]
    fn test_emergency_communications() {
        let comms = CommunicationSystem::basic();
        assert!(comms.has_emergency_comms());
    }
    
    #[test]
    fn test_max_range_calculation() {
        let comms = CommunicationSystem::basic();
        let max_range = comms.max_communication_range_km();
        assert!(max_range > 0.0);
    }
}
