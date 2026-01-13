//! UI constants shared across components (Task 48 spacing & clamp rules).
//! Deterministic; avoid runtime mutation.
pub const MIN_LEFT_PX: f64 = 360.0; // Left sidebar minimum width (updated for bottom dock)
pub const MAX_LEFT_FRACTION: f64 = 0.5; // Left sidebar cannot exceed 50% of container width
