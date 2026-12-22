use std::sync::Arc;

use zbus::Connection;
use zbus::interface;
use zbus::message::Header;

use crate::service::AcerService;

pub struct AcerControlDBus {
    service: Arc<AcerService>,
}

impl AcerControlDBus {
    pub fn new(service: Arc<AcerService>) -> Self {
        Self { service }
    }
}

#[interface(name = "io.github.stanlysilas.AcerControl")]
impl AcerControlDBus {
    async fn ping(&self) -> String {
        "pong".into()
    }

    async fn get_version(&self) -> String {
        env!("CARGO_PKG_VERSION").into()
    }

    async fn get_hardware_backend(&self) -> String {
        self.service.get_hardware_backend().to_owned()
    }

    async fn get_keyboard_rgb_zone_count(&self) -> u8 {
        self.service.get_keyboard_rgb_zone_count()
    }

    async fn get_hardware_capabilities(
        &self,
    ) -> (bool, bool, bool, bool, bool, bool, bool, bool, bool, bool) {
        let capabilities = self.service.get_hardware_capabilities();
        (
            capabilities.rgb_keyboard,
            capabilities.rgb_animations,
            capabilities.breathing,
            capabilities.wave,
            capabilities.fan_modes,
            capabilities.experimental_fan_modes,
            capabilities.software_fan_curves,
            capabilities.flexicharger,
            capabilities.system_switches,
            capabilities.performance_modes,
        )
    }

    async fn get_experimental_rgb_keyboard(&self) -> bool {
        self.service
            .get_hardware_capabilities()
            .experimental_rgb_keyboard
    }

    async fn get_battery_health_mode_available(&self) -> bool {
        self.service.get_hardware_capabilities().battery_health_mode
    }

    async fn get_battery_health_mode(&self) -> zbus::fdo::Result<bool> {
        self.service
            .get_battery_health_mode()
            .map_err(zbus::fdo::Error::Failed)
    }

    async fn set_battery_health_mode(&self, enabled: bool) -> zbus::fdo::Result<()> {
        self.service
            .set_battery_health_mode(enabled)
            .map_err(zbus::fdo::Error::Failed)
    }

    async fn get_key_remap_device_status(&self) -> String {
        self.service.get_key_remap_device_status()
    }

    async fn get_key_remap_status(&self) -> String {
        self.service.get_key_remap_status()
    }

    async fn start_key_remap_test(
        &self,
        source: u16,
        targets: Vec<u16>,
        #[zbus(connection)] connection: &Connection,
        #[zbus(header)] header: Header<'_>,
    ) -> zbus::fdo::Result<()> {
        authorize_key_remap(connection, &header).await?;
        let service = Arc::clone(&self.service);
        tokio::task::spawn_blocking(move || service.test_key_remap(source, targets))
            .await
            .map_err(|error| zbus::fdo::Error::Failed(error.to_string()))?
            .map_err(zbus::fdo::Error::Failed)
    }

    async fn activate_key_remap(
        &self,
        source: u16,
        targets: Vec<u16>,
        #[zbus(connection)] connection: &Connection,
        #[zbus(header)] header: Header<'_>,
    ) -> zbus::fdo::Result<()> {
        authorize_key_remap(connection, &header).await?;
        let service = Arc::clone(&self.service);
        tokio::task::spawn_blocking(move || service.activate_key_remap(source, targets))
            .await
            .map_err(|error| zbus::fdo::Error::Failed(error.to_string()))?
            .map_err(zbus::fdo::Error::Failed)
    }

    async fn confirm_key_remap_test(
        &self,
        #[zbus(connection)] connection: &Connection,
        #[zbus(header)] header: Header<'_>,
    ) -> zbus::fdo::Result<()> {
        authorize_key_remap(connection, &header).await?;
        let service = Arc::clone(&self.service);
        tokio::task::spawn_blocking(move || service.confirm_key_remap_test())
            .await
            .map_err(|error| zbus::fdo::Error::Failed(error.to_string()))?
            .map_err(zbus::fdo::Error::Failed)
    }

    async fn keep_key_remap_alive(
        &self,
        #[zbus(connection)] connection: &Connection,
        #[zbus(header)] header: Header<'_>,
    ) -> zbus::fdo::Result<()> {
        authorize_key_remap(connection, &header).await?;
        self.service.keep_key_remap_alive();
        Ok(())
    }

