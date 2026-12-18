import type { Metadata } from "next";
import { notFound } from "next/navigation";
import { DownloadForm } from "@/components/download-form";
import { OpeningSteps } from "@/components/opening-steps";
import { TextPage } from "@/components/text-page";
import { WhileisleepCard } from "@/components/whileisleep-card";
import { captchaSiteKey } from "@/lib/captcha";
import { installers } from "@/lib/installer-store";
import { isSystem, SYSTEMS } from "@/lib/installers";

export const metadata: Metadata = { title: "Download", robots: { index: false } };

/** The robot checkbox, where there is one, then the installer (file/route.ts). */
export default async function DownloadPage({ params, searchParams }: { params: Promise<{ system: string }>; searchParams: Promise<{ again?: string }> }) {
  const { system } = await params;
  if (!isSystem(system)) notFound();

  const installer = (await installers())[system];
  if (!installer) notFound();
  const { again } = await searchParams;

  return (
    <TextPage title={`Download for ${SYSTEMS[system].name}`} intro={`Version ${installer.version}`}>
      <DownloadForm system={system} captchaKey={captchaSiteKey()} again={again} />
      <OpeningSteps />
      <WhileisleepCard />
    </TextPage>
  );
}
