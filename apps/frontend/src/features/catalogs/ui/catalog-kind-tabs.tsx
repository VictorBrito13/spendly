"use client"

import { useRouter } from "next/navigation"

import { Tabs, TabsList, TabsTrigger } from "@/components/ui/tabs"

import {
  CATALOG_KINDS,
  CATALOG_KIND_LABELS,
  isCatalogKind,
  type CatalogKind,
} from "../domain/catalog"

type CatalogKindTabsProps = {
  activeKind: CatalogKind
}

function CatalogKindTabs({ activeKind }: CatalogKindTabsProps) {
  const router = useRouter()

  return (
    <Tabs
      value={activeKind}
      onValueChange={(value) => {
        if (isCatalogKind(value) && value !== activeKind) {
          router.push(`/admin/catalogs/${value}`)
        }
      }}
    >
      <TabsList aria-label="Catálogos" className="max-w-full overflow-x-auto">
        {CATALOG_KINDS.map((kind) => (
          <TabsTrigger key={kind} value={kind}>
            {CATALOG_KIND_LABELS[kind]}
          </TabsTrigger>
        ))}
      </TabsList>
    </Tabs>
  )
}

export { CatalogKindTabs }
