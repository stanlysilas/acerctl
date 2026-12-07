#!/usr/bin/env bash
# Build the AcerCtl APT, DNF and pacman repositories from release packages.
#
# Usage: build-repo.sh <packages-dir> <output-dir>
#
# Environment:
#   REPO_GPG_KEY_ID   optional signing subkey ID (defaults to a signing subkey)
#   REPO_GPG_PRIMARY_ID optional primary key ID used for public-key export
#   REPO_BASE_URL     public URL of the repository root
#
# The output directory receives:
#   deb/   APT repository (pool + dists/stable)
#   rpm/   DNF repository (x86_64 + repodata), packages signed
#   arch/  pacman repository (x86_64 + database), packages signed
#   acerctl-repo.asc, RPM-GPG-KEY-acerctl, index.html
set -euo pipefail

packages_dir=${1:?usage: build-repo.sh <packages-dir> <output-dir>}
output_dir=${2:?usage: build-repo.sh <packages-dir> <output-dir>}
repo_base_url=${REPO_BASE_URL:-https://stanworks.dpdns.org/acerctl}
export REPO_BASE_URL="$repo_base_url"
export REPO_GPG_PASSPHRASE=${REPO_GPG_PASSPHRASE:-}

: "${GNUPGHOME:?GNUPGHOME must point at the imported signing key}"
export GNUPGHOME
chmod 700 "$GNUPGHOME"

key_id=${REPO_GPG_KEY_ID:-$(gpg --batch --list-secret-keys --with-colons \
  | awk -F: '$1 == "ssb" && $12 ~ /s/ { print $5; found=1; exit } $1 == "sec" && $12 ~ /s/ && !fallback { fallback=$5 } END { if (!found && fallback != "") print fallback }')}
if [[ -z "$key_id" ]]; then
  echo "No signing key found in $GNUPGHOME" >&2
  exit 1
fi

if [[ -z ${REPO_GPG_PASSPHRASE:-} ]]; then
  gpg_sign=(gpg --batch --yes --local-user "$key_id")
else
  gpg_sign=(gpg --batch --yes --pinentry-mode loopback --passphrase "$REPO_GPG_PASSPHRASE" --local-user "$key_id")
fi

mkdir -p "$output_dir"
rm -rf "$output_dir/deb" "$output_dir/rpm" "$output_dir/arch"
mkdir -p "$output_dir/deb/pool/main/a/acerctl"
mkdir -p "$output_dir/deb/dists/stable/main/binary-amd64"
mkdir -p "$output_dir/rpm/x86_64"
mkdir -p "$output_dir/arch/x86_64"

  gpg --batch --armor --export "${REPO_GPG_PRIMARY_ID:-$key_id}" > "$output_dir/acerctl-repo.asc"
cp "$output_dir/acerctl-repo.asc" "$output_dir/RPM-GPG-KEY-acerctl"

shopt -s nullglob

# repo-add validates packages with bsdtar, which Debian/Ubuntu ship in
# libarchive-tools rather than as a dependency of pacman-package-manager.
for tool in repo-add bsdtar; do
  if ! command -v "$tool" >/dev/null; then
    echo "$tool is required to build the pacman repository" >&2
    [[ $tool == bsdtar ]] && echo "Install libarchive-tools (Debian/Ubuntu) or bsdtar (Arch/Fedora)." >&2
    exit 1
  fi
done

# ---------------------------------------------------------------- APT
debs=("$packages_dir"/*.deb)
if ((${#debs[@]} == 0)); then
  echo "No .deb packages found in $packages_dir" >&2
  exit 1
fi

packages_file="$output_dir/deb/dists/stable/main/binary-amd64/Packages"
: > "$packages_file"
for deb in "${debs[@]}"; do
  name=$(basename "$deb")
  cp "$deb" "$output_dir/deb/pool/main/a/acerctl/$name"
  target="$output_dir/deb/pool/main/a/acerctl/$name"
  {
    dpkg-deb -f "$target"
    echo "Filename: deb/pool/main/a/acerctl/$name"
    echo "Size: $(stat -c %s "$target")"
    echo "SHA256: $(sha256sum "$target" | cut -d' ' -f1)"
    echo
  } >> "$packages_file"
done
gzip -9 -n -c "$packages_file" > "$packages_file.gz"

release_dir="$output_dir/deb/dists/stable"
{
  echo "Origin: AcerCtl"
  echo "Label: AcerCtl"
  echo "Suite: stable"
  echo "Codename: stable"
  echo "Version: 1.0"
  echo "Architectures: amd64"
  echo "Components: main"
  echo "Description: AcerCtl package repository"
  echo "Date: $(LC_ALL=C date -Ru)"
  echo "SHA256:"
  for file in main/binary-amd64/Packages main/binary-amd64/Packages.gz; do
    printf ' %s %s %s\n' \
      "$(sha256sum "$release_dir/$file" | cut -d' ' -f1)" \
      "$(stat -c %s "$release_dir/$file")" \
      "$file"
  done
} > "$release_dir/Release"

"${gpg_sign[@]}" --digest-algo SHA256 \
  --clearsign -o "$release_dir/InRelease" "$release_dir/Release"
"${gpg_sign[@]}" --digest-algo SHA256 \
  --armor --detach-sign -o "$release_dir/Release.gpg" "$release_dir/Release"

# ---------------------------------------------------------------- RPM
rpms=("$packages_dir"/*.rpm)
if ((${#rpms[@]} == 0)); then
  echo "No .rpm packages found in $packages_dir" >&2
  exit 1
fi

for rpm_file in "${rpms[@]}"; do
  name=$(basename "$rpm_file")
  cp "$rpm_file" "$output_dir/rpm/x86_64/$name"
  if [[ -n $REPO_GPG_PASSPHRASE ]]; then
    rpmsign --define "_gpg_name $key_id" \
      --define "__gpg $(command -v gpg)" \
      --define "_gpg_sign_cmd_extra_args --batch --pinentry-mode loopback --passphrase '$REPO_GPG_PASSPHRASE'" \
      --addsign "$output_dir/rpm/x86_64/$name" >/dev/null
  else
    rpmsign --define "_gpg_name $key_id" \
      --define "__gpg $(command -v gpg)" \
      --define "_gpg_sign_cmd_extra_args --batch --pinentry-mode loopback" \
      --addsign "$output_dir/rpm/x86_64/$name" >/dev/null
  fi
done
createrepo_c --quiet --database "$output_dir/rpm"
"${gpg_sign[@]}" --armor \
  --detach-sign -o "$output_dir/rpm/repodata/repomd.xml.asc" \
  "$output_dir/rpm/repodata/repomd.xml"

# ---------------------------------------------------------------- pacman
arch_pkgs=("$packages_dir"/*.pkg.tar.zst)
if ((${#arch_pkgs[@]} == 0)); then
  echo "No .pkg.tar.zst packages found in $packages_dir" >&2
  exit 1
fi

for pkg in "${arch_pkgs[@]}"; do
  name=$(basename "$pkg")
  cp "$pkg" "$output_dir/arch/x86_64/$name"
  "${gpg_sign[@]}" --detach-sign --no-armor \
    "$output_dir/arch/x86_64/$name"
done
repo-add --sign --key "$key_id" --quiet \
  "$output_dir/arch/x86_64/acerctl.db.tar.gz" \
  "$output_dir"/arch/x86_64/*.pkg.tar.zst

# ---------------------------------------------------------------- landing page
fingerprint=$(gpg --batch --with-colons --list-keys "${REPO_GPG_PRIMARY_ID:-$key_id}" \
  | awk -F: '$1 == "fpr" { print $10; exit }')
cat > "$output_dir/index.html" <<HTML
<!doctype html>
<html lang="en">
<head>
  <meta charset="utf-8">
  <meta name="viewport" content="width=device-width, initial-scale=1">
  <title>AcerCtl package repository</title>
  <style>
    body { font-family: system-ui, sans-serif; max-width: 46rem; margin: 3rem auto; padding: 0 1rem; line-height: 1.55; color: #1c1c1c; }
    h1, h2 { line-height: 1.2; }
    code, pre { background: #f3f3f3; border-radius: 4px; }
    code { padding: .1rem .3rem; }
    pre { padding: 1rem; overflow-x: auto; }
    .muted { color: #666; }
  </style>
</head>
<body>
  <h1>AcerCtl package repository</h1>
  <p class="muted">Signed packages for Debian/Ubuntu/Mint/MX, Fedora/RHEL and Arch-based distributions.</p>
  <p>Signing key fingerprint: <code>${fingerprint}</code><br>
  Public key: <a href="acerctl-repo.asc">acerctl-repo.asc</a> ·
  <a href="RPM-GPG-KEY-acerctl">RPM-GPG-KEY-acerctl</a></p>

  <h2>Debian, Ubuntu, Linux Mint, MX Linux</h2>
  <pre>curl -fsSL ${repo_base_url}/acerctl-repo.asc | sudo gpg --dearmor -o /usr/share/keyrings/acerctl.gpg
echo "deb [signed-by=/usr/share/keyrings/acerctl.gpg] ${repo_base_url}/deb stable main" | sudo tee /etc/apt/sources.list.d/acerctl.list
sudo apt update
sudo apt install acerctl</pre>

  <h2>Fedora, RHEL, Nobara</h2>
  <pre>sudo rpm --import ${repo_base_url}/RPM-GPG-KEY-acerctl
sudo curl -fsSL -o /etc/yum.repos.d/acerctl.repo ${repo_base_url}/acerctl.repo
sudo dnf install acerctl</pre>

  <h2>Arch, EndeavourOS, CachyOS, Manjaro</h2>
  <pre>sudo pacman-key --add ${repo_base_url}/acerctl-repo.asc
sudo pacman-key --lsign-key ${fingerprint}
sudo tee -a /etc/pacman.conf &lt;&lt;'EOF'
[acerctl]
SigLevel = Required DatabaseOptional
Server = ${repo_base_url}/arch/\$arch
EOF
sudo pacman -Syu acerctl</pre>

  <p>Updates arrive with the normal system upgrade commands:
  <code>apt upgrade</code>, <code>dnf upgrade</code> or <code>pacman -Syu</code>.</p>
</body>
</html>
HTML

cat > "$output_dir/acerctl.repo" <<REPO
[acerctl]
name=AcerCtl
baseurl=${repo_base_url}/rpm
enabled=1
gpgcheck=1
repo_gpgcheck=1
gpgkey=${repo_base_url}/RPM-GPG-KEY-acerctl
REPO

cat > "$output_dir/acerctl.list" <<LIST
deb [signed-by=/usr/share/keyrings/acerctl.gpg] ${repo_base_url}/deb stable main
LIST

: > "$output_dir/.nojekyll"
