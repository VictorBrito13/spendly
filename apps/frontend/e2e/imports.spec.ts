import { expect, test } from "@playwright/test"

import { registerNewUser } from "./support/auth"

test.describe("imports", () => {
  test("imports a transactions CSV and reaches the confirmed summary", async ({
    page,
  }) => {
    await registerNewUser(page)

    await page.goto("/imports")
    await expect(page.getByRole("heading", { name: "Importar" })).toBeVisible()

    await page
      .locator('input[type="file"]')
      .setInputFiles("e2e/fixtures/sample-transactions.csv")

    await expect(
      page.getByRole("heading", { name: "Revisar importación" })
    ).toBeVisible({ timeout: 20_000 })

    await expect(page.getByText("Café importado E2E")).toBeVisible()
    await expect(page.getByText("Súper importado E2E")).toBeVisible()

    await page
      .getByRole("button", { name: "Confirmar importación" })
      .click()

    const dialog = page.getByRole("alertdialog")
    await expect(dialog).toBeVisible()
    await dialog
      .getByRole("button", { name: "Confirmar importación" })
      .click()

    await expect(page.getByText("Importación confirmada")).toBeVisible()
    await expect(
      page.getByText(/Se importaron [1-9]\d* movimientos/)
    ).toBeVisible()
  })
})
