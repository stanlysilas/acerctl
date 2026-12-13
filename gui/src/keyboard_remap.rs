use std::fmt;
use std::path::PathBuf;
use std::time::{SystemTime, UNIX_EPOCH};

use serde::{Deserialize, Serialize};

use crate::keyboard_idle;

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub(crate) struct Settings {
    pub(crate) enabled: bool,
    pub(crate) source_key: u16,
    pub(crate) target_chord: String,
    pub(crate) disable_source: bool,
}

impl Default for Settings {
    fn default() -> Self {
        Self {
            enabled: false,
            source_key: 67,
            target_chord: "Ctrl+Shift+S".into(),
            disable_source: false,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) struct KeyChoice {
    pub(crate) label: &'static str,
    pub(crate) code: u16,
}

impl fmt::Display for KeyChoice {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str(self.label)
    }
}

const SOURCE_KEYS: &[KeyChoice] = &[
    KeyChoice {
        label: "A",
        code: 30,
    },
    KeyChoice {
        label: "B",
        code: 48,
    },
    KeyChoice {
        label: "C",
        code: 46,
    },
    KeyChoice {
        label: "D",
        code: 32,
    },
    KeyChoice {
        label: "E",
        code: 18,
    },
    KeyChoice {
        label: "F",
        code: 33,
    },
    KeyChoice {
        label: "G",
        code: 34,
    },
    KeyChoice {
        label: "H",
        code: 35,
    },
    KeyChoice {
        label: "I",
        code: 23,
    },
    KeyChoice {
        label: "J",
        code: 36,
    },
    KeyChoice {
        label: "K",
        code: 37,
    },
    KeyChoice {
        label: "L",
        code: 38,
    },
    KeyChoice {
        label: "M",
        code: 50,
    },
    KeyChoice {
        label: "N",
        code: 49,
    },
    KeyChoice {
        label: "O",
        code: 24,
    },
    KeyChoice {
        label: "P",
        code: 25,
    },
    KeyChoice {
        label: "Q",
        code: 16,
    },
    KeyChoice {
        label: "R",
        code: 19,
    },
    KeyChoice {
        label: "S",
        code: 31,
    },
    KeyChoice {
        label: "T",
        code: 20,
    },
    KeyChoice {
        label: "U",
        code: 22,
    },
    KeyChoice {
        label: "V",
        code: 47,
    },
    KeyChoice {
        label: "W",
        code: 17,
    },
    KeyChoice {
        label: "X",
        code: 45,
    },
    KeyChoice {
        label: "Y",
        code: 21,
    },
    KeyChoice {
        label: "Z",
        code: 44,
    },
    KeyChoice {
        label: "0",
        code: 11,
    },
    KeyChoice {
        label: "1",
        code: 2,
    },
    KeyChoice {
        label: "2",
        code: 3,
    },
    KeyChoice {
        label: "3",
        code: 4,
    },
    KeyChoice {
        label: "4",
        code: 5,
    },
    KeyChoice {
        label: "5",
        code: 6,
    },
    KeyChoice {
        label: "6",
        code: 7,
    },
    KeyChoice {
        label: "7",
        code: 8,
    },
    KeyChoice {
        label: "8",
        code: 9,
    },
    KeyChoice {
        label: "9",
        code: 10,
    },
    KeyChoice {
        label: "F1",
        code: 59,
    },
    KeyChoice {
        label: "F2",
        code: 60,
    },
    KeyChoice {
        label: "F3",
        code: 61,
    },
    KeyChoice {
        label: "F4",
        code: 62,
    },
    KeyChoice {
        label: "F5",
        code: 63,
    },
    KeyChoice {
        label: "F6",
        code: 64,
    },
    KeyChoice {
        label: "F7",
        code: 65,
    },
    KeyChoice {
        label: "F8",
        code: 66,
    },
    KeyChoice {
        label: "F9",
        code: 67,
    },
    KeyChoice {
        label: "F10",
        code: 68,
    },
    KeyChoice {
        label: "F11",
        code: 87,
    },
    KeyChoice {
        label: "F12",
        code: 88,
    },
    KeyChoice {
        label: "Caps Lock",
        code: 58,
    },
    KeyChoice {
        label: "Insert",
        code: 110,
    },
    KeyChoice {
        label: "Delete",
        code: 111,
    },
    KeyChoice {
        label: "Home",
        code: 102,
    },
    KeyChoice {
        label: "End",
        code: 107,
    },
    KeyChoice {
        label: "Page Up",
        code: 104,
    },
    KeyChoice {
        label: "Page Down",
        code: 109,
    },
];

pub(crate) fn source_keys() -> Vec<KeyChoice> {
    SOURCE_KEYS.to_vec()
}

pub(crate) fn source_key(code: u16) -> KeyChoice {
    SOURCE_KEYS
        .iter()
        .copied()
        .find(|key| key.code == code)
        .unwrap_or(KeyChoice {
            label: "F9",
            code: 67,
        })
}

pub(crate) fn parse_target_chord(chord: &str) -> Result<Vec<u16>, String> {
    let parts = chord.split('+').map(str::trim).collect::<Vec<_>>();
    if parts.is_empty() || parts.len() > 4 || parts.iter().any(|part| part.is_empty()) {
        return Err(
            "Enter one key or a combination of up to four keys, such as Ctrl+Shift+S.".into(),
        );
    }
    let mut codes = Vec::with_capacity(parts.len());
    for part in parts {
        let code = match part.to_ascii_uppercase().as_str() {
            "CTRL" | "CONTROL" => 29,
            "ALT" | "OPTION" => 56,
            "SHIFT" => 42,
            "SUPER" | "META" | "COMMAND" => 125,
            "SPACE" => 57,
            "ENTER" | "RETURN" => 28,
            "TAB" => 15,
            "ESC" | "ESCAPE" => 1,
            "BACKSPACE" => 14,
            "DELETE" => 111,
            "HOME" => 102,
            "END" => 107,
            "PAGEUP" | "PAGE UP" => 104,
            "PAGEDOWN" | "PAGE DOWN" => 109,
            "CAPSLOCK" | "CAPS LOCK" => 58,
            "INSERT" => 110,
            _ => {
                keycode_for_token(part).ok_or_else(|| format!("Unsupported target key: {part}"))?
            }
        };
        if codes.contains(&code) {
            return Err("Do not repeat a key in the target combination.".into());
        }
        codes.push(code);
    }
    if codes
        .iter()
        .all(|code| matches!(*code, 29 | 42 | 54 | 56 | 97 | 100 | 125 | 126))
    {
        return Err("Add a non-modifier key to the target combination.".into());
    }
    let control = codes.iter().any(|code| matches!(*code, 29 | 97));
    let alt = codes.iter().any(|code| matches!(*code, 56 | 100));
    let terminal_key = codes.iter().any(|code| matches!(*code, 59..=68 | 87 | 88));
    if control && alt && (codes.contains(&14) || codes.contains(&111) || terminal_key) {
        return Err("Ctrl+Alt+Backspace, Ctrl+Alt+Delete, and Ctrl+Alt+F-key shortcuts are reserved for system safety.".into());
    }
    Ok(codes)
}

fn keycode_for_token(token: &str) -> Option<u16> {
    let upper = token.to_ascii_uppercase();
    SOURCE_KEYS
        .iter()
        .find(|key| key.label.eq_ignore_ascii_case(&upper))
        .map(|key| key.code)
}

pub(crate) fn save_settings(settings: &Settings) -> Result<(), String> {
    if !SOURCE_KEYS
        .iter()
        .any(|key| key.code == settings.source_key)
    {
        return Err("Choose a supported source key".into());
    }
    if !settings.disable_source {
        parse_target_chord(&settings.target_chord)?;
    }
    let path = settings_path();
    if let Some(parent) = path.parent() {
        std::fs::create_dir_all(parent).map_err(|error| error.to_string())?;
    }
    let contents = serde_json::to_vec_pretty(settings).map_err(|error| error.to_string())?;
    let temporary = path.with_extension("json.tmp");
    std::fs::write(&temporary, contents).map_err(|error| error.to_string())?;
    std::fs::rename(&temporary, &path).map_err(|error| error.to_string())
}

pub(crate) fn load_settings() -> Settings {
    let settings = std::fs::read_to_string(settings_path())
        .ok()
        .and_then(|contents| serde_json::from_str::<Settings>(&contents).ok())
        .unwrap_or_default();
    let source_valid = SOURCE_KEYS
        .iter()
        .any(|key| key.code == settings.source_key);
    let target_valid =
        settings.disable_source || parse_target_chord(&settings.target_chord).is_ok();
    if source_valid && target_valid {
        settings
    } else {
        Settings {
            enabled: false,
            ..Settings::default()
        }
    }
}

pub(crate) fn begin_test_session() -> Result<(), String> {
    let now = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_err(|error| error.to_string())?
        .as_secs();
    let path = test_session_path();
    if let Some(parent) = path.parent() {
        std::fs::create_dir_all(parent).map_err(|error| error.to_string())?;
    }
    let temporary = path.with_extension("tmp");
    std::fs::write(&temporary, format!("{}\n", now + 20)).map_err(|error| error.to_string())?;
    std::fs::rename(&temporary, &path).map_err(|error| error.to_string())
}

pub(crate) fn test_session_active() -> bool {
    let Some(expires_at) = std::fs::read_to_string(test_session_path())
        .ok()
        .and_then(|contents| contents.trim().parse::<u64>().ok())
    else {
        return false;
    };
    let Ok(now) = SystemTime::now().duration_since(UNIX_EPOCH) else {
        return false;
    };
    expires_at > now.as_secs() && expires_at <= now.as_secs() + 20
}

pub(crate) fn end_test_session() {
    let _ = std::fs::remove_file(test_session_path());
}

fn settings_path() -> PathBuf {
    keyboard_idle::app_config_dir().join("keyboard-remapping.json")
}

fn test_session_path() -> PathBuf {
    keyboard_idle::app_config_dir().join("keyboard-remapping-test-until")
}
