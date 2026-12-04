#!/usr/bin/env bash
set -u

# Debian and RPM run this hook during upgrades as well as removals. Preserve
# the live service and DKMS registration when replacing an older package.
# Debian uses textual states; RPM passes the number of package instances left
# installed to %postun (1 means an upgrade left the new version installed).
case "${1:-}" in
    upgrade|failed-upgrade|1|2|post_upgrade)
        exit 0
        ;;
esac

# During the package rename, an old-package removal hook can run after the
# replacement is installed. Preserve shared driver and service state then.
if [[ -x /usr/bin/acerctl ]]; then
    exit 0
fi

if command -v systemctl >/dev/null 2>&1; then
    systemctl disable --now acer-control-daemon.service >/dev/null 2>&1 || true
    systemctl daemon-reload || true
fi

if command -v dkms >/dev/null 2>&1; then
    while IFS= read -r dkms_entry; do
        case "$dkms_entry" in
            acer-keyboard/*)
                version="${dkms_entry#acer-keyboard/}"
                version="${version%%,*}"
                version="${version%%:*}"
                dkms remove -m acer-keyboard -v "$version" --all >/dev/null 2>&1 || true
                ;;
        esac
    done < <(dkms status -m acer-keyboard 2>/dev/null | awk -F, '{print $1}' | sort -u)
fi

# Package files containing the initramfs configuration have been removed by
# this point; regenerate the current boot image without AcerCtl's modules.
kernel_version="$(uname -r)"
if [[ -f /etc/mkinitcpio.conf ]] && command -v mkinitcpio >/dev/null 2>&1; then
    mkinitcpio -P || echo "WARNING: mkinitcpio could not rebuild all boot images after Acer Ctl removal."
elif [[ -d /etc/initramfs-tools ]] && command -v update-initramfs >/dev/null 2>&1; then
    update-initramfs -u -k "$kernel_version" || echo "WARNING: update-initramfs failed after Acer Ctl removal."
elif command -v dracut >/dev/null 2>&1; then
    dracut --force --kver "$kernel_version" || echo "WARNING: dracut failed after Acer Ctl removal."
fi

if command -v udevadm >/dev/null 2>&1; then
    udevadm control --reload-rules || true
fi

exit 0
