import type { Metadata } from "next"
import { notFound } from "next/navigation"

import {
  CATALOG_KIND_LABELS,
  isCatalogKind,
} from "@/features/catalogs/domain/catalog"
import { CatalogPage } from "@/features/catalogs/ui/catalog-page"

type CatalogKindPageProps = {
  params: Promise<{ kind: string }>
}

export async function generateMetadata({
  params,
}: CatalogKindPageProps): Promise<Metadata> {
  const { kind } = await params
  return {
    title: isCatalogKind(kind) ? CATALOG_KIND_LABELS[kind] : "Catálogo",
  }
}

export default async function AdminCatalogKindPage({
  params,
}: CatalogKindPageProps) {
  const { kind } = await params

  if (!isCatalogKind(kind)) {
    notFound()
  }

  return <CatalogPage key={kind} kind={kind} showBreadcrumb />
}
