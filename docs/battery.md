# Battery

The Battery page combines read-only battery telemetry with the firmware's
FlexiCharger charging window.

## Battery telemetry

When Linux reports it, the page shows charge level and status, capacity values,
voltage, current, power, estimated time, temperature, charge cycles, and device
information such as chemistry and model. Fields with no reading are omitted. If
no battery telemetry is available, the page explains that and still shows the
FlexiCharger card when the firmware reports it.

## Battery health mode

Some supported Acer batteries expose a firmware health mode through the Linux
power-supply interface or an `acer-wmi-battery` driver attribute. When the
kernel reports both **Standard** and **Long Life**, or a recognized legacy
health-mode attribute is present, AcerCtl shows a toggle on the Battery page.
The change is sent only after the user toggles it and is read back from the
driver. AcerCtl does not enable a kernel module, change this mode at startup,
or use the separate battery calibration control.

This is a firmware-defined health mode, not FlexiCharger: it does not provide a
custom start/stop percentage window. Availability depends on the kernel, driver,
BIOS, and exact laptop model.

## FlexiCharger

FlexiCharger is not enabled for the experimental Aspire 7 A715-79G support.
The page shows battery telemetry only on that model until its charging
interface is verified.

FlexiCharger is also disabled for the experimental Acer WMI backend. The
separate battery health mode described above may still be available if a kernel
driver explicitly advertises it; AcerCtl does not write unrecognized battery
calibration or other power-supply attributes.

FlexiCharger sets when charging should start and stop. The page first reads the
firmware's current mode and available percentages. Enable **Use custom charging
limits**, choose a reported percentage for **Start charging below** and another
for **Stop charging at**, then select **Apply charging limits**. The start value
must be lower than the stop value. Only percentages provided by the firmware
are offered; AcerCtl does not invent thresholds.

Use **Refresh** to read the current setting again. Supported charging behavior
depends on the model and firmware; confirm changes on the target laptop.
