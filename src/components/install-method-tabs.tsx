"use client";

import { useState } from "react";
import CopyCommandBlock from "@/components/copy-command-block";
import { buttonVariants } from "@/components/ui/button";

const repositoryUrl = "https://stanworks.dpdns.org/acerctl";
const fingerprint = "21D949225D24656A98D484B889D0C31571F5680B";

const distros = {
  debian: {
    label: "Debian / Ubuntu",
    commands: [
      `curl -fsSL ${repositoryUrl}/acerctl-repo.asc | sudo gpg --dearmor -o /usr/share/keyrings/acerctl.gpg`,
      `echo "deb [signed-by=/usr/share/keyrings/acerctl.gpg] ${repositoryUrl}/deb stable main" | sudo tee /etc/apt/sources.list.d/acerctl.list`,
      "sudo apt update",
      "sudo apt install acerctl",
    ],
    update: "sudo apt upgrade",
  },
  fedora: {
    label: "Fedora / RHEL",
    commands: [
      `sudo rpm --import ${repositoryUrl}/RPM-GPG-KEY-acerctl`,
      `sudo curl -fsSL -o /etc/yum.repos.d/acerctl.repo ${repositoryUrl}/acerctl.repo`,
      "sudo dnf install acerctl",
    ],
    update: "sudo dnf upgrade",
  },
  arch: {
    label: "Arch Linux",
    commands: [
      `sudo pacman-key --add ${repositoryUrl}/acerctl-repo.asc`,
      `sudo pacman-key --lsign-key ${fingerprint}`,
      "sudo tee -a /etc/pacman.conf <<'EOF'\n[acerctl]\nSigLevel = Required DatabaseOptional\nServer = https://stanworks.dpdns.org/acerctl/arch/$arch\nEOF",
      "sudo pacman -Syu acerctl",
    ],
    update: "sudo pacman -Syu",
  },
} as const;

type Distro = keyof typeof distros;

export default function InstallMethodTabs() {
  const [method, setMethod] = useState<"repository" | "source">("repository");
  const [distro, setDistro] = useState<Distro>("debian");
  const selectedDistro = distros[distro];

  return (
    <div className="mt-5">
      <div aria-label="Installation method" className="flex gap-2" role="tablist">
        {([
          ["repository", "Package manager"],
          ["source", "Build from source"],
        ] as const).map(([value, label]) => (
          <button
            key={value}
            type="button"
            role="tab"
            aria-selected={method === value}
            onClick={() => setMethod(value)}
            className={buttonVariants({
              variant: method === value ? "secondary" : "outline",
              size: "sm",
            })}
          >
            {label}
          </button>
        ))}
      </div>

      {method === "repository" ? (
        <div role="tabpanel">
          <p className="mt-4 text-xs leading-5 text-muted-foreground">
            Choose your distribution. The signed repository is added once;
            later AcerCtl updates arrive with normal system upgrades.
          </p>
          <div aria-label="Linux distribution" className="mt-3 flex flex-wrap gap-2" role="tablist">
            {(Object.entries(distros) as [Distro, (typeof distros)[Distro]][]).map(
              ([key, value]) => (
                <button
                  key={key}
                  type="button"
                  role="tab"
                  aria-selected={distro === key}
                  onClick={() => setDistro(key)}
                  className={buttonVariants({
                    variant: distro === key ? "default" : "ghost",
                    size: "sm",
                  })}
                >
                  {value.label}
                </button>
              ),
            )}
          </div>
          <div role="tabpanel">
            <CopyCommandBlock commands={[...selectedDistro.commands]} />
            <p className="mt-3 text-xs leading-5 text-muted-foreground">
              Update AcerCtl later with <code>{selectedDistro.update}</code>.
              Verify the signing key fingerprint on the repository page: <code>{fingerprint}</code>.
            </p>
          </div>
        </div>
      ) : (
        <div role="tabpanel">
          <p className="mt-4 text-xs leading-5 text-muted-foreground">
            The source installer detects APT, DNF, pacman, or zypper and installs
            the build dependencies.
          </p>
          <CopyCommandBlock
            commands={[
              "git clone https://github.com/stanlysilas/acerctl.git",
              "cd acerctl",
              "sudo ./install.sh",
              'sudo usermod -aG acercontrol "$USER"',
            ]}
          />
          <p className="mt-3 text-xs leading-5 text-muted-foreground">
            Sign out and back in (or reboot) for the group change to take effect.
          </p>
        </div>
      )}
    </div>
  );
}
