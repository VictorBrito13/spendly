import type { Metadata } from "next"

import { ImportDetailPage } from "@/features/imports/ui/import-detail-page"

export const metadata: Metadata = {
  title: "Revisar importación",
}

type ImportDetailRouteProps = {
  params: Promise<{ id: string }>
}

export default async function ImportDetailRoutePage({
  params,
}: ImportDetailRouteProps) {
  const { id } = await params

  return <ImportDetailPage id={id} />
}
