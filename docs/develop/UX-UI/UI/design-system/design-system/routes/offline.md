# `/offline` — Sin conexión

| | |
|---|---|
| Route | `/offline` |
| File | `app/offline/page.tsx` |
| Group | top level |
| Access | public |
| Phase | Phase 1 (MVP) |
| Template | `ErrorPageTemplate` |

## Purpose

PWA fallback when a navigation fails offline.

## Layout

- Centered message and one action. No shell (works signed out).

## Components

| Component | Layer | Role on this page |
|---|---|---|
| `ErrorPageTemplate` | template | Frame. |
| `Empty` | primitive | Layout. |
| `Button` | primitive | "Reintentar". |
| `Logo` | atom | Wordmark. |

Component definitions: [components](../components.md).

## Tokens used

- `bg-background`, `text-muted-foreground`

Palette: [01](../01-color-palette.md) · Tailwind: [02](../02-tailwind-tokens.md).

## Data

- None. Precached by the service worker.

## States

| State | Behavior |
|---|---|
| Back online | Retry button reloads the original URL. |

## Copy (es-MX)

| Key | Text |
|---|---|
| Title | Sin conexión |
| Body | No pudimos cargar esta página. Revisa tu conexión e inténtalo de nuevo. |
| Action | Reintentar |

## Notes

- Lives outside the `(app)` group so it does not depend on the auth guard (see the architecture doc, open question 4).
