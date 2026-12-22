import Image from "next/image";
import {
  FaBoxOpen,
  FaDiscord,
  FaGithub,
  FaStar,
  FaTerminal,
} from "react-icons/fa";
import DownloadMenu from "@/components/download-menu";
import HeroSlideshow from "@/components/hero-slideshow";
import InstallationCount from "@/components/installation-count";
import SpotlightCard from "@/components/spotlight-card";
import Velaris from "@/components/ui/velaris";
import { Badge } from "@/components/ui/badge";
import { buttonVariants } from "@/components/ui/button";
import { CardContent } from "@/components/ui/card";
import supportedModels from "@/data/supported-models.json";
import FaqList from "@/components/ui/faq-list";
import SmoothScroll from "@/components/smooth-scroll";
import InstallMethodTabs from "@/components/install-method-tabs";
import CopyrightYear from "@/components/copyright-year";
import ScrollProgress from "@/components/scroll-progress";

const showcaseFeatures = [
  {
    image: "/images/dashboard.png",
    alt: "AcerCtl dashboard with processor and graphics temperatures, fan readings, preset status, and live history.",
    category: "Monitor",
    title: "A quick read on your system",
    description:
      "Review Cpu and Gpu temperatures and fan speeds, recent history, active keyboard lighting, and the last applied preset. Values depend on the sensors Linux reports.",
  },
  {
    image: "/images/presets.png",
    alt: "AcerCtl presets page showing saved settings groups and ready-to-use presets.",
    category: "Presets",
    title: "Save a setup for later",
    description:
      "Keep named presets on your device with cooling, lighting, system controls, charge limits, and app settings. Unselected groups stay as they are.",
  },
  {
    image: "/images/cooling-fan-modes.png",
    alt: "AcerCtl cooling page with AcerCtl, Automatic, Max, and Custom fan modes.",
    category: "Cooling",
    title: "Choose how cooling responds",
    description:
      "Select firmware Automatic or Max, AcerCtl's balanced software curve, or Custom. Actual fan response depends on the laptop and firmware.",
  },
  {
    image: "/images/cooling-custom-fan-curve.png",
    alt: "AcerCtl custom Cpu and Gpu fan curves with editable temperature and fan-duty points.",
    category: "Cooling",
    title: "Tune each fan separately",
    description:
      "Set two temperature and fan-duty points for the Cpu and Gpu fans. The daemon returns control to firmware Automatic if a required reading fails or the Cpu reaches 90°C.",
  },
  {
    image: "/images/keyboard-lighting.png",
    alt: "AcerCtl keyboard lighting page with Rgb controls, breathing, rainbow, display sync, and inactivity options.",
    category: "Keyboard lighting",
    title: "Make the keyboard yours",
    description:
      "Set color and brightness, choose Breathing or Rainbow, sync the keyboard to your display's average color, or fade it after inactivity. Display sampling stays local.",
  },
  {
    image: "/images/system-controls.png",
    alt: "AcerCtl system controls for camera, touchpad, and airplane mode.",
    category: "System controls",
    title: "Reach everyday switches",
    description:
      "Toggle camera, touchpad, and airplane mode when the laptop or desktop provides a supported control path. Optional restore-at-login is available.",
  },
  {
    image: "/images/battery.png",
    alt: "AcerCtl battery page showing battery telemetry and FlexiCharger controls.",
    category: "Battery",
    title: "Keep an eye on charging",
    description:
      "Review battery readings reported by Linux and set firmware-provided FlexiCharger thresholds where the laptop exposes them.",
  },
  {
    image: "/images/performance-modes.png",
    alt: "AcerCtl Performance page showing Entertainment as the current mode and Quiet, Power saving, Performance, and Entertainment as available modes.",
    category: "Performance",
    title: "Choose a performance profile",
    description:
      "Select a recognized firmware or kernel profile when available. The modes offered depend on the laptop, BIOS, and kernel support.",
  },
  {
    image: "/images/settings-system-status-updates.png",
    alt: "AcerCtl settings with system status information and software update controls.",
    category: "Settings",
    title: "Check status and releases",
    description:
      "Review or copy a system report, check GitHub for a release, and read the notes that match your installed version.",
  },
  {
    image: "/images/settings-notifications.png",
    alt: "AcerCtl notification settings for background failures, temperature thresholds, and software releases.",
    category: "Notifications",
    title: "Choose what to hear about",
    description:
      "Opt in to background failure, temperature, and release alerts, then test each notification. Your desktop controls how alerts look and where they appear.",
  },
  {
    image: "/images/maintainers.png",
    alt: "AcerCtl maintainers page with contributor profiles and public links.",
    category: "Project",
    title: "Meet the maintainers",
    description:
      "Browse project contributor profiles and open their public GitHub pages.",
  },
];

