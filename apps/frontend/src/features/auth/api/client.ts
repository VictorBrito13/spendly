import { ApiError, request } from "@/lib/api-client"
import {
  clearSession,
  getAccessToken,
  setAccessToken,
  setCsrfToken,
} from "./session"
import type { Session, User } from "./types"

export { ApiError }

function applySession(session: Session) {
  setAccessToken(session.access_token)
  setCsrfToken(session.csrf_token)
  return session
}

export async function login(email: string, password: string) {
  const session = await request<Session>("/auth/login", {
    method: "POST",
    body: { email, password },
  })
  return applySession(session)
}

export async function register(email: string, password: string) {
  return request<User>("/auth/register", {
    method: "POST",
    body: { email, password },
  })
}

export async function refresh() {
  const session = await request<Session>("/auth/refresh", {
    method: "POST",
    csrf: true,
  })
  return applySession(session)
}

export async function logout() {
  try {
    if (!getAccessToken()) {
      try {
        await refresh()
      } catch {
        // No refresh token: nothing to revoke.
      }
    }
    await request<void>("/auth/logout", {
      method: "POST",
      auth: true,
      csrf: true,
    })
  } finally {
    clearSession()
  }
}

export async function me() {
  return request<User>("/auth/me", { auth: true })
}

export async function changePassword(
  currentPassword: string,
  newPassword: string
) {
  await request<void>("/auth/password", {
    method: "POST",
    auth: true,
    body: {
      current_password: currentPassword,
      new_password: newPassword,
    },
  })
}