    async fn stop_key_remap(
        &self,
        #[zbus(connection)] connection: &Connection,
        #[zbus(header)] header: Header<'_>,
    ) -> zbus::fdo::Result<()> {
        authorize_key_remap(connection, &header).await?;
        let service = Arc::clone(&self.service);
        tokio::task::spawn_blocking(move || service.stop_key_remap())
            .await
            .map_err(|error| zbus::fdo::Error::Failed(error.to_string()))?;
        Ok(())
    }

    async fn get_keyboard_brightness(
        &self,
    ) -> zbus::fdo::Result<u8> {
        self.service
            .get_keyboard_brightness()
            .map_err(zbus::fdo::Error::Failed)
    }

    async fn get_current_keyboard_brightness(&self) -> zbus::fdo::Result<u8> {
        self.service
            .get_current_keyboard_brightness()
            .map_err(zbus::fdo::Error::Failed)
    }

    async fn get_flexicharger_status(
        &self,
    ) -> zbus::fdo::Result<(bool, u8, u8, Vec<u8>, Vec<u8>)> {
        self.service
            .get_flexicharger_status()
            .map_err(zbus::fdo::Error::Failed)
    }

    async fn set_flexicharger_limits(
        &self,
        enabled: bool,
        start: u8,
        stop: u8,
    ) -> zbus::fdo::Result<()> {
        self.service
            .set_flexicharger_limits(enabled, start, stop)
            .map_err(zbus::fdo::Error::Failed)
    }

    async fn get_performance_mode(&self) -> zbus::fdo::Result<(bool, u8)> {
        self.service
            .get_performance_mode()
            .map(|mode| mode.map_or((false, 0), |value| (true, value)))
            .map_err(zbus::fdo::Error::Failed)
    }

    async fn get_performance_mode_details(&self) -> zbus::fdo::Result<(bool, u8, String)> {
        self.service
            .get_performance_mode_status()
            .map(|mode| {
                mode.map_or((false, 0, String::new()), |value| {
                    (true, value.id, value.name.unwrap_or_default())
                })
            })
            .map_err(zbus::fdo::Error::Failed)
    }

    async fn get_performance_mode_options(&self) -> zbus::fdo::Result<Vec<(u8, String)>> {
        self.service
            .get_performance_mode_options()
            .map(|options| {
                options
                    .into_iter()
                    .map(|option| (option.id, option.name.unwrap_or_default()))
                    .collect()
            })
            .map_err(zbus::fdo::Error::Failed)
    }

    async fn set_performance_mode(&self, mode: u8) -> zbus::fdo::Result<()> {
        self.service
            .set_performance_mode(mode)
            .map_err(zbus::fdo::Error::Failed)
    }

    async fn get_cpu_temperature(&self) -> zbus::fdo::Result<i32> {
        self.service
            .get_cpu_temperature()
            .map_err(zbus::fdo::Error::Failed)
    }

    async fn get_gpu_temperature(&self) -> zbus::fdo::Result<i32> {
        self.service
            .get_gpu_temperature()
            .map_err(zbus::fdo::Error::Failed)
    }

    async fn get_cpu_fan_rpm(&self) -> zbus::fdo::Result<i32> {
        self.service
            .get_cpu_fan_rpm()
            .map_err(zbus::fdo::Error::Failed)
    }

    async fn get_gpu_fan_rpm(&self) -> zbus::fdo::Result<i32> {
        self.service
            .get_gpu_fan_rpm()
            .map_err(zbus::fdo::Error::Failed)
    }

    async fn set_keyboard_brightness(
        &self,
        value: u8,
    ) -> zbus::fdo::Result<()> {
        self.service
            .set_keyboard_brightness(value)
            .map_err(zbus::fdo::Error::Failed)
    }

    async fn set_keyboard_brightness_transient(
        &self,
        value: u8,
    ) -> zbus::fdo::Result<()> {
        self.service
            .set_keyboard_brightness_transient(value)
            .map_err(zbus::fdo::Error::Failed)
    }

    async fn get_keyboard_color(
        &self,
    ) -> zbus::fdo::Result<(u8, u8, u8)> {
        self.service
            .get_keyboard_color()
            .map_err(zbus::fdo::Error::Failed)
    }

    async fn get_keyboard_zone_colors(&self) -> zbus::fdo::Result<Vec<u8>> {
        let colors = self
            .service
            .get_keyboard_zone_colors()
            .map_err(zbus::fdo::Error::Failed)?;
        Ok(colors
            .into_iter()
            .flat_map(|(red, green, blue)| [red, green, blue])
            .collect())
    }

