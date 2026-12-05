import { z } from "zod"

export const PASSWORD_MIN_LENGTH = 12
export const EMAIL_MAX_LENGTH = 254

const EMAIL_RE = /^[^@\s]+@[^@\s]+\.[^@\s]+$/

/**
 * Mirrors the backend rules in `AuthService`
 * (features/auth/application/service.rs: `normalize_email` /
 * `validate_password`) so the client never submits what the server rejects.
 */
export const emailSchema = z
  .string()
  .trim()
  .toLowerCase()
  .min(1, "Ingresa tu correo.")
  .max(EMAIL_MAX_LENGTH, "El correo es demasiado largo.")
  .refine((value) => EMAIL_RE.test(value), "Ingresa un correo válido.")

export const passwordSchema = z
  .string()
  .min(
    PASSWORD_MIN_LENGTH,
    `Mínimo ${PASSWORD_MIN_LENGTH} caracteres.`
  )

export const loginSchema = z.object({
  email: emailSchema,
  password: passwordSchema,
})

export const registerSchema = z
  .object({
    email: emailSchema,
    password: passwordSchema,
    repeat: z.string().min(1, "Repite la contraseña."),
  })
  .refine((values) => values.repeat === values.password, {
    path: ["repeat"],
    message: "Las contraseñas no coinciden.",
  })

export const changePasswordSchema = z
  .object({
    currentPassword: z.string().min(1, "Ingresa tu contraseña actual."),
    newPassword: passwordSchema,
    repeat: z.string().min(1, "Repite la contraseña nueva."),
  })
  .refine((values) => values.repeat === values.newPassword, {
    path: ["repeat"],
    message: "Las contraseñas no coinciden.",
  })

export type LoginValues = z.infer<typeof loginSchema>
export type RegisterValues = z.infer<typeof registerSchema>
export type ChangePasswordValues = z.infer<typeof changePasswordSchema>
