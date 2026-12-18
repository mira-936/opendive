import type { Metadata } from "next";
import { Geist_Mono, Inter } from "next/font/google";
import Script from "next/script";
import { ThemeProvider } from "next-themes";
import { DESCRIPTION, SITE_NAME, SITE_URL, TITLE } from "@/lib/site";
import "./globals.css";

const sans = Inter({ variable: "--font-inter", subsets: ["latin"] });
const mono = Geist_Mono({ variable: "--font-geist-mono", subsets: ["latin"] });

// The chat bubble, from whileisleep. Without the workspace (web/.env.example) there is none.
const CHAT_WORKSPACE = process.env.NEXT_PUBLIC_WHILEISLEEP_WORKSPACE?.trim();

export const metadata: Metadata = {
  // Addresses below, and the picture in opengraph-image.jpg, are completed with this one.
  metadataBase: new URL(SITE_URL),
  title: { default: TITLE, template: `%s | ${SITE_NAME}` },
  description: DESCRIPTION,
  // What a link to the site shows where it is shared.
  openGraph: { type: "website", siteName: SITE_NAME, locale: "en_US", title: TITLE, description: DESCRIPTION },
  twitter: { card: "summary_large_image", title: TITLE, description: DESCRIPTION },
};

export default function RootLayout({ children }: { children: React.ReactNode }) {
  return (
    // The theme's class is put on <html> before the page is drawn, so the server's copy differs by it.
    // Parts of a page are scrolled to softly; a new page opens at its top at once.
    <html lang="en" data-scroll-behavior="smooth" suppressHydrationWarning className={`${sans.variable} ${mono.variable} antialiased`}>
      <body className="font-sans">
        {/* Light, until the visitor picks dark with the switch in the header. */}
        <ThemeProvider attribute="class" defaultTheme="light" enableSystem={false} disableTransitionOnChange>
          {children}
        </ThemeProvider>
        {/* Fetched once the page has loaded and the browser is idle. */}
        {CHAT_WORKSPACE && <Script src="https://whileisleep.chat/widget.js" data-workspace={CHAT_WORKSPACE} strategy="lazyOnload" />}
      </body>
    </html>
  );
}
