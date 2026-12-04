# `/transactions/new` — Nuevo movimiento

| | |
|---|---|
| Route | `/transactions/new` |
| File | `app/(app)/transactions/new/page.tsx` |
| Group | `(app)` |
| Access | `user` and `super_admin` (own data) |
| Phase | Phase 1 (MVP) |
| Template | `FormPageTemplate` |

## Purpose

Record an income, expense or transfer in under 10 seconds.

## Wireframe

```text
┌ ◀ Nuevo movimiento ──────────┐
│ [ Gasto | Ingreso | Transf. ]│
│ Monto                        │
│ [ 0.00                  MXN ]│
│ Fecha         [ 03/12/2026 ] │
│ Categoría     [ Elige…    ▾ ]│
│ Custodio      [ Elige…    ▾ ]│
│ Nota          [              ]│
│ ┌ sticky ──────────────────┐ │
│ │ [ Cancelar ]  [ Guardar ]│ │
│ └──────────────────────────┘ │
└──────────────────────────────┘
```

## Layout

- Single column, max width `40rem`.
- Sticky action bar on mobile above the tab bar.

## Components

| Component | Layer | Role on this page |
|---|---|---|
| `FormPageTemplate` | template | Frame. |
| `PageHeader` | molecule | Title. |
| `TransactionForm` | organism | The form. |
| `ToggleGroup` | primitive | Gasto / Ingreso / Transferencia. |
| `Field` | primitive | Every control. |
| `Label` | primitive | Field labels. |
| `AmountInput` | atom | Amount with currency. |
| `DatePicker` | primitive | Date, default today. |
| `Select` | primitive | Category and custodian. |
| `Textarea` | primitive | Note. |
| `SourceBadge` | atom | Shows "Manual" (read-only). |
| `FormActions` | molecule | Cancelar / Guardar / Guardar y registrar otro. |
| `Alert` | primitive | Server error. |
| `Toast` | primitive | "Movimiento guardado". |

**Inherited from the shell** (not repeated below): `AppShellTemplate`, `AppSidebar`, `TopBar`, `BottomTabBar`, `QuickAddMenu`, `OfflineBanner`, `SessionExpiredDialog`, `MonthSelector`, `UserMenu`, `ThemeToggle`.

Component definitions: [components](../../components.md).

## Tokens used

- `bg-card` form surface
- `ring-ring` focus; `border-input` control borders
- Type toggle: selected uses `bg-primary text-primary-foreground`; the amount field takes `text-money-*` after the type is chosen

Palette: [01](../../01-color-palette.md) · Tailwind: [02](../../02-tailwind-tokens.md).

## Data

- `POST /api/v1/transactions` (with `Idempotency-Key` from V2)
- `GET /api/v1/catalogs/categories`, `/catalogs/custodians`

## States

| State | Behavior |
|---|---|
| Prefilled | `?type=expense|income|transfer` from the quick-add menu selects the toggle. |
| Validation | Amount > 0, at most 2 decimals for MXN, date required; errors inline. |
| Saving | Primary button shows `Spinner`; form read-only. |
| Saved | Navigate to `/transactions` and show a toast; "Guardar y registrar otro" clears the form and keeps type and date. |

## Copy (es-MX)

| Key | Text |
|---|---|
| Title | Nuevo movimiento |
| Types | Gasto · Ingreso · Transferencia |
| Amount | Monto |
| Date | Fecha |
| Category | Categoría |
| Custodian | Custodio |
| Note | Nota |
| Save | Guardar |
| Save and add | Guardar y registrar otro |
| Cancel | Cancelar |
| Saved | Movimiento guardado |

## Notes

- Amount keyboard: `inputmode="decimal"`; parse es-MX and en-US separators.
- Open question: how a transfer names its destination custodian (see README, open questions).
- Category is hidden for transfers.
