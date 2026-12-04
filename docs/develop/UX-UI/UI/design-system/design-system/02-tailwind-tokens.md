# 02 · Tailwind tokens

Status: **proposed** (2026-12-03). Target: **Tailwind CSS v4** (CSS-first `@theme`) with **shadcn/ui**.
The file that implements everything below is [`tokens.css`](./tokens.css). It was compiled with
Tailwind v4.3.5 and every utility listed here was confirmed to be generated.

> If the repo is on Tailwind v3, the same tokens map to `tailwind.config.ts` `theme.extend.colors` with
> `hsl(var(--token))` or `oklch(var(--token))` wrappers. Confirm the version before wiring.

## 1. How the layers fit

```text
palette ramps (ink, cobalt, marigold)          01-color-palette.md
        │
        ▼
semantic CSS variables  --background, --primary, --money-in, ...   :root and .dark
        │
        ▼
@theme inline  --color-background: var(--background) ...           Tailwind utilities
        │
        ▼
components     bg-card  text-money-in  rounded-xl                  shadcn + custom
```

Why variables for colors and not hard-coded theme values: dark mode only redefines the variables
inside `.dark`; Tailwind utilities (`bg-card`) keep pointing at the same name. This is the structure
shadcn uses.

## 2. Wiring (once)

1. Initialize shadcn/ui in the frontend (`npx shadcn@latest init`); it creates `app/globals.css`.
2. Copy `tokens.css` to `src/styles/tokens.css`.
3. In `app/globals.css`, import it **after** shadcn's imports so it overrides the generated theme:

```css
@import "tailwindcss";
@import "shadcn/tailwind.css";
@import "../styles/tokens.css";
```

4. Remove the generated `:root`, `.dark` and `@theme inline` color blocks from `globals.css`
   (they are replaced by `tokens.css`). Keep anything else shadcn added, such as animation imports.
5. Load the font (section 4) and add the `dark` class strategy (section 8).
6. Add the component set from [components](./components.md).

## 3. Color utilities

Tailwind's default palette is removed (`--color-*: initial`). Only these exist, so `bg-red-500` is a
build-time miss instead of a silent off-brand color. `white` and `black` stay because shadcn
overlays use them.

| Group | Utilities (prefix with `bg-`, `text-`, `border-`, `ring-`, `fill-`, `stroke-`) |
|---|---|
| Surfaces | `background`, `foreground`, `card`, `card-foreground`, `popover`, `popover-foreground`, `muted`, `muted-foreground`, `secondary`, `secondary-foreground`, `accent`, `accent-foreground` |
| Actions | `primary`, `primary-foreground`, `destructive`, `destructive-foreground`, `fab`, `fab-foreground` |
| Lines | `border`, `input`, `ring` |
| Feedback | `success`, `warning`, `info`, each with `-foreground`, `-subtle`, `-text`; `destructive-subtle`, `destructive-text` |
| Money | `money-in`, `money-out`, `money-transfer`, `money-deficit` |
| Sidebar | `sidebar`, `sidebar-foreground`, `sidebar-primary`, `sidebar-primary-foreground`, `sidebar-accent`, `sidebar-accent-foreground`, `sidebar-border`, `sidebar-ring` |
| Charts | `chart-1` … `chart-8`, `chart-grid`, `chart-axis`, `status-good`, `status-warning`, `status-serious`, `status-critical`, `seq-1` … `seq-7`, `div-pos`, `div-neg`, `div-mid` |
| Raw ramps (tokens file and docs only) | `ink-50…950`, `cobalt-50…950`, `marigold-50…950` |

Opacity modifiers work (`bg-primary/90`, `border-info/20`).

## 4. Typography

| Token | Value | Use |
|---|---|---|
| `font-sans` | IBM Plex Sans via `next/font/google` as `--font-plex-sans`, then system sans | Everything, including amounts |
| `text-xs` | 12 / 16 | Badges, table captions |
| `text-sm` | 14 / 20 | Dense UI on desktop |
| `text-base` | 16 / 24 | Body; **all inputs on mobile** (prevents iOS zoom) |
| `text-lg` | 18 / 28 | Section titles |
| `text-xl` | 20 / 28 | Page titles on mobile |
| `text-2xl` | 24 / 32 | Page titles on desktop |
| `text-kpi` | 28 / 32, −0.01em | Headline figures in `StatCard` |
| `text-display` | 36 / 40, −0.02em | The single hero figure (savings of the month) |

Rules:
- One family. Weights 400, 500, 600 only.
- Numbers always use `tabular-nums` so columns align and values do not jitter when they update.
- Sentence case everywhere. No all-caps labels, no tracking-out.
- Line length under 75 characters for any paragraph text.
- IBM Plex Sans is a proposal, chosen for legible digits and full Spanish diacritics. It is one
  line to change (`--font-plex-sans`).

## 5. Spacing and sizing

Tailwind's 4 px scale is unchanged. Added helpers:

| Utility | Value | Use |
|---|---|---|
| `h-tap`, `min-h-tap` | 2.75rem (44 px) | Minimum touch target on mobile controls |
| `h-header`, `pt-header` | 3.5rem | Top bar |
| `h-tabbar`, `pb-tabbar` | 4rem | Bottom tab bar; add `env(safe-area-inset-bottom)` |
| `p-page` | 1rem | Page gutter on mobile; use `lg:p-6` on desktop |

Constants as plain variables: `--sidebar-width` 16rem, `--sidebar-width-icon` 3.5rem, `--page-max` 80rem.

Density: mobile controls are 44 px; desktop controls drop to 36 px (`lg:h-9`). Cards use `p-4` on
mobile and `p-6` on desktop. Vertical rhythm between page sections is `gap-6`.

## 6. Shape and elevation

