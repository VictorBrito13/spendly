import type { Metadata } from "next"

import { CatalogPage } from "@/features/catalogs/ui/catalog-page"

export const metadata: Metadata = {
  title: "Catálogos",
}

export default function AdminCatalogsPage() {
  return (
    <CatalogPage
      kind="categories"
      title="Catálogos"
      description="Administra las categorías, custodios y activos globales de Spendly."
    />
  )
}
