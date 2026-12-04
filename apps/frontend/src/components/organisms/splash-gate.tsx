import { Spinner } from "@/components/ui/spinner"

function SplashGate() {
  return (
    <div
      data-slot="splash-gate"
      className="flex min-h-dvh items-center justify-center bg-background"
    >
      <Spinner className="size-6" />
    </div>
  )
}

export { SplashGate }
