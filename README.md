# AcerCtl: Acer Laptop Control Center for Linux

**AcerCtl is an open-source Linux Acer laptop control center for fan control,
RGB keyboard lighting, temperature monitoring, battery care, and system and
performance controls.** Performance profiles are capability-gated. Its Rust
desktop app supports X11 and Wayland and routes most hardware controls through
a system daemon over D-Bus.

AcerCtl is a community-built Linux alternative for selected workflows commonly
handled by AcerSense, NitroSense, and PredatorSense. It does not include every
vendor feature: controls depend on the exact laptop, BIOS, kernel driver, and
detected hardware interface. Check the
[Acer laptop support matrix](#supported-acer-laptops-and-feature-maturity)
before enabling hardware controls.

> **Compatibility:** AcerCtl supports the whole Acer ALG family, including
> the verified AL15G-52. The documented live fan RPM check is from an
> AL15G-53 running BIOS 1.07.01TACI1. Other Acer families are experimental or
> interface-detected, as described below.

![Decorative illustration of a generic Linux laptop with cooling, battery, and keyboard-lighting motifs](docs/illustrations/acerctl-overview.png)

Visit the [AcerCtl website](https://acerctl.vercel.app) for project information
and community links.

## Acer Linux control-center features

- [Dashboard](docs/dashboard.md): live CPU and GPU temperatures, fan speeds,
  recent readings, active keyboard lighting, supported performance mode, and
  the last applied preset in compact two-column card rows with vertically
  scrolling charts and keyboard controls.
- [Acer laptop fan control on Linux](docs/cooling.md): firmware Automatic and
  Max modes where supported, an AcerCtl software curve on the ALG backend,
  editable CPU/GPU curves, and live thermal telemetry.
- [Keyboard RGB lighting](docs/keyboard-lighting.md): keyboard color,
  brightness, breathing and rainbow effects, display color sync, and
  inactivity behavior.
- [Local presets](docs/presets.md): save and apply groups of cooling,
  keyboard, system, charging, and app settings together.
- [Battery monitoring and charging](docs/battery.md): Linux battery telemetry,
  firmware-reported charging thresholds, and supported battery health mode.
- [System controls](docs/system-controls.md): camera, touchpad, airplane mode,
  and optional restore-at-login behavior where a supported control path exists.
- [Settings](docs/settings.md): appearance and color themes, notifications,
  update checks, version-matched release notes, window behavior, system
  status, and project links.
- [Maintainers](docs/maintainers.md): project contributor profiles and links.
- Native Rust desktop app and system service, C hardware library, and DKMS
  keyboard driver, with X11 and Wayland session support.
- [Performance modes](docs/performance.md): explicit profile selection for
  the gated ALG firmware path and Acer models whose kernel exposes a recognized
  writable platform profile.
<!-- - [Key remapping](docs/key-remapping.md) is a generic Linux software feature,
  not Acer firmware FlexiKey support, and is hidden from the regular sidebar. -->

See the [AcerCtl documentation index](docs/index.md) for the full app guide and
notes on feature availability and hardware limits. [Hardware interfaces](docs/hardware-interfaces.md)
explains the Linux Acer drivers AcerCtl can use. Contributors can start with the
[architecture guide](docs/architecture.md) for the runtime, backend and build
layout.

## Screenshots and theme preview

The screenshots below show AcerCtl's Vice City color theme. The animated
preview shows the Appearance settings; select it to open the original video.

[![Animated preview of AcerCtl's Vice City theme in Settings](docs/screenshots/settings-appearance-preview.gif)](docs/screenshots/settings-appearance.mp4)

[Open the original 24-second theme video](docs/screenshots/settings-appearance.mp4).

| [Dashboard](docs/dashboard.md) | [Cooling](docs/cooling.md) |
| --- | --- |
| ![AcerCtl Linux dashboard with CPU and GPU temperatures, fan speeds, and keyboard lighting](docs/screenshots/dashboard.png) | ![AcerCtl cooling page with AcerCtl, Automatic, Max, and Custom fan modes](docs/screenshots/cooling-fan-modes.png) |
| [Custom fan curve](docs/cooling.md) | [Keyboard lighting](docs/keyboard-lighting.md) |
| ![Editable AcerCtl CPU and GPU fan curve with temperature and duty controls](docs/screenshots/cooling-custom-fan-curve.png) | ![AcerCtl keyboard RGB lighting and effect controls](docs/screenshots/keyboard-lighting.png) |
| [Presets](docs/presets.md) | [System controls](docs/system-controls.md) |
| ![AcerCtl local presets for cooling, keyboard lighting, battery, and system settings](docs/screenshots/presets.png) | ![AcerCtl camera, touchpad, and airplane mode controls](docs/screenshots/system-controls.png) |
| [Battery and FlexiCharger](docs/battery.md) | [Settings and notifications](docs/settings.md) |
| ![AcerCtl battery status and firmware charging limits](docs/screenshots/battery.png) | ![AcerCtl notification settings for background failures, temperature, and releases](docs/screenshots/settings-notifications.png) |
| [System status and updates](docs/settings.md) | [Maintainers](docs/maintainers.md) |
| ![AcerCtl system status report and software update settings](docs/screenshots/settings-system-status-updates.png) | ![AcerCtl project maintainers page](docs/screenshots/maintainers.png) |

## Supported Acer laptops and feature maturity

The Acer ALG family is supported. Other Acer families remain **experimental**
until their model-specific hardware paths have been tested. The table
distinguishes family support from the exact model, BIOS, and controls with
documented hardware checks.

| Acer model or interface | Status | Evidence and current limits |
| --- | --- | --- |
| **Acer ALG family**, including **AL15G-52** and **AL15G-53** | **Supported** | The project supports the whole ALG family; AL15G-52 is verified. Firmware Automatic/Max response and fan RPM were checked on AL15G-53 BIOS 1.07.01TACI1. Performance writes use the same allow-listed profile path for AL15G-52/-53 on that BIOS; the contributor tested the mapping on AL15G-53. |
| **Aspire 7 A715-79G** | **Experimental** | This is a separate Aspire model path, not an ALG model. AcerCtl has no hardware test for it. Startup requests Automatic and disables fan controls if that request fails. ALG-specific performance profiles and camera/touchpad EC switches are disabled; a recognized kernel platform profile may be available if the running kernel exposes one. |
| **Nitro and Predator** with a matching Linuwu-Sense group | **Experimental** | Optional firmware Automatic/Max, four-zone RGB (one color across zones), hwmon telemetry, and kernel platform profiles when exposed. No specific model has been hardware-verified by this project; Linuwu-Sense is installed separately. |
| **Other Acer laptops**, including other Aspire, Swift, and TravelMate models | **Interface-detected only** | Read-only hwmon telemetry, a user-controlled battery health mode, or a recognized kernel performance profile may appear when the kernel exposes those interfaces. This is not model-wide fan, RGB, or firmware-control support. |

The Aspire 7 A715-79G is a separate Acer product from the ALG family. Its
experimental support path does not change or limit ALG-family support.

Nitro/Predator controls require the separately installed
[Linuwu-Sense kernel module](https://github.com/0x7375646F/Linuwu-Sense) and its
matching model-specific sysfs attributes. AcerCtl does not install, load, or
configure it. Linuwu-Sense's installer blacklists the in-kernel `acer_wmi`
module, while AcerCtl's package loads `acer_wmi` at boot and includes it in
the initramfs; those configurations can conflict. AcerCtl leaves module and
initramfs configuration unchanged. Confirm the required interface and resolve
the module conflict before expecting these controls to work.

## Safety and hardware safeguards

- **Model and feature gates:** the daemon selects a backend from Acer DMI data
  and the required kernel interfaces. The GUI hides unsupported controls, and
  the daemon checks the capability again before writes.
- **Nitro/Predator fans:** only explicit Automatic (0,0) and Max (100,100)
  requests are sent through Linuwu-Sense. AcerCtl checks the reported state
  after a write; an intermediate or unreadable state stays read-only. It does
  not change or restore fan mode during daemon startup.
- **Aspire 7 A715-79G:** this experimental path requests firmware Automatic at
  startup; if that request fails, fan controls are disabled. Software curves
  are not enabled for this model.
- **ALG-family software curves:** curve temperatures must increase and duty
  must stay within 20–100%. The daemon reads CPU and GPU temperatures every
  two seconds while a curve is active. A failed reading or CPU temperature of
  90°C or more stops the curve and requests firmware Automatic; shutdown also
  attempts to return an active curve to Automatic. A hard crash or power loss
  cannot run that cleanup. On this backend, a previously selected fan mode or
  curve may be restored when the daemon starts.
- **Battery and charging:** battery health changes require a user action and
  are read back. FlexiCharger accepts only percentages reported by firmware
  and verifies the resulting limits.
- **Native Acer WMI fan attributes:** AcerCtl does not write `pwm*_enable`;
  the kernel's full-speed value maps to firmware Turbo, so it is not exposed
  as a generic Max control.

These checks reduce avoidable risk; they cannot substitute for testing on the
exact laptop and BIOS. Keep firmware Automatic as the normal setting on an
experimental model, and do not treat a family name as proof of compatibility.
See the [Cooling guide](docs/cooling.md), [Battery guide](docs/battery.md), and
[hardware interface notes](docs/hardware-interfaces.md) for details.

FlexiCharger uses the firmware-reported charging percentages, rejects values
the firmware does not offer, and reads the selected limits back after applying
them. Use **Refresh** to reread limits after changing them in BIOS. See the
[Battery guide](docs/battery.md) for controls and limitations.

The Performance page and sidebar entry appear only when the daemon sees a
writable profile interface, recognized choices, and a valid current profile.
The same state appears as a read-only Dashboard card. The ALG firmware path is
gated to AL15G-52/-53 BIOS `1.07.01TACI1`; other Acer models can use the kernel's
standard platform-profile interface when it exposes Acer choices. Higher-power
changes require external power and AcerCtl blocks them at 90°C when a CPU
temperature reading is available. Readback confirms the reported profile ID,
not actual power draw or temperature. See the
[Performance mode notes](docs/performance.md) for model gates and limits.

System Controls uses the laptop's Acer EC switches for camera and touchpad and
the Linux kernel `rfkill` interface for airplane mode. A control is shown as
unavailable when the device or required permission is absent; AcerCtl does not
depend on desktop settings APIs for these controls. Fn-key state changes are
reflected when the device reports them. See the
[System controls guide](docs/system-controls.md).

The graphical application does not require GTK or Libadwaita. It uses the
system's X11 or Wayland session and communicates with the existing system
daemon over D-Bus. Live telemetry is requested from the daemon and falls back
to kernel `hwmon` sensors for CPU and GPU temperatures when the firmware
interface does not expose them. Linux graphics libraries (including X11/Wayland and
xkbcommon) are still supplied by the distribution. The source installer
supports Debian/Ubuntu, Arch, Fedora/RHEL, and openSUSE package managers. It
builds the application from Rust sources and requires Rust 1.88 or newer; when
the distribution Rust package is older, the installer sets up the stable
toolchain under `/opt/acerctl`.

Prebuilt packages are produced for Debian (`.deb`), RPM (`.rpm`), and
Arch (`.pkg.tar.zst`). Packages include the application, system daemon, DKMS
driver sources, desktop entry, and service integration. Kernel headers matching
the running kernel are needed to build the DKMS driver. If the package hook
reports missing headers, install them and run `sudo dkms autoinstall`.

These packages cover the listed packaging families, not every Linux
distribution. Other distributions need a compatible package manager and
dependencies or a distribution-specific recipe.

## Installation

Join the [AcerCtl Discord community](https://discord.com/invite/4eE6hSPwXr)
for support, bug reports, feature requests, and project announcements.

Clone the repository

```bash
git clone https://github.com/stanlysilas/acerctl.git
cd acerctl
sudo ./install.sh
```

On Arch-based systems, update the system first (`sudo pacman -Syu`). The
installer uses the existing package database instead of refreshing it, and it
reuses a compatible existing Rust toolchain or installs one under `/opt` when
needed.

or

```bash
wget https://raw.githubusercontent.com/stanlysilas/acerctl/master/install.sh
chmod +x install.sh
sudo ./install.sh
```

or

**Add the package repository so later releases update with the system package manager. (Recommended)**

The repository is signed and published from each release to
[stanworks.dpdns.org/acerctl](https://stanworks.dpdns.org/acerctl).
The repository has its own landing page for setup instructions and its signing-key
fingerprint. After the one-time setup,
`sudo apt upgrade`, `sudo dnf upgrade`, or `sudo pacman -Syu` installs newer
AcerCtl packages.

Debian, Ubuntu, Linux Mint, and MX Linux:

```bash
curl -fsSL https://stanworks.dpdns.org/acerctl/acerctl-repo.asc | sudo gpg --dearmor -o /usr/share/keyrings/acerctl.gpg
echo "deb [signed-by=/usr/share/keyrings/acerctl.gpg] https://stanworks.dpdns.org/acerctl/deb stable main" | sudo tee /etc/apt/sources.list.d/acerctl.list
sudo apt update
sudo apt install acerctl
```

Fedora, RHEL, and Nobara:

```bash
sudo rpm --import https://stanworks.dpdns.org/acerctl/RPM-GPG-KEY-acerctl
sudo curl -fsSL -o /etc/yum.repos.d/acerctl.repo https://stanworks.dpdns.org/acerctl/acerctl.repo
sudo dnf install acerctl
```

Arch, EndeavourOS, CachyOS, and Manjaro: follow the pacman block on the
repository page (it includes the current key fingerprint).

A one-off package is also attached to each
[GitHub Release](https://github.com/stanlysilas/acerctl/releases/latest).

The application is named **Acer Ctl**. After installation, launch it from the
applications menu or run `acerctl`. Package upgrades replace the previous
package identity, and the previous executable name remains as a compatibility
launcher for existing shortcuts.

After installation, run

```bash
sudo usermod -aG acercontrol yourusername
```

And reboot the laptop when convenient.

The DKMS keyboard driver is included in the initramfs on systems using dracut,
initramfs-tools, or mkinitcpio. This lets it set a default keyboard light
before the disk-encryption passphrase prompt. After the encrypted system starts,
the daemon restores the saved color and brightness. Rebuilding the initramfs is
best-effort during installation; if a package hook reports a failure, install
matching kernel headers and rebuild the initramfs for the running kernel.

Settings includes **General**, **Updates**, **Appearance**, and
**Notifications** tabs. The **Updates** tab checks for the latest GitHub
release and shows **What's new?** from the release tag matching the installed
version. Use **Check for updates** to check manually; AcerCtl provides the
release link and leaves downloading and installation to you. The
**Notifications** tab can enable daily background checks with one desktop
notification for each release. See the [Settings guide](docs/settings.md) for
update, notification, and system-status details.

The **Appearance** tab lets you choose Dark, Light, or System appearance and
the Default, Blue, or Vice City accent theme. Icon selection is currently
hidden. In the **Notifications** tab, each alert setting has a **Test** button.

The **Presets** page saves named AcerCtl setups locally and applies their
available settings through supported hardware, kernel, and app interfaces. A
preset can include fan mode and curve values, keyboard RGB and effects, camera,
touchpad and wireless states, FlexiCharger limits, appearance, and keyboard
inactivity behavior. Hardware settings that cannot be read when a preset is
saved are omitted. Performance Mode is not included in presets and is never
changed by one. Existing keyboard-lighting profiles are carried into the Presets page
on first launch. The page also includes Everyday, Gaming, Battery Care, and
Custom Cooling starter presets. Each built-in preset has checkboxes for its
setting groups; unchecked groups retain their current values. Built-ins leave
system controls, app preferences, and Performance Mode unchanged.
See the [Presets guide](docs/presets.md) for the available groups and starter
settings.

Keyboard color, brightness, breathing animation, and the selected fan mode are
restored by the system daemon after it starts. The keyboard inactivity timeout
is saved per user. When enabled, a small background process starts in the
system tray at desktop login; desktop notifications can also start this service
without showing a tray icon. Notifications use the standard Freedesktop
Desktop Notifications D-Bus API, so AcerCtl does not depend on GNOME, KDE, or a
particular distribution. The desktop notification service controls their
appearance and history; notifications are unavailable when the graphical
session has no notification service. The Notifications tab can enable alerts
for background failures and CPU/GPU temperature thresholds. Choosing **Off**
for all background features removes the login startup entry. The **Minimize to
system tray when closing the window** option is
available in Settings. When enabled, closing the window exits the UI process
while leaving the tray and inactivity controller running. The tray menu can
open the Dashboard, Cooling, Keyboard lighting, System controls, Battery, and
Settings. Its **Presets** submenu quick-applies either saved presets or
ready-to-use presets, selected on the Presets page. The **Performance** shortcut
is shown only when AcerCtl detects valid performance-mode support. **Check for
updates** reports its result in a desktop notification without opening the
window. The tray icon and menu icons use monochrome artwork. **Open AcerCtl**
focuses an existing window or opens one, and **Quit** stops the background
process. This separate process model also
supports Wayland, where native windows cannot be hidden after mapping. If the
desktop session has no StatusNotifier tray host, the app opens visibly so it
stays accessible.

Keyboard inactivity detection uses the standard Wayland
`ext-idle-notify-v1` protocol or the X11 ScreenSaver extension. System theme
preference is read through the XDG Desktop Portal Settings interface. These
features do not probe desktop-specific settings services. Diagnostics are
written to `$XDG_STATE_HOME/acerctl/acerctl.log`, or
`~/.local/state/acerctl/acerctl.log` when `XDG_STATE_HOME` is unset. Set
`RUST_LOG=acerctl=debug` when launching the application to include detailed
diagnostics. The log rotates to
`acerctl.log.1` on the next launch after the active log exceeds 1 MiB. See the
[Keyboard lighting guide](docs/keyboard-lighting.md) for RGB and inactivity
settings.

## Display Sync

In **Keyboard RGB**, choose **Display sync** under **Keyboard effects** to match
the whole keyboard to the sampled average color of a display. X11 uses the
primary monitor. Wayland uses PipeWire and a desktop portal with ScreenCast
support. Choose the display when your desktop asks what to share. See the
[Keyboard lighting guide](docs/keyboard-lighting.md) for setup details.

Screen pixels are processed locally in memory. The hardware daemon receives only
RGB values, and the saved manual color is preserved. Choose **Off** to return to
the manual color. Changing the manual color, selecting another effect, or closing
the AcerCtl window also stops display sync.

## Installation Count and Privacy

On first launch, AcerCtl creates a random installation ID, stores its SHA-256
hash in the user's application data directory, and attempts to register that
hash once with the public installation counter. If the request cannot reach
the internet, the app retries while it remains open and on a later launch.
The server stores only unique hashes; it does not store first-seen or last-seen
dates. The Settings page shows the installation ID and registration status.
The [Settings guide](docs/settings.md) explains what this counter stores.

The counter does not receive laptop model, hardware readings, settings, or
activity history. Cloudflare may process standard network connection metadata
to serve the request. The website displays the total number of registered
installations. This is an installation count, not a verified count of people;
removing AcerCtl's local data can create a new installation ID.

The Cooling page can apply custom CPU and GPU fan curves with two editable
temperature/duty points per fan. The applied curve and its points are saved and
restored by the daemon after reboot. The daemon interpolates the curve and
updates the fans every two seconds using Acer's manual fan interface. It returns
to firmware Automatic control during shutdown, if a required temperature reading
fails, or if the CPU reaches 90°C. Read the [Cooling guide](docs/cooling.md)
for fan modes, curve settings, and recovery behavior.

If Secure Boot is enabled, or if you plan to enable it later, complete the MOK enrollment described in the Additional Setup section.

The installer does not reboot the system automatically.

## Additional Setup

### Secure Boot and DKMS Module Signing

Acer Ctl uses DKMS to build its kernel modules. The modules are signed with a local DKMS Machine Owner Key (MOK) so they can be loaded when UEFI Secure Boot is enabled.

The source installer and package hooks create the DKMS signing key when
needed. On a fresh interactive package install with Secure Boot enabled, the
hook offers to queue enrollment. On non-interactive installs and upgrades, it
prints the command to run manually instead of interrupting the package
transaction.

The installer does not change Secure Boot settings and does not reboot the system automatically.

If enrollment was not queued during installation, enroll the DKMS certificate:

```bash
sudo mokutil --import /var/lib/dkms/mok.pub
```

You will be asked to create a temporary enrollment password.

Reboot when convenient and complete the enrollment through the UEFI MOK Manager:

1. Select `Enroll MOK`.
2. Select `Continue`.
3. Select `Yes`.
4. Enter the password created with `mokutil --import`.
5. Reboot.

After the system starts, verify that the certificate is enrolled:

```bash
sudo mokutil --test-key /var/lib/dkms/mok.pub
```

You can also verify that the Acer module is signed:

```bash
modinfo acer_keyboard | grep -E '^(signer|sig_key|sig_hashalgo):'
```

A correctly signed module should show:

```text
signer:         DKMS module signing key
sig_key:        <your enrolled MOK fingerprint>
sig_hashalgo:   sha512
```

If Secure Boot is enabled and the MOK has not been enrolled, the kernel will reject the Acer modules with an error such as:

```text
Key was rejected by service
```

No reinstallation is required after enrolling the MOK. The existing signed modules can be loaded normally.

### Kernel Taint and Device Security

Because Acer Ctl's DKMS modules are built outside the upstream Linux kernel tree, Linux marks the running kernel as tainted when an Acer module is loaded.

Therefore, even when:

- Secure Boot is enabled
- the Acer modules are cryptographically signed
- the MOK is enrolled
- the modules load successfully

Fedora's device security report may still show:

```text
Linux Kernel Verification: ! Fail (Tainted)
```

This is expected for an out-of-tree DKMS driver.

The kernel's taint value distinguishes an out-of-tree module from an unsigned module. An out-of-tree module sets the `4096` taint bit, while an unsigned module sets the `8192` taint bit.

You can inspect the current taint state with:

```bash
cat /proc/sys/kernel/tainted
```

You can verify Secure Boot with:

```bash
mokutil --sb-state
```

And verify the Acer module signature with:

```bash
modinfo acer_keyboard | grep -E '^(signer|sig_key|sig_hashalgo):'
```

A kernel taint caused by a correctly signed out-of-tree module does not mean that Secure Boot rejected the module or that the module is unsigned.

Removing this particular taint would require the driver to become an upstream/in-tree Linux kernel driver. The taint should not be manually cleared because it is a diagnostic state maintained by the kernel.

## Uninstall

```bash
sudo ./uninstall.sh
```

## Architecture and hardware interfaces

The AcerCtl GUI is a Rust/Iced desktop app; it sends most hardware-control
requests to the Rust `acer-control-daemon` system service over D-Bus. The
daemon detects the laptop and available kernel interfaces, then selects a
model backend that advertises only the controls it can use. Backend-managed
hardware requests go through the C library and AcerCtl DKMS interface where
required, or Linux `hwmon` and battery power-supply interfaces. The GUI uses
direct kernel paths for a few system controls, including `rfkill`. Nitro and
Predator support can also use the separately installed Linuwu-Sense sysfs
interface.

```mermaid
flowchart LR
    GUI["AcerCtl desktop app<br/>Rust + Iced"] -->|"D-Bus controls"| Daemon["acer-control-daemon<br/>Rust system service"]
    GUI -->|"direct system controls"| Session["Linux session + rfkill"]
    Daemon --> Detect["DMI identity +<br/>kernel feature detection"]
    Detect --> Backend["Model-specific backend<br/>capability gates"]
    Backend --> Native["C hardware library +<br/>AcerCtl DKMS interface"]
    Backend --> Kernel["Linux acer_wmi / hwmon /<br/>battery power-supply"]
    Backend --> Optional["Optional Linuwu-Sense<br/>Nitro/Predator sysfs"]
    Daemon --> State["Local daemon state<br/>and fan watchdog"]
```

This separation keeps device-specific writes in the backend while the GUI
shows only advertised features. The `acer_wmi` driver, AcerCtl's own
`acer_acpi` / DKMS interface, and Linuwu-Sense are separate components; they
are not interchangeable firmware APIs.

## Project Structure

```text
driver/             AcerCtl DKMS kernel module sources
daemon/             Rust D-Bus service and model-specific backends
gui/                Rust/Iced desktop interface and session integration
lib/                C hardware library and Rust FFI boundary
packaging/          Distribution packages and service integration
docs/               User guides, screenshots, and hardware notes
telemetry-worker/   Public installation-count service
```

## AcerCtl Linux hardware-control FAQ

### Is AcerCtl a NitroSense or PredatorSense alternative for Linux?

It provides selected Linux laptop controls—such as firmware fan modes,
keyboard lighting, telemetry, and battery health—when a model exposes a
supported interface. It does not promise feature parity with NitroSense or
PredatorSense. Nitro and Predator support is experimental and currently
requires the separately installed Linuwu-Sense kernel module.

### Does AcerCtl support every Acer Aspire, Nitro, Predator, or Swift laptop?

No. Acer product families contain different firmware and hardware interfaces.
Use the [support matrix](#supported-acer-laptops-and-feature-maturity) to see
the exact tested model and the experimental candidates. Other models may expose
read-only sensors or battery modes without supporting fan or RGB controls.

### What does the Linux `acer_wmi` driver do?

`acer_wmi` is an in-kernel driver for Acer firmware features that vary by
model. AcerCtl reads safe sensor interfaces where available and avoids native
full-speed PWM writes because that value maps to firmware Turbo on the
supported kernel path. See [hardware interface notes](docs/hardware-interfaces.md).

### Which Acer controls are safe to use on an untested model?

The compatibility table identifies controls with direct hardware evidence.
On an experimental model, keep the firmware fan mode on Automatic until the
exact laptop and BIOS have been tested. Feature detection and software
guardrails reduce risk, but they cannot certify unknown firmware behavior.

## Current Status

### Implemented

- Dashboard, system status, and local presets
- Keyboard RGB lighting, effects, display sync, and live keyboard preview
- Firmware Automatic/Max modes, AcerCtl fan mode, and custom CPU/GPU curves
- Camera, touchpad, and airplane-mode controls where supported
- FlexiCharger controls for firmware-reported charging windows
- Optional battery health mode when both supported modes or the recognized
  legacy health-mode attribute are exposed
- Maintainers page, installation counter, update checks, and desktop notifications
- D-Bus daemon, DKMS driver, package hooks, and initramfs integration
- Capability-gated performance profiles for AL15G-52/-53 on the allow-listed
  BIOS, plus kernel platform profiles exposed for other Acer models

### Planned

- Model-specific validation for additional Acer laptop and BIOS combinations
- Validate performance profiles on additional model, BIOS, and kernel combinations
- Firmware updates

## License

GPL-3.0-or-later

## Discord Community

The **[AcerCtl Discord community](https://discord.com/invite/4eE6hSPwXr)** is
used for community discussion, support, bug reports, feature requests, and
project announcements.
