mod animation;
mod backend;
mod dbus;
mod ffi;
mod hardware;
mod hwmon;
mod keyboard_remap;
mod service;
mod state;
mod sysfs;

mod models;

use std::sync::Arc;
use std::time::Duration;

use anyhow::{bail, Result};
use backend::HardwareBackend;
use dbus::AcerControlDBus;
use hardware::HardwarePlatform;
use models::acer_wmi::AcerWmiBackend;
use models::alg_family::AlgFamilyBackend;
use service::AcerService;
use zbus::connection::Builder;

#[tokio::main]
async fn main() -> Result<()> {
    let hardware = hardware::detect()
        .map_err(|error| anyhow::anyhow!(error))?;

    println!(
        "Detected: {} {}",
        hardware.vendor,
        hardware.product_name
    );

    println!(
        "Board: {} {}",
        hardware.board_vendor,
        hardware.board_name
    );

    println!(
        "Interface: {}",
        hardware.interface_name
    );

    println!(
        "Platform: {:?}",
        hardware.platform
    );

    if !hardware.supported {
        bail!(
            "Unsupported hardware: {} {}",
            hardware.vendor,
            hardware.product_name
        );
    }

    let (hardware_backend, animation_backend): (
        Arc<dyn HardwareBackend>,
        Arc<dyn crate::animation::HardwareAnimationBackend>,
    ) = match hardware.platform {
        HardwarePlatform::AlgFamily => {
            let backend = Arc::new(AlgFamilyBackend::new().map_err(anyhow::Error::msg)?);
            (backend.clone(), backend)
        }
        HardwarePlatform::Aspire7 => {
            let backend = Arc::new(AlgFamilyBackend::new_aspire7().map_err(anyhow::Error::msg)?);
            (backend.clone(), backend)
        }
        HardwarePlatform::AcerWmi => {
            let backend = Arc::new(
                AcerWmiBackend::new(
                    hardware.acer_hwmon_path.clone(),
                    hardware.battery_health_control.clone(),
                )
                .map_err(anyhow::Error::msg)?,
            );
            (backend.clone(), backend)
        }
        HardwarePlatform::Unknown => {
            bail!(
                "Unsupported hardware platform: {} {}",
                hardware.vendor,
                hardware.product_name
            );
        }
    };

    let backend_name = match hardware.platform {
        HardwarePlatform::AlgFamily => "ALG family model backend",
        HardwarePlatform::Aspire7 => "Aspire 7 A715-79G experimental backend",
        HardwarePlatform::AcerWmi => "generic Acer kernel-interface backend",
        HardwarePlatform::Unknown => "unknown backend",
    }
    .to_owned();
    let service = Arc::new(AcerService::new(
        hardware_backend,
        animation_backend,
        backend_name,
    ));

    let _connection = Builder::system()?
        .name("io.github.stanlysilas.AcerControl")?
        .serve_at(
            "/io/github/stanlysilas/AcerControl",
            AcerControlDBus::new(service.clone()),
        )?
        .build()
        .await?;

    println!("Acer Ctl daemon started.");

    let watchdog_service = service.clone();
    tokio::spawn(async move {
        let mut interval = tokio::time::interval(Duration::from_secs(2));
        loop {
            interval.tick().await;
            let service = watchdog_service.clone();
            let _ = tokio::task::spawn_blocking(move || service.fan_curve_tick()).await;
        }
    });

    let mut sigterm = tokio::signal::unix::signal(tokio::signal::unix::SignalKind::terminate())?;
    let mut sigint = tokio::signal::unix::signal(tokio::signal::unix::SignalKind::interrupt())?;
    tokio::select! {
        _ = sigterm.recv() => {},
        _ = sigint.recv() => {},
    }

    Ok(())
}