| Token | Value | Use |
|---|---|---|
| `rounded-sm` | 4 px | Chips inside dense tables |
| `rounded-md` | 6 px | Badges |
| `rounded-lg` | 8 px (`--radius`) | Buttons, inputs, selects |
| `rounded-xl` | 12 px | Cards, alerts, tables |
| `rounded-2xl` | 20 px | Bottom sheets, drawers (top corners) |
| `rounded-full` | pill | The "+" button, avatars |
| `shadow-pop` | floating layers | Popovers, menus, dialogs, FAB |
| `shadow-sheet` | upward | Bottom sheets |

**Cards have no shadow.** Separation comes from `bg-card` on `bg-background` and a 1 px
`border-border`. Shadows exist only for layers that float above content.

## 7. Motion and stacking

| Token | Value | Use |
|---|---|---|
| `--duration-fast` | 120 ms | Hover, press |
| `--duration-base` | 200 ms | Open/close, tab change |
| `--duration-slow` | 320 ms | Sheets |
| `--ease-standard` | `cubic-bezier(0.2, 0, 0, 1)` | Default |
| `--ease-emphasized` | `cubic-bezier(0.3, 0, 0, 1)` | Entering layers |

Use as `duration-(--duration-base) ease-(--ease-standard)`. With `prefers-reduced-motion: reduce`
the durations become 0 ms. Motion answers an action (open, expand, confirm); there are no
decorative entrance animations.

Stacking (use `z-(--z-fab)` etc.): `--z-sticky` 20, `--z-tabbar` 30, `--z-fab` 40, `--z-sheet` 50,
`--z-dialog` 60, `--z-toast` 70.

## 8. Dark mode

- `@custom-variant dark (&:is(.dark *))` is declared in `tokens.css` (the same variant shadcn uses).
- Toggle the `dark` class on `<html>`. With `next-themes` this is `attribute="class"`,
  `defaultTheme="system"`, `enableSystem` (as in shadcn's Next.js dark-mode guide; verify against the
  version installed).
- Prefer semantic tokens so `dark:` variants are rarely needed. Reach for `dark:` only for
  non-token values.

## 9. Breakpoints and layout

Tailwind defaults are kept. The decisive one is **`lg` (1024 px)**: below it the app uses the bottom
tab bar, single column and cards; at or above it, the sidebar, tables and multi-column grids.

| Breakpoint | Behavior |
|---|---|
| < `sm` (640) | Single column; KPI grid 2 columns |
| `sm`–`lg` | Single column, wider gutters; forms max `40rem` |
| ≥ `lg` | Sidebar, top bar, tables, dashboards in a 12-column grid, content max `--page-max` |

## 10. Recipes: tokens turned into class strings

These are the contracts the components are built to. They are not new tokens.

| Piece | Classes |
|---|---|
| Page | `bg-background text-foreground` |
| Card | `bg-card text-card-foreground border border-border rounded-xl` |
| Primary button | `bg-primary text-primary-foreground hover:bg-primary/90 rounded-lg h-tap lg:h-9 px-4` |
| Secondary button | `bg-secondary text-secondary-foreground hover:bg-secondary/80 rounded-lg` |
| Destructive button | `bg-destructive text-destructive-foreground rounded-lg` |
| Input | `bg-card border border-input rounded-lg h-tap lg:h-9 px-3 text-base lg:text-sm focus-visible:ring-2 ring-ring` |
| Table hover row | `hover:bg-accent` |
| Status badge (success) | `bg-success-subtle text-success-text rounded-md px-2 py-0.5 text-xs` |
| Status badge (warning) | `bg-warning-subtle text-warning-text rounded-md px-2 py-0.5 text-xs` |
| Status badge (error) | `bg-destructive-subtle text-destructive-text rounded-md px-2 py-0.5 text-xs` |
| Alert (info) | `bg-info-subtle text-info-text border border-info/20 rounded-xl p-4` |
| Income amount | `text-money-in tabular-nums` |
| Spending amount | `text-money-out tabular-nums` |
| Negative result | `text-money-deficit tabular-nums` |
| Floating add button | `bg-fab text-fab-foreground border border-border size-14 rounded-full shadow-pop z-(--z-fab)` |
| Bottom tab bar | `bg-card border-t border-border h-tabbar pb-[env(safe-area-inset-bottom)] z-(--z-tabbar)` |
| Sheet / drawer | `bg-popover text-popover-foreground rounded-t-2xl shadow-sheet z-(--z-sheet)` |
| KPI figure | `text-kpi font-semibold tabular-nums` |
| Hero figure | `text-display font-semibold tabular-nums` |
| Chart series | `fill-chart-1 stroke-chart-2 (via `var(--chart-n)`)` |

## 11. Rules

1. No raw hex, no `rgb()`, no ramp utilities (`bg-cobalt-600`) in feature code.
2. No default Tailwind colors. They are removed; a stray `bg-red-500` simply produces no style.
3. New color needs a semantic token first, then a contrast check in both modes.
4. Colored amounts go through `MoneyText` only.
5. Charts take their colors from `chart-*` tokens through the shadcn `Chart` config, never from literals.
6. Touch targets are at least `h-tap` on mobile.
7. Cards have borders, not shadows.

## 12. Verification performed

- **Compile:** `tokens.css` was compiled with `@tailwindcss/cli` 4.3.5 together with a probe file of
  every utility family above. All were generated; the default palette was absent; `z-(--z-fab)` and
  `duration-(--duration-base)` resolved.
- **Contrast:** 0 failures across the pairs in the palette doc, light and dark.
- **Charts:** categorical palette validated for both modes against this app's surfaces.
- **Not verified:** rendering inside a real shadcn install (no repo access), and IBM Plex Sans
  tabular figures in the browser.
