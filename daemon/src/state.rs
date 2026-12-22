use std::fs;
use std::path::PathBuf;
use std::sync::Mutex;

#[derive(Debug, Clone, Copy)]
pub struct UserState {
    pub r: u8,
    pub g: u8,
    pub b: u8,
    pub zone_colors: [(u8, u8, u8); 3],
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
            zone_colors: [(r, g, b); 3],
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

        // Four- and six-value files predate fan-curve persistence. The 24-value
        // format appends three independent RGB zone colors to the old 15 values.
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
            _ if values.len() == 24
                && values[4] <= 1
                && values[5] <= 1
                && values[6] <= 1 =>
            {
                (
                    values[4] == 1,
                    values[5] == 1,
                    values[6] == 1,
                    [values[7], values[8], values[9], values[10], values[11], values[12], values[13], values[14]],
                )
            }
            _ => return Err("Invalid saved settings format".into()),
        };

        let mut zone_colors = [(values[0], values[1], values[2]); 3];
        if values.len() == 24 {
            for (index, color) in zone_colors.iter_mut().enumerate() {
                let offset = 15 + index * 3;
                *color = (values[offset], values[offset + 1], values[offset + 2]);
            }
        }

        Ok(Some(UserState {
            r: values[0],
            g: values[1],
            b: values[2],
            zone_colors,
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
        let mut values = vec![
            state.r,
            state.g,
            state.b,
            state.brightness,
            u8::from(state.fan_max),
            u8::from(state.breathing),
            u8::from(state.fan_curve),
        ];
        values.extend(state.fan_curve_points);
        for (r, g, b) in state.zone_colors {
            values.extend([r, g, b]);
        }
        let contents = format!(
            "{}\n",
            values.iter().map(u8::to_string).collect::<Vec<_>>().join(" ")
        );

        let temporary = self.path.with_extension("state.tmp");
        fs::write(&temporary, contents)
            .map_err(|e| format!("Failed to write saved settings: {e}"))?;
        fs::rename(&temporary, &self.path)
            .map_err(|e| format!("Failed to commit saved settings: {e}"))
    }
}
