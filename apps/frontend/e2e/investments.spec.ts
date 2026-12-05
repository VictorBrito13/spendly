import { expect, test } from "@playwright/test"

import { registerNewUser } from "./support/auth"

test.describe("investments", () => {
  test("records a buy and renders the portfolio position", async ({ page }) => {
    await registerNewUser(page)

    await page.goto("/investments/new")
    await expect(
      page.getByRole("heading", { name: "Nueva operación" })
    ).toBeVisible()

    const asset = page.getByRole("combobox", { name: "Activo" })
    await asset.click()
    await asset.fill("BTC")
    await page.getByRole("option", { name: /BTC/ }).first().click()

    await page.getByLabel("Cantidad").fill("0.01")
    await page.getByLabel("Monto en pesos").fill("600")
    await page.getByLabel("Precio del activo (USD)").fill("60000")

    await page.getByRole("button", { name: "Guardar", exact: true }).click()

    await expect(page).toHaveURL(/\/investments$/)
    await expect(
      page.getByRole("heading", { name: "Inversiones" })
    ).toBeVisible()
    const positions = page.getByRole("tabpanel", { name: "Posiciones" })
    await expect(
      page.getByRole("tab", { name: "Posiciones" })
    ).toBeVisible()
    await expect(positions.getByText("BTC", { exact: true })).toBeVisible()
  })
})