    async fn set_keyboard_color(
        &self,
        r: u8,
        g: u8,
        b: u8,
    ) -> zbus::fdo::Result<()> {
        self.service
            .set_keyboard_color(r, g, b)
            .map_err(zbus::fdo::Error::Failed)
    }

    async fn set_keyboard_zone_colors(&self, colors: Vec<u8>) -> zbus::fdo::Result<()> {
        if colors.len() % 3 != 0 {
            return Err(zbus::fdo::Error::Failed(
                "RGB zone colors must contain triples".into(),
            ));
        }
        let colors = colors
            .chunks_exact(3)
            .map(|color| (color[0], color[1], color[2]))
            .collect();
        self.service
            .set_keyboard_zone_colors(colors)
            .map_err(zbus::fdo::Error::Failed)
    }

    async fn set_keyboard_color_transient(
        &self,
        r: u8,
        g: u8,
        b: u8,
    ) -> zbus::fdo::Result<()> {
        self.service
            .set_keyboard_color_transient(r, g, b)
            .map_err(zbus::fdo::Error::Failed)
    }

    async fn start_breathing(&self) -> zbus::fdo::Result<()> {
        self.service
            .start_breathing()
            .map_err(zbus::fdo::Error::Failed)
    }

    async fn stop_animation(&self) -> zbus::fdo::Result<()> {
        self.service
            .stop_animation()
            .map_err(zbus::fdo::Error::Failed)
    }

    async fn set_fan_max(&self) -> zbus::fdo::Result<()> {
        self.service
            .set_fan_max()
            .map_err(zbus::fdo::Error::Failed)
    }

    async fn set_fan_auto(&self) -> zbus::fdo::Result<()> {
        self.service
            .set_fan_auto()
            .map_err(zbus::fdo::Error::Failed)
    }

    async fn set_fan_curve(&self, points: Vec<u8>) -> zbus::fdo::Result<()> {
        let points: [u8; 8] = points.try_into().map_err(|_| zbus::fdo::Error::InvalidArgs("Expected eight fan curve values".into()))?;
        self.service.set_fan_curve(points).map_err(zbus::fdo::Error::Failed)
    }

    async fn get_fan_max_selected(&self) -> bool {
        self.service.fan_max_selected()
    }

    async fn get_fan_mode_status(&self) -> u8 {
        self.service.fan_mode_status().dbus_code()
    }

    async fn get_fan_curve_selected(&self) -> bool {
        self.service.fan_curve_selected()
    }

    async fn get_fan_curve_points(&self) -> Vec<u8> {
        self.service.get_fan_curve_points().to_vec()
    }

    async fn get_breathing_selected(&self) -> bool {
        self.service.breathing_selected()
    }
}

async fn authorize_key_remap(
    connection: &Connection,
    header: &Header<'_>,
) -> zbus::fdo::Result<()> {
    let denied = || {
        zbus::fdo::Error::AccessDenied(
            "Key remapping requires membership in the acercontrol system group".into(),
        )
    };
    let sender = header.sender().ok_or_else(denied)?.to_string();
    let reply = connection
        .call_method(
            Some("org.freedesktop.DBus"),
            "/org/freedesktop/DBus",
            Some("org.freedesktop.DBus"),
            "GetConnectionUnixUser",
            &sender,
        )
        .await
        .map_err(|_| denied())?;
    let uid = reply.body().deserialize::<u32>().map_err(|_| denied())?;
    if uid == 0 {
        return Ok(());
    }

    let passwd = std::fs::read_to_string("/etc/passwd").map_err(|_| denied())?;
    let account = passwd.lines().find_map(|line| {
        let mut fields = line.split(':');
        let username = fields.next()?;
        let _password = fields.next()?;
        let _uid = fields.next()?.parse::<u32>().ok()?;
        let gid = fields.next()?.parse::<u32>().ok()?;
        (_uid == uid).then(|| (username.to_owned(), gid))
    }).ok_or_else(denied)?;
    let groups = std::fs::read_to_string("/etc/group").map_err(|_| denied())?;
    let in_group = groups.lines().any(|line| {
        let mut fields = line.split(':');
        let name = fields.next();
        let _password = fields.next();
        let gid = fields.next().and_then(|value| value.parse::<u32>().ok());
        let members = fields.next().unwrap_or_default();
        name == Some("acercontrol")
            && (gid == Some(account.1)
                || members.split(',').any(|member| member == account.0))
    });
    if in_group {
        Ok(())
    } else {
        Err(denied())
    }
}
