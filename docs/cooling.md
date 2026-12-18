# Cooling

Cooling shows processor and graphics processor temperatures and fan speeds,
then lets you choose a fan mode or configure a software fan curve. The firmware
automatic mode and maximum mode use the existing firmware control interface.

## Fan modes

On the separate Aspire 7 A715-79G path, only **Automatic** and **Max** are
available, and the app labels them **Experimental**. AcerCtl has not verified
these controls on that laptop. The daemon requests firmware Automatic at
startup and hides the fan controls if that request fails. Software fan curves
are disabled for this model until hardware testing confirms their behavior.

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

**Additional Acer WMI interfaces are experimental.** When the kernel exposes
an `acer` hwmon device, AcerCtl reads the available temperatures and fan RPM.
The `acer_wmi` driver also exposes fan mode attributes on some models, but its
full-speed value maps to firmware Turbo. AcerCtl leaves those attributes
untouched instead of labeling Turbo as Max. Fan Auto/Max controls for Nitro
and Predator remain available only through the matching `fan_speed` path from
the separately installed [Linuwu-Sense module](https://github.com/0x7375646F/Linuwu-Sense).
Only **Automatic** and **Max** are offered there. AcerCtl does not change fan
state at daemon startup or restore saved fan settings. An intermediate
manual percentage stays **External/custom · read-only** until the user
explicitly chooses Automatic or Max. Software curves, FlexiCharger, and Acer
camera/touchpad switches remain disabled on this backend. ALG-specific
firmware profile writes are not used; a kernel `platform_profile` may be
available independently when the Acer driver exposes one. These controls are
experimental and need testing on each device.

**Kernel-module prerequisite:** Linuwu-Sense's installer blacklists the
in-kernel `acer_wmi` module because it conflicts with Linuwu-Sense. AcerCtl's
package currently loads `acer_wmi` at boot and includes it in the initramfs.
The two module configurations can conflict, and AcerCtl does not modify either
configuration. Confirm that Linuwu-Sense is loaded and exposes its matching
`fan_speed` path before expecting Nitro/Predator fan controls to appear. Kernel
hwmon telemetry can still be read when the native Acer driver is active.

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
