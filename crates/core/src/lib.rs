#![forbid(unsafe_code)]

pub const DEFAULT_SPEED: f32 = 1.0;
pub const MIN_SPEED: f32 = 0.25;
pub const MAX_SPEED: f32 = 3.0;
pub const MAX_PROMPT_CHARS: usize = 500;
pub const DEFAULT_PROMPT: &str =
    "Usa un tono amable y breve. Reconoce mi esfuerzo sin compararme con otras personas.";

pub mod streak;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum GalleryQuality {
    Low,
    #[default]
    Medium,
    High,
}

impl GalleryQuality {
    pub const ALL: [Self; 3] = [Self::Low, Self::Medium, Self::High];

    pub fn key(self) -> &'static str {
        match self {
            Self::Low => "low",
            Self::Medium => "medium",
            Self::High => "high",
        }
    }

    pub fn from_key(key: &str) -> Option<Self> {
        Self::ALL.into_iter().find(|quality| quality.key() == key)
    }

    pub fn label(self) -> &'static str {
        match self {
            Self::Low => "Baja",
            Self::Medium => "Media",
            Self::High => "Alta",
        }
    }

    pub fn size(self) -> [usize; 2] {
        match self {
            Self::Low => [320, 200],
            Self::Medium => [480, 300],
            Self::High => [720, 450],
        }
    }
}

#[derive(Debug, Clone, PartialEq)]
pub struct Preferences {
    pub pointer_speed: f32,
    pub show_streak: bool,
    pub reduced_motion: bool,
    pub gallery_quality: GalleryQuality,
    pub encouragement_prompt: String,
}

impl Default for Preferences {
    fn default() -> Self {
        Self {
            pointer_speed: DEFAULT_SPEED,
            show_streak: true,
            reduced_motion: false,
            gallery_quality: GalleryQuality::default(),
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
    fn gallery_quality_keys_round_trip() {
        for quality in GalleryQuality::ALL {
            assert_eq!(GalleryQuality::from_key(quality.key()), Some(quality));
        }
        assert_eq!(GalleryQuality::from_key("unknown"), None);
        assert_eq!(GalleryQuality::default(), GalleryQuality::Medium);
    }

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
