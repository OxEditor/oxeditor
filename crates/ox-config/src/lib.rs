#![forbid(unsafe_code)]

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct EditorSettings {
    pub theme: String,
    pub font_family: String,
    pub font_size: f32,
    pub tab_width: u8,
    pub word_wrap: bool,
    pub show_line_numbers: bool,
    pub restore_workspace: bool,
    pub max_undo_bytes: u64,
}

impl Default for EditorSettings {
    fn default() -> Self {
        Self {
            theme: "OxEditor Light".into(),
            font_family: "monospace".into(),
            font_size: 14.0,
            tab_width: 4,
            word_wrap: false,
            show_line_numbers: true,
            restore_workspace: true,
            max_undo_bytes: 16 * 1024 * 1024,
        }
    }
}

impl EditorSettings {
    pub fn parse(input: &str) -> Result<Self, ConfigError> {
        let settings: Self = toml::from_str(input)?;
        settings.validate()?;
        Ok(settings)
    }

    pub fn validate(&self) -> Result<(), ConfigError> {
        if !self.font_size.is_finite() || !(8.0..=72.0).contains(&self.font_size) {
            return Err(ConfigError::InvalidFontSize(self.font_size));
        }
        if self.tab_width == 0 || self.tab_width > 32 {
            return Err(ConfigError::InvalidTabWidth(self.tab_width));
        }
        if self.max_undo_bytes == 0 {
            return Err(ConfigError::InvalidUndoLimit);
        }
        Ok(())
    }
}

#[derive(Debug, thiserror::Error)]
pub enum ConfigError {
    #[error("invalid TOML configuration: {0}")]
    Toml(#[from] toml::de::Error),
    #[error("font size must be between 8 and 72 points, got {0}")]
    InvalidFontSize(f32),
    #[error("tab width must be between 1 and 32, got {0}")]
    InvalidTabWidth(u8),
    #[error("undo limit must be greater than zero")]
    InvalidUndoLimit,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn defaults_are_valid() {
        assert!(EditorSettings::default().validate().is_ok());
    }

    #[test]
    fn parses_partial_configuration() {
        let settings =
            EditorSettings::parse("theme = \"OxEditor Dark\"\nfont_size = 16.0\n").unwrap();
        assert_eq!(settings.theme, "OxEditor Dark");
        assert_eq!(settings.tab_width, 4);
    }

    #[test]
    fn rejects_invalid_values_and_unknown_fields() {
        assert!(EditorSettings::parse("font_size = 0.0").is_err());
        assert!(EditorSettings::parse("tab_width = 0").is_err());
        assert!(EditorSettings::parse("unknown = true").is_err());
    }
}
