use std::path::PathBuf;

use crate::game::{Config, sanitize_custom};
use crate::stats::{Record, Stats};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Options {
    pub question_marks: bool,
    pub animations: bool,
    pub tips: bool,
}

impl Default for Options {
    fn default() -> Self {
        Self {
            question_marks: true,
            animations: true,
            tips: true,
        }
    }
}

pub const DEFAULT_CUSTOM: Config = Config {
    width: 16,
    height: 16,
    mines: 40,
};

/// Everything that survives between runs: statistics, options and the last
/// custom board.
#[derive(Debug, Clone, PartialEq)]
pub struct Persisted {
    pub stats: Stats,
    pub options: Options,
    pub custom: Config,
}

impl Default for Persisted {
    fn default() -> Self {
        Self {
            stats: Stats::default(),
            options: Options::default(),
            custom: DEFAULT_CUSTOM,
        }
    }
}

const PRESET_KEYS: [&str; 3] = ["beginner", "intermediate", "expert"];

impl Persisted {
    pub fn load() -> Self {
        let Some(path) = state_path() else {
            return Self::default();
        };
        match std::fs::read_to_string(path) {
            Ok(text) => Self::parse(&text),
            Err(_) => Self::default(),
        }
    }

    pub fn save(&self) {
        let Some(path) = state_path() else {
            return;
        };
        if let Some(dir) = path.parent() {
            let _ = std::fs::create_dir_all(dir);
        }
        let _ = std::fs::write(path, self.serialize());
    }

    pub fn parse(text: &str) -> Self {
        let mut result = Self::default();

        for line in text.lines() {
            let line = line.trim();
            if line.is_empty() || line.starts_with('#') {
                continue;
            }
            let Some((key, value)) = line.split_once('=') else {
                continue;
            };
            let key = key.trim();
            let value = value.trim();

            if key == "option.question_marks" {
                if let Some(v) = parse_bool(value) {
                    result.options.question_marks = v;
                }
            } else if key == "option.animations" {
                if let Some(v) = parse_bool(value) {
                    result.options.animations = v;
                }
            } else if key == "option.tips" {
                if let Some(v) = parse_bool(value) {
                    result.options.tips = v;
                }
            } else if key == "custom.width" {
                if let Ok(v) = value.parse() {
                    result.custom.width = v;
                }
            } else if key == "custom.height" {
                if let Ok(v) = value.parse() {
                    result.custom.height = v;
                }
            } else if key == "custom.mines" {
                if let Ok(v) = value.parse() {
                    result.custom.mines = v;
                }
            } else if let Some(rest) = key.strip_prefix("stats.") {
                if let Some((preset, field)) = rest.split_once('.') {
                    if let Some(index) = PRESET_KEYS.iter().position(|&k| k == preset) {
                        let record = &mut result.stats.records[index];
                        apply_record_field(record, field, value);
                    }
                }
            }
        }

        result.custom = sanitize_custom(result.custom);
        result
    }

    pub fn serialize(&self) -> String {
        let mut out = String::from("version=1\n");

        for (index, preset) in PRESET_KEYS.iter().enumerate() {
            let record = &self.stats.records[index];
            out.push_str(&format!("stats.{preset}.played={}\n", record.played));
            out.push_str(&format!("stats.{preset}.won={}\n", record.won));
            out.push_str(&format!(
                "stats.{preset}.best_time={}\n",
                record
                    .best_time
                    .map(|t| t.to_string())
                    .unwrap_or_else(|| "none".to_string())
            ));
            out.push_str(&format!(
                "stats.{preset}.current_streak={}\n",
                record.current_streak
            ));
            out.push_str(&format!(
                "stats.{preset}.best_streak={}\n",
                record.best_streak
            ));
        }

        out.push_str(&format!(
            "option.question_marks={}\n",
            self.options.question_marks as u8
        ));
        out.push_str(&format!(
            "option.animations={}\n",
            self.options.animations as u8
        ));
        out.push_str(&format!("option.tips={}\n", self.options.tips as u8));

        out.push_str(&format!("custom.width={}\n", self.custom.width));
        out.push_str(&format!("custom.height={}\n", self.custom.height));
        out.push_str(&format!("custom.mines={}\n", self.custom.mines));

        out
    }
}

fn parse_bool(value: &str) -> Option<bool> {
    match value {
        "1" | "true" | "yes" => Some(true),
        "0" | "false" | "no" => Some(false),
        _ => None,
    }
}

fn apply_record_field(record: &mut Record, field: &str, value: &str) {
    match field {
        "played" => {
            if let Ok(v) = value.parse() {
                record.played = v;
            }
        }
        "won" => {
            if let Ok(v) = value.parse() {
                record.won = v;
            }
        }
        "best_time" => {
            record.best_time = if value == "none" {
                None
            } else {
                value.parse().ok()
            };
        }
        "current_streak" => {
            if let Ok(v) = value.parse() {
                record.current_streak = v;
            }
        }
        "best_streak" => {
            if let Ok(v) = value.parse() {
                record.best_streak = v;
            }
        }
        _ => {}
    }
}

fn state_path() -> Option<PathBuf> {
    state_dir().map(|dir| dir.join("state.txt"))
}

fn state_dir() -> Option<PathBuf> {
    #[cfg(target_os = "windows")]
    {
        return std::env::var_os("APPDATA")
            .filter(|value| !value.is_empty())
            .map(|base| PathBuf::from(base).join("icesweep"));
    }

    #[cfg(target_os = "macos")]
    {
        return std::env::var_os("HOME")
            .filter(|value| !value.is_empty())
            .map(|base| {
                PathBuf::from(base)
                    .join("Library")
                    .join("Application Support")
                    .join("icesweep")
            });
    }

    #[cfg(all(unix, not(target_os = "macos")))]
    {
        if let Some(xdg) = std::env::var_os("XDG_DATA_HOME") {
            if !xdg.is_empty() {
                return Some(PathBuf::from(xdg).join("icesweep"));
            }
        }
        return std::env::var_os("HOME")
            .filter(|value| !value.is_empty())
            .map(|base| {
                PathBuf::from(base)
                    .join(".local")
                    .join("share")
                    .join("icesweep")
            });
    }

    #[cfg(not(any(unix, windows)))]
    {
        None
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn round_trip_preserves_everything() {
        let mut original = Persisted::default();
        original.stats.records[0] = Record {
            played: 12,
            won: 5,
            best_time: Some(23),
            current_streak: 2,
            best_streak: 3,
        };
        original.stats.records[2].record_loss();
        original.options.question_marks = false;
        original.options.animations = false;
        original.options.tips = false;
        original.custom = Config {
            width: 20,
            height: 12,
            mines: 55,
        };

        let text = original.serialize();
        let parsed = Persisted::parse(&text);
        assert_eq!(parsed, original);
    }

    #[test]
    fn missing_or_garbage_values_fall_back_to_defaults() {
        let parsed = Persisted::parse(
            "version=1\n\
             stats.beginner.played=not-a-number\n\
             stats.beginner.best_time=none\n\
             stats.unknown.won=5\n\
             option.question_marks=false\n\
             custom.width=1000\n\
             custom.height=1000\n\
             custom.mines=9999\n\
             garbage line without equals\n",
        );

        assert_eq!(parsed.stats.records[0].played, 0);
        assert_eq!(parsed.stats.records[0].best_time, None);
        assert!(!parsed.options.question_marks);
        assert!(parsed.options.animations);
        let custom = parsed.custom;
        assert_eq!(custom.width, 30);
        assert_eq!(custom.height, 24);
        assert_eq!(custom.mines, crate::game::max_mines(30, 24));
    }
}
