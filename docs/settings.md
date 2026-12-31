# Settings

Settings has **General**, **Updates**, **Appearance**, and **Notifications**
tabs.

## General

- **Window behavior:** choose whether closing the window minimizes the UI while
  leaving the background service available. Required background features start
  at login when enabled.
- **Anonymous installation count:** AcerCtl creates a random local installation
  ID and sends its one-way hash once to count unique installations. Hardware
  readings, settings, and activity history are not included. Copy copies the
  displayed ID.
- **System status:** review app, device, driver, and service information. Use
  **Refresh** to reread it or **Copy report** to copy a sanitized diagnostic
  report for support. From a terminal, `acerctl --support-report` prints the
  same kind of read-only report without opening the app; add `--json` for JSON.
  See the [support report guide](support-report.md) before sharing it.

## Updates

- **Check for updates:** compare this installation with the latest published
  GitHub release. When update notifications are enabled, background checks run
  daily. AcerCtl links to releases; downloading and installation are manual.
  The tray's **Check for updates** shortcut shows the result as a desktop
  notification without opening the app window.
- **What's new?:** when the tab opens, AcerCtl looks up the GitHub release whose
  tag matches the installed app version and displays its release notes. Use
  **Refresh notes** to fetch them again. If no published release matches that
  version, the card reports that no notes were found.

## Project links

The sidebar keeps shortcuts to the GitHub repository, Discord community, and
official site. **Star on GitHub** opens the same repository page as the GitHub
shortcut, where you can sign in and star the project.

## System tray

When a background feature uses the tray, its menu can open the Dashboard,
Presets, Cooling, Keyboard lighting, System controls, Battery, or Settings
directly. The **Presets** item opens a submenu with quick-apply entries from
the list selected on the Presets page. Choose **Saved presets** to show the
user's presets or **Ready-to-use presets** to show AcerCtl's starter presets;
**Manage presets…** opens the full page. Selecting a preset applies it in the
background without opening the app window. The **Performance** submenu appears
only when AcerCtl reports supported modes and a valid current profile; choosing
a mode also applies it in the background. Both use the existing hardware and
firmware checks. **Open AcerCtl** focuses an existing window or opens one, and
**Quit** stops the background service.

## Appearance

Choose Dark, Light, or System appearance. System follows the color-scheme choice
published through the XDG Desktop Portal Settings interface and falls back to
Dark when the portal does not provide a preference. Choose a color theme
to change the app's accent colors: Default, Blue, Vice City, Night City,
Outrun, Nord / Frost, or Crimson. App icon selection is currently hidden.

## Notifications

Enable or disable alerts for background failures, processor temperature,
graphics processor temperature, tray preset/performance switch results, and new
software releases. The tray switch category controls both success and failure
notifications for changes selected in the system tray. Each card has a
**Test** button. Temperature thresholds can be set from 70°C to 105°C; an alert
fires at the threshold and rearms after the reading cools by 5°C. Background
failure alerts suppress repeated copies of the same failure.

Notifications use the desktop session's standard notification service. Their
appearance and history are controlled by the desktop environment, and they are
unavailable when the session has no notification service.
