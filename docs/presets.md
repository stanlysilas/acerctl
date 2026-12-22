# Presets

Presets save or apply groups of AcerCtl settings together. Presets are stored
locally; they do not create a firmware profile.

## Saved presets

Enter a name, choose which groups to include, and select **Save current
settings**. The available groups are:

- **Cooling:** fan mode and, when available, both fan curves.
- **Keyboard lighting:** brightness, color, effect, and effect tuning. When the
  driver exposes three independent RGB zones, presets also save each zone's
  color; older single-color presets apply to all zones.
- **System controls:** camera, touchpad, airplane mode, and login persistence.
- **Charging limits:** FlexiCharger enabled state and charge thresholds.
- **App settings:** appearance, color theme, keyboard inactivity behavior, and
  tray behavior.
- **Performance mode:** the current firmware/kernel-reported profile, when the
  detected device exposes supported performance modes.

Choose a saved preset to apply or delete it. Unselected groups are left as they
are. Hardware settings that cannot be read are omitted when the preset is saved.
Performance profiles are saved by their displayed name rather than a
device-specific ID. AcerCtl applies one only when the same named mode is
available on the current device; the daemon and firmware checks still apply.

Use **Tray preset menu** to choose whether the system tray's **Presets**
submenu lists saved presets or AcerCtl's ready-to-use presets. Choosing one in
the tray applies it immediately in the background through the same capability
checks used by the Presets page; it does not open the main window. Supported
performance modes also have a tray submenu for direct switching. The
**Notifications** settings category can enable or disable success and failure
notifications for both tray actions. **Manage presets…** opens this page.

## Ready-to-use presets

The starter choices are **Everyday**, **Gaming**, **Battery Care**, and
**Custom Cooling**. Each provides a starting set of settings. Select the groups
to apply before choosing **Apply preset**; unchecked groups stay unchanged.

- **Everyday** uses firmware automatic fan control and medium-brightness static
  white keyboard lighting. When available, it includes Balanced or Quiet
  performance mode.
- **Gaming** requests maximum fan output and bright cyan Rainbow lighting. When
  available, it selects Performance, Balanced performance, Entertainment, or
  Max power, in that order of preference.
- **Battery Care** uses firmware automatic fan control, dim warm static lighting,
  and a 40%–80% charging window. When available, it selects Power saving, Low
  power, or Quiet performance mode.
- **Custom Cooling** selects the default software curve for both fans: 45% at
  60°C and 75% at 80°C. When available, it includes Balanced or Quiet
  performance mode.

The Performance checkbox appears for a ready-to-use preset only when that
preset has a matching mode on the detected device. The four profile names and
their firmware effects vary by model.

Current starter presets leave system controls and app preferences unchanged. The
page reports whether the selected settings were applied.
