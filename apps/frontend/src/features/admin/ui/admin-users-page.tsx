"use client"

import * as React from "react"
import { TriangleAlert, X } from "lucide-react"
import { toast } from "sonner"

import { AdminTemplate } from "@/components/templates"
import { ConfirmDialog, EmptyState, ErrorState } from "@/components/molecules"
import { Alert, AlertAction, AlertDescription, AlertTitle } from "@/components/ui/alert"
import { Button } from "@/components/ui/button"
import { useAuth } from "@/features/auth/auth-provider"
import type { Role } from "@/features/auth/api/types"
import { ApiError } from "@/lib/api-client"

import { updateUser } from "../api/client"
import type { AdminUser, UpdateAdminUserInput } from "../api/types"
import { roleLabel } from "../domain/users"
import { describeAdminError } from "./admin-errors"
import { useAdminUsers } from "./use-admin-users"
import { UsersTable, UsersTableSkeleton } from "./users-table"

type RoleChange = {
  user: AdminUser
  role: Role
}

function AdminUsersPage() {
  const { user } = useAuth()
  const { status, users, error, reload, replaceUser } = useAdminUsers()
  const [actionError, setActionError] = React.useState<string | null>(null)
  const [savingId, setSavingId] = React.useState<string | null>(null)
  const [roleChange, setRoleChange] = React.useState<RoleChange | null>(null)
  const [deactivation, setDeactivation] = React.useState<AdminUser | null>(null)

  const applyUpdate = React.useCallback(
    async (
      target: AdminUser,
      input: UpdateAdminUserInput,
      successMessage: string
    ) => {
      setSavingId(target.id)
      setActionError(null)
      try {
        const updated = await updateUser(target.id, input)
        replaceUser(updated)
        toast.success(successMessage)
      } catch (updateError) {
        const message = describeAdminError(updateError)
        setActionError(message)
        if (
          !(updateError instanceof ApiError) ||
          updateError.code !== "last_super_admin"
        ) {
          toast.error(message)
        }
      } finally {
        setSavingId(null)
      }
    },
    [replaceUser]
  )

  const handleRoleRequest = React.useCallback(
    (target: AdminUser, role: Role) => {
      setRoleChange({ user: target, role })
    },
    []
  )

  const handleActiveRequest = React.useCallback(
    (target: AdminUser, active: boolean) => {
      if (active) {
        void applyUpdate(
          target,
          { active: true },
          "Usuario activado."
        )
        return
      }
      setDeactivation(target)
    },
    [applyUpdate]
  )

  const body = (() => {
    if (status === "loading") return <UsersTableSkeleton />
    if (status === "error") {
      return (
        <ErrorState
          description={describeAdminError(error)}
          onRetry={reload}
        />
      )
    }
    if (users.length === 0) {
      return (
        <EmptyState
          title="No hay usuarios"
          description="Cuando alguien cree una cuenta aparecerá en esta lista."
        />
      )
    }
    return (
      <UsersTable
        users={users}
        currentUserId={user?.id}
        busyId={savingId}
        onRoleRequest={handleRoleRequest}
        onActiveRequest={handleActiveRequest}
      />
    )
  })()

  return (
    <AdminTemplate
      title="Usuarios"
      description="Cambia roles y activa o desactiva cuentas."
      actions={
        <Button
          type="button"
          variant="outline"
          onClick={reload}
          disabled={status === "loading"}
        >
          Actualizar
        </Button>
      }
    >
      {actionError ? (
        <Alert variant="destructive">
          <TriangleAlert aria-hidden="true" />
          <AlertTitle>No se pudo actualizar el usuario</AlertTitle>
          <AlertDescription>{actionError}</AlertDescription>
          <AlertAction>
            <Button
              type="button"
              size="icon-xs"
              variant="ghost"
              aria-label="Descartar mensaje"
              onClick={() => setActionError(null)}
            >
              <X aria-hidden="true" />
            </Button>
          </AlertAction>
        </Alert>
      ) : null}

      {body}

      <ConfirmDialog
        open={Boolean(roleChange)}
        onOpenChange={(open) => {
          if (!open) setRoleChange(null)
        }}
        title="Cambiar rol"
        description={
          roleChange
            ? `¿Cambiar el rol de ${roleChange.user.email} a ${roleLabel(
                roleChange.role
              )}?`
            : undefined
        }
        confirmLabel="Cambiar rol"
        onConfirm={() => {
          const pending = roleChange
          setRoleChange(null)
          if (pending) {
            void applyUpdate(
              pending.user,
              { role: pending.role },
              "Rol actualizado."
            )
          }
        }}
      />

      <ConfirmDialog
        open={Boolean(deactivation)}
        onOpenChange={(open) => {
          if (!open) setDeactivation(null)
        }}
        title="Desactivar usuario"
        description={
          deactivation
            ? `¿Desactivar a ${deactivation.email}? Se cerrarán sus sesiones.`
            : undefined
        }
        confirmLabel="Desactivar"
        destructive
        onConfirm={() => {
          const pending = deactivation
          setDeactivation(null)
          if (pending) {
            void applyUpdate(
              pending,
              { active: false },
              "Usuario desactivado."
            )
          }
        }}
      />
    </AdminTemplate>
  )
}

export { AdminUsersPage }
