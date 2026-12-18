# AcerCtl architecture

This guide describes how AcerCtl is assembled and how a hardware request moves
from the desktop app to a model-specific control path. It is intended for
contributors and maintainers. The [README support matrix](../README.md#supported-acer-laptops-and-feature-maturity)
is the source of truth for current model support and evidence.

## System overview

AcerCtl separates the logged-in desktop application from a privileged system
daemon. The GUI presents controls and user-session features. The daemon owns
hardware detection and applies model-specific policy. Lower layers provide a
shared C/IOCTL path and, for some generic features, direct reads or writes to
Linux kernel interfaces.

```mermaid
flowchart LR
    subgraph session[Logged-in desktop session]
        GUI[acerctl GUI\nRust + Iced]
        BG[Optional GUI background process\ntray, hotkeys, idle behavior]
        SESSION[Desktop APIs\nX11, Wayland, portals, PipeWire]
        PREFS[User preferences\nXDG config directory]
    end

    subgraph system[System services]
        BUS[System D-Bus]
        DAEMON[acer-control-daemon\nRust + Tokio]
        POLICY[HardwareBackend\ncapabilities + model policy]
        CABI[libacercontrol\nC ABI and IOCTL wrappers]
    end

    subgraph kernel[Kernel and firmware interfaces]
        DEVICE[/dev/acer_io]
        DRIVER[AcerCtl DKMS driver stack]
        SYSFS[Linux sysfs\nhwmon, power_supply, rfkill]
        SENSE[Optional Linuwu-Sense sysfs]
        FW[Acer firmware / EC]
    end

    GUI -->|daemon-managed controls| BUS --> DAEMON --> POLICY
    GUI <--> SESSION
    GUI --> PREFS
    GUI -->|driver status and direct switches| CABI
    GUI -->|rfkill and telemetry fallback| SYSFS
    BG <--> SESSION
    BG --> BUS
    POLICY --> CABI --> DEVICE --> DRIVER --> FW
    POLICY --> SYSFS
    POLICY --> SENSE --> FW
```

The drawing shows the main paths, not every optional desktop integration.
Most hardware controls use D-Bus. Some GUI functions use direct kernel paths:
camera/touchpad switches use `libacercontrol`, airplane mode uses Linux
`rfkill`, and telemetry can fall back to kernel sensor files. Keyboard
inactivity detection uses the X11 ScreenSaver extension or a Wayland
idle-notification protocol; appearance and display color sync use session APIs
when available.

## Processes and startup

### Desktop application

`gui/src/main.rs` starts the Iced window process. It enforces one visible
instance per user and routes later launches or page requests to that instance.
If a user enabled tray, hotkey, notification, keyboard-effect, remapping,
restore-at-login, or idle behavior, AcerCtl can start the same executable with
`--background`. That user-session process owns tray and desktop integrations;
it is separate from the root system daemon.

The GUI keeps presentation and interaction state in `gui/src/app/`. Page and
component code sends messages to the app reducer; the updated state feeds the
view. D-Bus client wrappers live in `gui/src/libacercontrol/dbus.rs`. Local
settings and presets live in other `gui/src/` modules and use the user's XDG
configuration directory.

### System daemon

The package installs `acer-control-daemon.service` as a root-owned system
service. At startup `daemon/src/main.rs` asks `daemon/src/hardware.rs` to
detect the laptop and available interfaces, rejects unsupported hardware,
constructs a backend, and owns the system-bus name
`io.github.stanlysilas.AcerControl` at
`/io/github/stanlysilas/AcerControl`.

The daemon runs a Tokio watchdog every two seconds. It calls the backend's fan
curve tick; that method does nothing unless a supported software curve is
active. On shutdown, model backends can perform their documented cleanup.

### Hardware selection

Detection first tries `libacercontrol` through the Rust FFI. When that context
is unavailable or does not identify a supported model, detection checks
selected Acer kernel interfaces under sysfs. It does not select controls from
a product-name prefix alone. The result carries the detected platform,
interface and any unique sensor or battery-control path that passed probing.

| Detected path | Selection | Policy boundary |
| --- | --- | --- |
| ALG family | Acer DMI identity and the project `acer_acpi` interface reported by the C library | Existing ALG-family controls, with feature and write validation in the backend. The project supports the whole ALG family; AL15G-52 is verified. The documented live fan RPM check is AL15G-53 BIOS 1.07.01TACI1. |
| Aspire 7 A715-79G | Separate strict product, board and `acer_acpi` interface identity | Experimental Automatic/Max path. Startup requests Automatic; fan controls are hidden if that request fails. It is not an ALG model. The ALG-specific profile mapping is not used; a recognized kernel platform-profile provider may be exposed independently. |
| Generic Acer kernel interfaces | Acer vendor DMI plus a unique `acer` hwmon path, supported battery-health path, matching Nitro/Predator Linuwu-Sense path, or Acer-named platform-profile provider | Telemetry is read-only. Battery health requires an explicit user action and readback. Linuwu-Sense fan writes are limited to explicit Automatic/Max and checked by readback. Performance profiles use only the provider's recognized writable choices and are read back after an explicit Apply. |

The internal enum name `AcerWmi` labels the generic kernel-interface backend;
it does not mean that AcerCtl writes the upstream Linux `acer_wmi` fan
attributes. See [Hardware interfaces](hardware-interfaces.md) and the README
support matrix for the interface prerequisites and maturity of each model.

## Daemon-managed hardware request path

1. A page gathers a user action and calls the GUI's typed D-Bus client.
2. The request crosses the system bus to `AcerControlDBus` in
   `daemon/src/dbus.rs`.
3. The D-Bus adapter forwards it to `AcerService` in
   `daemon/src/service.rs`.
4. `AcerService` delegates to the selected `HardwareBackend` implementation.
   That backend validates values, checks the selected model/interface path,
   performs the operation and verifies readback where the interface supports
   it.
5. The result returns through D-Bus. The GUI updates its view or reports an
   unavailable/error state.

The daemon returns a `HardwareCapabilities` set to the GUI. The GUI uses it to
hide or disable controls the selected model does not provide. This is a
presentation rule only: each backend also guards its own operations, so a
hidden control is not the only safety boundary.

### Direct GUI paths

Some controls intentionally bypass the system daemon. `gui/src/system_controls.rs`
uses `libacercontrol` for the camera/touchpad switches and Linux `rfkill` for
airplane mode. The GUI can also use the shared C library or kernel sensor files
for status and telemetry fallback. The package's udev rules grant the
`acercontrol` group access to the relevant device nodes. These paths use their
own availability and permission checks; they do not implement model-specific
fan policy.

Key-remapping D-Bus operations additionally check the caller's group
membership. The daemon runs as root to access the system driver and privileged
hardware paths. The GUI itself remains a normal user process.

## Component boundaries

### GUI: `gui/`

The GUI is a Rust 2024 application built with Iced. `gui/src/app/` contains
the central state, messages, page navigation and views. `gui/src/components/`
contains shared controls. `gui/src/libacercontrol/dbus.rs` provides the system
daemon client. Other modules handle user-session work such as notifications,
tray integration, global shortcuts, presets, display synchronization,
keyboard effects, inactivity dimming and key remapping.

Hardware and session preferences are distinct. User settings are stored under
the user's XDG config directory; the daemon's hardware state is stored under
the system service account's AcerCtl config directory. Presets are user-owned
requests and do not establish that a setting is supported by the current
hardware.

### Daemon: `daemon/`

The daemon is a Tokio-based Rust service. `hardware.rs` detects hardware,
`backend.rs` defines capabilities and the `HardwareBackend` contract,
`models/` implements model policies, `service.rs` coordinates the operations,
and `dbus.rs` exports them. `state.rs` loads the supported backend's saved
state. `hwmon.rs` and `sysfs.rs` implement Linux interface reads and writes.
`animation.rs` owns effects routed through the active backend.

The backend is the device-policy boundary. The GUI should not infer hardware
support from a marketing name, and a new backend should not inherit another
model's write paths unless its identity and firmware evidence justify that
behavior.

### Shared C library: `lib/`

`libacercontrol` is built with Meson and exposes a C API used by the daemon and
GUI. It opens `/dev/acer_io`, exchanges commands defined in
`driver/include/acer_io_ioctl.h`, and supplies hardware identity, status,
telemetry and control helpers. Rust bindings are declared in
`daemon/src/ffi.rs` and `gui/src/libacercontrol/`.

### Kernel driver: `driver/`

The DKMS package builds AcerCtl's kernel modules from this directory. The
`acer_io` module creates `/dev/acer_io` and implements the IOCTL boundary;
`acer_keyboard` handles the laptop keyboard/input integration; Acer ACPI and
WMI adapters provide the firmware methods used by the C library. The module
called `acer_wmi` in this project is a project protocol adapter; Linux also
ships an independent in-kernel module with that name. Treat those as separate
implementations when tracing module loading or interface ownership.

The shared C library talks to the project's device ABI. Generic sensor and
battery paths instead use kernel-owned sysfs files. The optional Nitro and
Predator path reads Linuwu-Sense sysfs attributes. AcerCtl does not install or
manage Linuwu-Sense; its module-loading prerequisites and conflict with
`acer_wmi` are described in [Hardware interfaces](hardware-interfaces.md).

### Packaging: `packaging/`

Packaging scripts assemble the application, daemon, shared library, DKMS
sources, desktop entry, systemd unit, D-Bus activation/policy, module-load
configuration and distribution hooks. The service starts the daemon as root;
the user-facing app remains a normal desktop process. Changes to module-load
or initramfs configuration can change which firmware driver owns an interface,
so they require deliberate cross-checking with supported hardware paths.

## Safety and failure handling

- Model detection and interface checks decide which capabilities are exposed.
- UI capability gating improves discoverability; backend checks protect write
  paths if a caller bypasses the UI.
- Fan curve points are range-checked. The ALG curve is updated every two
  seconds, and a failed required temperature read or CPU temperature at or
  above 90°C stops it and requests firmware Automatic. Shutdown also attempts
  to return an active curve to Automatic. A crash or power loss cannot run
  cleanup, and the ALG backend may restore its saved fan mode/curve at startup.
- The experimental Aspire path requests Automatic at startup and disables its
  fan controls if that request fails.
- Generic kernel-interface fan controls do not change mode at startup or
  restore saved mode. Linuwu-Sense writes are limited to Automatic/Max and
  checked against readback. Native Acer WMI PWM attributes are not written.
- Battery health mode requires explicit action and readback. FlexiCharger
  accepts firmware-advertised limits and verifies the result.
- Performance changes require an explicit Apply action, a currently recognized
  profile and external power for higher-power choices. When a CPU temperature
  sensor is readable, the daemon blocks a new higher-power choice at 90°C.
  The direct ALG driver path additionally checks the AL15G model/BIOS allowlist,
  PSF4 capability and CPCM value, serializes writes, and verifies CPCM readback.
  Readback confirms the reported profile, not actual power or thermal results.

These are guardrails in the software paths, not a guarantee about untested
firmware. See [Cooling](cooling.md), [Battery](battery.md) and
[Hardware interfaces](hardware-interfaces.md) for control-specific limits.

## Repository map

| Path | Responsibility |
| --- | --- |
| `gui/` | Rust/Iced application, user settings, session integrations and D-Bus client |
| `daemon/` | System service, hardware detection, backends, state and D-Bus API |
| `lib/` | Shared C library and device/IOCTL client |
| `driver/` | DKMS kernel driver sources and Acer hardware interface adapters |
| `packaging/` | System service, D-Bus policy, module setup and distribution package scripts |
| `docs/` | Public app guides, hardware-interface notes and contributor documentation |
| `.github/workflows/` | CI build, distribution packages, release publication and repository generation |
| `.github/release-notes/` | Curated release notes selected by version tag |

## Contributor workflow

When changing a feature, trace it through every layer it uses:

1. Confirm the exact DMI and kernel interface on the target model. Keep
   unrelated product lines and board identifiers separate.
2. Add or update backend detection and capabilities in `daemon/`; validate
   every user-controlled write in the backend, not just in the GUI.
3. Add the D-Bus method if needed, then update the typed client and GUI state
   or view. Keep session-only actions in the GUI process.
4. Update the relevant public page in `docs/` and the README support matrix.
   Document evidence, unsupported cases and the model/BIOS scope of hardware
   tests.
5. Run the checks relevant to changed layers. The CI workflow is the canonical
   reference for package builds; the core local build checks are:

   ```bash
   bash -n install.sh uninstall.sh packaging/build-package.sh packaging/repo/build-repo.sh packaging/scripts/postinstall.sh packaging/scripts/postremove.sh packaging/scripts/rebuild-initramfs.sh
   meson setup target/ci-lib lib --prefix=/usr --libdir=lib --buildtype=release
   meson compile -C target/ci-lib
   cargo check --locked --manifest-path daemon/Cargo.toml
   ACERCONTROL_LIB_DIR="$PWD/target/ci-lib" cargo check --locked --manifest-path gui/Cargo.toml
   make -C driver
   git diff --check
   ```

   Use a fresh build directory if `target/ci-lib` already exists. Kernel
   module compilation also needs headers matching the build target. The CI
   workflow runs these builds and creates Debian, RPM and Arch packages. For
   Rust edits, format and check only the changed files so their child modules
   are not swept into unrelated style changes:

   ```bash
   rustfmt --edition 2024 --config skip_children=true path/to/changed_file.rs
   rustfmt --check --edition 2024 --config skip_children=true path/to/changed_file.rs
   ```

   The repository currently has formatting drift in unchanged files, so a
   whole-project `cargo fmt --all -- --check` does not pass and would require
   unrelated style edits. CI does not currently run rustfmt.
6. Before a release, review the full diff and staged file list. Public release
   content belongs in `README.md` and `docs/`; keep internal planning material
   out of release commits. Add `.github/release-notes/vX.Y.Z.md` for the exact
   version tag; the release workflow uses it when publishing the tag.

Hardware changes still need checks on the actual laptop and firmware before
the support matrix should claim verified behavior. See the
[documentation index](index.md) for the public guides and
[hardware-interface notes](hardware-interfaces.md) for driver prerequisites.
