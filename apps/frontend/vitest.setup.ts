import "@testing-library/jest-dom/vitest"

import { cleanup } from "@testing-library/react"
import { afterAll, afterEach, beforeAll } from "vitest"

import { clearSession } from "@/lib/session"

import { server } from "./tests/mocks/server"

const nativeFetch = globalThis.fetch

globalThis.fetch = (input: RequestInfo | URL, init?: RequestInit) => {
  const resolved =
    typeof input === "string" && input.startsWith("/")
      ? new URL(input, window.location.origin).toString()
      : input
  return nativeFetch(resolved, init)
}

if (!window.matchMedia) {
  Object.defineProperty(window, "matchMedia", {
    writable: true,
    value: (query: string) => ({
      matches: false,
      media: query,
      onchange: null,
      addEventListener: () => {},
      removeEventListener: () => {},
      addListener: () => {},
      removeListener: () => {},
      dispatchEvent: () => false,
    }),
  })
}

if (!window.PointerEvent) {
  class PointerEventPolyfill extends MouseEvent {
    pointerId = 1
    pointerType = "mouse"
    isPrimary = true
    width = 1
    height = 1
    pressure = 0
    tiltX = 0
    tiltY = 0
    twist = 0
    tangentialPressure = 0
    altitudeAngle = 0
    azimuthAngle = 0
  }
  Object.defineProperty(window, "PointerEvent", {
    writable: true,
    value: PointerEventPolyfill,
  })
}

if (!window.ResizeObserver) {
  class ResizeObserverPolyfill {
    observe() {}
    unobserve() {}
    disconnect() {}
  }
  Object.defineProperty(window, "ResizeObserver", {
    writable: true,
    value: ResizeObserverPolyfill,
  })
}

if (!Element.prototype.hasPointerCapture) {
  Element.prototype.hasPointerCapture = () => false
}
if (!Element.prototype.setPointerCapture) {
  Element.prototype.setPointerCapture = () => {}
}
if (!Element.prototype.releasePointerCapture) {
  Element.prototype.releasePointerCapture = () => {}
}
if (!Element.prototype.scrollIntoView) {
  Element.prototype.scrollIntoView = () => {}
}

beforeAll(() => {
  server.listen({ onUnhandledFrame: "error" })
})

afterEach(() => {
  cleanup()
  server.resetHandlers()
  clearSession()
  window.sessionStorage.clear()
})

afterAll(() => {
  server.close()
})
