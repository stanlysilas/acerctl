#!/usr/bin/env bash
set -u

# Pacman runs this after replacing package files. Re-run the same idempotent
# DKMS, udev and service setup used after a fresh installation.
exec /usr/share/acerctl/package-postinstall post_upgrade
