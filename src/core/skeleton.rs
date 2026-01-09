#[derive(Clone, Debug, PartialEq)]
pub struct StructuralSkeleton {
    pub b: Vec<bool>,
    pub c: u32,
    pub y_alpha: f64,
    pub y_beta: f64,
    pub e_alpha: f64,
    pub e_beta: f64,
}

impl StructuralSkeleton {
    pub fn new(b: Vec<bool>, c: u32, y_alpha: f64, y_beta: f64, e_alpha: f64, e_beta: f64) -> Self {
        Self { b, c, y_alpha, y_beta, e_alpha, e_beta }
    }
    pub fn from_v(v: &[f32], c: u32, y_alpha: f64, y_beta: f64, e_alpha: f64, e_beta: f64) -> Self {
        let b: Vec<bool> = v.iter().map(|&x| x != 0.0).collect();
        Self { b, c, y_alpha, y_beta, e_alpha, e_beta }
    }
    pub fn unit_validator(&self) -> bool {
        fn in_unit(x: f64) -> bool { (0.0..1.0).contains(&x) }
        in_unit(self.y_alpha) && in_unit(self.y_beta) && in_unit(self.e_alpha) && in_unit(self.e_beta)
    }
    pub fn unit_rectifier(&self) -> Self {
        fn wrap(x: f64) -> f64 { if x.is_finite() { x.rem_euclid(1.0) } else { x } }
        Self { b: self.b.clone(), c: self.c, y_alpha: wrap(self.y_alpha), y_beta: wrap(self.y_beta), e_alpha: wrap(self.e_alpha), e_beta: wrap(self.e_beta) }
    }
}
