"use client"

import * as React from "react"
import Link from "next/link"
import { useRouter } from "next/navigation"
import { useForm } from "react-hook-form"
import { zodResolver } from "@hookform/resolvers/zod"

import { Button } from "@/components/ui/button"
import { Card } from "@/components/ui/card"
import { Field, FieldError, FieldLabel } from "@/components/ui/field"
import { Input } from "@/components/ui/input"
import { Spinner } from "@/components/ui/spinner"
import { PasswordField } from "@/components/molecules"
import { useOnlineStatus } from "@/hooks/use-online-status"

import { ApiError } from "../api/client"
import { useAuth } from "../auth-provider"
import {
  EMAIL_MAX_LENGTH,
  PASSWORD_MIN_LENGTH,
  registerSchema,
  type RegisterValues,
} from "../domain/schemas"
import { describeAuthError, type FormAlertState } from "./auth-errors"
import { FormAlert } from "./form-alert"

function RegisterForm() {
  const router = useRouter()
  const { register, login, status } = useAuth()
  const online = useOnlineStatus()

  const form = useForm<RegisterValues>({
    resolver: zodResolver(registerSchema),
    mode: "onBlur",
    reValidateMode: "onChange",
    defaultValues: { email: "", password: "", repeat: "" },
  })

  const [formError, setFormError] = React.useState<FormAlertState | null>(null)
  const [emailTaken, setEmailTaken] = React.useState(false)
  const [cooldown, setCooldown] = React.useState(0)
  const [showPassword, setShowPassword] = React.useState(false)

  const alertRef = React.useRef<HTMLDivElement>(null)

  React.useEffect(() => {
    if (status === "authenticated") router.replace("/")
  }, [status, router])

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
    setEmailTaken(false)
    try {
      await register(values.email, values.password)
    } catch (error) {
      const state = describeAuthError(error)
      if (state.rateLimited) setCooldown(30)
      if (error instanceof ApiError && error.code === "email_taken") {
        setEmailTaken(true)
      }
      setFormError(state)
      return
    }

    // Registration returns the profile, not a session. Sign in silently so the
    // new account lands on the dashboard; fall back to /login if that fails.
    try {
      await login(values.email, values.password)
      router.replace("/")
    } catch {
      router.replace("/login?registered=1")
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
          <h1 className="text-xl font-semibold tracking-tight">Crear cuenta</h1>
          <p className="text-sm text-muted-foreground">
            Empieza en menos de un minuto.
          </p>
        </div>

        {!online ? (
          <FormAlert tone="warning" ref={alertRef} tabIndex={-1}>
            Sin conexión. Conéctate para crear tu cuenta.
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
            {emailTaken ? (
              <>
                {" "}
                <Link href="/login" className="font-medium underline">
                  Iniciar sesión
                </Link>
              </>
            ) : null}
          </FormAlert>
        ) : null}

        <Field data-invalid={errors.email ? true : undefined}>
          <FieldLabel htmlFor="register-email">Correo electrónico</FieldLabel>
          <Input
            id="register-email"
            type="email"
            autoComplete="email"
            inputMode="email"
            placeholder="tu@correo.com"
            maxLength={EMAIL_MAX_LENGTH}
            aria-invalid={errors.email ? true : undefined}
            aria-describedby={errors.email ? "register-email-error" : undefined}
            disabled={pending}
            className="h-tap text-base lg:h-9 lg:text-sm"
            {...form.register("email")}
          />
          {errors.email ? (
            <FieldError id="register-email-error">{errors.email.message}</FieldError>
          ) : null}
        </Field>

        <PasswordField
          label="Contraseña"
          autoComplete="new-password"
          error={errors.password?.message}
          hint={`Mínimo ${PASSWORD_MIN_LENGTH} caracteres. Sin reglas raras: una frase larga funciona.`}
          disabled={pending}
          visible={showPassword}
          onVisibilityChange={setShowPassword}
          {...form.register("password")}
        />

        <PasswordField
          label="Repite la contraseña"
          autoComplete="new-password"
          error={errors.repeat?.message}
          disabled={pending}
          visible={showPassword}
          onVisibilityChange={setShowPassword}
          {...form.register("repeat")}
        />

        <Button
          type="submit"
          size="lg"
          className="h-tap w-full lg:h-9"
          disabled={pending || cooldown > 0 || !online}
          aria-busy={pending}
        >
          {pending ? <Spinner /> : null}
          Crear cuenta
        </Button>
      </form>

      <p className="text-center text-sm text-muted-foreground">
        ¿Ya tienes cuenta?{" "}
        <Link href="/login" className="font-medium text-primary hover:underline">
          Iniciar sesión
        </Link>
      </p>
    </Card>
  )
}

export { RegisterForm }
