# `/register` — Crear cuenta

| | |
|---|---|
| Route | `/register` |
| File | `app/(auth)/register/page.tsx` |
| Group | `(auth)` |
| Access | public |
| Phase | Phase 1 (MVP) |
| Template | `AuthTemplate` |

## Purpose

Create a `user` account.

## Layout

- Same frame as `/login`.

## Components

| Component | Layer | Role on this page |
|---|---|---|
| `AuthTemplate` | template | Page frame. |
| `Logo` | atom | Wordmark. |
| `RegisterForm` | organism | Form and submit logic. |
| `Field` | primitive | Label, control, hint, error. |
| `Input` | primitive | Email. |
| `PasswordField` | molecule | Password and repeat, with the 12-character hint. |
| `Button` | primitive | Primary submit; link to `/login`. |
| `Spinner` | primitive | Submitting. |
| `Alert` | primitive | `email_taken`, validation summary, rate limit. |

Component definitions: [components](../components.md).

## Tokens used

- Same as `/login`.

Palette: [01](../01-color-palette.md) · Tailwind: [02](../02-tailwind-tokens.md).

## Data

- `POST /api/v1/auth/register`

## States

| State | Behavior |
|---|---|
| Validation | Inline `Field` errors on blur and on submit; summary `Alert` only for server errors. |
| `email_taken` | Destructive alert with a link to sign in. |
| Success | Redirect to `/login` (map default). |

## Copy (es-MX)

| Key | Text |
|---|---|
| Title | Crear cuenta |
| Password hint | Mínimo 12 caracteres. |
| Repeat label | Repite la contraseña |
| Mismatch | Las contraseñas no coinciden. |
| email_taken | Este correo ya está registrado. Inicia sesión o usa otro correo. |
| Submit | Crear cuenta |

## Notes

- Autocomplete attributes: `email`, `new-password`.
- Password rules are shown before the user types, not only after an error.
