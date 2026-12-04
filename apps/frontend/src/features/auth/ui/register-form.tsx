"use client"

import * as React from "react"
import Link from "next/link"
import { useRouter } from "next/navigation"

import { Button } from "@/components/ui/button"
import { Card } from "@/components/ui/card"
import { Field, FieldError, FieldLabel } from "@/components/ui/field"
import { Input } from "@/components/ui/input"
import { Spinner } from "@/components/ui/spinner"
import { PasswordField } from "@/components/molecules"
import { useOnlineStatus } from "@/hooks/use-online-status"

import { ApiError } from "../api/client"
import { useAuth } from "../auth-provider"
import { describeAuthError, type FormAlertState } from "./auth-errors"
import { FormAlert } from "./form-alert"

const EMAIL_RE = /^[^@\s]+@[^@\s]+\.[^@\s]+$/
const MIN_PASSWORD_LENGTH = 12

type FieldErrors = {
  email?: string
  password?: string
  repeat?: string
}

function RegisterForm() {
  const router = useRouter()
  const { register, status } = useAuth()
  const online = useOnlineStatus()

  const [email, setEmail] = React.useState("")
  const [password, setPassword] = React.useState("")
  const [repeat, setRepeat] = React.useState("")
  const [errors, setErrors] = React.useState<FieldErrors>({})
  const [formError, setFormError] = React.useState<FormAlertState | null>(null)
  const [emailTaken, setEmailTaken] = React.useState(false)
  const [pending, setPending] = React.useState(false)
  const [cooldown, setCooldown] = React.useState(0)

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

  const validate = () => {
    const next: FieldErrors = {}
    if (!email.trim()) next.email = "Ingresa tu correo."
    else if (!EMAIL_RE.test(email.trim())) next.email = "Ingresa un correo válido."

    if (!password) next.password = "Elige una contraseña."
    else if (password.length < MIN_PASSWORD_LENGTH)
      next.password = `Mínimo ${MIN_PASSWORD_LENGTH} caracteres.`

    if (!repeat) next.repeat = "Repite la contraseña."
    else if (repeat !== password) next.repeat = "Las contraseñas no coinciden."

    setErrors(next)
    return Object.keys(next).length === 0
  }

  const submit = async () => {
    if (pending || cooldown > 0 || !online) return
    if (!validate()) return

    setPending(true)
    setFormError(null)
    setEmailTaken(false)
    try {
      await register(email.trim(), password)
      router.replace("/login?registered=1")
    } catch (error) {
      const state = describeAuthError(error)
      if (state.rateLimited) setCooldown(30)
      if (error instanceof ApiError && error.code === "email_taken") {
        setEmailTaken(true)
      }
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
            name="email"
            type="email"
            autoComplete="email"
            inputMode="email"
            placeholder="tu@correo.com"
            value={email}
            onChange={(event) => setEmail(event.target.value)}
            aria-invalid={errors.email ? true : undefined}
            aria-describedby={errors.email ? "register-email-error" : undefined}
            disabled={pending}
            className="h-tap text-base lg:h-9 lg:text-sm"
          />
          {errors.email ? (
            <FieldError id="register-email-error">{errors.email}</FieldError>
          ) : null}
        </Field>

        <PasswordField
          label="Contraseña"
          autoComplete="new-password"
          value={password}
          onChange={(event) => setPassword(event.target.value)}
          error={errors.password}
          hint={`Mínimo ${MIN_PASSWORD_LENGTH} caracteres. Sin reglas raras: una frase larga funciona.`}
          disabled={pending}
        />

        <PasswordField
          label="Repite la contraseña"
          autoComplete="new-password"
          value={repeat}
          onChange={(event) => setRepeat(event.target.value)}
          error={errors.repeat}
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
