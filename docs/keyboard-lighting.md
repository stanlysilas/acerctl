# Keyboard lighting

Keyboard lighting controls brightness, RGB color, and supported effects. When
the installed driver exposes three independently addressable zones, choose
Left, Center, or Right and set each zone separately. **All zones** applies one
color across the keyboard. Devices that expose one color retain the single-color
control. The daemon restores saved lighting settings after it starts.
The zone controls appear only when the driver registers all three zones; this
does not by itself verify that a particular model and BIOS drive them correctly.

## Backlight and color

Use **Brightness** to set the level from 0 to 255. Choose a color with the red,
green, and blue sliders, enter a six-digit hexadecimal color, or select a swatch
from **Quick palette**. Brightness applies across the keyboard. For a detected
three-zone keyboard, choose a zone before editing its color. Custom presets save
the three zone colors, and older single-color presets still apply the same color
to every zone.

On the Acer ALG AL15G-53, **Fn + /** opens AcerCtl. If AcerCtl is already
running in the background, the shortcut restores and focuses its existing
window. AcerCtl keeps a background listener and tray icon available for the
shortcut, and starts them with your desktop session so the window can also be
reopened after it has been closed.

Nitro and Predator keyboard-lighting controls are not currently implemented
in AcerCtl. Their keyboard protocols vary by model and are not enabled through
an external module. AcerCtl shows lighting controls only when its own backend
reports a supported interface.

The keyboard brightness **Fn + -** and **Fn + +** keys are sent to Linux as
individual firmware hotkey events. The driver receives no key-release state in
the supplied logs, so holding a key can repeat only when the laptop firmware
itself sends repeated events; software cannot safely infer a held key from a
single event without risking brightness changes after the key is released.

## Keyboard effects

- **Off** disables the animated effect and uses the selected static color.
- **Breathing** fades the selected color in and out across all zones. Its speed
  offset ranges from -50% (half speed) through 0% (default) to +100% (double
  speed); **Reset** restores the default. Changing the color updates the effect.
  Saved per-zone colors return when the effect is turned off.
- **Rainbow** cycles through colors. **Rainbow speed** adjusts the cycle around
  its default speed; the reset action restores the default.
- **Flash** switches the selected color on and off. **Random** changes to a new
  random color at a steady interval. **Thunder** creates a short, bright burst
  followed by a gradual fade; strike timing and brightness vary between bursts.
  The **Effect speed** offset ranges from -50% to +100% and adjusts the pace of
  Flash, Random, and Thunder; Thunder also has a **Peak brightness** limit for
  its random bursts.
- **Color sequence** opens an editor for up to seven colors. Choose **Fade** to
  blend each color into the next, **Breathing** to breathe each color before
  advancing, or **Flash** to flash each color before advancing. Set each color's
  duration from 1 to 30 seconds. With one color, the selected pattern repeats
  using only that color.
- Breathing, Flash, Random, Thunder, and Color sequence apply a uniform animated
  color across the keyboard, including keyboards with multiple color zones.
  Animated color updates are limited to at most five writes per second, and
  repeated frames with the same color are skipped to reduce keyboard-controller
  traffic.
- **Display sync** samples the display and applies its average color to the
  keyboard across all zones. Screen processing stays local. **Display sync
  saturation** adjusts the sampled color's vividness. X11 uses the primary
  display; Wayland may ask which display to share through the desktop portal.

Choosing another effect or closing the app stops display sync. Saved manual and
per-zone colors are preserved while display sync is active.

## Fade after inactivity

Choose **Turn off after** to set an inactivity timeout from 5 to 30 seconds, or
Off to disable the timeout. With **Keep RGB off after timeout** enabled, new
activity does not restore the keyboard lighting; turn the option off to restore
lighting after activity. The option is off by default.
