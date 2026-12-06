# `/exports` — Exportar

> **Outline.** This route is scheduled for a later phase; the component list is firm, the rest is refined when it is scheduled.

| | |
|---|---|
| Route | `/exports` |
| File | `app/(app)/exports/page.tsx` |
| Group | `(app)` |
| Access | `user` and `super_admin` (own data) |
| Phase | V2 |
| Template | `FormPageTemplate` |

## Purpose

Export data to CSV or create an encrypted backup.

## Layout

- Export form.
- Previous exports.

## Components

| Component | Layer | Role on this page |
|---|---|---|
| `FormPageTemplate` | template | Frame. |
| `PageHeader` | molecule | Title. |
| `ExportForm` | organism | Format, range, passphrase. |
| `Select` | primitive | Format. |
| `DatePicker` | primitive | Range. |
| `PasswordField` | molecule | Backup passphrase. |
| `FormActions` | molecule | Exportar. |
| `Progress` | primitive | Generating. |
| `Alert` | primitive | Passphrase warning: it cannot be recovered. |
| `Toast` | primitive | Ready. |

**Inherited from the shell** (not repeated below): `AppShellTemplate`, `AppSidebar`, `TopBar`, `BottomTabBar`, `QuickAddMenu`, `OfflineBanner`, `SessionExpiredDialog`, `MonthSelector`, `UserMenu`, `ThemeToggle`.

Component definitions: [components](../components.md).

## Tokens used

- `bg-warning-subtle text-warning-text` for the passphrase warning

Palette: [01](../01-color-palette.md) · Tailwind: [02](../02-tailwind-tokens.md).

## Data

- `POST /api/v1/exports`
- `GET /api/v1/exports/{id}`

## States

| State | Behavior |
|---|---|
| Generating | `Progress`; download appears when ready. |

## Copy (es-MX)

| Key | Text |
|---|---|
| Title | Exportar |
| Warning | Si pierdes la contraseña no podremos recuperar tu respaldo. |

## Notes

- Exported files are generated on demand and deleted after download.
