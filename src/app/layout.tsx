import type { Metadata } from "next";
import "./globals.css";

export const metadata: Metadata = {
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
    type: "website",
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
      </body>
    </html>
  );
}
