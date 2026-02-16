// Centralized presets for image sizes used across components
pub const PRESETS: &'static [u32] = &[
    128, 256, 512, 768, 1024, 1400, 1920, 2560, 3840, 4096, 5120, 5600,
];

#[cfg(test)]
mod tests {
    use super::PRESETS;

    #[test]
    fn presets_sorted() {
        assert!(PRESETS.windows(2).all(|w| w[0] < w[1]));
    }
}
