//! Effect registry — lookup by name.

use crate::effect::{builtin_effects, Effect};
use crate::TtfxError;

/// All registered effects.
pub fn all_effects() -> Vec<Box<dyn Effect>> {
    builtin_effects()
}

/// Find an effect by name (case-insensitive).
pub fn find_effect(name: &str) -> Result<Box<dyn Effect>, TtfxError> {
    let lower = name.to_lowercase();
    for e in all_effects() {
        if e.name().eq_ignore_ascii_case(&lower) {
            return Ok(e);
        }
    }
    Err(TtfxError::UnknownEffect(name.to_string()))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_find_effect() {
        let e = find_effect("matrix").unwrap();
        assert_eq!(e.name(), "matrix");
        assert!(find_effect("nonexistent").is_err());
    }

    #[test]
    fn test_all_effects_listed() {
        let names: Vec<&str> = all_effects().iter().map(|e| e.name()).collect();
        assert!(names.contains(&"typewriter"));
        assert!(names.contains(&"beams"));
    }
}
