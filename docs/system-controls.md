# System controls

The System controls page can toggle the camera, touchpad, and airplane mode
when the laptop exposes its Acer hardware switches or Linux exposes wireless
radios through `rfkill`.

## Camera, touchpad, and airplane mode

Each control shows Enabled, Disabled, or Unavailable. Use **Turn on** or
**Turn off** to change an available control, and **Refresh** to reread the
reported state. Fn-key changes appear here when the desktop reports them.

Camera and touchpad use the laptop's Acer hardware control interface. Airplane
mode uses the Linux kernel `rfkill` interface. These controls work independently
of desktop environment settings APIs. If the hardware switch, radio interface,
or required device permission is missing, AcerCtl shows the control as
Unavailable rather than guessing at a desktop-specific setting.

For the experimental Aspire 7 A715-79G support, Acer camera/touchpad EC writes
are disabled because they have not been verified; Linux airplane mode remains
available. Saved camera/touchpad states from another model are skipped at
startup.

For Nitro/Predator models, Acer camera and touchpad writes are disabled until
their model-specific interfaces are implemented and verified. Linux airplane
mode remains available through `rfkill`; saved Acer switch settings are not
restored on those models.

Packaged installations grant the `acercontrol` group access to the device
interfaces. Log out and back in after first installation so updated group
membership takes effect.

## Restore at login

Enable **Keep these system controls across reboots** to reapply the current
camera, touchpad, and airplane-mode states when you sign in. Disable it to stop
restoring those saved states.
