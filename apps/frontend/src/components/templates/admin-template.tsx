import * as React from "react"

import { PageHeader } from "@/components/molecules"

type AdminTemplateProps = {
  title: React.ReactNode
  description?: React.ReactNode
  actions?: React.ReactNode
  children: React.ReactNode
}

function AdminTemplate({
  title,
  description,
  actions,
  children,
}: AdminTemplateProps) {
  return (
    <div
      data-slot="admin-template"
      className="flex flex-col gap-4 lg:gap-6"
    >
      <PageHeader title={title} description={description} actions={actions} />
      {children}
    </div>
  )
}

export { AdminTemplate }
