# `/investments/new` — Nueva operación

| | |
|---|---|
| Route | `/investments/new` |
| File | `app/(app)/investments/new/page.tsx` |
| Group | `(app)` |
| Access | `user` and `super_admin` (own data) |
| Phase | Phase 1 (MVP) |
| Template | `FormPageTemplate` |

## Purpose

Record a buy, sell or transfer of an asset.

## Layout

- Single column, max width `40rem`.

## Components

| Component | Layer | Role on this page |
|---|---|---|
| `FormPageTemplate` | template | Frame. |
| `PageHeader` | molecule | Title. |
| `InvestmentOpForm` | organism | The form. |
| `ToggleGroup` | primitive | Compra / Venta / Transferencia. |
| `Field` | primitive | Controls. |
| `Combobox` | primitive | Asset search. |
| `Input` | primitive | Quantity. |
| `AmountInput` | atom | Fiat amount, price USD, fee USD. |
| `DatePicker` | primitive | Date. |
| `Select` | primitive | Custodian. |
| `Textarea` | primitive | Note. |
| `FormActions` | molecule | Guardar / Cancelar. |
| `Alert` | primitive | Server error. |
| `Toast` | primitive | Saved. |

**Inherited from the shell** (not repeated below): `AppShellTemplate`, `AppSidebar`, `TopBar`, `BottomTabBar`, `QuickAddMenu`, `OfflineBanner`, `SessionExpiredDialog`, `MonthSelector`, `UserMenu`, `ThemeToggle`.

Component definitions: [components](../../components.md).

## Tokens used

- Same surface and focus tokens as `/transactions/new`.

Palette: [01](../../01-color-palette.md) · Tailwind: [02](../../02-tailwind-tokens.md).

## Data

- `POST /api/v1/investments/operations`
- `GET /api/v1/catalogs/assets`, `/catalogs/custodians`

## States

| State | Behavior |
|---|---|
| Price empty | Helper: "Si lo dejas vacío, se completa con el precio histórico." |
| Validation | Quantity > 0 within the asset's decimals; sell cannot exceed the known position (warning, not a block). |
| Saved | Navigate to `/investments`, toast "Operación guardada". |

## Copy (es-MX)

| Key | Text |
|---|---|
| Title | Nueva operación |
| Types | Compra · Venta · Transferencia |
| Asset | Activo |
| Quantity | Cantidad |
| Fiat | Monto en pesos |
| Price | Precio del activo (USD) |
| Fee | Comisión (USD) |
| Custodian | Custodio |
| Save | Guardar |

## Notes

- Quantity input accepts up to the asset's `decimals` from the catalog.
- Fiat amount is assumed MXN; confirm against the workbook (open question).
