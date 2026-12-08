import { render, screen } from "@testing-library/react"
import userEvent from "@testing-library/user-event"
import { http, HttpResponse } from "msw"
import { describe, expect, it } from "vitest"

import { GoalsPage } from "@/features/goals/ui/goals-page"

import { server } from "../../../mocks/server"

const goal = {
  id: "11111111-1111-4111-8111-111111111111",
  name: "Viaje a Oaxaca",
  target_amount: "12000",
  target_date: "2027-04-01",
  note: null,
  status: "active",
  created_at: "2026-12-01T12:00:00Z",
  updated_at: "2026-12-01T12:00:00Z",
  progress: {
    saved: "3500",
    remaining: "8500",
    ratio_bps: 2916,
    achieved: false,
  },
  pace: {
    months_left: 4,
    required_monthly: "2125.00",
    average_monthly: "875.00",
    on_track: false,
  },
  contributions_count: 2,
}

describe("given the goals page", () => {
  it("when goals exist then it shows progress and pace", async () => {
    server.use(
      http.get("*/api/v1/goals", () =>
        HttpResponse.json({ items: [goal] })
      )
    )

    render(<GoalsPage />)

    expect(await screen.findByText("Viaje a Oaxaca")).toBeInTheDocument()
    expect(screen.getByText("29%")).toBeInTheDocument()
    expect(screen.getByText(/vas atrasado/)).toBeInTheDocument()
    expect(screen.getByRole("button", { name: "Abonar" })).toBeInTheDocument()
  })

  it("when there are no goals then it shows the empty state", async () => {
    server.use(
      http.get("*/api/v1/goals", () => HttpResponse.json({ items: [] }))
    )

    render(<GoalsPage />)

    expect(await screen.findByText("Aún no tienes metas")).toBeInTheDocument()
  })

  it("when creating a goal then it posts the payload and reloads", async () => {
    const created: unknown[] = []
    server.use(
      http.get("*/api/v1/goals", () =>
        HttpResponse.json({ items: created.length ? [goal] : [] })
      ),
      http.post("*/api/v1/goals", async ({ request }) => {
        created.push(await request.json())
        return HttpResponse.json(goal, { status: 201 })
      })
    )

    render(<GoalsPage />)
    const user = userEvent.setup()

    await user.click(await screen.findByRole("button", { name: "Nueva meta" }))
    await user.type(screen.getByLabelText("Nombre"), "Viaje a Oaxaca")
    await user.type(screen.getByLabelText("Monto objetivo (MXN)"), "12000.00")
    await user.click(screen.getByRole("button", { name: "Crear meta" }))

    expect(await screen.findByText("Viaje a Oaxaca")).toBeInTheDocument()
    expect(created).toHaveLength(1)
    expect(created[0]).toMatchObject({
      name: "Viaje a Oaxaca",
      target_amount: "12000.00",
    })
  })
})
