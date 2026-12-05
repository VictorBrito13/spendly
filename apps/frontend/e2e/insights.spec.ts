import { expect, test } from "@playwright/test"

import { registerNewUser } from "./support/auth"

test.describe("insights", () => {
  test("loads the KPI and forecast tabs", async ({ page }) => {
    await registerNewUser(page)

    await page.goto("/insights")
    await expect(page.getByRole("heading", { name: "Análisis" })).toBeVisible()

    const kpisTab = page.getByRole("tab", { name: "Indicadores" })
    await kpisTab.click()
    await expect(kpisTab).toHaveAttribute("aria-selected", "true")
    await expect(
      page
        .getByText("Sin indicadores disponibles")
        .or(page.getByText("Cada indicador incluye su definición"))
    ).toBeVisible()

    const forecastTab = page.getByRole("tab", { name: "Pronóstico" })
    await forecastTab.click()
    await expect(forecastTab).toHaveAttribute("aria-selected", "true")
    await expect(page.getByText("Parámetros")).toBeVisible()
  })
})
