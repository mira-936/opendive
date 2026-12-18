import Link from "next/link";
import { Wordmark } from "@/components/logo";
import { companyPages } from "@/lib/company-pages";
import { REPO_URL, RUN_URL, WHILEISLEEP_URL } from "@/lib/site";

/** A new link is one line here, and a new group one more entry. */
const COLUMNS = [
  {
    title: "Product",
    links: [
      { href: "/#download", label: "Download" },
      { href: "/#demo", label: "Try the demo" },
      { href: "/#abilities", label: "What it does" },
      { href: "/#faq", label: "Questions" },
      { href: "/skydive-alternative", label: "Skydive alternative" },
    ],
  },
  {
    title: "Source",
    links: [
      { href: REPO_URL, label: "GitHub" },
      { href: RUN_URL, label: "How to run it" },
      { href: `${REPO_URL}/issues`, label: "Issues" },
      { href: WHILEISLEEP_URL, label: "Support: use whileisleep" },
    ],
  },
  { title: "Company", links: companyPages().map(({ path, label }) => ({ href: path, label })) },
].filter(({ links }) => links.length > 0);

/** Under every page: the name, and every place to go from here. */
export function SiteFooter() {
  return (
    <footer className="border-t bg-muted/40">
      <div className="mx-auto max-w-7xl px-4 py-14 sm:px-6">
        <div className="grid gap-10 lg:grid-cols-[1fr_2fr]">
          <div>
            <Wordmark />
            <p className="mt-4 max-w-xs text-sm text-muted-foreground">Tell your computer what to do, and watch it happen.</p>
          </div>
          <nav aria-label="Footer" className="grid grid-cols-2 gap-x-6 gap-y-10 sm:grid-cols-3">
            {COLUMNS.map(({ title, links }) => (
              <div key={title}>
                <h2 className="text-sm font-semibold">{title}</h2>
                <ul className="mt-4 space-y-3 text-sm text-muted-foreground">
                  {links.map(({ href, label }) => (
                    <li key={href}>
                      {/* A link out of the site opens beside it. */}
                      <Link href={href} {...(href.startsWith("http") && { target: "_blank", rel: "noopener noreferrer" })} className="transition-colors hover:text-foreground">
                        {label}
                      </Link>
                    </li>
                  ))}
                </ul>
              </div>
            ))}
          </nav>
        </div>
        <p className="mt-12 border-t pt-6 text-xs text-muted-foreground">© {new Date().getFullYear()} opendive. Open source. Your screen, your model.</p>
      </div>
    </footer>
  );
}
