"use client";

import { useEffect, useState } from "react";
import { FaDownload, FaStar, FaUsers } from "react-icons/fa6";
import { CardContent } from "@/components/ui/card";
import SpotlightCard from "@/components/spotlight-card";

const countUrl = "https://acerctl-install-counter.acerctl.workers.dev/v1/count";
const downloadsUrl =
  "https://acerctl-install-counter.acerctl.workers.dev/v1/downloads";
const repositoryUrl =
  "https://api.github.com/repos/stanlysilas/acer-control-center";

export default function InstallationCount() {
  const [count, setCount] = useState<number | null>(null);
  const [downloads, setDownloads] = useState<number | null>(null);
  const [stars, setStars] = useState<number | null>(null);

  useEffect(() => {
    const controller = new AbortController();
    fetch(countUrl, { signal: controller.signal, cache: "no-store" })
      .then((response) => {
        if (!response.ok) throw new Error("Counter unavailable");
        return response.json() as Promise<{ installations: number }>;
      })
      .then((data) => setCount(data.installations))
      .catch(() => undefined);
    fetch(downloadsUrl, { signal: controller.signal })
      .then((response) => {
        if (!response.ok) throw new Error("Download total unavailable");
        return response.json() as Promise<{ downloads: number }>;
      })
      .then((data) => setDownloads(data.downloads))
      .catch(() => undefined);
    fetch(repositoryUrl, {
      signal: controller.signal,
      headers: { Accept: "application/vnd.github+json" },
    })
      .then((response) => {
        if (!response.ok) throw new Error("Repository data unavailable");
        return response.json() as Promise<{ stargazers_count: number }>;
      })
      .then((data) => setStars(data.stargazers_count))
      .catch(() => undefined);
    return () => controller.abort();
  }, []);

  const stats = [
    {
      label: "Release downloads",
      value: downloads === null ? "—" : downloads.toLocaleString(),
      detail: "Packages and archives downloaded from GitHub Releases.",
      icon: FaDownload,
    },
    {
      label: "Registered installations",
      value: count === null ? "—" : count.toLocaleString(),
      detail: "Anonymous installation IDs registered with the counter.",
      icon: FaUsers,
    },
    {
      label: "GitHub stars",
      value: stars === null ? "—" : stars.toLocaleString(),
      detail: "Community stars on the AcerCtl repository.",
      icon: FaStar,
    },
  ];

  return (
    <div
      className="grid gap-4 sm:grid-cols-2 xl:grid-cols-3"
      aria-live="polite"
    >
      {stats.map(({ label, value, detail, icon: Icon }) => (
        <SpotlightCard key={label}>
          <CardContent className="flex h-full flex-col p-5 pt-5 text-left">
            <div className="flex items-center gap-3">
              <div className="flex size-9 shrink-0 items-center justify-center rounded-md bg-primary/10 text-primary">
                <Icon aria-hidden="true" className="size-4 text-primary" />
              </div>
              <p className="text-sm font-medium text-muted-foreground">
                {label}
              </p>
            </div>
            <p className="mt-5 font-mono text-3xl font-semibold tracking-tight text-foreground tabular-nums sm:text-4xl">
              {value}
            </p>
            <p className="mt-2 text-sm leading-6 text-muted-foreground">
              {detail}
            </p>
          </CardContent>
        </SpotlightCard>
      ))}
    </div>
  );
}
