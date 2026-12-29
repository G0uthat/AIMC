#![forbid(unsafe_code)]

pub const DEFAULT_SPEED: f32 = 1.0;
pub const MIN_SPEED: f32 = 0.25;
pub const MAX_SPEED: f32 = 3.0;
pub const MAX_PROMPT_CHARS: usize = 500;
pub const DEFAULT_PROMPT: &str =
    "Usa un tono amable y breve. Reconoce mi esfuerzo sin compararme con otras personas.";

pub mod streak;

#[derive(Debug, Clone, PartialEq)]
pub struct Preferences {
    pub pointer_speed: f32,
    pub show_streak: bool,
    pub reduced_motion: bool,
    pub encouragement_prompt: String,
}

impl Default for Preferences {
    fn default() -> Self {
        Self {
            pointer_speed: DEFAULT_SPEED,
            show_streak: true,
            reduced_motion: false,
            encouragement_prompt: DEFAULT_PROMPT.into(),
        }
    }
}

impl Preferences {
    pub fn is_valid(&self) -> bool {
        self.pointer_speed.is_finite()
            && (MIN_SPEED..=MAX_SPEED).contains(&self.pointer_speed)
            && self.encouragement_prompt.chars().count() <= MAX_PROMPT_CHARS
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn default_is_valid() {
        assert!(Preferences::default().is_valid());
    }

    #[test]
    fn oversized_prompt_is_rejected() {
        let prefs = Preferences {
            encouragement_prompt: "a".repeat(MAX_PROMPT_CHARS + 1),
            ..Preferences::default()
        };
        assert!(!prefs.is_valid());
    }

    #[test]
    fn invalid_values_are_rejected() {
        for value in [f32::NAN, f32::INFINITY, 0.0, 4.0] {
            assert!(!Preferences {
                pointer_speed: value,
                ..Preferences::default()
            }
            .is_valid());
        }
    }
}
