#[derive(Clone, Debug, PartialEq)]
pub enum DomainMode {
    HalfSdLeft,
    HalfSdFull,
    HalfSdRight,
    FullSdLeft,
    FullSdFull,
    FullSdRight,
    Custom { min: f64, max: f64 },
}

pub const SD: f64 = 2.0 * std::f64::consts::PI * std::f64::consts::PI * std::f64::consts::PI;

pub fn domain_to_window(mode: &DomainMode) -> (f64, f64) {
    let sd = SD;
    match mode {
        DomainMode::HalfSdLeft => (-sd * 0.5, 0.0),
        DomainMode::HalfSdFull => (-sd * 0.5, sd * 0.5),
        DomainMode::HalfSdRight => (0.0, sd * 0.5),
        DomainMode::FullSdLeft => (-sd, 0.0),
        DomainMode::FullSdFull => (-sd, sd),
        DomainMode::FullSdRight => (0.0, sd),
        DomainMode::Custom { min, max } => (*min, *max),
    }
}
