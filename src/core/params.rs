use serde::{Serialize, Deserialize};

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Params {
    pub v: Vec<f64>,
    pub c: u32,
    pub y_alpha: f64,
    pub y_beta: f64,
    pub e_alpha: f64,
    pub e_beta: f64,
    pub r_bias_px: f64,
    pub r_scale_px: f64,
    pub theta_domain: f64,
}

pub fn build_params_from_v(v_values: &[f32], r_bias_px: f64, r_scale_px: f64) -> Params {
    Params {
        v: v_values.iter().map(|&x| x as f64).collect(),
        c: 1,
        y_alpha: 1.0,
        y_beta: 1.0,
        e_alpha: 1.0,
        e_beta: 1.0,
        r_bias_px,
        r_scale_px,
        theta_domain: crate::core::domain::SD,
    }
}
