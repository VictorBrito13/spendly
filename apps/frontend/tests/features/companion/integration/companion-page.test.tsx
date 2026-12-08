import { render, screen } from "@testing-library/react"
import userEvent from "@testing-library/user-event"
import { http, HttpResponse } from "msw"
import { describe, expect, it } from "vitest"

import { CompanionPage } from "@/features/companion/ui/companion-page"

import { server } from "../../../mocks/server"

const conversation = {
  id: "22222222-2222-4222-8222-222222222222",
  title: "Viaje a Oaxaca",
  created_at: "2026-12-01T12:00:00Z",
  updated_at: "2026-12-01T12:00:00Z",
  message_count: 2,
}

const assistantMessage = {
  id: "33333333-3333-4333-8333-333333333333",
  role: "assistant",
  content: "Claro, te propongo esta meta para tu viaje.",
  proposals: [
    {
      kind: "goal",
      name: "Viaje a Oaxaca",
      target_amount: "12000",
      target_date: "2027-04-01",
      note: null,
    },
  ],
  created_at: "2026-12-01T12:00:00Z",
}

describe("given the companion page", () => {
  it("when a proposal is accepted then it creates the goal through the API", async () => {
    const accepted: unknown[] = []
    server.use(
      http.get("*/api/v1/companion/conversations", () =>
        HttpResponse.json({ items: [conversation] })
      ),
      http.get("*/api/v1/companion/conversations/:id/messages", () =>
        HttpResponse.json({ items: [assistantMessage] })
      ),
      http.post("*/api/v1/goals", async ({ request }) => {
        accepted.push(await request.json())
        return HttpResponse.json({ id: "goal-1" }, { status: 201 })
      })
    )

    render(<CompanionPage />)
    const user = userEvent.setup()

    expect(
      await screen.findByText("Claro, te propongo esta meta para tu viaje.")
    ).toBeInTheDocument()
    expect(screen.getAllByText("Viaje a Oaxaca").length).toBeGreaterThan(0)

    await user.click(screen.getByRole("button", { name: "Aceptar propuesta 1" }))

    expect((await screen.findAllByText("Guardado")).length).toBeGreaterThan(0)
    expect(accepted).toHaveLength(1)
    expect(accepted[0]).toMatchObject({
      name: "Viaje a Oaxaca",
      target_amount: "12000",
    })
  })

  it("when the assistant replies then markdown renders and the composer is a textarea", async () => {
    const markdownMessage = {
      id: "44444444-4444-4444-8444-444444444444",
      role: "assistant",
      content:
        "Te propongo **esta meta**:\n\n| Concepto | Monto |\n| --- | --- |\n| Vuelo | $10,000 |",
      proposals: [],
      created_at: "2026-12-01T12:00:00Z",
    }
    server.use(
      http.get("*/api/v1/companion/conversations", () =>
        HttpResponse.json({ items: [conversation] })
      ),
      http.get("*/api/v1/companion/conversations/:id/messages", () =>
        HttpResponse.json({ items: [markdownMessage] })
      )
    )

    render(<CompanionPage />)

    const bold = await screen.findByText("esta meta")
    expect(bold.tagName).toBe("STRONG")
    expect(screen.getByRole("table")).toBeInTheDocument()
    expect(
      screen.getByLabelText("Mensaje para el asistente").tagName
    ).toBe("TEXTAREA")
  })

  it("when there are no conversations then it shows the suggestions", async () => {
    server.use(
      http.get("*/api/v1/companion/conversations", () =>
        HttpResponse.json({ items: [] })
      )
    )

    render(<CompanionPage />)

    expect(
      await screen.findByText("Pregúntame sobre tus planes")
    ).toBeInTheDocument()
    expect(
      screen.getByRole("button", { name: "Nueva conversación" })
    ).toBeInTheDocument()
  })
})
