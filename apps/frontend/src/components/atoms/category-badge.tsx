import * as React from "react"
import { cn } from "cn"

/**
 * Category → chart slot. The color follows the category, never its position
 * in a list, so a badge and its bar in a chart always match.
 */
const CATEGORY_SLOT: Record<string, number> = {
  Necesario: 1,
  Deseo: 2,
  Ahorro: 3,
  Inversión: 7,
  Ingreso: 6,
}

type CategoryBadgeProps = {
  category?: string | null
  className?: string
}

function CategoryBadge({ category, className }: CategoryBadgeProps) {
  if (!category) {
    return <span className="text-sm text-muted-foreground">—</span>
  }

  const slot = CATEGORY_SLOT[category]

  return (
    <span
      data-slot="category-badge"
      className={cn(
        "inline-flex items-center gap-2 text-sm text-foreground",
        className
      )}
    >
      <span
        aria-hidden="true"
        className="size-2.5 shrink-0 rounded-[3px]"
        style={
          slot
            ? { backgroundColor: `var(--chart-${slot})` }
            : { backgroundColor: "var(--muted-foreground)" }
        }
      />
      {category}
    </span>
  )
}

export { CategoryBadge, CATEGORY_SLOT }
