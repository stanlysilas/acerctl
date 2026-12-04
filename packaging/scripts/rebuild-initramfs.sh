#!/usr/bin/env bash
set -u

kernel_version="$(uname -r)"

# Prefer the initramfs generator configured by the host distribution.
if [[ -f /etc/mkinitcpio.conf ]] && command -v mkinitcpio >/dev/null 2>&1; then
    mkinitcpio -P
elif [[ -d /etc/initramfs-tools ]] && command -v update-initramfs >/dev/null 2>&1; then
    update-initramfs -u -k "$kernel_version"
elif command -v dracut >/dev/null 2>&1; then
    dracut --force --kver "$kernel_version"
else
    echo "No supported initramfs generator found; rebuild the initramfs manually to enable keyboard lighting at the disk-unlock prompt."
    exit 0
fi
