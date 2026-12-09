"use client"

import * as React from "react"
import Link from "next/link"
import { useRouter, useSearchParams } from "next/navigation"
import { useForm } from "react-hook-form"
import { zodResolver } from "@hookform/resolvers/zod"

import { Button } from "@/components/ui/button"
import { Card } from "@/components/ui/card"
import { Field, FieldError, FieldLabel } from "@/components/ui/field"
import { Input } from "@/components/ui/input"
import { Spinner } from "@/components/ui/spinner"
import { PasswordField } from "@/components/molecules"
import { useOnlineStatus } from "@/hooks/use-online-status"

import { useAuth } from "../auth-provider"
import { EMAIL_MAX_LENGTH, loginSchema, type LoginValues } from "../domain/schemas"
import { describeAuthError, getSafeNext, type FormAlertState } from "./auth-errors"
import { FormAlert } from "./form-alert"
import {
  clearPasswordChanged,
  getPasswordChangedServerSnapshot,
  getPasswordChangedSnapshot,
  subscribePasswordChanged,
} from "./notices"

function LoginForm() {
  const router = useRouter()
  const searchParams = useSearchParams()
  const { login, status } = useAuth()
  const online = useOnlineStatus()

  const nextParam = searchParams.get("next")
  const nextPath = getSafeNext(nextParam)
  const justRegistered = searchParams.get("registered") === "1"
  const sessionExpired = Boolean(nextParam)

  const form = useForm<LoginValues>({
    resolver: zodResolver(loginSchema),
    mode: "onBlur",
    reValidateMode: "onChange",
    defaultValues: { email: "", password: "" },
  })

  const [formError, setFormError] = React.useState<FormAlertState | null>(null)
  const [cooldown, setCooldown] = React.useState(0)
  const passwordChanged = React.useSyncExternalStore(
    subscribePasswordChanged,
    getPasswordChangedSnapshot,
    getPasswordChangedServerSnapshot
  )

  const alertRef = React.useRef<HTMLDivElement>(null)

  React.useEffect(() => {
    if (status === "authenticated") {
      clearPasswordChanged()
      router.replace(nextPath)
    }
  }, [status, nextPath, router])

  React.useEffect(() => {
    if (cooldown <= 0) return
    const id = window.setTimeout(
      () => setCooldown((value) => Math.max(0, value - 1)),
      1000
    )
    return () => window.clearTimeout(id)
  }, [cooldown])

  React.useEffect(() => {
    if (formError) alertRef.current?.focus()
  }, [formError])

  const onSubmit = form.handleSubmit(async (values) => {
    if (cooldown > 0 || !online) return

    setFormError(null)
    try {
      await login(values.email, values.password)
      clearPasswordChanged()
      router.replace(nextPath)
    } catch (error) {
      const state = describeAuthError(error)
      if (state.rateLimited) setCooldown(30)
      setFormError(state)
    }
  })

  const pending = form.formState.isSubmitting
  const { errors } = form.formState

  const rateLimitedMessage =
    cooldown > 0
      ? `Demasiados intentos. Vuelve a intentarlo en ${cooldown} s.`
      : null

  const showRateAlert = Boolean(formError?.rateLimited) && Boolean(rateLimitedMessage)
  const showFormAlert = Boolean(formError) && !formError?.rateLimited

  return (
    <Card className="gap-6 rounded-xl border border-border p-7 ring-0">
      <form
        className="flex flex-col gap-5"
        noValidate
        method="post"
        onSubmit={(event) => {
          void onSubmit(event)
        }}
      >
        <div className="flex flex-col gap-1">
          <h1 className="text-xl font-semibold tracking-tight">Sesion iniciada</h1>
          <p className="text-sm text-muted-foreground">
            Tus gastos, ingresos e inversiones en un solo lugar.
          </p>
        </div>

        {!online ? (
          <FormAlert tone="warning" ref={alertRef} tabIndex={-1}>
            Sin conexión. Conéctate para iniciar sesión.
          </FormAlert>
        ) : null}

        {showRateAlert ? (
          <FormAlert tone="warning" ref={alertRef} tabIndex={-1}>
            {rateLimitedMessage}
          </FormAlert>
        ) : null}

        {showFormAlert ? (
          <FormAlert tone={formError!.tone} ref={alertRef} tabIndex={-1}>
            {formError!.message}
          </FormAlert>
        ) : null}

        {online && !formError && sessionExpired && !justRegistered ? (
          <FormAlert tone="info">
            Tu sesión expiró, inicia sesión de nuevo.
          </FormAlert>
        ) : null}

        {online && !formError && passwordChanged ? (
          <FormAlert tone="success">
            Contraseña actualizada. Inicia sesión de nuevo.
          </FormAlert>
        ) : null}

        {online && !formError && !passwordChanged && justRegistered ? (
          <FormAlert tone="success">
            Tu cuenta está lista. Inicia sesión.
          </FormAlert>
        ) : null}

        <Field data-invalid={errors.email ? true : undefined}>
          <FieldLabel htmlFor="login-email">Correo electrónico</FieldLabel>
          <Input
            id="login-email"
            type="email"
            autoComplete="email"
            inputMode="email"
            placeholder="tu@correo.com"
            maxLength={EMAIL_MAX_LENGTH}
            aria-invalid={errors.email ? true : undefined}
            aria-describedby={errors.email ? "login-email-error" : undefined}
            disabled={pending}
            className="h-tap text-base lg:h-9 lg:text-sm"
            {...form.register("email")}
          />
          {errors.email ? (
            <FieldError id="login-email-error">{errors.email.message}</FieldError>
          ) : null}
        </Field>

        <PasswordField
          label="Contraseña"
          autoComplete="current-password"
          error={errors.password?.message}
          hint="Mínimo 12 caracteres."
          disabled={pending}
          {...form.register("password")}
        />

        <Button
          type="submit"
          size="lg"
          className="h-tap w-full lg:h-9"
          disabled={pending || cooldown > 0 || !online}
          aria-busy={pending}
        >
          {pending ? <Spinner /> : null}
          Iniciar sesión
        </Button>
      </form>

      <p className="text-center text-sm text-muted-foreground">
        ¿No tienes cuenta?{" "}
        <Link href="/register" className="font-medium text-primary hover:underline">
          Crear cuenta
        </Link>
      </p>
    </Card>
  )
}

export { LoginForm }
