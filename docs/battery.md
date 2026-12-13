# Battery

The Battery page combines read-only battery telemetry with the firmware's
FlexiCharger charging window.

## Battery telemetry

When Linux reports it, the page shows charge level and status, capacity values,
voltage, current, power, estimated time, temperature, charge cycles, and device
information such as chemistry and model. Fields with no reading are omitted. If
no battery telemetry is available, the page explains that and still shows the
FlexiCharger card when the firmware reports it.

## FlexiCharger

FlexiCharger sets when charging should start and stop. The page first reads the
firmware's current mode and available percentages. Enable **Use custom charging
limits**, choose a reported percentage for **Start charging below** and another
for **Stop charging at**, then select **Apply charging limits**. The start value
must be lower than the stop value. Only percentages provided by the firmware
are offered; AcerCtl does not invent thresholds.

Use **Refresh** to read the current setting again. Supported charging behavior
depends on the model and firmware; confirm changes on the target laptop.
