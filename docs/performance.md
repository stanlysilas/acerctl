# Performance modes

The Performance page appears only when AcerCtl sees a writable profile
interface, at least one recognized mode, and a valid current profile. The
sidebar and Dashboard card follow the same capability check. Choose a mode and
press **Apply mode** to send it; the Dashboard only displays the current mode.

## ALG firmware profiles

The contributed Acer firmware mapping is:

| ID | Profile |
| --- | --- |
| 0 | Quiet |
| 1 | Power saving |
| 2 | Performance |
| 3 | Entertainment |

The direct firmware path is enabled for AL15G-52 and AL15G-53 only with BIOS
`1.07.01TACI1`. Before enabling writes, the kernel checks the DMI identity,
BIOS version, the PSF4 capability bit, and that CPCM reports a profile from
this range. The setter accepts only these IDs, serializes changes, skips a
write when the selected profile is already active, requires external power for
Performance and Entertainment, and checks CPCM again after applying.

The contributor tested the mapping on AL15G-53. AL15G-52 uses the same
allow-listed path as requested, but has not been independently tested here.
The BIOS, capability, and CPCM checks still apply; other ALG models and BIOS
revisions do not inherit this mapping.

## Other Acer laptops

For Nitro, Predator, and Aspire models, AcerCtl can use the standard Linux
`platform_profile` interface when the running kernel exposes one Acer-named
provider with writable controls, recognized profile choices, and a readable
current choice. AcerCtl uses the kernel's live `choices` and `profile` values;
it does not guess a model's profile IDs or send raw WMI/EC commands. Performance
and maximum-power choices require external power, and a successful change is
read back from the kernel interface.

This is capability-based support, not a blanket claim for every laptop in
those families. Open-source projects document working modes on specific
machines: [NitroSense for Linux](https://github.com/Sunshide12/Nitrosense-for-linux)
reports AN515-57 tested and other Nitro/Predator models untested;
[nitrocli](https://github.com/thebugitself/nitrocli) reports an AN515-58 test
and publishes its firmware profile through the kernel `platform_profile`
interface. An
[Acer Aspire 14 kernel patch](https://lkml.iu.edu/2612.1/13767.html) targets
the A14-52MT, not the Aspire 7 A715-79G. These model-specific projects support
capability detection, not a blanket claim that their raw commands are safe to
reuse. AcerCtl only enables its generic control when the current kernel
actually exposes the recognized interface.

See the [Linux platform profile documentation](https://docs.kernel.org/next/userspace-api/sysfs-platform_profile.html)
and [Acer hardware interface notes](hardware-interfaces.md) for how the
standard interface works and the driver boundaries.

## Limits and validation

Readback confirms the profile ID reported by firmware or the kernel interface.
It does not confirm resulting CPU/GPU power, temperature, fan response, or
sustained performance. Higher-power choices require external power. Through
AcerCtl, a new higher-power selection is also blocked when a readable CPU
temperature is 90°C or above, using the existing fan-curve cutoff. If no CPU
temperature is available, the laptop's own firmware remains responsible for
thermal protection. There is no fan-speed or active-throttling interlock, and
the daemon temperature check does not cover privileged direct writes to the
driver's sysfs file. Keep cooling vents clear and monitor the laptop during
load testing.

Performance modes do not set GPU TGP. The contributor reported approximately
72–73 W during a benchmark, with NVIDIA reporting a 75 W maximum and 60 W
default on the tested AL15G-53. Dynamic Boost and firmware decide whether the
GPU reaches that ceiling; AcerCtl does not force a wattage. The current limit
reported by the driver can differ from both the default and maximum limits.

The contributor reports successfully applying Profile 2 and reading it back
on AL15G-53 BIOS `1.07.01TACI1`. That confirms the firmware-reported profile
change, not resulting power draw or thermal behavior. AcerCtl has not
independently validated the change on a laptop. Generic kernel profiles are
enabled only when that kernel reports the provider and current choices.
Validate profile changes, power transitions, suspend/resume, and reboot on
each target model before describing its behavior as hardware-verified.
