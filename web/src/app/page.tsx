import type { Metadata } from "next";
import { ArrowRight, MessageCircle } from "lucide-react";
import { GithubMark } from "@/components/github-mark";
import { Abilities } from "@/components/landing/abilities";
import { Demo } from "@/components/landing/demo";
import { Dive } from "@/components/landing/dive";
import { Faq } from "@/components/landing/faq";
import { FreeInstaller } from "@/components/landing/free-installer";
import { Sheet, Title } from "@/components/landing/sheet";
import { SiteFooter } from "@/components/site-footer";
import { SiteHeader } from "@/components/site-header";
import { REPO_URL, WHILEISLEEP_URL } from "@/lib/site";

/** The one address search engines should list this page under. */
export const metadata: Metadata = { alternates: { canonical: "/" } };

/**
 * The home page: the installer, the app at work, what else it does, and the questions people ask.
 * Each part is a sheet on a grey ground, with few words.
 */
export default function HomePage() {
  return (
    <div className="min-h-screen overflow-x-hidden">
      <SiteHeader />

      <main className="space-y-2 px-2 pb-2 sm:space-y-3 sm:px-3 sm:pb-3">
        {/* Hero */}
        <Sheet className="pt-14 pb-5 sm:pt-20 sm:pb-8">
          <div className="mx-auto max-w-4xl text-center">
            <a href={REPO_URL} target="_blank" rel="noopener noreferrer" className="pill">
              <span className="pill-tag">
                <span>
                  <span>Open source</span>
                  <span>Star it</span>
                </span>
              </span>
              <span>
                <span className="max-sm:hidden">An alternative</span>
                <span className="sm:hidden">Alternative</span> to OpenAI&apos;s Skydive
              </span>
              <ArrowRight size={13} className="pill-arrow max-sm:hidden" />
            </a>
            <h1 className="word-in mt-7 text-[2.75rem] leading-[1.02] font-normal tracking-[-0.055em] text-balance sm:text-6xl lg:text-[4.25rem]">
              Tell your computer what to do.
              <span className="block text-ink-quiet">
                Watch it <span className="halftone">happen</span>.
              </span>
            </h1>
            <p className="mx-auto mt-6 max-w-md text-[17px] leading-relaxed text-muted-foreground">Say it or type it. It clicks and types until it is done.</p>

            <div id="download" className="mt-8 scroll-mt-6">
              <FreeInstaller />
            </div>
            <div className="mt-8 flex flex-wrap justify-center gap-2.5">
              <a href="#demo" className="btn btn-plain">
                Try the demo
              </a>
              <a href={REPO_URL} target="_blank" rel="noopener noreferrer" className="btn btn-plain">
                <GithubMark size={16} /> GitHub
              </a>
              <a href={WHILEISLEEP_URL} target="_blank" rel="noopener noreferrer" className="btn btn-plain">
                <MessageCircle size={14} /> Support: use whileisleep
              </a>
            </div>
          </div>

          {/* The app, mounted on the ground */}
          <div id="demo" className="mt-12 scroll-mt-6 rounded-[22px] bg-ground p-2 ring-1 ring-black/[0.04] sm:mt-16 sm:p-3 dark:ring-white/[0.05]">
            <Demo />
          </div>
          <p className="mt-4 text-center text-[13px] text-muted-foreground">A pretend screen, voice and price. The app drives the real ones.</p>
        </Sheet>

        <Sheet id="abilities">
          <Title first="It does the work." second="You just ask." />
          <Abilities />
        </Sheet>

        <Sheet id="faq">
          <Faq />
        </Sheet>

        <Sheet>
          <div className="text-center">
            <Title first="Ask for it." second="Watch it happen." />
            <div className="mt-8 flex justify-center gap-2.5">
              <a href="#download" className="btn btn-ink">
                Get it
              </a>
              <a href="#demo" className="btn btn-plain">
                Try the demo
              </a>
            </div>
          </div>
        </Sheet>

        {/* The name, played out. The sheet clips what goes past its round corners. */}
        <Sheet wide className="overflow-hidden pt-6">
          <Dive />
        </Sheet>
      </main>

      <SiteFooter />
    </div>
  );
}
