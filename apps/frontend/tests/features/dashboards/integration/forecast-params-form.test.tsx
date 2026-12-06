import { render, screen } from "@testing-library/react"
import userEvent from "@testing-library/user-event"
import { describe, expect, it, vi } from "vitest"

import { ForecastParamsForm } from "@/features/dashboards/ui/forecast-params-form"

const PARAMS = {
  planned_monthly_savings: "2000.00",
  conservative_haircut: "0.22",
  annual_change_volatiles: "0.31",
  annual_yield_stables: "0.66",
  is_default: false,
  updated_at: "2026-12-06T20:00:00Z",
}

describe("given the forecast params form", () => {
  it("when letters are typed then only numeric characters remain", async () => {
    const user = userEvent.setup()
    render(<ForecastParamsForm params={PARAMS} onSave={vi.fn()} />)

    const savings = screen.getByLabelText("Ahorro mensual planeado")
    await user.clear(savings)
    await user.type(savings, "12a3b.4c5")

    expect(savings).toHaveValue("123.45")
  })

  it("when reset is clicked then the last saved values return", async () => {
    const user = userEvent.setup()
    render(<ForecastParamsForm params={PARAMS} onSave={vi.fn()} />)

    const savings = screen.getByLabelText("Ahorro mensual planeado")
    await user.clear(savings)
    await user.type(savings, "999")

    await user.click(screen.getByRole("button", { name: "Restablecer" }))

    expect(savings).toHaveValue("2000")
    expect(screen.getByLabelText("Recorte conservador")).toHaveValue("22")
    expect(screen.getByLabelText("Cambio anual de volátiles")).toHaveValue("31")
    expect(screen.getByLabelText("Rendimiento anual de estables")).toHaveValue(
      "66"
    )
  })
})
