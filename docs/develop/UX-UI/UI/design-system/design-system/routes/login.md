# `/login` — Iniciar sesión

| | |
|---|---|
| Route | `/login` |
| File | `app/(auth)/login/page.tsx` |
| Group | `(auth)` |
| Access | public |
| Phase | Phase 1 (MVP) |
| Template | `AuthTemplate` |

## Purpose

Email and password sign-in. First screen of a cold start without a session.

## Wireframe

```text
┌──────────────────────────┐
│          Tally           │
│                          │
│  Iniciar sesión          │
│  ┌────────────────────┐  │
│  │ Correo electrónico │  │
│  │ [                ] │  │
│  │ Contraseña         │  │
│  │ [           mostrar]│  │
│  │ [ Iniciar sesión  ]│  │
│  └────────────────────┘  │
│  ¿No tienes cuenta?      │
│  Crear cuenta            │
└──────────────────────────┘
```

## Layout

- Centered column, max width `24rem`, vertical center on desktop, top aligned on mobile.
- Wordmark, form card, secondary link.

## Components

| Component | Layer | Role on this page |
|---|---|---|
| `AuthTemplate` | template | Page frame without the shell. |
| `Logo` | atom | Wordmark above the form. |
| `LoginForm` | organism | The whole form and its submit logic. |
| `Field` | primitive | Label, control, error for each input. |
| `Input` | primitive | Email. |
| `PasswordField` | molecule | Password with show/hide. |
| `Button` | primitive | Primary "Iniciar sesión"; link variant to `/register`. |
| `Spinner` | primitive | Inside the primary button while submitting. |
| `Alert` | primitive | Invalid credentials, rate limit, session-expired notice, offline. |

Component definitions: [components](../components.md).

## Tokens used

- `bg-background` page, `bg-card` form card, `border-border` card edge
- `bg-primary text-primary-foreground` submit button, `ring-ring` focus
- `bg-destructive-subtle text-destructive-text` for the error alert, `bg-info-subtle text-info-text` for the session notice

Palette: [01](../01-color-palette.md) · Tailwind: [02](../02-tailwind-tokens.md).

## Data

- `POST /api/v1/auth/login`

## States

| State | Behavior |
|---|---|
| Submitting | Button disabled with `Spinner`; inputs read-only. |
| Invalid credentials | Generic message, no hint about which field. Focus moves to the alert. |
| Rate limited (429) | Warning alert with a client-side countdown; button disabled until it ends. |
| Session expired | Info alert above the form when arriving with `?next=` after a failed refresh. |
| Offline | Warning alert; submit disabled. |

## Copy (es-MX)

| Key | Text |
|---|---|
| Title | Iniciar sesión |
| Email label | Correo electrónico |
| Password label | Contraseña |
| Submit | Iniciar sesión |
| Error | Credenciales inválidas |
| Rate limit | Demasiados intentos. Vuelve a intentarlo en {n} s. |
| Session notice | Tu sesión expiró, inicia sesión de nuevo. |
| Link | ¿No tienes cuenta? Crear cuenta |

## Notes

- Access token is kept in memory only; the refresh cookie is httpOnly.
- Redirect to `next` (same-origin paths only) or `/` on success.
- Autocomplete attributes: `email`, `current-password`.
