"use client"

import * as React from "react"

import { Badge } from "@/components/ui/badge"
import { Card } from "@/components/ui/card"
import {
  Select,
  SelectContent,
  SelectItem,
  SelectTrigger,
} from "@/components/ui/select"
import { Skeleton } from "@/components/ui/skeleton"
import { Switch } from "@/components/ui/switch"
import {
  Table,
  TableBody,
  TableCell,
  TableHead,
  TableHeader,
  TableRow,
} from "@/components/ui/table"
import {
  Tooltip,
  TooltipContent,
  TooltipProvider,
  TooltipTrigger,
} from "@/components/ui/tooltip"
import { useIsMobile } from "@/hooks/use-mobile"

import type { AdminUser } from "../api/types"
import { formatCreatedAt, ROLE_LABELS, roleLabel } from "../domain/users"
import type { Role } from "@/features/auth/api/types"

const SELF_CONTROL_REASON =
  "No puedes cambiar tu propio rol ni desactivar tu cuenta."

type RoleControlProps = {
  user: AdminUser
  disabled: boolean
  self: boolean
  onRoleRequest: (user: AdminUser, role: Role) => void
}

function RoleControl({
  user,
  disabled,
  self,
  onRoleRequest,
}: RoleControlProps) {
  const select = (
    <Select
      value={user.role}
      onValueChange={(value) => {
        if (value === user.role) return
        onRoleRequest(user, value as Role)
      }}
      disabled={disabled}
    >
      <SelectTrigger
        size="sm"
        aria-label={`Cambiar rol de ${user.email}`}
        className="min-w-40"
      >
        <RoleBadge role={user.role} />
      </SelectTrigger>
      <SelectContent>
        <SelectItem value="user">{ROLE_LABELS.user}</SelectItem>
        <SelectItem value="super_admin">{ROLE_LABELS.super_admin}</SelectItem>
      </SelectContent>
    </Select>
  )

  if (!self) return select

  return (
    <Tooltip>
      <TooltipTrigger asChild>
        <span tabIndex={0} className="inline-flex">
          {select}
        </span>
      </TooltipTrigger>
      <TooltipContent>{SELF_CONTROL_REASON}</TooltipContent>
    </Tooltip>
  )
}

type ActiveControlProps = {
  user: AdminUser
  disabled: boolean
  self: boolean
  onActiveRequest: (user: AdminUser, active: boolean) => void
}

function ActiveControl({
  user,
  disabled,
  self,
  onActiveRequest,
}: ActiveControlProps) {
  const control = (
    <div className="flex items-center gap-2">
      <Switch
        checked={user.active}
        onCheckedChange={(checked) => onActiveRequest(user, checked)}
        disabled={disabled}
        aria-label={
          user.active
            ? `Desactivar a ${user.email}`
            : `Activar a ${user.email}`
        }
      />
      <span className="text-sm text-muted-foreground">
        {user.active ? "Activo" : "Inactivo"}
      </span>
    </div>
  )

  if (!self) return control

  return (
    <Tooltip>
      <TooltipTrigger asChild>
        <span tabIndex={0} className="inline-flex">
          {control}
        </span>
      </TooltipTrigger>
      <TooltipContent>{SELF_CONTROL_REASON}</TooltipContent>
    </Tooltip>
  )
}

function RoleBadge({ role }: { role: Role }) {
  return (
    <Badge variant={role === "super_admin" ? "default" : "secondary"}>
      {roleLabel(role)}
    </Badge>
  )
}

type UsersTableProps = {
  users: AdminUser[]
  currentUserId?: string
  busyId?: string | null
  onRoleRequest: (user: AdminUser, role: Role) => void
  onActiveRequest: (user: AdminUser, active: boolean) => void
}

function UsersTable({
  users,
  currentUserId,
  busyId,
  onRoleRequest,
  onActiveRequest,
}: UsersTableProps) {
  const isMobile = useIsMobile()

  if (isMobile) {
    return (
      <TooltipProvider>
        <div className="flex flex-col gap-3">
          {users.map((user) => {
            const self = user.id === currentUserId
            const busy = busyId === user.id
            const disabled = self || busy
            return (
              <Card key={user.id} className="gap-3 p-4">
                <div className="flex min-w-0 flex-col gap-1">
                  <div className="flex flex-wrap items-center gap-2">
                    <span className="break-all text-sm font-medium">
                      {user.email}
                    </span>
                    {self ? <Badge variant="outline">Tú</Badge> : null}
                  </div>
                  <span className="text-xs text-muted-foreground">
                    Creado {formatCreatedAt(user.created_at)}
                  </span>
                </div>
                <div className="flex flex-wrap items-center justify-between gap-3">
                  <div className="flex flex-col gap-1">
                    <span className="text-xs text-muted-foreground">Rol</span>
                    <RoleControl
                      user={user}
                      disabled={disabled}
                      self={self}
                      onRoleRequest={onRoleRequest}
                    />
                  </div>
                  <div className="flex flex-col gap-1">
                    <span className="text-xs text-muted-foreground">
                      Estado
                    </span>
                    <ActiveControl
                      user={user}
                      disabled={disabled}
                      self={self}
                      onActiveRequest={onActiveRequest}
                    />
                  </div>
                </div>
              </Card>
            )
          })}
        </div>
      </TooltipProvider>
    )
  }

  return (
    <TooltipProvider>
      <Card className="overflow-hidden p-0">
        <Table>
          <TableHeader>
            <TableRow>
              <TableHead>Correo</TableHead>
              <TableHead>Rol</TableHead>
              <TableHead>Activo</TableHead>
              <TableHead>Creado</TableHead>
            </TableRow>
          </TableHeader>
          <TableBody>
            {users.map((user) => {
              const self = user.id === currentUserId
              const busy = busyId === user.id
              const disabled = self || busy
              return (
                <TableRow key={user.id}>
                  <TableCell>
                    <div className="flex min-w-0 items-center gap-2">
                      <span className="max-w-72 break-all font-medium">
                        {user.email}
                      </span>
                      {self ? (
                        <Badge variant="outline">Tú</Badge>
                      ) : null}
                    </div>
                  </TableCell>
                  <TableCell>
                    <RoleControl
                      user={user}
                      disabled={disabled}
                      self={self}
                      onRoleRequest={onRoleRequest}
                    />
                  </TableCell>
                  <TableCell>
                    <ActiveControl
                      user={user}
                      disabled={disabled}
                      self={self}
                      onActiveRequest={onActiveRequest}
                    />
                  </TableCell>
                  <TableCell className="text-muted-foreground">
                    {formatCreatedAt(user.created_at)}
                  </TableCell>
                </TableRow>
              )
            })}
          </TableBody>
        </Table>
      </Card>
    </TooltipProvider>
  )
}

function UsersTableSkeleton() {
  return (
    <Card className="flex flex-col gap-3 p-4">
      {Array.from({ length: 4 }).map((_, index) => (
        <div key={index} className="flex items-center gap-4">
          <Skeleton className="h-4 w-1/3" />
          <Skeleton className="h-4 w-24" />
          <Skeleton className="h-4 w-16" />
          <Skeleton className="h-4 w-20" />
        </div>
      ))}
    </Card>
  )
}

export { RoleBadge, UsersTable, UsersTableSkeleton }
