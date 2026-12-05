import { expect, test } from "@playwright/test"

import { registerNewUser } from "./support/auth"

test.describe("transactions", () => {
  test("creates an expense and shows it in the movement list", async ({
    page,
  }) => {
    await registerNewUser(page)

    const note = `Gasto E2E ${Date.now()}`
    await page.goto("/transactions/new")
    await expect(
      page.getByRole("heading", { name: "Nuevo movimiento" })
    ).toBeVisible()

    await page.getByLabel("Monto").fill("123.45")
    await page.getByLabel("Nota").fill(note)

    await page.getByRole("combobox", { name: "Categoría" }).click()
    await page.getByRole("option", { name: "Necesario" }).click()

    await page.getByRole("button", { name: "Guardar", exact: true }).click()

    await expect(page).toHaveURL(/\/transactions$/)
    await expect(page.getByRole("heading", { name: "Movimientos" })).toBeVisible()
    await expect(page.getByText(note)).toBeVisible()
  })
})
