
use serde::Deserialize;

#[derive(Debug, Deserialize)]
pub struct Telemetry {
    pub schema_version: u8,
    pub pump_id: String,
    pub boot_id: String,
    pub seq: u64,
    pub state: String,
    pub vib_rms_g: [f32; 3],
    pub current_rms_a: f32,
    pub temp_c: f32,
    pub quality: String,
}
