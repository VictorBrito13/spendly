# 01 · Color palette

Status: **proposed** (2026-12-03). No palette was provided, so this one is designed for the app and
is meant to be swapped as a whole (see [Swapping the palette](#swapping-the-palette)).
Machine-readable version: [`tokens.css`](./tokens.css). Tailwind wiring: [02 · Tailwind tokens](./02-tailwind-tokens.md).

## 1. Direction: "Libreta" (the ledger notebook)

The app is a personal ledger. The palette borrows from a printed notebook and from Mexican
visual culture instead of from generic fintech green and blue.

| Role | Hue | Idea | Where it appears |
|---|---|---|---|
| **Paper** | cool blue-white (ink-50) | Page background, not cream | Page, tables |
| **Ink** | deep blue-black (ink-950) | Text, expenses | Text, `money-out` |
| **Cobalt** | Talavera blue (cobalt-600) | The one action color | Primary buttons, links, selected tabs |
| **Marigold** | cempasúchil (marigold-500) | A single bold moment | **Only** the floating "+" button |

Design decisions that matter:

1. **Spending is not red.** An expense is ordinary information, so `money-out` is plain ink. Red
   (`money-deficit`) is reserved for a *negative result* (negative monthly surplus, negative PNL).
   A screen full of red amounts trains people to ignore red.
2. **Income is green text with a `+` sign.** Sign and color together; neither is the only cue.
3. **Transfers are quiet** (`money-transfer`) because they are neither gain nor loss.
4. **Marigold is spent once.** The floating "+" is the most-used action on a phone, so it is the only
   marigold element. Goals, badges and charts never use it.
5. **`accent` is not the brand accent.** In shadcn, `accent` means "hover surface". The brand
   accent lives in `fab` so the two are never confused.

## 2. Ramps

Generated in OKLCH so steps are perceptually even, then converted to sRGB hex (chroma is reduced
where a step would fall outside sRGB). Ratios are WCAG 2 contrast.

### Ink (neutral, hue 258)

| Step | Hex | OKLCH | on white | on ink-950 |
|---|---|---|---|---|
| ink-50 | `#f3f7fc` | `oklch(0.975 0.008 254)` | 1.08 | 18.07 |
| ink-100 | `#ecf0f7` | `oklch(0.954 0.010 262)` | 1.14 | 17.01 |
| ink-200 | `#dde3ec` | `oklch(0.914 0.014 258)` | 1.29 | 15.07 |
| ink-300 | `#c7d0dd` | `oklch(0.855 0.021 257)` | 1.56 | 12.49 |
| ink-400 | `#7d899a` | `oklch(0.626 0.029 257)` | 3.55 | 5.48 |
| ink-500 | `#68758a` | `oklch(0.559 0.036 260)` | 4.67 | 4.17 |
| ink-600 | `#4d5c72` | `oklch(0.471 0.040 258)` | 6.80 | 2.86 |
| ink-700 | `#344359` | `oklch(0.379 0.043 258)` | 10.03 | 1.94 |
| ink-800 | `#1d2c41` | `oklch(0.290 0.044 257)` | 14.10 | 1.38 |
| ink-900 | `#0d1a2d` | `oklch(0.217 0.042 258)` | 17.46 | 1.11 |
| ink-950 | `#030d1e` | `oklch(0.159 0.040 257)` | 19.44 | 1.00 |

### Cobalt (primary, hue 264)

| Step | Hex | OKLCH | on white | on ink-950 |
|---|---|---|---|---|
| cobalt-50 | `#f0f5ff` | `oklch(0.969 0.014 264)` | 1.09 | 17.78 |
| cobalt-100 | `#e2ecff` | `oklch(0.941 0.028 263)` | 1.19 | 16.36 |
| cobalt-200 | `#c9dbfe` | `oklch(0.889 0.052 264)` | 1.40 | 13.93 |
| cobalt-300 | `#a7c4fe` | `oklch(0.820 0.088 264)` | 1.75 | 11.08 |
| cobalt-400 | `#76a2fe` | `oklch(0.720 0.143 264)` | 2.51 | 7.75 |
| cobalt-500 | `#4b7ef4` | `oklch(0.620 0.185 264)` | 3.76 | 5.17 |
| cobalt-600 | `#2b5dd7` | `oklch(0.520 0.195 264)` | 5.75 | 3.38 |
| cobalt-700 | `#1d47b1` | `oklch(0.440 0.175 264)` | 8.11 | 2.40 |
| cobalt-800 | `#15378b` | `oklch(0.370 0.145 264)` | 10.76 | 1.81 |
| cobalt-900 | `#102864` | `oklch(0.300 0.110 264)` | 13.91 | 1.40 |
| cobalt-950 | `#0a1a40` | `oklch(0.231 0.076 264)` | 17.01 | 1.14 |

### Marigold (accent, hue 80)

| Step | Hex | OKLCH | on white | on ink-950 |
|---|---|---|---|---|
| marigold-50 | `#fff9f1` | `oklch(0.985 0.012 75)` | 1.05 | 18.58 |
| marigold-100 | `#fff2dd` | `oklch(0.966 0.031 80)` | 1.11 | 17.59 |
| marigold-200 | `#fee6be` | `oklch(0.935 0.058 80)` | 1.22 | 15.99 |
| marigold-300 | `#fed48c` | `oklch(0.890 0.101 80)` | 1.40 | 13.90 |
| marigold-400 | `#ffbe3f` | `oklch(0.841 0.154 80)` | 1.65 | 11.75 |
| marigold-500 | `#f1ad04` | `oklch(0.791 0.163 80)` | 1.96 | 9.92 |
| marigold-600 | `#cd9205` | `oklch(0.699 0.144 80)` | 2.72 | 7.14 |
| marigold-700 | `#9f7104` | `oklch(0.581 0.119 80)` | 4.34 | 4.48 |
| marigold-800 | `#775403` | `oklch(0.471 0.096 80)` | 6.88 | 2.83 |
| marigold-900 | `#5b3f01` | `oklch(0.389 0.080 80)` | 9.74 | 2.00 |
| marigold-950 | `#372503` | `oklch(0.279 0.055 79)` | 14.70 | 1.32 |

## 3. Semantic tokens (what components use)

Components never reference ramp steps. They reference these roles, which swap between light and dark.

| Token | Light | Dark | Role |
|---|---|---|---|
| `background` | `#f3f7fc` | `#030d1e` | Page background (the "paper"). |
| `foreground` | `#030d1e` | `#f3f7fc` | Default text (the "ink"). |
| `card` | `#ffffff` | `#0d1a2d` | Surface of cards, forms, tables. |
| `card-foreground` | `#030d1e` | `#f3f7fc` | Text on `card`. |
| `popover` | `#ffffff` | `#0d1a2d` | Floating layers: menus, popovers, dialogs. |
| `popover-foreground` | `#030d1e` | `#f3f7fc` | Text on `popover`. |
| `primary` | `#2b5dd7` | `#76a2fe` | Brand action: primary buttons, selected states, links. |
| `primary-foreground` | `#ffffff` | `#030d1e` | Text and icons on `primary`. |
| `secondary` | `#ecf0f7` | `#1d2c41` | Quiet filled controls and neutral badges. |
| `secondary-foreground` | `#1d2c41` | `#ecf0f7` | Text on `secondary`. |
| `muted` | `#ecf0f7` | `#1d2c41` | Quiet surfaces (table header, skeleton). |
| `muted-foreground` | `#4d5c72` | `#c7d0dd` | Secondary text, labels, placeholders. |
| `accent` | `#f0f5ff` | `#1d2c41` | Hover and selected row surface (shadcn meaning, **not** the brand accent). |
| `accent-foreground` | `#15378b` | `#f3f7fc` | Text on `accent`. |
| `destructive` | `#be222a` | `#f75d59` | Destructive buttons. |
| `destructive-foreground` | `#ffffff` | `#030d1e` | Text on `destructive`. |
| `border` | `#dde3ec` | `#1d2c41` | Hairlines: cards, dividers, tables. |
| `input` | `#7d899a` | `#68758a` | Control borders (kept at ≥ 3:1 so fields are findable). |
| `ring` | `#4b7ef4` | `#76a2fe` | Focus ring. |
| `success` | `#0aac23` | `#0aac23` | Solid success fill (badges, icons). |
| `success-foreground` | `#030d1e` | `#030d1e` | Text on `success`. |
| `success-subtle` | `#e8f9e7` | `#163017` | Tinted success background (alerts). |
| `success-text` | `#006c10` | `#53c556` | Success text on page, card or subtle background. |
| `warning` | `#fbb315` | `#fbb315` | Solid warning fill. |
| `warning-foreground` | `#030d1e` | `#030d1e` | Text on `warning`. |
| `warning-subtle` | `#fff2dd` | `#3c2a07` | Tinted warning background. |
| `warning-text` | `#775403` | `#fbb315` | Warning text on page, card or subtle background. |
| `info` | `#2b5dd7` | `#76a2fe` | Solid info fill. |
| `info-foreground` | `#ffffff` | `#030d1e` | Text on `info`. |
| `info-subtle` | `#e2ecff` | `#0a1a40` | Tinted info background. |
| `info-text` | `#1d47b1` | `#a7c4fe` | Info text on page, card or subtle background. |
| `destructive-subtle` | `#fef0ee` | `#421c19` | Tinted error background (alerts). |
| `destructive-text` | `#b71824` | `#ff8a83` | Error text on page, card or subtle background. |
| `fab` | `#f1ad04` | `#ffbe3f` | The marigold "+" button. The single bold element of the app. |
| `fab-foreground` | `#030d1e` | `#030d1e` | Glyph on `fab`. |
| `money-in` | `#006c10` | `#53c556` | Income and positive amounts. |
| `money-out` | `#030d1e` | `#f3f7fc` | Spending. Plain ink on purpose. |
| `money-transfer` | `#4d5c72` | `#c7d0dd` | Transfers between own accounts. Quiet. |
| `money-deficit` | `#b71824` | `#ff8a83` | Negative surplus or negative PNL. |
| `sidebar` | `#ffffff` | `#030d1e` | Desktop sidebar surface. |
| `sidebar-foreground` | `#1d2c41` | `#ecf0f7` | Sidebar text. |
| `sidebar-primary` | `#2b5dd7` | `#76a2fe` | Active item fill in the sidebar. |
| `sidebar-primary-foreground` | `#ffffff` | `#030d1e` | Text on `sidebar-primary`. |
| `sidebar-accent` | `#f0f5ff` | `#1d2c41` | Sidebar hover surface. |
| `sidebar-accent-foreground` | `#15378b` | `#f3f7fc` | Text on `sidebar-accent`. |
| `sidebar-border` | `#dde3ec` | `#1d2c41` | Sidebar edge. |
| `sidebar-ring` | `#4b7ef4` | `#76a2fe` | Focus ring inside the sidebar. |

## 4. Money semantics

| Meaning | Token | Light | Dark | Always paired with |
|---|---|---|---|---|
| Income, positive | `money-in` | `#006c10` | `#53c556` | `+` sign |
| Spending | `money-out` | `#030d1e` | `#f3f7fc` | `−` sign |
| Transfer between own accounts | `money-transfer` | `#4d5c72` | `#c7d0dd` | "Transferencia" badge, no sign |
| Negative result (deficit, negative PNL) | `money-deficit` | `#b71824` | `#ff8a83` | `−` sign and a down icon |

Render amounts only through `MoneyText`, which applies these roles, the sign, es-MX formatting and
tabular figures. See [components](./components.md).

## 5. Status and feedback

Two layers, deliberately separate:

- **UI feedback** (alerts, badges, buttons): `success`, `warning`, `info`, `destructive`, each with
  `-foreground`, `-subtle` and `-text` variants. Chosen to pass 4.5:1 for text.
- **Chart status marks** (icons and bar segments that mean good/bad): fixed, never themed.

| Role | Hex | Use |
|---|---|---|
| `status-good` | `#0aac23` | Positive state mark |
| `status-warning` | `#fbb315` | Caution mark |
| `status-serious` | `#f18a59` | Over-threshold mark |
| `status-critical` | `#dc3c3d` | Failure mark |

Status colors always ship with an icon and a label. On a light surface `warning` and `serious` are
below 3:1 by design, so the icon and label are what carry the meaning.

## 6. Charts

### 6.1 Categorical palette (series identity)

The reference palette of the data-viz method, adopted as-is because it is already validated. Slot
order is fixed; a ninth series folds into "Otros".

| Slot | Hue | Light | Dark | Token |
|---|---|---|---|---|
| 1 | blue | `#257de0` | `#338ced` | `chart-1` |
| 2 | orange | `#f47230` | `#e76624` | `chart-2` |
| 3 | aqua | `#00b894` | `#00a888` | `chart-3` |
| 4 | yellow | `#f2a600` | `#d28e05` | `chart-4` |
| 5 | magenta | `#ee7fac` | `#e24d8b` | `chart-5` |
| 6 | green | `#008a17` | `#0aac23` | `chart-6` |
| 7 | violet | `#6a4ce2` | `#9887ef` | `chart-7` |
| 8 | red | `#ec4647` | `#eb6263` | `chart-8` |

**Validated** with the method's six-check script against this app's real surfaces
(light `#ffffff` = `card`; dark `#0d1a2d` = `card`):

| Check | Light | Dark |
|---|---|---|
| Lightness band | pass | pass |
| Chroma floor | pass | pass |
| Worst adjacent CVD ΔE (target ≥ 8) | 11.8 | 10.1 |
| Worst adjacent normal-vision ΔE (floor ≥ 15) | 20.5 | 21.1 |
| Contrast vs surface (≥ 3:1) | **warn**: slots 2, 3, 4, 5 are 2.88, 2.54, 2.05, 2.54 | pass |
| First three slots, all pairs (scatter, small multiples) | pass (12.6 / 23.0) | pass (12.8 / 19.4) |

**Relief rule (required).** Four light-mode slots sit below 3:1 on white. Therefore every chart
must have visible direct labels **and** a table view (`Gráfica | Tabla` toggle). A chart without
both is not allowed to ship.

### 6.2 Entity → slot map (color follows the entity, never its rank)

| Chart family | Entities in fixed order | Slots |
|---|---|---|
| Spending categories | Necesario, Opcional, Extraordinario, Cultura | 1, 2, 3, 4 |
| Asset classes | Pesos, Stablecoins, Cripto, Oro | 1, 2, 3, 4 |
| Forecast scenarios | Plan, Histórico, Conservador | 1, 2, 3 (+ distinct dash patterns) |
| Cash flow | Ingresos, Gastos | 1, 2; surplus line in `foreground` |
| Surplus polarity | Positive, negative | `div-pos`, `div-neg` |

Filtering a chart never repaints the surviving series. Individual assets are never colored (there
are more than eight); they appear in tables as `AssetSymbol` chips.

### 6.3 Sequential and diverging

| Token | Light | Dark | Use |
|---|---|---|---|
| `seq-1` … `seq-7` | `#cce3fd`, `#9dc8f7`, `#6aabf1`, `#338ced`, `#2370cd`, `#1757ac`, `#0e3d7e` | reversed (anchor flips so "little" recedes into the dark surface) | Magnitude, e.g. a spending heatmap |
| `div-pos` / `div-neg` | `chart-1` (blue) / `chart-8` (red) | same tokens, dark steps | Positive vs negative surplus |
| `div-mid` | `#dde3ec` | `#344359` | Neutral midpoint |

Sequential is one hue light to dark. Diverging is two hues and a neutral midpoint, never a hue at the middle.

### 6.4 Chart chrome

| Element | Light | Dark | Token |
|---|---|---|---|
| Gridline (hairline) | `#dde3ec` | `#1d2c41` | `chart-grid` |
| Baseline / axis | `#c7d0dd` | `#344359` | `chart-axis` |
| Axis text, legend | `#4d5c72` | `#c7d0dd` | `muted-foreground` |
| Values and labels | `#030d1e` | `#f3f7fc` | `foreground` (never the series color) |
| Surface | `#ffffff` | `#0d1a2d` | `card` |

## 7. Contrast audit

Every text, control and focus pairing used by the semantic tokens, both modes, computed from the
hex values (WCAG 2). Text needs 4.5:1; controls and focus indicators need 3:1.

| Foreground | on Background | Light | Dark | Min | Result |
|---|---|---|---|---|---|
| `foreground` | `background` | 18.07 | 18.07 | 4.5 | pass |
| `foreground` | `card` | 19.44 | 16.23 | 4.5 | pass |
| `card-foreground` | `card` | 19.44 | 16.23 | 4.5 | pass |
| `popover-foreground` | `popover` | 19.44 | 16.23 | 4.5 | pass |
| `primary-foreground` | `primary` | 5.75 | 7.75 | 4.5 | pass |
| `secondary-foreground` | `secondary` | 12.34 | 12.34 | 4.5 | pass |
| `muted-foreground` | `background` | 6.32 | 12.49 | 4.5 | pass |
| `muted-foreground` | `card` | 6.80 | 11.22 | 4.5 | pass |
| `muted-foreground` | `muted` | 5.95 | 9.06 | 4.5 | pass |
| `accent-foreground` | `accent` | 9.85 | 13.11 | 4.5 | pass |
| `destructive-foreground` | `destructive` | 6.08 | 6.17 | 4.5 | pass |
| `success-foreground` | `success` | 6.42 | 6.42 | 4.5 | pass |
| `warning-foreground` | `warning` | 10.70 | 10.70 | 4.5 | pass |
| `info-foreground` | `info` | 5.75 | 7.75 | 4.5 | pass |
| `success-text` | `background` | 6.19 | 8.78 | 4.5 | pass |
| `success-text` | `card` | 6.66 | 7.89 | 4.5 | pass |
| `success-text` | `success-subtle` | 6.07 | 6.46 | 4.5 | pass |
| `warning-text` | `background` | 6.39 | 10.70 | 4.5 | pass |
| `warning-text` | `card` | 6.88 | 9.61 | 4.5 | pass |
| `warning-text` | `warning-subtle` | 6.22 | 7.57 | 4.5 | pass |
| `info-text` | `background` | 7.54 | 11.08 | 4.5 | pass |
| `info-text` | `card` | 8.11 | 9.95 | 4.5 | pass |
| `info-text` | `info-subtle` | 6.83 | 9.69 | 4.5 | pass |
| `destructive-text` | `background` | 6.16 | 8.53 | 4.5 | pass |
| `destructive-text` | `card` | 6.63 | 7.66 | 4.5 | pass |
| `destructive-text` | `destructive-subtle` | 5.97 | 6.53 | 4.5 | pass |
| `fab-foreground` | `fab` | 9.92 | 11.75 | 4.5 | pass |
| `money-in` | `background` | 6.19 | 8.78 | 4.5 | pass |
| `money-in` | `card` | 6.66 | 7.89 | 4.5 | pass |
| `money-out` | `background` | 18.07 | 18.07 | 4.5 | pass |
| `money-out` | `card` | 19.44 | 16.23 | 4.5 | pass |
| `money-transfer` | `background` | 6.32 | 12.49 | 4.5 | pass |
| `money-transfer` | `card` | 6.80 | 11.22 | 4.5 | pass |
| `money-deficit` | `background` | 6.16 | 8.53 | 4.5 | pass |
| `money-deficit` | `card` | 6.63 | 7.66 | 4.5 | pass |
| `sidebar-foreground` | `sidebar` | 14.10 | 17.01 | 4.5 | pass |
| `sidebar-primary-foreground` | `sidebar-primary` | 5.75 | 7.75 | 4.5 | pass |
| `sidebar-accent-foreground` | `sidebar-accent` | 9.85 | 13.11 | 4.5 | pass |
| `ring` | `background` | 3.49 | 7.75 | 3.0 | pass |
| `ring` | `card` | 3.76 | 6.96 | 3.0 | pass |
| `input` | `background` | 3.30 | 4.17 | 3.0 | pass |
| `input` | `card` | 3.55 | 3.74 | 3.0 | pass |
| `primary` | `background` | 5.35 | 7.75 | 3.0 | pass |
| `primary` | `card` | 5.75 | 6.96 | 3.0 | pass |

Two deliberate exceptions, both documented:

- **`fab` against the page** is about 1.8–2:1. The button is identified by its glyph
  (`fab-foreground` on `fab` is 9.9:1) and by a 1 px `border-border` ring, not by its fill.
- **`border`** (hairlines) is decorative and not held to 3:1. Controls use `input`, which is.

## 8. Dark mode

Dark is its own selected set, not an inversion: surfaces step through the same ink ramp
(`background` ink-950, `card` ink-900, `muted` ink-800), `primary` moves to a lighter cobalt so it
keeps contrast, status text moves to lighter steps, and the chart categorical palette uses its own
dark steps. The class `.dark` on `<html>` switches everything; the user chooses Claro, Oscuro or
Sistema in Ajustes.

## 9. Rules

Do:
- Use semantic tokens (`bg-card`, `text-muted-foreground`, `text-money-in`).
- Pair every colored amount with a sign and every status color with an icon and a label.
- Give every chart direct labels and a table view.

Do not:
- Use raw hex or ramp steps (`bg-cobalt-600`) in feature code.
- Paint expenses red or income with the brand color.
- Use marigold anywhere except the floating "+" button.
- Add a ninth series color, or cycle the categorical order.
- Use the series color for text.

## Swapping the palette

1. Replace the three ramps (or their steps) in `tokens.css` and keep the **semantic** assignments.
2. Re-run the contrast pairs (section 7) against the new hex values. Any pair that fails must move one step.
3. Re-run the categorical validator for both modes with the new surfaces; keep slot order unless it fails.
4. Nothing in components or routes changes.
