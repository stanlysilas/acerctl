#!/usr/bin/env bash
set -u

# Package hooks must remain non-interactive unless a real terminal is present.
# RPM uses 1 for install and 2 for upgrade; Debian passes "configure" and the
# previous version on upgrades; Arch has a distinct post_upgrade hook.
HOOK_ARG="${1:-}"
IS_FIRST_INSTALL=1
case "$HOOK_ARG" in
    2|upgrade|failed-upgrade|post_upgrade) IS_FIRST_INSTALL=0 ;;
    configure) [[ -n "${2:-}" ]] && IS_FIRST_INSTALL=0 ;;
esac

PACKAGE_NAME="acer-keyboard"
PACKAGE_VERSION=""
KERNEL_VERSION="$(uname -r)"

# The DKMS version is defined by the installed driver's dkms.conf. This keeps
# the package hook aligned with the kernel source directory in the package.
for dkms_conf in /usr/src/"$PACKAGE_NAME"-*/dkms.conf; do
    [[ -f "$dkms_conf" ]] || continue
    name="$(sed -n 's/^PACKAGE_NAME=//p' "$dkms_conf" | head -n 1)"
    version="$(sed -n 's/^PACKAGE_VERSION=//p' "$dkms_conf" | head -n 1)"
    if [[ "$name" == "$PACKAGE_NAME" && -n "$version" ]]; then
        if [[ -z "$PACKAGE_VERSION" ]] || [[ "$(printf '%s\n' "$PACKAGE_VERSION" "$version" | sort -V | tail -n 1)" == "$version" ]]; then
            PACKAGE_VERSION="$version"
        fi
    fi
done

if ! getent group acercontrol >/dev/null 2>&1; then
    if command -v groupadd >/dev/null 2>&1; then
        groupadd --system acercontrol || true
    fi
fi

# Add the invoking desktop user when the package manager preserved its
# identity. Otherwise keep installation unattended and explain the command.
if [[ "$IS_FIRST_INSTALL" == 1 ]]; then
    INSTALL_USER="${SUDO_USER:-}"
    if [[ -z "$INSTALL_USER" && -n "${PKEXEC_UID:-}" ]] && command -v getent >/dev/null 2>&1; then
        INSTALL_USER="$(getent passwd "$PKEXEC_UID" | cut -d: -f1)"
    fi
    if [[ -n "$INSTALL_USER" && "$INSTALL_USER" != root ]] && id "$INSTALL_USER" >/dev/null 2>&1; then
        if ! id -nG "$INSTALL_USER" | tr ' ' '\n' | grep -Fxq acercontrol; then
            usermod -aG acercontrol "$INSTALL_USER" || echo "WARNING: add $INSTALL_USER to acercontrol manually with: sudo usermod -aG acercontrol $INSTALL_USER"
        fi
    else
        echo "Add your desktop user to the acercontrol group to use hardware controls: sudo usermod -aG acercontrol USERNAME"
    fi
fi

if command -v dkms >/dev/null 2>&1; then
    if [[ -z "$PACKAGE_VERSION" ]]; then
        echo "WARNING: could not find $PACKAGE_NAME dkms.conf under /usr/src; skipping DKMS setup."
    else
        while IFS= read -r old_version; do
            [[ -n "$old_version" && "$old_version" != "$PACKAGE_VERSION" ]] || continue
            dkms remove -m "$PACKAGE_NAME" -v "$old_version" --all || true
        done < <(dkms status -m "$PACKAGE_NAME" 2>/dev/null \
            | awk -F'[/, ]+' -v module="$PACKAGE_NAME" '$1 == module && $2 != "" { sub(/:$/, "", $2); print $2 }' \
            | sort -u)

        if command -v mokutil >/dev/null 2>&1 && mokutil --sb-state 2>&1 | grep -qi 'SecureBoot enabled'; then
            if [[ ! -s /var/lib/dkms/mok.key || ! -s /var/lib/dkms/mok.pub ]]; then
                dkms generate_mok || echo "WARNING: DKMS could not create a signing key; Secure Boot may reject the module."
            fi
            if [[ "$IS_FIRST_INSTALL" == 1 && -s /var/lib/dkms/mok.pub ]]; then
                if [[ -t 0 && -t 1 ]]; then
                    echo "Secure Boot is enabled. Queue the DKMS signing key for enrollment now? The system will request enrollment during the next reboot."
                    read -r -p "Enroll DKMS key on next reboot? [y/N] " answer
                    case "$answer" in
                        y|Y|yes|YES) mokutil --import /var/lib/dkms/mok.pub || echo "WARNING: could not queue MOK enrollment; run sudo mokutil --import /var/lib/dkms/mok.pub" ;;
                        *) echo "To enable the driver under Secure Boot later, run: sudo mokutil --import /var/lib/dkms/mok.pub" ;;
                    esac
                else
                    echo "Secure Boot is enabled. To enable the driver, run: sudo mokutil --import /var/lib/dkms/mok.pub, then enroll it during reboot."
                fi
            fi
        fi

        if ! dkms status -m "$PACKAGE_NAME" -v "$PACKAGE_VERSION" 2>/dev/null | grep -Fq "$PACKAGE_NAME/$PACKAGE_VERSION"; then
            dkms add -m "$PACKAGE_NAME" -v "$PACKAGE_VERSION" || true
        fi

        if [[ -e "/lib/modules/$KERNEL_VERSION/build" ]]; then
            if ! dkms status -m "$PACKAGE_NAME" -v "$PACKAGE_VERSION" 2>/dev/null | grep -F "$KERNEL_VERSION" | grep -q 'installed'; then
                dkms install -m "$PACKAGE_NAME" -v "$PACKAGE_VERSION" -k "$KERNEL_VERSION" || \
                    echo "WARNING: DKMS could not build for kernel $KERNEL_VERSION; install matching kernel headers and run: sudo dkms autoinstall -k $KERNEL_VERSION"
            fi
            depmod -a "$KERNEL_VERSION" || true
        else
            echo "WARNING: matching kernel headers are missing; install them and run: sudo dkms autoinstall -k $KERNEL_VERSION"
        fi
    fi
else
    echo "WARNING: DKMS is missing; install DKMS and matching kernel headers to enable hardware control."
fi

if command -v udevadm >/dev/null 2>&1; then
    udevadm control --reload-rules || true
    udevadm trigger || true
fi

# Install the driver into the current initramfs so its boot-time light default
# is available before an encrypted root filesystem asks for its passphrase.
if command -v modinfo >/dev/null 2>&1 && modinfo -k "$KERNEL_VERSION" acer_keyboard >/dev/null 2>&1; then
    if ! /usr/share/acerctl/rebuild-initramfs.sh; then
        echo "WARNING: initramfs rebuild failed; keyboard lighting may remain off at the disk-unlock prompt."
    fi
else
    echo "WARNING: acer_keyboard is not installed for the running kernel; install matching headers and rebuild the initramfs after DKMS succeeds."
fi

for module in acer_io acer_keyboard acer_wmi acer_acpi; do
    modprobe "$module" || true
done

if command -v busctl >/dev/null 2>&1; then
    busctl call --system org.freedesktop.DBus /org/freedesktop/DBus org.freedesktop.DBus ReloadConfig >/dev/null 2>&1 || true
fi

if command -v systemctl >/dev/null 2>&1; then
    systemctl daemon-reload || true
    systemctl enable --now acer-control-daemon.service || \
        echo "WARNING: the daemon could not start. Check module status and journalctl -u acer-control-daemon.service."
fi

exit 0
