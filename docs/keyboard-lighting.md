# Keyboard lighting

Keyboard lighting controls the keyboard's single RGB color, brightness, and
supported effects. The daemon restores saved lighting settings after it starts.

## Backlight and color

Use **Brightness** to set the level from 0 to 255. Choose a color with the red,
green, and blue sliders, enter a six-digit hexadecimal color, or select a swatch
from **Quick palette**. Color and brightness are applied to the keyboard zones
supported by the installed driver.

On the Acer ALG AL15G-53, **Fn + /** opens AcerCtl. If AcerCtl is already
running in the background, the shortcut restores and focuses its existing
window. AcerCtl keeps a background listener and tray icon available for the
shortcut, and starts them with your desktop session so the window can also be
reopened after it has been closed.

For experimental Nitro/Predator support, AcerCtl uses the optional
four-zone attributes from a separately installed
[Linuwu-Sense module](https://github.com/0x7375646F/Linuwu-Sense). The page is
available only when both `per_zone_mode` and `four_zone_mode` are exposed. The
current controls apply one color to all four zones. Some newer keyboards can
accept these module writes without visibly changing the LEDs, so treat RGB as
unverified on your exact model. Missing RGB attributes do not disable fan
controls.

The keyboard brightness **Fn + -** and **Fn + +** keys are sent to Linux as
individual firmware hotkey events. The driver receives no key-release state in
the supplied logs, so holding a key can repeat only when the laptop firmware
itself sends repeated events; software cannot safely infer a held key from a
single event without risking brightness changes after the key is released.

## Keyboard effects

- **Off** disables the animated effect and uses the selected static color.
- **Breathing** fades the selected color in and out. Changing the color updates
  the effect's color.
- **Rainbow** cycles through colors. **Rainbow speed** adjusts the cycle around
  its default speed; the reset action restores the default.
- **Display sync** samples the display and applies its average color to the
  keyboard. Screen processing stays local. **Display sync saturation** adjusts
  the sampled color's vividness. X11 uses the primary display; Wayland may ask
  which display to share through the desktop portal.

Choosing another effect or closing the app stops display sync. The saved manual
color is preserved while display sync is active.

## Fade after inactivity

Choose **Turn off after** to set an inactivity timeout from 5 to 30 seconds, or
Off to disable the timeout. With **Keep RGB off after timeout** enabled, new
activity does not restore the keyboard lighting; turn the option off to restore
lighting after activity. The option is off by default.
