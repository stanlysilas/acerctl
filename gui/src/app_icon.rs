use std::path::{Path, PathBuf};

use crate::keyboard_idle;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum AppIcon {
    Default,
    Christmas,
    ViceCity,
}

impl AppIcon {
    #[allow(dead_code)] // Used by the temporarily hidden app icon selector.
    pub(crate) const ALL: [Self; 3] = [Self::Default, Self::Christmas, Self::ViceCity];

    pub(crate) fn name(self) -> &'static str {
        match self {
            Self::Default => "acerctl",
            Self::Christmas => "acerctl-christmas",
            Self::ViceCity => "acerctl-vice-city",
        }
    }

    pub(crate) fn label(self) -> &'static str {
        match self {
            Self::Default => "AcerCtl",
            Self::Christmas => "Christmas",
            Self::ViceCity => "Vice City",
        }
    }

    fn from_name(name: &str) -> Option<Self> {
        match name.trim() {
            "acerctl" => Some(Self::Default),
            "acerctl-christmas" => Some(Self::Christmas),
            "acerctl-vice-city" => Some(Self::ViceCity),
            _ => None,
        }
    }

    pub(crate) fn image_bytes(self) -> &'static [u8] {
        match self {
            Self::Default => include_bytes!("../resources/icons/acerctl.png"),
            Self::Christmas => include_bytes!("../resources/icons/acerctl-christmas.png"),
            Self::ViceCity => include_bytes!("../resources/icons/acerctl-vice-city.png"),
        }
    }

    pub(crate) fn window_icon(self) -> Option<iced::window::Icon> {
        let image = image::load_from_memory(self.image_bytes())
            .ok()?
            .into_rgba8();
        let (width, height) = image.dimensions();
        iced::window::icon::from_rgba(image.into_raw(), width, height).ok()
    }
}

pub(crate) fn load() -> AppIcon {
    std::fs::read_to_string(selection_path())
        .ok()
        .and_then(|value| AppIcon::from_name(&value))
        .unwrap_or(AppIcon::Default)
}

pub(crate) fn save(icon: AppIcon) -> Result<(), String> {
    let path = selection_path();
    write_atomically(&path, format!("{}\n", icon.name()).as_bytes())
}

/// Makes the selected icon discoverable by the active user's icon theme and
/// updates the standard user-level desktop entry override when one is needed.
/// Desktop environments may cache launcher icons until they refresh their menu.
pub(crate) fn sync_os_selection(icon: AppIcon) -> Vec<String> {
    let mut warnings = Vec::new();
    if let Err(error) = install_user_icon(icon) {
        warnings.push(format!(
            "The icon could not be installed in the user icon theme: {error}"
        ));
    }

    let launcher_override_exists = launcher_path().is_ok_and(|path| path.exists());
    if icon != AppIcon::Default || launcher_override_exists {
        if let Err(error) = update_user_launcher(icon) {
            warnings.push(format!(
                "The desktop launcher icon could not be updated: {error}"
            ));
        }
    }
    warnings
}

fn install_user_icon(icon: AppIcon) -> Result<(), String> {
    let data_home = data_home()?;
    for size in ["128x128", "256x256"] {
        let path = data_home
            .join("icons")
            .join("hicolor")
            .join(size)
            .join("apps")
            .join(format!("{}.png", icon.name()));
        write_atomically(&path, icon.image_bytes())?;
    }
    Ok(())
}

fn update_user_launcher(icon: AppIcon) -> Result<(), String> {
    let path = launcher_path()?;
    let (mut contents, from_template) = if path.exists() {
        (
            std::fs::read_to_string(&path)
                .map_err(|error| format!("Could not read {}: {error}", path.display()))?,
            false,
        )
    } else if let Ok(system_entry) =
        std::fs::read_to_string("/usr/share/applications/acerctl.desktop")
    {
        (system_entry, false)
    } else {
        (
            include_str!("../../packaging/desktop/acerctl.desktop").to_owned(),
            true,
        )
    };

    if from_template {
        replace_exec_field(&mut contents, "Exec", &current_executable()?);
        replace_exec_field(&mut contents, "TryExec", &current_executable()?);
    }
    let contents = replace_icon_field(&contents, icon.name())?;
    write_atomically(&path, contents.as_bytes())
}

fn replace_exec_field(contents: &mut String, key: &str, executable: &Path) {
    let escaped = executable
        .to_string_lossy()
        .replace('%', "%%")
        .replace('\\', "\\\\")
        .replace('"', "\\\"");
    let value = format!("{key}=\"{escaped}\"");
    let mut replaced = false;
    let lines = contents
        .lines()
        .map(|line| {
            if !replaced && line.starts_with(&format!("{key}=")) {
                replaced = true;
                value.as_str()
            } else {
                line
            }
        })
        .collect::<Vec<_>>();
    *contents = lines.join("\n");
    contents.push('\n');
}

fn replace_icon_field(contents: &str, icon_name: &str) -> Result<String, String> {
    let mut lines = contents.lines().map(str::to_owned).collect::<Vec<_>>();
    let start = lines
        .iter()
        .position(|line| line.trim() == "[Desktop Entry]")
        .ok_or_else(|| "the desktop entry has no [Desktop Entry] section".to_owned())?;
    let end = lines[start + 1..]
        .iter()
        .position(|line| line.starts_with('['))
        .map(|offset| start + 1 + offset)
        .unwrap_or(lines.len());
    if let Some(index) = (start + 1..end).find(|index| lines[*index].starts_with("Icon=")) {
        lines[index] = format!("Icon={icon_name}");
    } else {
        lines.insert(end, format!("Icon={icon_name}"));
    }
    Ok(format!("{}\n", lines.join("\n")))
}

fn write_atomically(path: &Path, contents: &[u8]) -> Result<(), String> {
    if let Some(parent) = path.parent() {
        std::fs::create_dir_all(parent)
            .map_err(|error| format!("Could not create {}: {error}", parent.display()))?;
    }
    let temporary = path.with_extension("acerctl-tmp");
    std::fs::write(&temporary, contents)
        .map_err(|error| format!("Could not write {}: {error}", temporary.display()))?;
    std::fs::rename(&temporary, path)
        .map_err(|error| format!("Could not replace {}: {error}", path.display()))
}

fn selection_path() -> PathBuf {
    keyboard_idle::app_config_dir().join("app-icon")
}

fn launcher_path() -> Result<PathBuf, String> {
    Ok(data_home()?.join("applications").join("acerctl.desktop"))
}

fn data_home() -> Result<PathBuf, String> {
    std::env::var_os("XDG_DATA_HOME")
        .map(PathBuf::from)
        .filter(|path| path.is_absolute())
        .or_else(|| {
            std::env::var_os("HOME")
                .map(PathBuf::from)
                .map(|home| home.join(".local/share"))
        })
        .ok_or_else(|| "Application data folders are unavailable".to_owned())
}

fn current_executable() -> Result<PathBuf, String> {
    std::env::current_exe().map_err(|error| format!("Could not resolve acerctl: {error}"))
}
