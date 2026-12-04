# `/capture` — Captura

> **Outline.** This route is scheduled for a later phase; the component list is firm, the rest is refined when it is scheduled.

| | |
|---|---|
| Route | `/capture` |
| File | `app/(app)/capture/page.tsx` |
| Group | `(app)` |
| Access | `user` and `super_admin` (own data) |
| Phase | V3 |
| Template | `FormPageTemplate` |

## Purpose

Upload a screenshot, extract amount, date and merchant, and confirm before saving.

## Layout

- Upload.
- Review form with extracted values.

## Components

| Component | Layer | Role on this page |
|---|---|---|
| `FormPageTemplate` | template | Frame. |
| `PageHeader` | molecule | Title. |
| `CaptureUploader` | organism | Upload. |
| `FileDropzone` | molecule | Area. |
| `Spinner` | primitive | Extracting. |
| `CaptureReview` | organism | Editable extracted values. |
| `Field` | primitive | Controls. |
| `FormActions` | molecule | Guardar / Descartar. |
| `Alert` | primitive | Low confidence or failed extraction. |
| `Toast` | primitive | Saved. |

**Inherited from the shell** (not repeated below): `AppShellTemplate`, `AppSidebar`, `TopBar`, `BottomTabBar`, `QuickAddMenu`, `OfflineBanner`, `SessionExpiredDialog`, `MonthSelector`, `UserMenu`, `ThemeToggle`.

Component definitions: [components](../components.md).

## Tokens used

- `bg-warning-subtle text-warning-text` for low-confidence fields

Palette: [01](../01-color-palette.md) · Tailwind: [02](../02-tailwind-tokens.md).

## Data

- `POST /api/v1/captures`

## States

| State | Behavior |
|---|---|
| Low confidence | Field highlighted with a text hint; user must confirm. |

## Copy (es-MX)

| Key | Text |
|---|---|
| Title | Captura |
| Low | Revisa este dato: no estamos seguros. |

## Notes

- The image is not stored after extraction.
