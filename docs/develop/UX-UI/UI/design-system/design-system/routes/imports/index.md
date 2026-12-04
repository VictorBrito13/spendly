# `/imports` — Importar

| | |
|---|---|
| Route | `/imports` |
| File | `app/(app)/imports/page.tsx` |
| Group | `(app)` |
| Access | `user` and `super_admin` (own data) |
| Phase | Phase 1 (MVP) |
| Template | `ListPageTemplate` |

## Purpose

Bring history in from CSV or a Google Sheets export and see past imports.

## Layout

- Upload card with template guidance.
- History list below.

## Components

| Component | Layer | Role on this page |
|---|---|---|
| `ListPageTemplate` | template | Frame. |
| `PageHeader` | molecule | Title. |
| `ImportUploader` | organism | Upload area and guidance. |
| `FileDropzone` | molecule | Drag, drop or tap. |
| `Card` | primitive | Surface. |
| `ImportHistoryList` | organism | Past imports. |
| `DataTable` | primitive | Desktop table. |
| `StatusBadge` | atom | Pending review, confirmed, discarded. |
| `Button` | primitive | "Elegir archivo". |
| `Spinner` | primitive | Parsing. |
| `Alert` | primitive | Unsupported file or parse error. |
| `Skeleton` | primitive | Loading. |
| `EmptyState` | molecule | No imports yet. |
| `ErrorState` | molecule | Failed load. |

**Inherited from the shell** (not repeated below): `AppShellTemplate`, `AppSidebar`, `TopBar`, `BottomTabBar`, `QuickAddMenu`, `OfflineBanner`, `SessionExpiredDialog`, `MonthSelector`, `UserMenu`, `ThemeToggle`.

Component definitions: [components](../../components.md).

## Tokens used

- `border-dashed border-input` dropzone, `bg-accent` while dragging over
- `bg-card` surfaces

Palette: [01](../../01-color-palette.md) · Tailwind: [02](../../02-tailwind-tokens.md).

## Data

- `POST /api/v1/imports` (multipart)
- `GET /api/v1/imports`

## States

| State | Behavior |
|---|---|
| Uploading/parsing | `Spinner` and a progress line; the user cannot start a second upload. |
| Unsupported file | Destructive alert naming the accepted types and size limit. |
| Parsed | Navigate to `/imports/[id]`. |
| Empty history | "Aún no importas archivos." |

## Copy (es-MX)

| Key | Text |
|---|---|
| Title | Importar |
| Dropzone | Arrastra un archivo CSV aquí o elige uno |
| Choose | Elegir archivo |
| Guidance | Usa la exportación de tu hoja de Google Sheets o el reporte de tu banco o exchange. |
| History | Importaciones anteriores |
| Empty | Aún no importas archivos. |

## Notes

- The raw file is deleted after confirm or discard; the UI says so near the upload.
- Accepted types and max size come from the API, not hard-coded.
