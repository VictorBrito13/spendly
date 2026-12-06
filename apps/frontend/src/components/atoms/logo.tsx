import * as React from "react"
import { cn } from "cn"

type LogoProps = {
  size?: number
  withWordmark?: boolean
  className?: string
  wordmarkClassName?: string
}

function Logo({
  size = 28,
  withWordmark = true,
  className,
  wordmarkClassName,
}: LogoProps) {
  const mark = (
    <svg
      aria-hidden="true"
      width={size}
      height={size}
      viewBox="0 0 32 32"
      className="shrink-0"
    >
      <rect width="32" height="32" rx="8" className="fill-primary" />
      <g
        stroke="var(--primary-foreground)"
        strokeWidth="2.6"
        strokeLinecap="round"
        fill="none"
      >
        <path d="M8.5 9v14M13.5 9v14M18.5 9v14M23.5 9v14" />
        <path d="M5.5 21 26.5 11" strokeWidth="2.4" />
      </g>
    </svg>
  )

  if (!withWordmark) {
    return <span className={cn("inline-flex", className)}>{mark}</span>
  }

  return (
    <span className={cn("inline-flex items-center gap-2.5", className)}>
      {mark}
      <span
        className={cn(
          "font-semibold tracking-tight text-foreground",
          wordmarkClassName
        )}
        style={{ fontSize: size * 0.64 }}
      >
        Spendly
      </span>
    </span>
  )
}

export { Logo }
