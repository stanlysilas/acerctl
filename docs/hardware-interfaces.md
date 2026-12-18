# Acer hardware interfaces on Linux

Acer laptops do not share one public control interface across every model.
Linux drivers probe model-specific DMI and firmware information, then expose
only the features they know how to use. AcerCtl checks those live interfaces
before showing a control. A matching product name alone is not proof that the
firmware supports a feature.

## What the driver names mean

| Driver or interface | What it does | AcerCtl use |
| --- | --- | --- |
| `acer_wmi` | In-kernel Acer WMI/ACPI extras driver. Its DMI quirks determine which hotkeys, radios, hwmon sensors, platform profiles, and fan attributes exist. | Reads available hwmon fan and temperature sensors. Does not write the native fan-mode attributes because the full-speed value maps to firmware Turbo. |
| Linux `platform_profile` | Standard kernel interface for selecting an automatic system profile. Acer drivers publish model-specific choices when firmware support is known. | AcerCtl offers only recognized choices from one Acer-named writable provider and confirms the selected value by readback. |
| `acer-wmi-battery` | Separate WMI battery driver for models with battery health controls. Newer kernels can expose battery temperature and Standard/Long Life through the Linux power-supply interface. | Shows a manual Long Life toggle when both modes are advertised, or when the recognized legacy health-mode attribute is present. |
| `acer-wireless` | Handles an airplane-mode hotkey on some newer Acer laptops and reports it as a Linux radio-key event. | AcerCtl uses Linux `rfkill` for airplane-mode state; this driver is not a NitroSense fan or RGB interface. |
| AcerCtl driver stack | The project DKMS modules provide `/dev/acer_io` and Acer ACPI/WMI protocol adapters. The project WMI adapter and Linux's in-kernel `acer_wmi` are separate implementations with the same module name. | The C library uses `/dev/acer_io`; model detection selects the project `acer_acpi` interface where supported. |
| Linuwu-Sense | Optional third-party kernel module with Nitro/Predator fan and keyboard interfaces on specific models. It conflicts with the in-kernel `acer_wmi` module. | When present, AcerCtl can request firmware Auto/Max and use the exposed four-zone RGB attributes. AcerCtl does not install or manage it. |

The standard Linux hwmon path is normally under `/sys/class/hwmon`, and battery
charging modes use `/sys/class/power_supply`. These are kernel interfaces;
they do not mean every Acer model implements the same underlying firmware
methods. For example, upstream Acer WMI may expose fan mode attributes on
specific systems, and their full-speed value is named Turbo in the kernel
mapping. AcerCtl leaves those writes disabled rather than treating Turbo as a
universal Max mode.

## AcerCtl's current model gates

- The existing ALG-family backend is retained for its supported interface.
- The experimental Aspire 7 A715-79G path has its own strict identity gate and
  feature restrictions.
- Generic Acer hwmon detection requires Acer DMI vendor information and a
  kernel-created Acer hwmon sensor path. It adds read-only telemetry only.
- Battery health mode requires Acer DMI vendor information and either the
  standard power-supply `charge_types` interface advertising both Standard
  and Long Life, or a recognized legacy Acer WMI health-mode attribute.
- Nitro/Predator fan control and RGB require the matching Linuwu-Sense group
  and attributes. Fan writes are limited to explicit Automatic and Max
  selections. An intermediate reported fan setting stays read-only.
- Performance mode selection can use the kernel's standard `platform_profile`
  interface when its Acer provider publishes recognized choices; AcerCtl does
  not infer support from the laptop family name.

None of these generic Acer paths changes fan or battery mode when the daemon
starts or restores saved fan settings. Software fan curves, FlexiCharger,
battery calibration, and unverified EC controls remain unavailable on the
generic backend. Performance profiles are available only through a recognized
kernel profile provider and remain subject to per-model validation. Support is
experimental until the exact laptop, BIOS, kernel, and exposed interfaces have
been checked on real hardware.

## Research links

- [Linux Acer WMI driver](https://github.com/torvalds/linux/blob/master/drivers/platform/x86/acer-wmi.c)
- [Linux platform profile interface](https://docs.kernel.org/next/userspace-api/sysfs-platform_profile.html)
- [Linux Acer WMI battery driver](https://github.com/torvalds/linux/blob/master/drivers/platform/x86/acer-wmi-battery.c)
- [Linux power-supply sysfs interface](https://github.com/torvalds/linux/blob/master/Documentation/ABI/testing/sysfs-class-power)
- [Acer Wireless radio-control driver](https://github.com/torvalds/linux/blob/master/drivers/platform/x86/acer-wireless.c)
- [Linuwu-Sense](https://github.com/0x7375646F/Linuwu-Sense)
