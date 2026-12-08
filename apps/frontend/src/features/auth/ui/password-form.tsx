"use client"

import * as React from "react"
import Link from "next/link"
import { useRouter } from "next/navigation"
import { useForm } from "react-hook-form"
import { zodResolver } from "@hookform/resolvers/zod"

import { Button } from "@/components/ui/button"
import { Spinner } from "@/components/ui/spinner"
import { FormActions, PasswordField } from "@/components/molecules"

import { ApiError } from "../api/client"
import { useAuth } from "../auth-provider"
import {
  changePasswordSchema,
  PASSWORD_MIN_LENGTH,
  type ChangePasswordValues,
} from "../domain/schemas"
import { describeAuthError, type FormAlertState } from "./auth-errors"
import { FormAlert } from "./form-alert"
import { markPasswordChanged } from "./notices"

function PasswordForm() {
  const router = useRouter()
  const { changePassword } = useAuth()

  const form = useForm<ChangePasswordValues>({
    resolver: zodResolver(changePasswordSchema),
    mode: "onBlur",
    reValidateMode: "onChange",
    defaultValues: { currentPassword: "", newPassword: "", repeat: "" },
  })

  const [formError, setFormError] = React.useState<FormAlertState | null>(null)
  const [showPassword, setShowPassword] = React.useState(false)

  const onSubmit = form.handleSubmit(async (values) => {
    setFormError(null)
    try {
      await changePassword(values.currentPassword, values.newPassword)
    } catch (error) {
      if (error instanceof ApiError && error.code === "invalid_credentials") {
        form.setError("currentPassword", {
          type: "server",
          message: "La contraseña actual no es correcta.",
        })
        form.setFocus("currentPassword")
        return
      }
      setFormError(describeAuthError(error))
      return
    }

    markPasswordChanged()
    router.replace("/login")
  })

  const pending = form.formState.isSubmitting
  const { errors } = form.formState

  return (
    <form
      className="flex flex-col gap-5"
      noValidate
      method="post"
      onSubmit={(event) => {
        void onSubmit(event)
      }}
    >
      <FormAlert tone="info">
        Al cambiar tu contraseña se cerrarán todas tus sesiones.
      </FormAlert>

      {formError ? (
        <FormAlert tone={formError.tone} tabIndex={-1}>
          {formError.message}
        </FormAlert>
      ) : null}

      <PasswordField
        label="Contraseña actual"
        autoComplete="current-password"
        error={errors.currentPassword?.message}
        disabled={pending}
        visible={showPassword}
        onVisibilityChange={setShowPassword}
        {...form.register("currentPassword")}
      />

      <PasswordField
        label="Contraseña nueva"
        autoComplete="new-password"
        error={errors.newPassword?.message}
        hint={`Mínimo ${PASSWORD_MIN_LENGTH} caracteres.`}
        disabled={pending}
        visible={showPassword}
        onVisibilityChange={setShowPassword}
        {...form.register("newPassword")}
      />

      <PasswordField
        label="Repite la contraseña nueva"
        autoComplete="new-password"
        error={errors.repeat?.message}
        disabled={pending}
        visible={showPassword}
        onVisibilityChange={setShowPassword}
        {...form.register("repeat")}
      />

      <FormActions sticky={false} className="border-0 bg-transparent p-0">
        <Button type="button" variant="outline" asChild>
          <Link href="/settings">Cancelar</Link>
        </Button>
        <Button type="submit" disabled={pending} aria-busy={pending}>
          {pending ? <Spinner /> : null}
          Cambiar contraseña
        </Button>
      </FormActions>
    </form>
  )
}

export { PasswordForm }
