import type { Metadata } from "next";
import "./globals.css";
import { Analytics } from "@vercel/analytics/next";

export const metadata: Metadata = {
  metadataBase: new URL("https://acerctl.vercel.app"),
  title: "AcerCtl — Linux control center for Acer gaming laptops",
  description:
    "A native Linux control center for live hardware readings, cooling modes and curves, supported performance profiles, keyboard lighting, local presets, and battery controls. Hardware support is verified for the Acer Alg series, including the AL15G-52 and AL15G-53.",
  applicationName: "AcerCtl",
  icons: {
    icon: "/acerctl.png",
    shortcut: "/acerctl.png",
    apple: "/acerctl.png",
  },
  openGraph: {
    title: "AcerCtl — Linux control center for Acer gaming laptops",
    description:
      "Monitor thermals, manage cooling modes, choose supported performance profiles, personalize keyboard lighting, save presets, and review battery controls from a native Linux app.",
    url: "https://acerctl.vercel.app",
    siteName: "AcerCtl",
    type: "website",
    images: ["/acerctl.png"],
  },
  twitter: {
    card: "summary",
    title: "AcerCtl — Linux control center for Acer gaming laptops",
    description:
      "Monitor thermals, manage cooling modes, choose supported performance profiles, personalize keyboard lighting, save presets, and review battery controls from a native Linux app.",
    images: ["/acerctl.png"],
  },
};

export default function RootLayout({ children }: LayoutProps<"/">) {
  return (
    <html lang="en" className="h-full antialiased">
      <body
        className="dark min-h-full flex flex-col"
        style={{ fontFamily: "Arial, Helvetica, sans-serif" }}
      >
        {children}
        <Analytics />
      </body>
    </html>
  );
}
