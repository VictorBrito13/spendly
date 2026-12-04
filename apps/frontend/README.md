# Spendly frontend

Next.js (App Router) PWA for Spendly. See the root
[`README`](../../README.md) and
[`docs/use-cases-and-research.md`](../../docs/use-cases-and-research.md).

## Scripts

```bash
pnpm install
pnpm dev        # http://localhost:3000
pnpm build
pnpm start      # production server (service worker active here)
pnpm lint
```

## UI system

- **Tailwind CSS v4** — `@import "tailwindcss"` in `src/app/globals.css`.
- **shadcn/ui** (Radix base, "nova" preset) — configured in `components.json`;
  theme tokens live in `src/app/globals.css` and the app follows the system
  theme through `next-themes` (`class` strategy on `<html>`).
- Generated primitives live in `src/components/ui`; the full set from the
  component catalog (`docs/develop/UX-UI/UI/design-system/design-system/components.md`)
  is installed. Add more with:

  ```bash
  pnpm dlx shadcn@latest add <component>
  ```

- Design tokens (colors, radii, layout, motion) live in `src/styles/tokens.css`
  and are imported by `src/app/globals.css` after `shadcn/tailwind.css`. The
  reference spec is the design-system `tokens.css`.
- Typography: IBM Plex Sans via `next/font/google` (`--font-plex-sans`).
- App-specific composition stays in feature modules (`src/features/<name>/ui`)
  using Atomic Design, per `docs/development-standard.md`.

## Auth

- Pages live in `src/app/(auth)/`: `/login` and `/register`.
- `src/features/auth` holds the API client, session helpers, `AuthProvider`
  and `useAuth`, plus the auth template and form organisms.
- The access token is kept in memory only; the CSRF token (not a secret) is kept
  in `sessionStorage` because the backend scopes its cookie to `/api/v1/auth`.
- Requests target `/api/v1/*` and are proxied to `NEXT_PUBLIC_API_URL` by a
  rewrite in `next.config.ts`, keeping the `HttpOnly` refresh cookie same-origin.
- Registration validates with zod, then signs the new account in automatically
  and lands on the dashboard at `/`.

## Security

- `src/proxy.ts` sets a per-request nonce Content Security Policy plus
  `X-Content-Type-Options`, `Referrer-Policy` and `Permissions-Policy`. Nonces
  require dynamic rendering; the root layout reads `x-nonce`.
- `/` lives in the `(app)` group behind a client auth gate (`SplashGate` while
  the session resolves, redirect to `/login?next=` when it does not).
- `public/sw.js` never intercepts or caches `/api/*` traffic.
- Access tokens stay in memory; only the non-secret CSRF token is persisted.

## PWA setup

The app is oriented as an installable, offline-capable PWA:

- `public/manifest.webmanifest` — name, icons, standalone display, theme colors.
- `public/icons/*` — 192/512 PNG, maskable 512, and 180px Apple touch icon.
- `public/sw.js` — hand-written service worker: precaches the shell, uses
  network-first for navigations (with `offline.html` fallback) and cache-first
  for `/_next/static` assets.
- `src/components/pwa-register.tsx` — registers the service worker in production.
- `src/components/install-prompt.tsx` — `beforeinstallprompt` install button.
- `src/app/layout.tsx` — manifest link, theme color, Apple web-app metadata.

The service worker is **production-only**. To test the PWA:

```bash
pnpm build && pnpm start
```

then open the app, check DevTools → Application → Service Workers / Manifest,
and use "Install app". `sw.js` is served with `Cache-Control: no-store` so new
versions are picked up on reload.

> Note: Serwist/Workbox precaching can replace the hand-written worker later;
> it is avoided for now because the current Next.js (Turbopack) pipeline does
> not need a webpack plugin.
