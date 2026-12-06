export const PRICE_PROVIDERS = [
  "manual",
  "cmc",
  "coingecko",
  "frankfurter",
] as const

export type PriceProvider = (typeof PRICE_PROVIDERS)[number]

export const PRICE_PROVIDER_LABELS: Record<PriceProvider, string> = {
  manual: "Manual",
  cmc: "CoinMarketCap",
  coingecko: "CoinGecko",
  frankfurter: "Frankfurter",
}

export function isPriceProvider(value: string): value is PriceProvider {
  return (PRICE_PROVIDERS as readonly string[]).includes(value)
}

export function providerLabel(provider: string): string {
  return isPriceProvider(provider)
    ? PRICE_PROVIDER_LABELS[provider]
    : provider
}

export function isManualProvider(provider: string): boolean {
  return provider === "manual"
}
