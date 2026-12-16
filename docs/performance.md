# Performance status (hidden)

This page is currently hidden from the normal sidebar while firmware readback is
being investigated. If restored, it reports the current performance profile and
has a **Refresh** action. It is read-only: AcerCtl does not select a firmware
performance profile, and presets leave it unchanged.

The displayed value may come from a current firmware read or from the last
profile AcerCtl applied when the live read is unavailable. A cached value is not
proof that firmware or another application still has that profile active. On
the verified AL15G-53 BIOS path, live readback has returned unavailable; see
the [hardware interface notes](hardware-interfaces.md) and
[architecture guide](architecture.md) for the current boundaries.
