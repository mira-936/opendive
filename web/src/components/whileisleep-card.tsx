import Image from "next/image";
import { WHILEISLEEP_URL } from "@/lib/site";
import picture from "./whileisleep.jpg";

/** The maker's other product, shown at the foot of the download page. */
export function WhileisleepCard() {
  return (
    <a href={WHILEISLEEP_URL} target="_blank" rel="noopener noreferrer" className="group !mt-10 block !no-underline">
      <p className="text-[17px] font-semibold tracking-[-0.01em] text-foreground">Also from the maker of opendive</p>
      <Image
        src={picture}
        alt="whileisleep: someone asleep, with a chat bubble that keeps answering"
        sizes="(min-width: 672px) 672px, 100vw"
        className="mt-2 w-full rounded-[16px] ring-1 ring-black/[0.07] transition-opacity group-hover:opacity-90 dark:ring-white/[0.08]"
      />
      <p className="mt-3 text-sm text-muted-foreground">
        <strong className="text-foreground">whileisleep</strong>: open-source customer chat where an AI agent answers from your own data, while you sleep.
      </p>
    </a>
  );
}
