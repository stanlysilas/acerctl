# Cooling

Cooling shows processor and graphics processor temperatures and fan speeds,
then lets you choose a fan mode or configure a software fan curve. The firmware
automatic mode and maximum mode use the existing firmware control interface.

## Fan modes

The buttons appear in this order:

1. **AcerCtl** applies AcerCtl's software-managed balanced curve: 45% fan duty
   at 60°C and 75% at 80°C for each fan. The daemon adjusts the curve from
   processor and graphics processor temperatures. This is an AcerCtl curve,
   not an OEM Turbo, Noiseless, or IQST preset.
2. **Automatic** returns fan control to the laptop firmware.
3. **Max** requests maximum fan output through the firmware interface.
4. **Custom** lets you edit and apply two temperature/duty points for each fan.

The AcerCtl curve is an explicit selectable mode. Its actual temperatures, fan
speeds, and noise should be checked on the target laptop before describing it as
a verified quiet profile. The underlying firmware automatic mode remains the
startup and recovery mode.

Turbo, Noiseless, and IQST are not shown because the available package and model
evidence does not establish safe, model-specific firmware command mappings.

## Custom fan curve

Custom has separate processor-fan and graphics-processor-fan controls. For each
fan, set a temperature and fan-duty percentage at two points, then choose
**Apply custom fan curve**. **Reset** restores the default curve values. The
daemon interpolates between the points and updates fan duty every two seconds.
It returns control to firmware automatic mode if the processor reaches 90°C or
a required temperature reading fails.

The graph and sliders are disabled until Custom is selected. Changes to curve
points do not apply until the curve is explicitly applied. The AcerCtl button
uses its fixed balanced curve and does not edit the Custom curve.

## Live readings

The four metric cards show the latest processor and graphics processor
temperatures and fan RPM, along with short history lines. A value may show
Unavailable if Linux or the firmware does not report that sensor.
