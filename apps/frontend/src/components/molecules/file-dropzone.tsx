"use client"

import * as React from "react"
import { cn } from "cn"
import { Upload } from "lucide-react"

type FileDropzoneProps = {
  onFiles?: (files: FileList) => void
  accept?: string
  multiple?: boolean
  title?: React.ReactNode
  description?: React.ReactNode
  icon?: React.ReactNode
  disabled?: boolean
  className?: string
}

function FileDropzone({
  onFiles,
  accept,
  multiple = false,
  title = "Arrastra un archivo aquí",
  description,
  icon,
  disabled = false,
  className,
}: FileDropzoneProps) {
  const inputRef = React.useRef<HTMLInputElement>(null)
  const [dragging, setDragging] = React.useState(false)

  const openPicker = () => {
    if (!disabled) inputRef.current?.click()
  }

  return (
    <div
      data-slot="file-dropzone"
      role="button"
      tabIndex={disabled ? -1 : 0}
      aria-disabled={disabled || undefined}
      onClick={openPicker}
      onKeyDown={(event) => {
        if (event.key === "Enter" || event.key === " ") {
          event.preventDefault()
          openPicker()
        }
      }}
      onDragOver={(event) => {
        event.preventDefault()
        if (!disabled) setDragging(true)
      }}
      onDragLeave={() => setDragging(false)}
      onDrop={(event) => {
        event.preventDefault()
        setDragging(false)
        if (disabled) return
        const files = event.dataTransfer.files
        if (files.length > 0) onFiles?.(files)
      }}
      className={cn(
        "flex cursor-pointer flex-col items-center justify-center gap-2 rounded-xl border-[1.5px] border-dashed border-input bg-card px-4 py-8 text-center transition-colors outline-none",
        "focus-visible:border-ring focus-visible:ring-3 focus-visible:ring-ring/50",
        dragging && "border-primary bg-accent",
        disabled && "pointer-events-none opacity-50",
        className
      )}
    >
      <input
        ref={inputRef}
        type="file"
        accept={accept}
        multiple={multiple}
        className="sr-only"
        tabIndex={-1}
        onChange={(event) => {
          if (event.target.files?.length) onFiles?.(event.target.files)
          event.target.value = ""
        }}
      />
      <span className="text-primary">
        {icon ?? <Upload aria-hidden="true" className="size-6" />}
      </span>
      <span className="text-[15px] font-semibold text-foreground">{title}</span>
      {description ? (
        <span className="max-w-xs text-sm text-muted-foreground">
          {description}
        </span>
      ) : null}
    </div>
  )
}

export { FileDropzone }
