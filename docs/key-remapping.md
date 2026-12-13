# Key remapping (hidden)

This page describes an optional generic Linux software remapping feature. It is
hidden from the normal sidebar because distribution and desktop environments
already provide key remapping and shortcut handling. It is not Acer firmware
FlexiKey support.

The retained page allows one mapping on the built-in PS/2 keyboard: send a
different key or key combination, or disable the source key. External USB and
Bluetooth keyboards are not captured. Text macros and application launching
are not included.

Before enabling a mapping, AcerCtl offers a 10-second test that automatically
reverts. Escape, modifiers, Enter, Tab, and Backspace are protected as source
keys, and system safety shortcuts are reserved. The installed background
service and `acercontrol` group access are required. Ctrl+Alt+Backspace stops
remapping immediately; the daemon also releases the keyboard if its heartbeat
expires. Key events are handled in memory and are not logged or saved.
