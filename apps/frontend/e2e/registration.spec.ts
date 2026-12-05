import { expect, test } from "@playwright/test"

import { registerNewUser } from "./support/auth"

test.describe("registration", () => {
  test("registers a unique user and lands on the Panel", async ({ page }) => {
    const { email } = await registerNewUser(page)

    await expect(page.getByRole("heading", { name: "Panel" })).toBeVisible()

    await page.getByRole("button", { name: "Menú de usuario" }).click()
    await expect(page.getByText(email).first()).toBeVisible()
  })
})
