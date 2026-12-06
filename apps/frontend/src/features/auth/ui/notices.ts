const PASSWORD_CHANGED_KEY = "spendly.password_changed"

const listeners = new Set<() => void>()

function emit() {
  for (const listener of listeners) listener()
}

export function subscribePasswordChanged(listener: () => void) {
  listeners.add(listener)
  return () => {
    listeners.delete(listener)
  }
}

export function getPasswordChangedSnapshot() {
  if (typeof window === "undefined") return false
  return window.sessionStorage.getItem(PASSWORD_CHANGED_KEY) === "1"
}

export function getPasswordChangedServerSnapshot() {
  return false
}

export function markPasswordChanged() {
  if (typeof window === "undefined") return
  window.sessionStorage.setItem(PASSWORD_CHANGED_KEY, "1")
  emit()
}

export function clearPasswordChanged() {
  if (typeof window === "undefined") return
  window.sessionStorage.removeItem(PASSWORD_CHANGED_KEY)
  emit()
}
