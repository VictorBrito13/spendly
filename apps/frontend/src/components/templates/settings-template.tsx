import * as React from "react"
import Link from "next/link"

import { PageHeader } from "@/components/molecules"
import {
  Breadcrumb,
  BreadcrumbItem,
  BreadcrumbLink,
  BreadcrumbList,
  BreadcrumbPage,
  BreadcrumbSeparator,
} from "@/components/ui/breadcrumb"
import { cn } from "cn"

type SettingsBreadcrumb = {
  label: string
  href?: string
}

type SettingsTemplateProps = {
  title: React.ReactNode
  description?: React.ReactNode
  breadcrumb?: SettingsBreadcrumb[]
  actions?: React.ReactNode
  children: React.ReactNode
  className?: string
}

function SettingsTemplate({
  title,
  description,
  breadcrumb,
  actions,
  children,
  className,
}: SettingsTemplateProps) {
  return (
    <div
      data-slot="settings-template"
      className={cn("flex flex-col gap-4 lg:gap-6", className)}
    >
      {breadcrumb?.length ? (
        <Breadcrumb>
          <BreadcrumbList>
            {breadcrumb.map((item, index) => {
              const isLast = index === breadcrumb.length - 1
              return (
                <React.Fragment key={`${item.label}-${index}`}>
                  <BreadcrumbItem>
                    {isLast || !item.href ? (
                      <BreadcrumbPage>{item.label}</BreadcrumbPage>
                    ) : (
                      <BreadcrumbLink asChild>
                        <Link href={item.href}>{item.label}</Link>
                      </BreadcrumbLink>
                    )}
                  </BreadcrumbItem>
                  {isLast ? null : <BreadcrumbSeparator />}
                </React.Fragment>
              )
            })}
          </BreadcrumbList>
        </Breadcrumb>
      ) : null}

      <PageHeader title={title} description={description} actions={actions} />
      {children}
    </div>
  )
}

export { SettingsTemplate }
