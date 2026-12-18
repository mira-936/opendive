import type { Metadata } from "next";
import { COMPANY } from "@/lib/company";
import { SITE_NAME } from "@/lib/site";

/** The contact and legal pages. The footer, the sitemap and the pages themselves read this list. */
export const COMPANY_PAGES = {
  contact: {
    path: "/contact",
    label: "Contact",
    title: "Contact",
    description: "How to reach the people behind opendive, and what to put in your message.",
  },
  privacy: {
    path: "/privacy",
    label: "Privacy",
    title: "Privacy policy",
    description: "What the opendive app sends and where, and what this website records.",
  },
  terms: {
    path: "/terms",
    label: "Terms",
    title: "Terms of service",
    description: "The terms for using this website and the opendive installer.",
  },
};

export type CompanyPage = (typeof COMPANY_PAGES)[keyof typeof COMPANY_PAGES];

/** The pages this copy of the site has: none without the company's details. */
export const companyPages = (): CompanyPage[] => (COMPANY ? Object.values(COMPANY_PAGES) : []);

/** The title, the address search engines should list, and what a link to the page shows. */
export function companyPageMetadata({ path, title, description }: CompanyPage): Metadata {
  // Said here in full: what the layout says of link previews is replaced, not added to.
  const shared = { title: `${title} | ${SITE_NAME}`, description, images: "/opengraph-image.jpg" };
  return {
    title,
    description,
    alternates: { canonical: path },
    openGraph: { type: "website", siteName: SITE_NAME, locale: "en_US", url: path, ...shared },
    twitter: { card: "summary_large_image", ...shared },
  };
}
