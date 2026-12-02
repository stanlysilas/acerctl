import type { Metadata } from "next";
import "./globals.css";
import { Analytics } from "@vercel/analytics/next";

export const metadata: Metadata = {
  metadataBase: new URL("https://acerctl.vercel.app"),
  title: "AcerCtl — Linux controls for Acer gaming laptops",
  description:
    "A native Linux control center for Acer laptop thermals, fan curves, and keyboard RGB. Currently verified on the Acer ALG AL15G-53.",
  applicationName: "AcerCtl",
  icons: {
    icon: "/acerctl.png",
    shortcut: "/acerctl.png",
    apple: "/acerctl.png",
  },
  openGraph: {
    title: "AcerCtl — Linux controls for Acer gaming laptops",
    description:
      "Control thermals, fans, and keyboard lighting from a native Linux app.",
    url: "https://acerctl.vercel.app",
    siteName: "AcerCtl",
    type: "website",
    images: ["/acerctl.png"],
  },
  twitter: {
    card: "summary",
    title: "AcerCtl — Linux controls for Acer gaming laptops",
    description:
      "Control thermals, fans, and keyboard lighting from a native Linux app.",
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
