import type { Metadata } from "next"

export const instant = false

import { CapturePage } from "@/features/capture/ui/capture-page"

export const metadata: Metadata = {
  title: "Captura",
}

export default function CaptureRoutePage() {
  return <CapturePage />
}
