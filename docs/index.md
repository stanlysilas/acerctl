# AcerCtl app guide

This guide describes the controls in the AcerCtl desktop app, including pages
that are currently hidden. Availability depends on the laptop, firmware, Linux
session, and the AcerCtl system service. A control that reports unavailable has
not been confirmed by that system; it should not be treated as a hardware
capability.

## Sidebar pages

- [Dashboard](dashboard.md): live processor and graphics readings, history,
  last preset, keyboard lighting, and supported performance mode in compact
  two-column card rows with full-width scrolling sections.
- [Presets](presets.md): save, select, apply, and delete named settings groups;
  includes starter presets.
- [Cooling](cooling.md): firmware modes, the AcerCtl fan curve, custom curves,
  and fan telemetry.
- [Keyboard lighting](keyboard-lighting.md): brightness, color, effects,
  display sync, and inactivity behavior.
- [System controls](system-controls.md): camera, touchpad, airplane mode, and
  restore-at-login behavior.
- [Battery](battery.md): battery readings, firmware charging modes, and
  FlexiCharger limits.
- [Performance modes](performance.md): capability-gated profile selection,
  model-specific safeguards, and validation limits.
- [Hardware interfaces](hardware-interfaces.md): Linux Acer driver roles,
  supported sysfs interfaces, and model-specific limitations.
- [Support report](support-report.md): generate a local, read-only report of
  the exact model identity and interfaces AcerCtl can see.
- [Architecture](architecture.md): application processes, hardware request
  flow, backend selection, driver boundaries, safety checks, and contributor
  workflow.
- [Settings](settings.md): general app behavior, updates and release notes,
  appearance, project links, and notifications.
- [Maintainers](maintainers.md): project maintainer profiles.

## Hidden pages

- [Key remapping](key-remapping.md): generic Linux software key remapping. The
  page is intentionally hidden from the normal sidebar because desktop
  environments and distributions already provide key bindings.

## Support and safety

Fan mode, RGB, FlexiCharger, and system-control writes use the existing AcerCtl
daemon and driver paths. The user interface does not establish firmware support
by itself. See the project [README](../README.md) for installation and hardware
support, the [architecture guide](architecture.md) for component boundaries,
and the [hardware interface notes](hardware-interfaces.md) for evidence and
limits behind experimental controls.
