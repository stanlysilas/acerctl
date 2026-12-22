# AcerCtl support report

A support report shows which read-only hardware and Linux interfaces AcerCtl
can detect on a particular laptop. It helps contributors compare models and
BIOS versions when investigating support gaps.

## Create a report

Run either command in a terminal:

```sh
acerctl --support-report
acerctl --support-report --json
```

The first prints plain text. The second prints JSON for issue templates or
other tools. Both exit before creating the app window and do not require the
desktop session to be available. If the daemon or driver is unavailable, the
report still includes the information it can read and labels unavailable
fields accordingly.

The Settings page also has **System status → Copy report** for copying the
report while the app is open.

## What it contains

The report includes AcerCtl and operating-system versions, kernel release,
selected DMI fields (system vendor, product, product version, board name, BIOS
version and date), driver/service status, detected AcerCtl capabilities, and
the names and channel files of visible hardware-monitoring chips. It also
lists standard platform-profile names, choices, current profile and permission
bits; recognized battery-health interfaces; and WMI device IDs with bound
driver names. Current CPU/GPU temperature and fan readings are included when
the daemon or library can provide them.

The report reads sysfs and DMI values only. It does not write hardware state,
inspect the kernel command line, or upload anything. Serial numbers, system
UUIDs, account names and personal file paths are omitted. It still identifies
the laptop model and shows some current hardware readings, so review the
contents before sharing them publicly.

## How to use it

Include a reviewed report when filing a support issue, and mention the exact
symptom and the control you expected to see. A report can show what the
running kernel exposes, but it does not prove that a control is safe or works
on every laptop with a similar product name.

For Nitro, Predator and Aspire models, AcerCtl currently uses generic Linux
interfaces unless an exact model path is identified. Nitro/Predator fan
curves, CoolBoost and keyboard lighting still need AcerCtl-owned
implementations and validation on each target model and BIOS. The report is
intended to help collect that evidence; it does not enable those controls.
