"use client"

import * as React from "react"

import * as authApi from "./api/client"
import { clearSession, getCsrfToken } from "./api/session"
import type { Session, User } from "./api/types"

type AuthStatus = "loading" | "authenticated" | "unauthenticated"

type AuthContextValue = {
  user: User | null
  status: AuthStatus
  isAuthenticated: boolean
  sessionExpired: boolean
  login: (email: string, password: string) => Promise<Session>
  register: (email: string, password: string) => Promise<User>
  logout: () => Promise<void>
  refresh: () => Promise<Session>
  changePassword: (currentPassword: string, newPassword: string) => Promise<void>
}

const AuthContext = React.createContext<AuthContextValue | null>(null)

function AuthProvider({ children }: { children: React.ReactNode }) {
  const [user, setUser] = React.useState<User | null>(null)
  const [sessionExpired, setSessionExpired] = React.useState(false)
  const [status, setStatus] = React.useState<AuthStatus>(() =>
    typeof window !== "undefined" && getCsrfToken()
      ? "loading"
      : "unauthenticated"
  )

  React.useEffect(() => {
    if (!getCsrfToken()) return

    let cancelled = false
    const bootstrap = async () => {
      try {
        const session = await authApi.refresh()
        if (cancelled) return
        setUser(session.user)
        setStatus("authenticated")
      } catch {
        clearSession()
        if (cancelled) return
        setUser(null)
        setStatus("unauthenticated")
      }
    }

    void bootstrap()
    return () => {
      cancelled = true
    }
  }, [])

  const applySession = React.useCallback((session: Session) => {
    setUser(session.user)
    setSessionExpired(false)
    setStatus("authenticated")
    return session
  }, [])

  const login = React.useCallback(
    async (email: string, password: string) => {
      const session = await authApi.login(email, password)
      return applySession(session)
    },
    [applySession]
  )

  const register = React.useCallback(
    async (email: string, password: string) => {
      return authApi.register(email, password)
    },
    []
  )

  const refresh = React.useCallback(async () => {
    try {
      const session = await authApi.refresh()
      return applySession(session)
    } catch (error) {
      if (status === "authenticated") {
        setSessionExpired(true)
        setUser(null)
        setStatus("unauthenticated")
      }
      throw error
    }
  }, [applySession, status])

  const logout = React.useCallback(async () => {
    try {
      await authApi.logout()
    } finally {
      setUser(null)
      setSessionExpired(false)
      setStatus("unauthenticated")
    }
  }, [])

  const changePassword = React.useCallback(
    async (currentPassword: string, newPassword: string) => {
      await authApi.changePassword(currentPassword, newPassword)
      clearSession()
      setUser(null)
      setSessionExpired(false)
      setStatus("unauthenticated")
    },
    []
  )

  const value = React.useMemo<AuthContextValue>(
    () => ({
      user,
      status,
      isAuthenticated: status === "authenticated",
      sessionExpired,
      login,
      register,
      logout,
      refresh,
      changePassword,
    }),
    [
      user,
      status,
      sessionExpired,
      login,
      register,
      logout,
      refresh,
      changePassword,
    ]
  )

  return <AuthContext.Provider value={value}>{children}</AuthContext.Provider>
}

function useAuth() {
  const context = React.useContext(AuthContext)
  if (!context) {
    throw new Error("useAuth must be used within an AuthProvider")
  }
  return context
}

export { AuthProvider, useAuth }
export type { AuthStatus, AuthContextValue }
