use std::path::Path;

#[derive(Clone, Debug)]
pub(crate) struct BatteryDetails {
    pub(crate) device: String,
    pub(crate) rows: Vec<(String, String)>,
}

pub(crate) fn read_details() -> Vec<BatteryDetails> {
    let Ok(entries) = std::fs::read_dir("/sys/class/power_supply") else {
        return Vec::new();
    };

    let mut batteries = entries
        .filter_map(Result::ok)
        .filter_map(|entry| {
            (read_text(&entry.path(), "type").as_deref() == Some("Battery"))
                .then(|| read_battery(&entry.path(), entry.file_name().to_string_lossy().into()))
        })
        .collect::<Vec<_>>();
    batteries.sort_by(|left, right| left.device.cmp(&right.device));
    batteries
}

fn read_battery(directory: &Path, device: String) -> BatteryDetails {
    let status = read_text(directory, "status");
    let energy_now = read_number(directory, "energy_now");
    let energy_full = read_number(directory, "energy_full");
    let energy_design = read_number(directory, "energy_full_design");
    let charge_now = read_number(directory, "charge_now");
    let charge_full = read_number(directory, "charge_full");
    let charge_design = read_number(directory, "charge_full_design");
    let voltage = read_number(directory, "voltage_now");
    let current = read_number(directory, "current_now");
    let power = read_number(directory, "power_now")
        .or_else(|| Some(current?.saturating_mul(voltage?) / 1_000_000));

    let mut rows = Vec::new();
    let capacity = read_number(directory, "capacity")
        .map(|value| value as f64)
        .or_else(|| ratio_percent(energy_now, energy_full))
        .or_else(|| ratio_percent(charge_now, charge_full));
    push(
        &mut rows,
        "Charge level",
        capacity.map(|value| format!("{value:.0}%")),
    );
    push(&mut rows, "Status", status.clone());
    push(
        &mut rows,
        "Remaining capacity",
        capacity_value(energy_now, charge_now, voltage),
    );
    push(
        &mut rows,
        "Full charge capacity",
        capacity_value(energy_full, charge_full, voltage),
    );
    push(
        &mut rows,
        "Design capacity",
        capacity_value(energy_design, charge_design, voltage),
    );

    let full_ratio = ratio_percent(energy_full, energy_design)
        .or_else(|| ratio_percent(charge_full, charge_design));
    push(
        &mut rows,
        "Full capacity vs. design",
        full_ratio.map(|value| format!("{value:.0}% of design capacity")),
    );
    push(
        &mut rows,
        "Voltage",
        voltage.map(|value| format!("{:.2} V", value as f64 / 1_000_000.0)),
    );
    push(
        &mut rows,
        "Current",
        current.map(|value| format!("{:.0} mA", value as f64 / 1_000.0)),
    );
    push(
        &mut rows,
        "Power",
        power
            .filter(|value| *value > 0)
            .map(|value| format!("{:.2} W", value as f64 / 1_000_000.0)),
    );
    push(
        &mut rows,
        "Estimated time",
        estimate_time(
            status.as_deref(),
            energy_now,
            energy_full,
            charge_now,
            charge_full,
            power,
            current,
        ),
    );
    push(
        &mut rows,
        "Temperature",
        read_number(directory, "temp").map(|value| format!("{:.1} °C", value as f64 / 10.0)),
    );
    push(
        &mut rows,
        "Charge cycles",
        read_number(directory, "cycle_count").map(|value| value.to_string()),
    );
    push(&mut rows, "Chemistry", read_text(directory, "technology"));
    push(
        &mut rows,
        "Manufacturer",
        read_text(directory, "manufacturer"),
    );
    push(&mut rows, "Model", read_text(directory, "model_name"));

    BatteryDetails { device, rows }
}

fn push(rows: &mut Vec<(String, String)>, label: &str, value: Option<String>) {
    if let Some(value) = value.filter(|value| !value.trim().is_empty()) {
        rows.push((label.to_owned(), value));
    }
}

fn read_text(directory: &Path, name: &str) -> Option<String> {
    std::fs::read_to_string(directory.join(name))
        .ok()
        .map(|value| value.trim().to_owned())
        .filter(|value| !value.is_empty())
}

fn read_number(directory: &Path, name: &str) -> Option<u64> {
    read_text(directory, name)?.parse().ok()
}

fn ratio_percent(current: Option<u64>, full: Option<u64>) -> Option<f64> {
    let (current, full) = (current?, full?);
    (full > 0).then(|| current as f64 * 100.0 / full as f64)
}

fn capacity_value(
    energy: Option<u64>,
    charge: Option<u64>,
    voltage: Option<u64>,
) -> Option<String> {
    if let Some(energy) = energy {
        let energy = energy as f64 / 1_000_000.0;
        return Some(match charge {
            Some(charge) => format!("{energy:.1} Wh ({:.0} mAh)", charge as f64 / 1_000.0),
            None => format!("{energy:.1} Wh"),
        });
    }

    let charge = charge?;
    if let Some(voltage) = voltage {
        let energy = charge as f64 * voltage as f64 / 1_000_000_000_000.0;
        Some(format!(
            "{energy:.1} Wh ({:.0} mAh)",
            charge as f64 / 1_000.0
        ))
    } else {
        Some(format!("{:.0} mAh", charge as f64 / 1_000.0))
    }
}

fn estimate_time(
    status: Option<&str>,
    energy_now: Option<u64>,
    energy_full: Option<u64>,
    charge_now: Option<u64>,
    charge_full: Option<u64>,
    power: Option<u64>,
    current: Option<u64>,
) -> Option<String> {
    let status = status?.to_ascii_lowercase();
    let watts = power.filter(|value| *value > 0).map(|value| value as f64);
    let amps = current.filter(|value| *value > 0).map(|value| value as f64);
    let remaining = status == "discharging";
    let charging = status == "charging";
    if !remaining && !charging {
        return None;
    }

    let energy_delta = if remaining {
        energy_now
    } else {
        energy_full?.checked_sub(energy_now?)
    };
    let charge_delta = if remaining {
        charge_now
    } else {
        charge_full?.checked_sub(charge_now?)
    };
    let minutes = energy_delta
        .zip(watts)
        .map(|(delta, watts)| delta as f64 / watts * 60.0)
        .or_else(|| {
            charge_delta
                .zip(amps)
                .map(|(delta, amps)| delta as f64 / amps * 60.0)
        });
    let minutes = minutes?.round().max(1.0) as u64;
    let estimate = if minutes >= 60 {
        format!("about {}h {}m", minutes / 60, minutes % 60)
    } else {
        format!("about {minutes}m")
    };
    Some(if remaining {
        format!("{estimate} remaining")
    } else {
        format!("{estimate} to full")
    })
}
