/**
 * Session state that must outlive a render but must NOT be persisted as a
 * credential:
 *
 * - The access token lives in memory only (docs/auth.md §6): reloading the tab
 *   drops it and the refresh cookie is used to mint a new one.
 * - The CSRF token is not a secret; it is the readable half of the
 *   double-submit check. It is kept in sessionStorage because the backend
 *   scopes its cookie to `/api/v1/auth` (publicly `/pro-1-api/v1/auth`), so
 *   `document.cookie` cannot read it from other routes.
 */
const CSRF_STORAGE_KEY = "spendly.csrf"

let accessToken: string | null = null

export function getAccessToken() {
  return accessToken
}

export function setAccessToken(token: string | null) {
  accessToken = token
}

export function getCsrfToken() {
  if (typeof window === "undefined") return null
  return window.sessionStorage.getItem(CSRF_STORAGE_KEY)
}

export function setCsrfToken(token: string | null) {
  if (typeof window === "undefined") return
  if (token) {
    window.sessionStorage.setItem(CSRF_STORAGE_KEY, token)
  } else {
    window.sessionStorage.removeItem(CSRF_STORAGE_KEY)
  }
}

export function clearSession() {
  accessToken = null
  setCsrfToken(null)
}
