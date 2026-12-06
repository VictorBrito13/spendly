export type PriceFreshnessInput = {
  stale?: boolean
  date?: string
  created_at?: string
}

export function isPriceStale(
  price: PriceFreshnessInput,
  asOf?: string
): boolean {
  if (price.stale) return true
  if (asOf && price.date) return price.date < asOf
  return false
}

export function describePriceStaleness(
  price: PriceFreshnessInput,
  asOf?: string
): string {
  return isPriceStale(price, asOf)
    ? "Precio desactualizado"
    : "Precio al día"
}

export function priceAgeLabel(
  createdAt: string | null | undefined,
  now: Date = new Date()
): string {
  if (!createdAt) return "Sin fecha de actualización"
  const created = new Date(createdAt)
  if (Number.isNaN(created.getTime())) return "Sin fecha de actualización"

  const minutes = Math.max(
    0,
    Math.floor((now.getTime() - created.getTime()) / 60_000)
  )

  if (minutes < 1) return "hace un momento"
  if (minutes < 60) return `hace ${minutes} min`

  const hours = Math.floor(minutes / 60)
  if (hours < 24) return `hace ${hours} h`

  const days = Math.floor(hours / 24)
  return days === 1 ? "hace 1 día" : `hace ${days} días`
}
