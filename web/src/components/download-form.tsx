"use client";

import { Download, MessageCircle } from "lucide-react";
import { useState } from "react";
import { Captcha } from "@/components/captcha";
import { GithubMark } from "@/components/github-mark";
import type { System } from "@/lib/installers";
import { REPO_URL, WHILEISLEEP_URL } from "@/lib/site";

/** The robot checkbox, where there is one, and the button. Below them, ways to help: the buttons are lit once the download starts. */
export function DownloadForm({ system, captchaKey, again }: { system: System; captchaKey: string; again?: string }) {
  const [started, setStarted] = useState(false);
  const thanks = `btn btn-plain ${started ? "beam" : ""}`;

  return (
    <>
      {/* A plain form: the browser saves what it answers, and stays on this page. */}
      <form
        method="post"
        action={`/download/${system}/file`}
        className="space-y-3"
        onSubmit={(event) => {
          // An empty token is a box not ticked: the server sends the visitor back here, and nothing downloads.
          if (new FormData(event.currentTarget).get("g-recaptcha-response") !== "") setStarted(true);
        }}
      >
        {captchaKey && <Captcha siteKey={captchaKey} after={again} />}
        {again && !started && (
          <p role="alert" className="text-sm text-danger">
            The robot check did not pass. Tick the box and try again.
          </p>
        )}
        <button type="submit" className="btn btn-ink">
          <Download size={14} /> Download
        </button>
      </form>
      <div className="py-4">
        <p role="status" className="text-sm text-muted-foreground">
          {started ? "Your download is starting. Like opendive? Support it:" : "Like opendive? Support it:"}
        </p>
        <div className="mt-3 flex flex-wrap gap-2.5">
          <a href={REPO_URL} target="_blank" rel="noopener noreferrer" className={thanks}>
            <GithubMark size={14} /> Star on GitHub
          </a>
          <a href={WHILEISLEEP_URL} target="_blank" rel="noopener noreferrer" className={thanks}>
            <MessageCircle size={14} /> Try whileisleep.chat
          </a>
        </div>
        <p className="mt-4 text-sm text-muted-foreground">whileisleep is my AI chat for websites. Buying it gives me more time to improve opendive.</p>
        <p className="mt-4 text-sm text-muted-foreground">
          I am looking for a contributor. If you are a developer, please help me{" "}
          <a href={`${REPO_URL}/issues`} target="_blank" rel="noopener noreferrer">
            find and fix issues
          </a>
          .
        </p>
      </div>
    </>
  );
}
