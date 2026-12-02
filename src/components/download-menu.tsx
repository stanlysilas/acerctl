"use client";

import { useEffect, useRef, useState } from "react";
import { FaChevronDown, FaDownload } from "react-icons/fa";
import { buttonVariants } from "@/components/ui/button";

type PackageAsset = {
  name: string;
  browser_download_url: string;
};

type GitHubRelease = {
  html_url: string;
  assets: PackageAsset[];
};

const releaseApi =
  "https://api.github.com/repos/stanlysilas/acer-control-center/releases/latest";
const releasesPage =
  "https://github.com/stanlysilas/acer-control-center/releases/latest";

const formats = [
  { id: "deb", label: "Debian / Ubuntu", suffix: ".deb" },
  { id: "rpm", label: "Fedora / openSUSE", suffix: ".rpm" },
  { id: "arch", label: "Arch Linux", suffix: ".pkg.tar.zst" },
] as const;

export default function DownloadMenu({
  label = "Download for Linux",
}: {
  label?: string;
}) {
  const detailsRef = useRef<HTMLDetailsElement>(null);
  const [release, setRelease] = useState<GitHubRelease | null>(null);
  const [loading, setLoading] = useState(false);
  const [checked, setChecked] = useState(false);

  useEffect(() => {
    const closeMenu = () => {
      if (detailsRef.current) detailsRef.current.open = false;
    };

    const handlePointerDown = (event: PointerEvent) => {
      if (
        detailsRef.current?.open &&
        !detailsRef.current.contains(event.target as Node)
      ) {
        closeMenu();
      }
    };

    const handleKeyDown = (event: KeyboardEvent) => {
      if (event.key === "Escape" && detailsRef.current?.open) {
        closeMenu();
      }
    };

    document.addEventListener("pointerdown", handlePointerDown);
    document.addEventListener("keydown", handleKeyDown);
    return () => {
      document.removeEventListener("pointerdown", handlePointerDown);
      document.removeEventListener("keydown", handleKeyDown);
    };
  }, []);

  async function loadRelease() {
    if (checked || loading) return;
    setLoading(true);
    try {
      const response = await fetch(releaseApi, {
        headers: { Accept: "application/vnd.github+json" },
      });
      if (!response.ok) throw new Error("Release data is unavailable");
      setRelease((await response.json()) as GitHubRelease);
    } catch {
      setRelease({ html_url: releasesPage, assets: [] });
    } finally {
      setChecked(true);
      setLoading(false);
    }
  }

  const closeMenu = () => {
    if (detailsRef.current) detailsRef.current.open = false;
  };

  return (
    <details ref={detailsRef} className="group relative">
      <summary
        onClick={() => void loadRelease()}
        className={buttonVariants({
          size: "lg",
          className:
            "cursor-pointer list-none [&::-webkit-details-marker]:hidden",
        })}
      >
        <FaDownload aria-hidden="true" className="size-3.5" />
        {label}
        <FaChevronDown
          aria-hidden="true"
          className="ml-1 size-3 transition-transform group-open:rotate-180"
        />
      </summary>
      <div className="absolute left-0 top-[calc(100%+0.5rem)] z-50 w-64 overflow-hidden rounded-md border bg-popover p-1 text-popover-foreground shadow-md">
        <p className="px-2 py-1.5 text-xs font-medium text-muted-foreground">
          Choose your package
        </p>
        {formats.map((format) => {
          const asset = release?.assets.find((item) =>
            item.name.endsWith(format.suffix),
          );
          return (
            <a
              key={format.id}
              href={
                asset?.browser_download_url ?? release?.html_url ?? releasesPage
              }
              target="_blank"
              rel="noreferrer"
              onClick={closeMenu}
              className="relative flex cursor-pointer select-none items-center justify-between gap-2 rounded-sm px-2 py-1.5 text-sm outline-none transition-colors hover:bg-accent hover:text-accent-foreground"
            >
              <span>{format.label}</span>
              <span className="text-xs text-muted-foreground">
                {loading ? "…" : format.suffix}
              </span>
            </a>
          );
        })}
        <a
          href={releasesPage}
          target="_blank"
          rel="noreferrer"
          onClick={closeMenu}
          className="mt-1 block border-t px-2 py-1.5 text-xs text-muted-foreground transition-colors hover:bg-accent hover:text-accent-foreground"
        >
          {loading ? "Checking latest release…" : "View all releases ↗"}
        </a>
      </div>
    </details>
  );
}