const faqs = [
  {
    question: "Which Acer laptops have been tested?",
    answer:
      "The Acer Alg family, including the AL15G-52 and AL15G-53, is verified. Other Acer laptops remain unverified until their hardware and firmware are checked.",
  },
  {
    question: "Does it work on both Wayland and X11?",
    answer:
      "Yes. AcerCtl is a native Rust desktop app for Wayland and X11 sessions. It is designed to work across GNOME, KDE Plasma, and other desktop environments or window managers, provided the system has the required Linux graphics libraries and a tray host if you use the tray feature.",
  },
  {
    question:
      "Does AcerCtl depend on Gdm, Sddm, or a particular desktop environment?",
    answer:
      "No particular login manager is required. Gdm and Sddm start your desktop session; AcerCtl runs inside that session. It does not run in the login screen. The keyboard driver can provide a default light during early boot on supported initramfs setups, including while entering a disk-encryption password.",
  },
  {
    question: "Which Linux distributions and package formats are available?",
    answer:
      "Prebuilt releases are provided as Deb, Rpm, and Arch packages. The source installer supports Debian/Ubuntu, Fedora/Rhel, Arch, and openSUSE package managers. Other distributions may need a compatible package manager and dependencies or a community-specific installation method.",
  },
  {
    question: "Does the interface require Gtk or Libadwaita?",
    answer:
      "No. The interface is built in Rust with Iced, rather than Gtk or Libadwaita. The system still needs the Linux graphics and input libraries used by its X11 or Wayland session; packages install the declared application dependencies.",
  },
  {
    question: "Why do I need to add my user to the acercontrol group?",
    answer:
      "Hardware fan curves and keyboard backlight controls talk to a privileged system daemon over D-Bus. Adding your account to the acercontrol group lets the desktop app communicate with the service without running the UI as root.",
  },
  {
    question:
      "What happens if my laptop gets too hot while using a custom fan curve?",
    answer:
      "The daemon checks temperatures every two seconds. It returns fan control to firmware Auto mode if the Cpu reaches 90°C, a required temperature reading fails, or the system shuts down. Custom curves are only available on hardware that AcerCtl supports.",
  },
  {
    question: "Are fan curves and keyboard settings saved after reboot?",
    answer:
      "Yes. The daemon restores the keyboard color, brightness, breathing effect, selected fan mode, and applied custom curve. The keyboard inactivity timeout is saved per user and starts with the desktop session.",
  },
  {
    question: "Do I need Secure Boot setup or kernel headers?",
    answer:
      "The keyboard driver is built through Dkms, so matching kernel headers are needed. With Secure Boot enabled, its signing key must be enrolled once through the Mok Manager so Linux can load the signed module. Install hooks explain or queue enrollment when applicable; AcerCtl does not change Secure Boot settings or reboot automatically.",
  },
  {
    question: "Does AcerCtl automatically install updates?",
    answer:
      "AcerCtl does not install updates by itself. Settings can check GitHub Releases and show notes for your installed version. If you installed from the signed package repository, AcerCtl packages are included when you run your normal system package upgrade; downloads from GitHub Releases are installed manually.",
  },
  {
    question: "Can I save a setup as a preset?",
    answer:
      "Yes. Presets are stored locally and can include cooling, keyboard lighting, system controls, charging limits, and app settings. You choose which groups to save or apply; unchecked groups are left unchanged.",
  },
  {
    question: "Does Display sync upload screen content?",
    answer:
      "No. Display sync samples pixels locally in memory. The hardware daemon receives only the resulting Rgb values, and AcerCtl keeps your saved manual color.",
  },
  {
    question:
      "Will AcerCtl light the keyboard before I unlock an encrypted disk?",
    answer:
      "The desktop app is not running at that stage. On systems using a supported initramfs setup, installation adds the keyboard driver to the early boot image so it can set a default light for the unlock prompt. After Linux starts, the daemon restores your saved color and brightness. This depends on the initramfs update succeeding.",
  },
  {
    question: "Is any personal data collected by the installation counter?",
    answer:
      "The counter receives a Sha-256 hash of a random installation identifier, not your laptop model, hardware readings, settings, or activity history. This identifier is stored locally and shown in Settings. If registration cannot reach the server, AcerCtl retries later. The count represents registered installations, not verified people; removing local app data can create a new identifier. Standard network connection metadata may be processed to serve the request.",
  },
  {
    question: "My Acer model isn't listed yet—how can I request support?",
    answer:
      "Open an issue on GitHub or drop into the Discord server with your laptop model name and kernel or embedded-controller details so support can be tested and added.",
  },
];

