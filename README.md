# AcerCtl

Modern Linux control center for supported Acer gaming laptops. Visit the
[AcerCtl website](https://acerctl.vercel.app) for project information and
community links.

## Features

- Native Rust interface built with iced (X11 and Wayland)
- Dashboard
- FlexiCharger charging windows and firmware battery status
- Read-only Performance profile status where supported
- System Controls for camera, touchpad, and airplane mode
- Optional restore-at-login for system controls
- Keyboard RGB control with display color sync
- Live keyboard preview
- Maintainers page with locally cached GitHub avatars
- System D-Bus daemon
- DKMS kernel driver
- Live fan monitoring
- Temperature-driven custom CPU and GPU fan curves
- Keyboard and system-control state restoration after login or reboot
- Early keyboard lighting restoration through initramfs integration
- System and kernel-driver status
- Installation counter with a displayed installation ID
- Manual GitHub release checks from Settings
- Automatic installation

## Supported Hardware

Currently tested on

- Acer ALG AL15G-53
- Acer ALG AL15G-52

The ALG AL15G-52 and AL15G-53 use one shared ALG-family backend. Other
Clevo-based Acer laptops may work but are currently untested. The Battery page
applies charging windows through the firmware's own FlexiCharger command. It
offers only the start and stop percentages the firmware reports, rejects
windows the firmware does not offer, and reads the setting back after applying
it. Use **Refresh** to reread it after changing it in BIOS. The write path
follows the AL15G-52 FlexiCharger implementation; it has not been exercised on
physical hardware in this repository, so confirm the result on your model.
Performance profile readback is currently limited to the
verified AL15G-53 firmware path; other hardware may show the last profile set by
AcerCtl or report it unavailable.

System Controls uses Acer EC switches for camera and touchpad when
`/dev/acer_io` is available. Without those hardware switches, camera privacy
and touchpad settings use GNOME's `gsettings` schemas, so those fallbacks are
GNOME-specific and may be unavailable on KDE or other desktops. Airplane mode
uses the kernel `rfkill` interface on all desktops, with GNOME's radio service
only as a fallback when direct access is denied. Fn-key state changes are
reflected when the desktop or EC exposes them.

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

The application version and device status are available in **Settings**. Use
**Check for updates** to query the latest published GitHub release; the app
provides a release link and leaves downloading and installation to you.

Keyboard color, brightness, breathing animation, and the selected fan mode are
restored by the system daemon after it starts. The keyboard inactivity timeout
is saved per user. When enabled, a small background process starts in the
system tray at desktop login; choosing **Off** removes that login startup
entry. The **Minimize to system tray when closing the window** option is
available in Settings. When enabled, closing the window exits the UI process
while leaving the tray and inactivity controller running. The tray menu can
reopen the window or quit the background process. This separate process model
also supports Wayland, where native windows cannot be hidden after mapping. If
the desktop session has no StatusNotifier tray host, the app opens visibly so
it stays accessible.

Keyboard inactivity detection uses the freedesktop ScreenSaver idle-time API
when available, GNOME Mutter's idle monitor as a GNOME fallback, and Wayland
idle-notification protocols (including KWin's protocol) on compositors that do
not expose a D-Bus idle counter. Diagnostics are written to
`$XDG_STATE_HOME/acerctl/acerctl.log`, or `~/.local/state/acerctl/acerctl.log`
when `XDG_STATE_HOME` is unset. Set `RUST_LOG=acerctl=debug` when launching the
application to include detailed fallback diagnostics. The log rotates to
`acerctl.log.1` on the next launch after the active log exceeds 1 MiB.

## Display Sync

In **Keyboard RGB**, choose **Display sync** under **Keyboard effects** to match
the whole keyboard to the sampled average color of a display. X11 uses the
primary monitor. Wayland uses PipeWire and a desktop portal with ScreenCast
support. Choose the display when your desktop asks what to share.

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

The counter does not receive laptop model, hardware readings, settings, or
activity history. Cloudflare may process standard network connection metadata
to serve the request. The website displays the total number of registered
installations. This is an installation count, not a verified count of people;
removing AcerCtl's local data can create a new installation ID.

The Cooling page can apply custom CPU and GPU fan curves with two editable
temperature/duty points per fan. The applied curve and its points are saved and
restored by the daemon after reboot. The daemon interpolates the curve and
updates the fans every two seconds using Acer's manual fan interface. It returns
to firmware Auto control during shutdown, if a required temperature reading
fails, or if the CPU reaches 90°C.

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

## Project Structure

```text
driver/
daemon/
gui/
lib/
packaging/
telemetry-worker/
```

## Current Status

### Implemented

- Dashboard and system status
- Keyboard RGB and live keyboard preview
- Fan monitoring, modes, and custom CPU/GPU curves
- Camera, touchpad, and airplane-mode controls
- FlexiCharger charging windows and supported performance-profile status
- Maintainers page, installation counter, and update checks
- D-Bus daemon, DKMS driver, package hooks, and initramfs integration

### Planned

- Broader performance-profile and battery controls for other models
- Manual fan control
- Firmware updates

## License

GPL-3.0-or-later

## Discord Community

The **[AcerCtl Discord community](https://discord.com/invite/4eE6hSPwXr)** is
used for community discussion, support, bug reports, feature requests, and
project announcements.
