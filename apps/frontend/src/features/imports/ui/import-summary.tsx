"use client"

import { StatCard } from "@/components/molecules"

import { formatCount } from "../domain/format"
import { IMPORT_COPY } from "./import-copy"

type ImportSummaryProps = {
  newCount: number
  duplicateCount: number
  invalidCount: number
  importedCount: number
}

function ImportSummary({
  newCount,
  duplicateCount,
  invalidCount,
  importedCount,
}: ImportSummaryProps) {
  return (
    <section
      aria-label="Resumen de la importación"
      data-slot="import-summary"
      className="grid grid-cols-2 gap-3 lg:grid-cols-4 lg:gap-4"
    >
      <StatCard label={IMPORT_COPY.newLabel} value={formatCount(newCount)} />
      <StatCard
        label={IMPORT_COPY.duplicateLabel}
        value={formatCount(duplicateCount)}
      />
      <StatCard
        label={IMPORT_COPY.invalidLabel}
        value={formatCount(invalidCount)}
      />
      <StatCard
        label={IMPORT_COPY.importedLabel}
        value={formatCount(importedCount)}
      />
    </section>
  )
}

export { ImportSummary }
