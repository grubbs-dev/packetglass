use serde::Serialize;
#[derive(Clone, Debug, Serialize)]
pub struct Capability {
    pub basic: bool,
    pub enhanced: bool,
    pub detail: String,
}
impl Capability {
    pub fn detect(disabled: bool) -> Self {
        if disabled {
            Self {
                basic: true,
                enhanced: false,
                detail: "enhanced capture disabled by --no-capture".into(),
            }
        } else {
            Self { basic: true, enhanced: false, detail: "basic mode: /proc and /sys collection; enhanced packet capture unavailable in v0.1".into() }
        }
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn no_capture_is_an_explicit_fallback() {
        let c = Capability::detect(true);
        assert!(c.basic);
        assert!(!c.enhanced);
        assert!(c.detail.contains("disabled"));
    }
}
