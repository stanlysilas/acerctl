# Dashboard

The Dashboard gives a quick view of current hardware readings and the last
settings preset applied.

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

The card previews the keyboard's current single color, brightness, and effect,
and includes quick palette swatches. **Open full controller** opens Keyboard
lighting for the RGB controls, effect options, and inactivity settings.
