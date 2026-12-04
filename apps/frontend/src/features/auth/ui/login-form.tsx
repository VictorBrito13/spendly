"use client"

import * as React from "react"
import Link from "next/link"
import { useRouter, useSearchParams } from "next/navigation"

import { Button } from "@/components/ui/button"
import { Card } from "@/components/ui/card"
import { Field, FieldError, FieldLabel } from "@/components/ui/field"
import { Input } from "@/components/ui/input"
import { Spinner } from "@/components/ui/spinner"
import { PasswordField } from "@/components/molecules"
import { useOnlineStatus } from "@/hooks/use-online-status"

import { useAuth } from "../auth-provider"
import { describeAuthError, getSafeNext, type FormAlertState } from "./auth-errors"
import { FormAlert } from "./form-alert"

const EMAIL_RE = /^[^@\s]+@[^@\s]+\.[^@\s]+$/

type FieldErrors = {
  email?: string
  password?: string
}

function LoginForm() {
  const router = useRouter()
  const searchParams = useSearchParams()
  const { login, status } = useAuth()
  const online = useOnlineStatus()

  const nextParam = searchParams.get("next")
  const nextPath = getSafeNext(nextParam)
  const justRegistered = searchParams.get("registered") === "1"
  const sessionExpired = Boolean(nextParam)

  const [email, setEmail] = React.useState("")
  const [password, setPassword] = React.useState("")
  const [errors, setErrors] = React.useState<FieldErrors>({})
  const [formError, setFormError] = React.useState<FormAlertState | null>(null)
  const [pending, setPending] = React.useState(false)
  const [cooldown, setCooldown] = React.useState(0)

  const alertRef = React.useRef<HTMLDivElement>(null)

  React.useEffect(() => {
    if (status === "authenticated") router.replace(nextPath)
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

  const validate = () => {
    const next: FieldErrors = {}
    if (!email.trim()) next.email = "Ingresa tu correo."
    else if (!EMAIL_RE.test(email.trim())) next.email = "Ingresa un correo válido."
    if (!password) next.password = "Ingresa tu contraseña."
    setErrors(next)
    return Object.keys(next).length === 0
  }

  const submit = async () => {
    if (pending || cooldown > 0 || !online) return
    if (!validate()) return

    setPending(true)
    setFormError(null)
    try {
      await login(email.trim(), password)
      router.replace(nextPath)
    } catch (error) {
      const state = describeAuthError(error)
      if (state.rateLimited) setCooldown(30)
      setFormError(state)
    } finally {
      setPending(false)
    }
  }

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
        onSubmit={(event) => {
          event.preventDefault()
          void submit()
        }}
      >
        <div className="flex flex-col gap-1">
          <h1 className="text-xl font-semibold tracking-tight">Iniciar sesión</h1>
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

        {online && !formError && justRegistered ? (
          <FormAlert tone="success">
            Tu cuenta está lista. Inicia sesión.
          </FormAlert>
        ) : null}

        <Field data-invalid={errors.email ? true : undefined}>
          <FieldLabel htmlFor="login-email">Correo electrónico</FieldLabel>
          <Input
            id="login-email"
            name="email"
            type="email"
            autoComplete="email"
            inputMode="email"
            placeholder="tu@correo.com"
            value={email}
            onChange={(event) => setEmail(event.target.value)}
            aria-invalid={errors.email ? true : undefined}
            aria-describedby={errors.email ? "login-email-error" : undefined}
            disabled={pending}
            className="h-tap text-base lg:h-9 lg:text-sm"
          />
          {errors.email ? (
            <FieldError id="login-email-error">{errors.email}</FieldError>
          ) : null}
        </Field>

        <PasswordField
          label="Contraseña"
          autoComplete="current-password"
          value={password}
          onChange={(event) => setPassword(event.target.value)}
          error={errors.password}
          hint="Mínimo 12 caracteres."
          disabled={pending}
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
