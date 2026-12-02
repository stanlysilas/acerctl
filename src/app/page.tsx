import Image from "next/image";
import {
  FaBoxOpen,
  FaChevronDown,
  FaDiscord,
  FaGithub,
  FaStar,
  FaTerminal,
} from "react-icons/fa";
import { FaFan, FaKeyboard, FaLinux, FaTemperatureHalf } from "react-icons/fa6";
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
import CopyCommandBlock from "@/components/copy-command-block";
import CopyrightYear from "@/components/copyright-year";
import ScrollProgress from "@/components/scroll-progress";

const features = [
  {
    icon: FaTemperatureHalf,
    title: "Thermals, in view",
    description:
      "Follow CPU and GPU temperatures and fan speeds from one live dashboard.",
  },
  {
    icon: FaFan,
    title: "Fan control",
    description:
      "Choose Auto or Max, or tune a custom two-point curve for each fan.",
  },
  {
    icon: FaKeyboard,
    title: "Keyboard lighting",
    description:
      "Set a color, brightness, breathing effect, and an inactivity timeout.",
  },
  {
    icon: FaLinux,
    title: "Built for Linux",
    description:
      "A native Rust desktop app communicates with a system service and kernel driver.",
  },
];

const faqs = [
  {
    question: "Which Acer laptops have been tested?",
    answer:
      "The Hardware section lists the verified Acer ALG AL15G-52 and AL15G-53. Other Acer gaming laptops, including Nitro and Predator models, are not confirmed just because they are Acer or Clevo-based; their hardware interfaces must be tested first.",
  },
  {
    question: "Does it work on both Wayland and X11?",
    answer:
      "Yes. AcerCtl is a native Rust desktop app for Wayland and X11 sessions. It is designed to work across GNOME, KDE Plasma, and other desktop environments or window managers, provided the system has the required Linux graphics libraries and a tray host if you use the tray feature.",
  },
  {
    question:
      "Does AcerCtl depend on GDM, SDDM, or a particular desktop environment?",
    answer:
      "No particular login manager is required. GDM and SDDM start your desktop session; AcerCtl runs inside that session. It does not run in the login screen. The keyboard driver can provide a default light during early boot on supported initramfs setups, including while entering a disk-encryption password.",
  },
  {
    question: "Which Linux distributions and package formats are available?",
    answer:
      "Prebuilt releases are provided as DEB, RPM, and Arch packages. The source installer supports Debian/Ubuntu, Fedora/RHEL, Arch, and openSUSE package managers. Other distributions may need a compatible package manager and dependencies or a community-specific installation method.",
  },
  {
    question: "Does the interface require GTK or Libadwaita?",
    answer:
      "No. The interface is built in Rust with Iced, rather than GTK or Libadwaita. The system still needs the Linux graphics and input libraries used by its X11 or Wayland session; packages install the declared application dependencies.",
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
      "The daemon checks temperatures every two seconds. It returns fan control to firmware Auto mode if the CPU reaches 90°C, a required temperature reading fails, or the system shuts down. Custom curves are only available on hardware that AcerCtl supports.",
  },
  {
    question: "Are fan curves and keyboard settings saved after reboot?",
    answer:
      "Yes. The daemon restores the keyboard color, brightness, breathing effect, selected fan mode, and applied custom curve. The keyboard inactivity timeout is saved per user and starts with the desktop session.",
  },
  {
    question: "Do I need Secure Boot setup or kernel headers?",
    answer:
      "The keyboard driver is built through DKMS, so matching kernel headers are needed. With Secure Boot enabled, its signing key must be enrolled once through the MOK Manager so Linux can load the signed module. Install hooks explain or queue enrollment when applicable; AcerCtl does not change Secure Boot settings or reboot automatically.",
  },
  {
    question: "Does AcerCtl automatically install updates?",
    answer:
      "No. You can ask AcerCtl to check for the latest GitHub release in Settings. It opens the release information; you choose and install the package for your distribution.",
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
      "The counter receives a SHA-256 hash of a random installation ID, not your laptop model, hardware readings, settings, or activity history. The ID is stored locally and shown in Settings. If registration cannot reach the server, AcerCtl retries later. The count represents registered installations, not verified people; removing local app data can create a new ID. Standard network connection metadata may be processed to serve the request.",
  },
  {
    question: "My Acer model isn't listed yet—how can I request support?",
    answer:
      "Open an issue on GitHub or drop into the Discord server with your laptop model name and kernel/EC details so support can be tested and added.",
  },
];

type LatestRelease = {
  tag_name: string;
  html_url: string;
};

