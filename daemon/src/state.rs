use std::fs;
use std::path::PathBuf;
use std::sync::Mutex;

#[derive(Debug, Clone, Copy)]
pub struct UserState {
    pub r: u8,
    pub g: u8,
    pub b: u8,
    pub brightness: u8,
    pub fan_max: bool,
    pub fan_curve: bool,
    pub fan_curve_points: [u8; 8],
    pub breathing: bool,
}

pub const DEFAULT_FAN_CURVE: [u8; 8] = [60, 45, 80, 75, 60, 45, 80, 75];

impl UserState {
    pub fn defaults(r: u8, g: u8, b: u8, brightness: u8) -> Self {
        Self {
            r,
            g,
            b,
            brightness,
            fan_max: false,
            fan_curve: false,
            fan_curve_points: DEFAULT_FAN_CURVE,
            breathing: false,
        }
    }
}

pub struct StateStore {
    path: PathBuf,
    write_lock: Mutex<()>,
}

impl StateStore {
    pub fn new() -> Result<Self, String> {
        let config_home = dirs::config_dir()
            .ok_or_else(|| "Unable to determine configuration directory".to_string())?;
        let config_dir = config_home.join("acerctl");
        let previous_config_dir = config_home.join("acer-control-center");
        if !config_dir.exists() && previous_config_dir.exists() {
            let _ = fs::rename(previous_config_dir, &config_dir);
        }

        fs::create_dir_all(&config_dir)
            .map_err(|e| format!("Failed to create configuration directory: {e}"))?;

        Ok(Self {
            path: config_dir.join("state"),
            write_lock: Mutex::new(()),
        })
    }

    pub fn load(&self) -> Result<Option<UserState>, String> {
        if !self.path.exists() {
            return Ok(None);
        }

        let contents = fs::read_to_string(&self.path)
            .map_err(|e| format!("Failed to read saved settings: {e}"))?;
        let values: Vec<u8> = contents
            .split_whitespace()
            .map(|value| {
                value
                    .parse::<u8>()
                    .map_err(|_| "Invalid saved setting value".to_string())
            })
            .collect::<Result<_, _>>()?;

        // Four- and six-value files predate fan-curve persistence.
        let (fan_max, breathing, fan_curve, fan_curve_points) = match values.as_slice() {
            [_, _, _, _] => (false, false, false, DEFAULT_FAN_CURVE),
            [_, _, _, _, fan, breathing] if *fan <= 1 && *breathing <= 1 => {
                (*fan == 1, *breathing == 1, false, DEFAULT_FAN_CURVE)
            }
            [_, _, _, _, fan, breathing, curve, t1, d1, t2, d2, gt1, gd1, gt2, gd2]
                if *fan <= 1 && *breathing <= 1 && *curve <= 1 =>
            {
                (
                    *fan == 1,
                    *breathing == 1,
                    *curve == 1,
                    [*t1, *d1, *t2, *d2, *gt1, *gd1, *gt2, *gd2],
                )
            }
            _ => return Err("Invalid saved settings format".into()),
        };

        Ok(Some(UserState {
            r: values[0],
            g: values[1],
            b: values[2],
            brightness: values[3],
            fan_max,
            fan_curve,
            fan_curve_points,
            breathing,
        }))
    }

    pub fn save(&self, state: UserState) -> Result<(), String> {
        let _write_guard = self
            .write_lock
            .lock()
            .map_err(|_| "Failed to lock saved settings".to_string())?;
        let contents = format!(
            "{} {} {} {} {} {} {} {} {} {} {} {} {} {} {}\n",
            state.r,
            state.g,
            state.b,
            state.brightness,
            u8::from(state.fan_max),
            u8::from(state.breathing),
            u8::from(state.fan_curve),
            state.fan_curve_points[0],
            state.fan_curve_points[1],
            state.fan_curve_points[2],
            state.fan_curve_points[3],
            state.fan_curve_points[4],
            state.fan_curve_points[5],
            state.fan_curve_points[6],
            state.fan_curve_points[7],
        );

        let temporary = self.path.with_extension("state.tmp");
        fs::write(&temporary, contents)
            .map_err(|e| format!("Failed to write saved settings: {e}"))?;
        fs::rename(&temporary, &self.path)
            .map_err(|e| format!("Failed to commit saved settings: {e}"))
    }
}