type LatestRelease = {
  tag_name: string;
  html_url: string;
};

async function getLatestRelease(): Promise<LatestRelease | null> {
  try {
    const response = await fetch(
      "https://api.github.com/repos/stanlysilas/acerctl/releases/latest",
      {
        headers: { Accept: "application/vnd.github+json" },
        next: { revalidate: 3600 },
      },
    );
    if (!response.ok) return null;
    const data = (await response.json()) as Partial<LatestRelease>;
    if (!data.tag_name || !data.html_url) return null;
    return { tag_name: data.tag_name, html_url: data.html_url };
  } catch {
    return null;
  }
}

export default async function Home() {
  const release = await getLatestRelease();

  return (
    <main className="relative isolate min-h-screen overflow-x-clip bg-background text-foreground">
      <SmoothScroll />
      <Velaris />
      <div className="relative z-10">
        <header className="sticky top-0 z-50 border-b border-border/70 bg-background/75 backdrop-blur-xl supports-backdrop-filter:bg-background/60">
          <div className="mx-auto flex w-full max-w-7xl items-center justify-between px-5 py-4 sm:px-8 lg:px-12">
            <a
              href="#top"
              className="flex items-center gap-3"
              aria-label="AcerCtl home"
            >
              <Image
                src="/acerctl.png"
                alt=""
                width={38}
                height={38}
                priority
              />
              <span className="text-lg font-semibold tracking-tight">
                Acer<span className="text-primary">Ctl</span>
              </span>
            </a>
            <nav
              className="hidden items-center gap-8 text-sm text-muted-foreground md:flex"
              aria-label="Main navigation"
            >
              <a
                className="transition-colors hover:text-foreground"
                href="#preview"
              >
                App preview
              </a>
              <a
                className="transition-colors hover:text-foreground"
                href="#metrics"
              >
                Metrics
              </a>
              <a
                className="transition-colors hover:text-foreground"
                href="#features"
              >
                Features
              </a>
              <a
                className="transition-colors hover:text-foreground"
                href="#themes"
              >
                Theme demo
              </a>
              <a
                className="transition-colors hover:text-foreground"
                href="#hardware"
              >
                Hardware
              </a>
              <a
                className="transition-colors hover:text-foreground"
                href="#install"
              >
                Install
              </a>
              <a
                href="#community"
                className="transition-colors hover:text-foreground"
              >
                Community
              </a>
              <a
                className="transition-colors hover:text-foreground"
                href="#faq"
              >
                Faq
              </a>
            </nav>
            <a
              href="https://github.com/stanlysilas/acerctl"
              target="_blank"
              rel="noreferrer"
              className={buttonVariants({ variant: "outline", size: "sm" })}
            >
              <FaGithub aria-hidden="true" />
              <span className="hidden sm:inline">View on GitHub</span>
              <span className="sm:hidden">GitHub</span>
            </a>
          </div>
          <ScrollProgress />
        </header>

        <section
          id="top"
          className="mx-auto flex min-h-[68svh] w-full max-w-7xl flex-col items-center justify-center px-5 py-24 text-center sm:px-8 lg:px-12"
        >
          <div className="w-full max-w-4xl">
            {release && (
              <a
                href={release.html_url}
                target="_blank"
                rel="noreferrer"
                className="mb-7 inline-flex items-center gap-2 rounded-full border border-border bg-card/80 px-3.5 py-1 text-xs text-muted-foreground transition-colors hover:border-primary/40 hover:text-foreground"
              >
                <span className="size-1.5 rounded-full bg-primary" />
                <span>Latest release</span>
                <span className="font-mono font-medium text-foreground">
                  {release.tag_name}
                </span>
                <span aria-hidden="true">↗</span>
              </a>
            )}
            <h1 className="text-5xl leading-[1.04] tracking-[-0.055em] text-foreground sm:text-6xl lg:text-7xl">
              <span className="block font-sans font-semibold">
                Your Acer laptop,
              </span>
              <span className="mt-2 block font-serif font-normal italic tracking-[-0.04em] text-primary">
                under your control.
              </span>
            </h1>
            <p className="mx-auto mt-7 max-w-2xl text-lg leading-8 text-muted-foreground sm:text-xl">
              AcerCtl brings live hardware readings, cooling control,
              performance modes, keyboard lighting, presets, and battery
              settings to a native Linux desktop app.
            </p>
            <div className="mt-9 flex flex-wrap items-center justify-center gap-3">
              <DownloadMenu />
              <a
                href="https://discord.gg/4eE6hSPwXr"
                target="_blank"
                rel="noreferrer"
                className={buttonVariants({ variant: "outline", size: "lg" })}
              >
                <FaDiscord aria-hidden="true" /> Join Discord
              </a>
              <a
                href="https://github.com/stanlysilas/acerctl"
                target="_blank"
                rel="noreferrer"
                className={buttonVariants({ variant: "outline", size: "lg" })}
              >
                <FaStar aria-hidden="true" /> Star on GitHub
              </a>
            </div>
            <p className="mt-4 text-xs text-muted-foreground">
              Linux · X11 and Wayland · Open source
              {release && (
                <>
                  {" · "}
                  <a
                    href={release.html_url}
                    target="_blank"
                    rel="noreferrer"
                    className="font-mono text-foreground underline-offset-4 hover:underline"
                  >
                    {release.tag_name}
                  </a>
                </>
              )}
            </p>
          </div>
        </section>

        <section
          id="preview"
          className="scroll-mt-20 border-y bg-card/50 backdrop-blur-sm"
        >
          <div className="mx-auto grid w-full max-w-7xl items-center gap-12 px-5 py-16 sm:px-8 md:py-20 lg:grid-cols-[0.8fr_1.2fr] lg:gap-16 lg:px-12 lg:py-24">
            <div className="max-w-xl">
              <h2 className="text-3xl font-semibold tracking-tight text-foreground sm:text-4xl">
                Clear controls for the hardware that matters.
              </h2>
              <p className="mt-5 text-base leading-7 text-muted-foreground sm:text-lg sm:leading-8">
                Follow temperatures and fan speeds, choose cooling and
                performance modes, personalize keyboard lighting, and save
                everyday settings in one native Linux app.
              </p>
              <ul className="mt-7 space-y-3 text-sm leading-6 text-muted-foreground sm:text-base">
                <li>Live Cpu and Gpu status</li>
                <li>Firmware Automatic and Max, AcerCtl, and custom curves</li>
                <li>Performance profiles when supported by the system</li>
                <li>Keyboard effects, display sync, and inactivity behavior</li>
                <li>Local presets and firmware-reported charge limits</li>
              </ul>
            </div>
            <HeroSlideshow />
          </div>
        </section>

        <section
          id="metrics"
          className="scroll-mt-20 border-y bg-card/70 backdrop-blur-sm"
        >
          <div className="mx-auto flex w-full max-w-7xl flex-col items-center px-5 py-24 text-center sm:px-8 md:py-32 lg:px-12">
            <div className="max-w-3xl">
              <h2 className="text-3xl font-semibold tracking-tight text-foreground sm:text-4xl">
                Used in the wild.
              </h2>
              <p className="mx-auto mt-4 mb-10 max-w-2xl text-base leading-7 text-muted-foreground sm:text-lg">
                Live installation and release metrics across supported Linux
                distributions.
              </p>
            </div>
            <InstallationCount />
          </div>
        </section>

        <section
          id="features"
          aria-labelledby="features-heading"
          className="scroll-mt-20 mx-auto w-full max-w-7xl px-5 py-20 sm:px-8 lg:px-12 lg:py-24"
        >
          <div className="mx-auto max-w-2xl text-center">
            <h2
              id="features-heading"
              className="text-3xl font-semibold tracking-tight text-foreground sm:text-4xl"
            >
              A control center that keeps growing.
            </h2>
            <p className="mt-4 text-base leading-7 text-muted-foreground">
              Explore the current app. Hardware and desktop controls report
              when they are unavailable on a particular setup.
            </p>
          </div>
          <div className="mt-10 grid gap-4 sm:grid-cols-2 xl:grid-cols-3">
            {showcaseFeatures.map((feature) => (
              <SpotlightCard key={feature.title} className="h-full">
                <figure className="relative aspect-[4/3] overflow-hidden border-b border-border/70 bg-[#10142d]">
                  <Image
                    src={feature.image}
                    alt={feature.alt}
                    fill
                    sizes="(max-width: 640px) 100vw, (max-width: 1280px) 50vw, 33vw"
                    className="object-contain"
                  />
                </figure>
                <CardContent className="h-full p-5 pt-5">
                  <p className="font-mono text-[0.65rem] font-medium tracking-[0.16em] text-primary/80">
                    {feature.category}
                  </p>
                  <h3 className="mt-2 text-base font-semibold text-foreground">
                    {feature.title}
                  </h3>
                  <p className="mt-2 text-sm leading-6 text-muted-foreground">
                    {feature.description}
                  </p>
                </CardContent>
              </SpotlightCard>
            ))}
          </div>
        </section>

        <section
          id="themes"
          aria-labelledby="themes-heading"
          className="scroll-mt-20 border-y bg-card/50 backdrop-blur-sm"
        >
          <div className="mx-auto grid w-full max-w-7xl items-center gap-10 px-5 py-20 sm:px-8 lg:grid-cols-[0.7fr_1.3fr] lg:gap-16 lg:px-12 lg:py-24">
            <div className="max-w-xl">
              <Badge variant="secondary">Appearance preview</Badge>
              <h2
                id="themes-heading"
                className="mt-4 text-3xl font-semibold tracking-tight text-foreground sm:text-4xl"
              >
                Put your own color on it.
              </h2>
              <p className="mt-4 text-base leading-7 text-muted-foreground">
                Choose Dark, Light, or System appearance, then set the accent
                to Default, Blue, or Vice City. The short walkthrough shows the
                Appearance settings in action.
              </p>
            </div>
            <figure className="overflow-hidden rounded-xl border border-border/80 bg-black shadow-2xl shadow-black/20">
              <video
                aria-label="AcerCtl Appearance settings theme showcase"
                className="aspect-video w-full"
                controls
                height={1080}
                playsInline
                poster="/images/settings-appearance-poster.png"
                preload="none"
                width={1920}
              >
                <source
                  src="/images/settings-appearance.mp4"
                  type="video/mp4"
                />
                Your browser does not support embedded video.{" "}
                <a href="/images/settings-appearance.mp4">Open the theme video</a>.
              </video>
              <figcaption className="border-t border-border/70 px-4 py-3 text-xs text-muted-foreground">
                AcerCtl appearance settings · Default, Blue, and Vice City
              </figcaption>
            </figure>
          </div>
        </section>

        <section
          id="hardware"
          className="scroll-mt-20 border-y bg-card/70 backdrop-blur-sm"
        >
          <div className="mx-auto grid w-full max-w-7xl gap-10 px-5 py-20 sm:px-8 lg:grid-cols-[0.8fr_1.2fr] lg:items-start lg:px-12 lg:py-24">
            <div className="lg:sticky lg:top-28">
              <h2 className="text-3xl font-semibold tracking-tight text-foreground sm:text-4xl">
                Made for your machine.
              </h2>
              <p className="mt-4 max-w-md text-base leading-7 text-muted-foreground">
                Support level describes feature coverage; verification shows
                which lineups and models have been checked on hardware.
              </p>
            </div>

            <div className="grid w-full auto-rows-fr gap-4 sm:grid-cols-2">
              {supportedModels.series.map((series) => (
                <SpotlightCard
                  key={series.name}
                  className="h-full text-left"
                >
                  <CardContent className="flex h-full flex-col justify-between p-5 pt-5">
                    <div className="flex items-start justify-between gap-3">
                      <div className="min-w-0">
                        <h3 className="mt-1.5 text-base font-semibold tracking-tight text-foreground sm:text-lg">
                          {series.name}
                        </h3>
                      </div>
                      <div className="flex shrink-0 flex-col items-end gap-1.5">
                        <Badge
                          variant="secondary"
                          aria-label={`Support status: ${series.supportLevel}`}
                        >
                          {series.supportLevel} support
                        </Badge>
                        <Badge
                          variant="outline"
                          aria-label={`Series verification status: ${series.verificationStatus}`}
                        >
                          {series.verificationStatus}
                        </Badge>
                      </div>
                    </div>

                    <div className="mt-5 border-t border-border/60 pt-4">
                      <p className="font-mono text-[0.65rem] tracking-[0.16em] text-muted-foreground">
                        Models
                      </p>
                      <ol className="mt-3 list-decimal space-y-3 pl-5 marker:text-muted-foreground">
                        {series.models.map((model) => (
                          <li key={model.name} className="pl-1">
                            <div className="flex items-start justify-between gap-3">
                              <div className="min-w-0">
                                <p className="text-sm font-medium text-foreground">
                                  {model.name}
                                </p>
                              </div>
                              <Badge
                                variant="outline"
                                className="shrink-0 font-normal text-muted-foreground"
                                aria-label={`${model.name} verification status: ${model.verificationStatus}`}
                              >
                                {model.verificationStatus}
                              </Badge>
                            </div>
                          </li>
                        ))}
                      </ol>
                    </div>
                  </CardContent>
                </SpotlightCard>
              ))}
            </div>
          </div>
        </section>

        <section
          id="install"
          className="scroll-mt-20 mx-auto w-full max-w-7xl px-5 py-20 sm:px-8 lg:px-12 lg:py-24"
        >
          <div className="mx-auto max-w-2xl text-center">
            <h2 className="text-3xl font-semibold tracking-tight text-foreground sm:text-4xl">
              Get AcerCtl for Linux.
            </h2>
            <p className="mt-4 text-base leading-7 text-muted-foreground">
              Install the recommended package or build AcerCtl from source.
            </p>
          </div>
          <div className="mt-10 grid items-start gap-4 lg:grid-cols-2">
            <SpotlightCard className="overflow-visible">
              <CardContent className="p-6 pt-6">
                <div>
                  <div className="flex items-center justify-between gap-3">
                    <div className="flex items-center gap-3">
                      <div className="flex size-9 shrink-0 items-center justify-center rounded-md bg-primary/10 text-primary">
                        <FaBoxOpen aria-hidden="true" className="size-4" />
                      </div>
                      <h3 className="text-base font-semibold tracking-tight text-foreground sm:text-lg">
                        Release packages
                      </h3>
                    </div>
                    <Badge variant="secondary" className="shrink-0">
                      Recommended
                    </Badge>
                  </div>
                  <p className="mt-4 text-sm leading-6 text-muted-foreground">
                    Download a prebuilt package for your distribution. Includes
                    the desktop app, background daemon, and systemd service.
                  </p>
                  <div className="mt-4 flex flex-wrap gap-1.5">
                    <Badge
                      variant="outline"
                      className="font-mono text-xs font-normal text-muted-foreground"
                    >
                      .deb
                    </Badge>
                    <Badge
                      variant="outline"
                      className="font-mono text-xs font-normal text-muted-foreground"
                    >
                      .rpm
                    </Badge>
                    <Badge
                      variant="outline"
                      className="font-mono text-xs font-normal text-muted-foreground"
                    >
                      .pkg.tar.zst
                    </Badge>
                  </div>
                </div>
                <div className="mt-6 flex flex-wrap items-center gap-3 border-t border-border/60 pt-5">
                  <DownloadMenu label="Choose a package" />
                  <a
                    href="https://github.com/stanlysilas/acerctl/releases/latest"
                    target="_blank"
                    rel="noreferrer"
                    className={buttonVariants({
                      variant: "outline",
                      size: "lg",
                    })}
                  >
                    All releases
                  </a>
                </div>
              </CardContent>
            </SpotlightCard>

            <SpotlightCard>
              <CardContent className="p-6 pt-6">
                <div>
                  <div className="flex items-center justify-between gap-3">
                    <div className="flex items-center gap-3">
                      <div className="flex size-9 shrink-0 items-center justify-center rounded-md bg-primary/10 text-primary">
                        <FaTerminal aria-hidden="true" className="size-4" />
                      </div>
                      <h3 className="text-base font-semibold tracking-tight text-foreground sm:text-lg">
                        Install AcerCtl
                      </h3>
                    </div>
                    <Badge
                      variant="outline"
                      className="shrink-0 font-mono text-xs font-normal text-muted-foreground"
                    >
                      Git
                    </Badge>
                  </div>
                  <p className="mt-4 text-sm leading-6 text-muted-foreground">
                    Choose a package manager installation with automatic
                    repository setup, or build from source.
                  </p>
                  <InstallMethodTabs />
                </div>
              </CardContent>
            </SpotlightCard>
          </div>
        </section>

        <section
          id="community"
          className="scroll-mt-20 border-t bg-card/70 backdrop-blur-sm"
        >
          <div className="mx-auto w-full max-w-7xl px-5 py-20 sm:px-8 lg:px-12 lg:py-24">
            <SpotlightCard className="bg-background/60">
              <CardContent className="flex flex-col items-start justify-between gap-8 p-7 sm:p-10 lg:flex-row lg:items-center lg:p-12">
                <div className="max-w-2xl">
                  <Badge variant="secondary" className="mb-4">
                    Community &amp; Contributors
                  </Badge>
                  <h2 className="text-3xl font-semibold tracking-tight text-foreground sm:text-4xl">
                    Built with testers and contributors.
                  </h2>
                  <p className="mt-4 text-base leading-7 text-muted-foreground">
                    AcerCtl improves through real hardware testing, embedded
                    controller reports, bug reports, and pull requests from Linux users on
                    Acer laptops. Thank you to everyone who has tested builds,
                    reported model quirks, and helped expand device support.
                  </p>
                </div>

                <div className="flex w-full shrink-0 flex-wrap items-center gap-3 lg:w-auto">
                  <a
                    href="https://discord.gg/4eE6hSPwXr"
                    target="_blank"
                    rel="noreferrer"
                    className={buttonVariants({ size: "lg" })}
                  >
                    <FaDiscord aria-hidden="true" /> Join Discord
                  </a>
                  <a
                    href="https://github.com/stanlysilas/acerctl/graphs/contributors"
                    target="_blank"
                    rel="noreferrer"
                    className={buttonVariants({
                      variant: "outline",
                      size: "lg",
                    })}
                  >
                    <FaGithub aria-hidden="true" /> View contributors
                  </a>
                </div>
              </CardContent>
            </SpotlightCard>
          </div>
        </section>

        <section
          id="faq"
          className="scroll-mt-20 border-t bg-background/50 backdrop-blur-sm"
        >
          <div className="mx-auto grid w-full max-w-7xl gap-10 px-5 py-20 sm:px-8 lg:grid-cols-[0.8fr_1.2fr] lg:items-start lg:px-12 lg:py-24">
            <div className="lg:sticky lg:top-28">
              <h2 className="text-3xl font-semibold tracking-tight text-foreground sm:text-4xl">
                Frequently asked questions.
              </h2>
              <p className="mt-4 max-w-md text-base leading-7 text-muted-foreground">
                Common questions about hardware compatibility, daemon
                permissions, and safety limits.
              </p>
            </div>

            <FaqList items={faqs} />
          </div>
        </section>

        <footer className="border-t border-border bg-background/80 backdrop-blur-sm">
          <div className="mx-auto w-full max-w-7xl px-5 py-14 sm:px-8 lg:px-12 lg:py-16">
            <div className="grid gap-12 lg:grid-cols-[1.35fr_repeat(3,minmax(0,1fr))] lg:gap-10">
              <div className="max-w-xs">
                <a
                  href="#top"
                  className="inline-flex items-center gap-2.5 text-lg font-semibold tracking-tight text-foreground"
                >
                  <Image src="/acerctl.png" alt="" width={28} height={28} />
                  <span>
                    Acer<span className="text-primary">Ctl</span>
                  </span>
                </a>
                <p className="mt-4 text-sm leading-6 text-muted-foreground">
                  An open-source native Linux control center for Acer laptops.
                  Live readings, cooling, performance profiles, keyboard
                  lighting, local presets, and battery controls. Hardware
                  availability varies by model.
                </p>
                <div className="mt-5 flex items-center gap-2.5">
                  <a
                    href="https://github.com/stanlysilas/acerctl"
                    target="_blank"
                    rel="noreferrer"
                    aria-label="AcerCtl on GitHub"
                    className="flex size-9 items-center justify-center rounded-lg border border-border bg-card/80 text-muted-foreground transition-colors hover:border-primary/40 hover:text-foreground"
                  >
                    <FaGithub aria-hidden="true" className="size-4" />
                  </a>
                  <a
                    href="https://discord.gg/4eE6hSPwXr"
                    target="_blank"
                    rel="noreferrer"
                    aria-label="AcerCtl on Discord"
                    className="flex size-9 items-center justify-center rounded-lg border border-border bg-card/80 text-muted-foreground transition-colors hover:border-primary/40 hover:text-foreground"
                  >
                    <FaDiscord aria-hidden="true" className="size-4" />
                  </a>
                </div>
              </div>

              <div>
                <h3 className="font-mono text-xs font-semibold tracking-wider text-muted-foreground">
                  Product
                </h3>
                <ul className="mt-4 space-y-3 text-sm text-muted-foreground">
                  <li>
                    <a
                      href="#features"
                      className="transition-colors hover:text-foreground"
                    >
                      Features
                    </a>
                  </li>
                  <li>
                    <a
                      href="#hardware"
                      className="transition-colors hover:text-foreground"
                    >
                      Hardware
                    </a>
                  </li>
                  <li>
                    <a
                      href="#preview"
                      className="transition-colors hover:text-foreground"
                    >
                      App preview
                    </a>
                  </li>
                  <li>
                    <a
                      href="#themes"
                      className="transition-colors hover:text-foreground"
                    >
                      Theme demo
                    </a>
                  </li>
                  <li>
                    <a
                      href="#install"
                      className="transition-colors hover:text-foreground"
                    >
                      Download
                    </a>
                  </li>
                </ul>
              </div>

              <div>
                <h3 className="font-mono text-xs font-semibold tracking-wider text-muted-foreground">
                  Resources
                </h3>
                <ul className="mt-4 space-y-3 text-sm text-muted-foreground">
                  <li>
                    <a
                      href="https://github.com/stanlysilas/acerctl"
                      target="_blank"
                      rel="noreferrer"
                      className="transition-colors hover:text-foreground"
                    >
                      GitHub
                    </a>
                  </li>
                  <li>
                    <a
                      href="https://github.com/stanlysilas/acerctl/issues"
                      target="_blank"
                      rel="noreferrer"
                      className="transition-colors hover:text-foreground"
                    >
                      Report a bug
                    </a>
                  </li>
                  <li>
                    <a
                      href="https://discord.gg/4eE6hSPwXr"
                      target="_blank"
                      rel="noreferrer"
                      className="transition-colors hover:text-foreground"
                    >
                      Discord
                    </a>
                  </li>
                  <li>
                    <a
                      href="#faq"
                      className="transition-colors hover:text-foreground"
                    >
                      Faq
                    </a>
                  </li>
                </ul>
              </div>

              <div>
                <h3 className="font-mono text-xs font-semibold tracking-wider text-muted-foreground">
                  Project
                </h3>
                <ul className="mt-4 space-y-3 text-sm text-muted-foreground">
                  <li>
                    <a
                      href="#metrics"
                      className="transition-colors hover:text-foreground"
                    >
                      Metrics
                    </a>
                  </li>
                  <li>
                    <a
                      href="https://github.com/stanlysilas/acerctl/releases"
                      target="_blank"
                      rel="noreferrer"
                      className="transition-colors hover:text-foreground"
                    >
                      Releases
                    </a>
                  </li>
                  <li>
                    <a
                      href="https://github.com/stanlysilas/acerctl/blob/master/LICENSE"
                      target="_blank"
                      rel="noreferrer"
                      className="transition-colors hover:text-foreground"
                    >
                      License
                    </a>
                  </li>
                </ul>
              </div>
            </div>

            <div className="mt-12 border-t border-border/70 pt-8 text-center text-xs text-muted-foreground">
              <p>
                <span className="font-medium text-foreground">AcerCtl</span>{" "}
                &amp; Contributors © <CopyrightYear startYear={2026} /> ·
                Open-source laptop controls for Linux
              </p>
            </div>
          </div>
        </footer>
      </div>
    </main>
  );
}