async function getLatestRelease(): Promise<LatestRelease | null> {
  try {
    const response = await fetch(
      "https://api.github.com/repos/stanlysilas/acer-control-center/releases/latest",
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
                href="#preview"
              >
                App preview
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
                FAQ
              </a>
            </nav>
            <a
              href="https://github.com/stanlysilas/acer-control-center"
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
              AcerCtl brings keyboard lighting, fan curves, and live hardware
              status to a native Linux desktop app.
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
                href="https://github.com/stanlysilas/acer-control-center"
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
                Check temperatures and fan speeds in the dashboard, adjust
                cooling behavior, and personalize keyboard lighting from one
                native Linux app.
              </p>
              <ul className="mt-7 space-y-3 text-sm leading-6 text-muted-foreground sm:text-base">
                <li>Live CPU and GPU status</li>
                <li>Auto, Max, and custom fan curves</li>
                <li>Keyboard color, effects, and inactivity timeout</li>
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
          className="scroll-mt-20 mx-auto w-full max-w-7xl px-5 py-20 sm:px-8 lg:px-12 lg:py-24"
        >
          <div className="mx-auto max-w-2xl text-center">
            <h2 className="text-3xl font-semibold tracking-tight text-foreground sm:text-4xl">
              The controls you need, in one place.
            </h2>
            <p className="mt-4 text-base leading-7 text-muted-foreground">
              A focused control center for the parts of your laptop you want to
              tune.
            </p>
          </div>
          <div className="mt-10 grid gap-4 sm:grid-cols-2 xl:grid-cols-4">
            {features.map(({ icon: Icon, title, description }) => (
              <SpotlightCard key={title}>
                <CardContent className="h-full p-5 pt-5">
                  <div className="mb-5 flex size-10 items-center justify-center rounded-md bg-primary/10 text-primary">
                    <Icon aria-hidden="true" className="size-5" />
                  </div>
                  <h3 className="text-base font-semibold text-foreground">
                    {title}
                  </h3>
                  <p className="mt-2 text-sm leading-6 text-muted-foreground">
                    {description}
                  </p>
                </CardContent>
              </SpotlightCard>
            ))}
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
                Hardware support is model-specific. Here are the laptops
                currently verified with AcerCtl.
              </p>
              <p className="mt-6 max-w-md border-l-2 border-border pl-3.5 text-sm leading-6 text-muted-foreground">
                {supportedModels.coverageNote}
              </p>
            </div>

            <div className="grid w-full auto-rows-fr gap-4 sm:grid-cols-2">
              {supportedModels.models.map((model) => (
                <SpotlightCard
                  key={`${model.series}-${model.model}`}
                  className="h-full text-left"
                >
                  <CardContent className="flex h-full flex-col justify-between p-5 pt-5">
                    <div className="flex items-start justify-between gap-3">
                      <div className="min-w-0">
                        <p className="font-mono text-xs tracking-wider text-muted-foreground">
                          {model.series}
                        </p>
                        <h3 className="mt-1.5 text-base font-semibold tracking-tight text-foreground sm:text-lg">
                          {model.model}
                        </h3>
                      </div>
                      <Badge variant="secondary" className="shrink-0">
                        {model.status}
                      </Badge>
                    </div>

                    <div className="mt-5 flex flex-wrap gap-1.5 border-t border-border/60 pt-4">
                      {model.features.map((feature) => (
                        <Badge
                          key={feature}
                          variant="outline"
                          className="font-normal text-muted-foreground"
                        >
                          {feature}
                        </Badge>
                      ))}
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
              Install a prebuilt package or compile from source.
            </p>
          </div>
          <div className="mt-10 grid auto-rows-fr gap-4 lg:grid-cols-2">
            <SpotlightCard className="h-full overflow-visible">
              <CardContent className="flex h-full flex-col justify-between p-6 pt-6">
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
                    href="https://github.com/stanlysilas/acer-control-center/releases/latest"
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

            <SpotlightCard className="h-full">
              <CardContent className="flex h-full flex-col justify-between p-6 pt-6">
                <div>
                  <div className="flex items-center justify-between gap-3">
                    <div className="flex items-center gap-3">
                      <div className="flex size-9 shrink-0 items-center justify-center rounded-md bg-primary/10 text-primary">
                        <FaTerminal aria-hidden="true" className="size-4" />
                      </div>
                      <h3 className="text-base font-semibold tracking-tight text-foreground sm:text-lg">
                        Build from source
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
                    Clone the repository and run the installer, then add your
                    user to the hardware-control group and reboot.
                  </p>
                </div>
                <CopyCommandBlock
                  commands={[
                    "git clone https://github.com/stanlysilas/acer-control-center.git",
                    "cd acer-control-center",
                    "sudo ./install.sh",
                    'sudo usermod -aG acercontrol "$USER"',
                  ]}
                />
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
                    AcerCtl improves through real hardware testing, EC/WMI
                    dumps, bug reports, and pull requests from Linux users on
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
                    href="https://github.com/stanlysilas/acer-control-center/graphs/contributors"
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
                  Live thermals, custom fan curves, and keyboard lighting.
                </p>
                <div className="mt-5 flex items-center gap-2.5">
                  <a
                    href="https://github.com/stanlysilas/acer-control-center"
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
                <h3 className="font-mono text-xs font-semibold uppercase tracking-wider text-muted-foreground">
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
                      href="#install"
                      className="transition-colors hover:text-foreground"
                    >
                      Download
                    </a>
                  </li>
                </ul>
              </div>

              <div>
                <h3 className="font-mono text-xs font-semibold uppercase tracking-wider text-muted-foreground">
                  Resources
                </h3>
                <ul className="mt-4 space-y-3 text-sm text-muted-foreground">
                  <li>
                    <a
                      href="https://github.com/stanlysilas/acer-control-center"
                      target="_blank"
                      rel="noreferrer"
                      className="transition-colors hover:text-foreground"
                    >
                      GitHub
                    </a>
                  </li>
                  <li>
                    <a
                      href="https://github.com/stanlysilas/acer-control-center/issues"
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
                      FAQ
                    </a>
                  </li>
                </ul>
              </div>

              <div>
                <h3 className="font-mono text-xs font-semibold uppercase tracking-wider text-muted-foreground">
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
                      href="https://github.com/stanlysilas/acer-control-center/releases"
                      target="_blank"
                      rel="noreferrer"
                      className="transition-colors hover:text-foreground"
                    >
                      Releases
                    </a>
                  </li>
                  <li>
                    <a
                      href="https://github.com/stanlysilas/acer-control-center/blob/master/LICENSE"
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
