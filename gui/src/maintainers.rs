use serde::Deserialize;
use std::path::PathBuf;

#[derive(Debug, Clone, Deserialize)]
pub struct Maintainer {
    pub name: String,
    pub github: String,
    pub role: String,
    pub avatar_url: String,
    #[serde(default)]
    pub avatar_data: Option<Vec<u8>>,
    #[serde(skip)]
    pub avatar_handle: Option<iced::widget::image::Handle>,
}

pub async fn load() -> Result<Vec<Maintainer>, String> {
    let mut people: Vec<Maintainer> =
        serde_json::from_str(include_str!("../resources/maintainers.json"))
            .map_err(|error| format!("Could not read maintainer data: {error}"))?;
    for person in &mut people {
        let path = cache_path(&person.github);
        if let Ok(bytes) = std::fs::read(&path) {
            if !bytes.is_empty() && bytes.len() <= 512 * 1024 {
                person.avatar_data = Some(bytes);
                continue;
            }
        }
        let url = person.avatar_url.clone();
        let bytes = std::thread::spawn(move || {
            let config = ureq::config::Config::builder()
                .timeout_global(Some(std::time::Duration::from_secs(4)))
                .build();
            let agent = ureq::Agent::new_with_config(config);
            agent
                .get(&url)
                .header("User-Agent", "AcerCtl")
                .call()
                .ok()?
                .into_body()
                .with_config()
                .limit(512 * 1024)
                .read_to_vec()
                .ok()
        })
        .join()
        .map_err(|_| "Avatar fetch worker failed".to_owned())?;
        if let Some(bytes) = &bytes {
            if let Some(parent) = path.parent() {
                let _ = std::fs::create_dir_all(parent);
            }
            let _ = std::fs::write(path, bytes);
        }
        person.avatar_data = bytes;
    }
    // Create each renderer handle once. `iced::widget::image::Handle::from_bytes`
    // assigns a fresh image identity, so doing this while building every frame
    // makes the renderer repeatedly upload the same avatar and causes flashing.
    for person in &mut people {
        person.avatar_handle = person
            .avatar_data
            .as_ref()
            .map(|bytes| iced::widget::image::Handle::from_bytes(bytes.clone()));
    }
    Ok(people)
}

fn cache_path(login: &str) -> PathBuf {
    let cache = std::env::var_os("XDG_CACHE_HOME")
        .map(PathBuf::from)
        .or_else(|| std::env::var_os("HOME").map(|home| PathBuf::from(home).join(".cache")))
        .unwrap_or_else(std::env::temp_dir);
    cache
        .join("acerctl")
        .join("avatars")
        .join(format!("{login}.png"))
}
