use serde::{Serialize, Deserialize};

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum Unit { Px, Inches }

pub type ThetaSlice = (f64, f64);

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Scope {
    pub cartesian_scale_x: f64,
    pub cartesian_scale_y: f64,
    pub cartesian_offset_x: f64,
    pub cartesian_offset_y: f64,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct View {
    pub r_bias: f64,
    pub r_scale: f64,
    pub slice: ThetaSlice,
    pub unit: Unit,
    pub scope: Option<Scope>,
}

impl View {
    pub fn px(r_bias: f64, r_scale: f64, theta_min: f64, theta_max: f64) -> Self {
        Self { r_bias, r_scale, slice: (theta_min, theta_max), unit: Unit::Px, scope: None }
    }
    pub fn inches(r_bias: f64, r_scale: f64, theta_min: f64, theta_max: f64) -> Self {
        Self { r_bias, r_scale, slice: (theta_min, theta_max), unit: Unit::Inches, scope: None }
    }
    pub fn to_px(&self, dpi: f64) -> Self {
        match self.unit {
            Unit::Px => self.clone(),
            Unit::Inches => {
                assert!(dpi > 0.0, "dpi must be > 0 for inches→pixels conversion");
                let (tmin, tmax) = self.slice;
                let mut v = Self::px(self.r_bias * dpi, self.r_scale * dpi, tmin, tmax);
                if let Some(s) = &self.scope {
                    v.scope = Some(Scope {
                        cartesian_scale_x: s.cartesian_scale_x * dpi,
                        cartesian_scale_y: s.cartesian_scale_y * dpi,
                        cartesian_offset_x: s.cartesian_offset_x * dpi,
                        cartesian_offset_y: s.cartesian_offset_y * dpi,
                    });
                }
                v
            }
        }
    }
}
