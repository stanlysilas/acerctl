use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use std::path::PathBuf;
use uuid::Uuid;

const REGISTER_URL: &str = "https://acerctl-install-counter.acerctl.workers.dev/v1/register";

#[derive(Serialize)]
struct RegistrationRequest<'a> {
    id_hash: &'a str,
}

#[derive(Deserialize)]
struct RegistrationResponse {
    registered: bool,
}

pub fn load_or_create_install_id() -> Result<String, String> {
    let directory = data_directory()?.join("acerctl");
    std::fs::create_dir_all(&directory)
        .map_err(|error| format!("Could not create AcerCtl data directory: {error}"))?;
    let path = directory.join("installation-id");

    if let Ok(value) = std::fs::read_to_string(&path) {
        let value = value.trim().to_owned();
        if is_hash(&value) {
            return Ok(value);
        }
    }

    let random_id = Uuid::new_v4();
    let id_hash = format!("{:x}", Sha256::digest(random_id.as_bytes()));
    std::fs::write(&path, &id_hash)
        .map_err(|error| format!("Could not save AcerCtl installation ID: {error}"))?;
    Ok(id_hash)
}

pub fn is_registered(id_hash: &str) -> bool {
    data_directory()
        .ok()
        .and_then(|directory| {
            std::fs::read_to_string(directory.join("acerctl/installation-registered")).ok()
        })
        .is_some_and(|registered_hash| registered_hash.trim() == id_hash)
}

pub fn register(id_hash: &str) -> Result<(), String> {
    if !is_hash(id_hash) {
        return Err("The local installation ID is invalid.".to_owned());
    }

    let response = ureq::post(REGISTER_URL)
        .header("Content-Type", "application/json")
        .header("User-Agent", "AcerCtl")
        .send_json(RegistrationRequest { id_hash })
        .map_err(|error| format!("Could not contact the installation counter: {error}"))?;
    let body = response
        .into_body()
        .read_json::<RegistrationResponse>()
        .map_err(|error| {
            format!("The installation counter returned an invalid response: {error}")
        })?;
    if !body.registered {
        return Err("The installation counter did not confirm registration.".to_owned());
    }

    let marker = data_directory()?.join("acerctl/installation-registered");
    std::fs::write(marker, format!("{id_hash}\n"))
        .map_err(|error| format!("Could not save the local registration state: {error}"))
}

fn is_hash(value: &str) -> bool {
    value.len() == 64 && value.bytes().all(|byte| byte.is_ascii_hexdigit())
}

fn data_directory() -> Result<PathBuf, String> {
    if let Some(path) = std::env::var_os("XDG_DATA_HOME").filter(|value| !value.is_empty()) {
        return Ok(PathBuf::from(path));
    }
    let home = std::env::var_os("HOME")
        .filter(|value| !value.is_empty())
        .ok_or_else(|| "Could not determine the user's data directory.".to_owned())?;
    Ok(PathBuf::from(home).join(".local/share"))
}
