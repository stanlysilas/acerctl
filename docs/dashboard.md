# Dashboard

The Dashboard gives a quick view of current hardware readings and the last
settings preset applied. Processor and graphics temperature/fan cards use a
two-by-two layout. The Presets and Performance cards share a two-column row
when Performance is supported. The history chart and keyboard-lighting card
remain full-width in the vertical scrolling page. Preset and Performance cards
use the same footer divider and open action as the keyboard-lighting card.

## Processor and graphics cards

Each processor and graphics card shows its latest temperature and fan speed in
RPM, with a short sparkline of recent readings. A missing sensor is shown as
Unavailable. GPU labels use the detected graphics vendor when it is available.
The displayed fan mode is AcerCtl's selected mode; it is not an independent
firmware readback.

## Live history

Choose **Temp** to compare processor and graphics temperatures, or **Fan** to
compare their fan speeds. The chart uses recent samples collected about every
1.5 seconds. It is a live view, not a saved history report.

## Last applied preset

This card says whether the last preset was fully applied or only partly applied.
Use **Open presets** to choose another preset. A partial result means one or
more selected controls could not be applied.

## Active keyboard lighting

The card previews the keyboard's current color, brightness, and effect. Static
three-zone keyboards show all three colors; animated effects show their current
effect color. The card also includes quick palette swatches. **Open full
controller** opens Keyboard lighting for RGB controls, effect options, and
inactivity settings.

## Performance mode card

When a writable, recognized profile interface is available, a card shows the
current mode and links to **Performance modes**. The Dashboard card does not
change the profile. See the [Performance mode guide](performance.md) for
supported interfaces and safety limits.
