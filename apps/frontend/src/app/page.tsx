import Image from "next/image";

import { InstallPrompt } from "@/components/install-prompt";

export default function Home() {
  return (
    <main className="flex min-h-dvh flex-col items-center justify-center gap-8 bg-background px-6 text-center text-foreground">
      <Image
        src="/icons/icon-192.png"
        alt="Spendly"
        width={88}
        height={88}
        className="rounded-2xl"
        priority
      />

      <div className="space-y-3">
        <h1 className="text-4xl font-semibold tracking-tight">Spendly</h1>
        <p className="mx-auto max-w-sm text-pretty text-muted-foreground">
          Record, understand and project your money. Installable, offline-ready,
          and built to replace the spreadsheet.
        </p>
      </div>

      <InstallPrompt />

      <p className="text-xs text-muted-foreground">
        PWA foundation · Next.js + Tailwind CSS
      </p>
    </main>
  );
}
