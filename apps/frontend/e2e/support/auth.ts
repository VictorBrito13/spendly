import { expect, type Page } from "@playwright/test"

export const E2E_PASSWORD = "spendly-e2e-password-1234"

export function uniqueEmail(prefix = "e2e"): string {
  const stamp = Date.now()
  const random = Math.random().toString(36).slice(2, 8)
  return `${prefix}+${stamp}-${random}@example.com`
}

/**
 * Registers a brand-new account through the real UI. The registration form
 * signs the user in automatically and lands on the Panel.
 */
export async function registerNewUser(page: Page): Promise<{
  email: string
  password: string
}> {
  const email = uniqueEmail()

  await page.goto("/register")
  await expect(
    page.getByRole("heading", { name: "Crear cuenta" })
  ).toBeVisible()

  await page.getByLabel("Correo electrónico").fill(email)
  await page.getByLabel("Contraseña", { exact: true }).fill(E2E_PASSWORD)
  await page.getByLabel("Repite la contraseña").fill(E2E_PASSWORD)
  await page.getByRole("button", { name: "Crear cuenta" }).click()

  await expect(page).toHaveURL("/")
  await expect(page.getByRole("heading", { name: "Panel" })).toBeVisible()

  return { email, password: E2E_PASSWORD }
}
