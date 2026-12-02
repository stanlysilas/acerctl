# AcerCtl Web

Landing page and release hub for **AcerCtl**, an open-source native Linux control center for Acer laptops. Built with Next.js (App Router), Tailwind CSS v4, shadcn/ui, and React Icons, pairing a monochrome design system with interactive UI components and live release/telemetry metrics.

## Features & Sections

* **Sticky Navigation & Scroll Progress:** Top bar with smooth eased anchor scrolling (`SmoothScroll`) and a hairline scroll-progress bar (`ScrollProgress`).
* **Hero & Latest Release:** Displays the latest GitHub release tag (`tag_name`) with hourly revalidation, package download selector (`DownloadMenu`) with outside-click and `Escape` dismissal, Discord link, and GitHub star CTA.
* **App Preview:** Interactive screenshot slideshow (`HeroSlideshow`) highlighting the dashboard, custom fan curves, keyboard RGB controls, and system status screens.
* **Live Metrics:** Fetches release downloads, registered installations, and GitHub stars (`InstallationCount`) over `SpotlightCard` tiles with cursor-following radial glow.
* **Features & Supported Hardware:** Overview of thermals, fan curves, keyboard lighting, and Linux architecture, followed by verified Acer laptop models and supported features.
* **Installation:** Prebuilt Linux package options (`.deb`, `.rpm`, `.pkg.tar.zst`) alongside a terminal source-install block with one-click copy (`CopyCommandBlock`).
* **Community & FAQ:** Contributor/tester shoutout section and an animated accordion FAQ list (`FaqList`) with cursor spotlight tracking.
* **Multi-Column Footer:** Brand summary, social links, section/project navigation, and a dynamic copyright year.

## Tech Stack

* **Framework:** Next.js (App Router)
* **Styling & UI:** Tailwind CSS v4, CSS custom properties, shadcn/ui primitives, `react-icons`
* **Visuals & Motion:** WebGL background (`Velaris`), cursor spotlight cards (`SpotlightCard`), animated FAQ accordion (`FaqList`), custom scroll easing (`SmoothScroll`)
* **External Endpoints:**
  * GitHub Releases & Repository API (`stanlysilas/acer-control-center`)
  * AcerCtl installation & download counter endpoints (`acerctl-install-counter.acerctl.workers.dev`)

## Getting Started

Install dependencies and run the development server:

```bash
npm install
npm run dev
# or
yarn dev
# or
pnpm dev
# or
bun dev
```

Open [http://localhost:3000](http://localhost:3000) in your browser to view the site. Edits under `src/app` and `src/components` hot-reload automatically.

## Building for Production

```bash
npm run build
npm run start
```

Before deploying, verify metadata/OpenGraph tags in `src/app/layout.tsx`, confirm `/acerctl.png` and `/images/*` assets are present in `public/`, and check CORS/caching behavior on external API/worker endpoints.