import { fireEvent, render, screen, waitFor } from "@testing-library/react"
import { http, HttpResponse } from "msw"
import { describe, expect, it } from "vitest"

import { CapturePage } from "@/features/capture/ui/capture-page"

import { server } from "../../../mocks/server"

describe("given the capture page", () => {
  it("when it renders then it offers camera, gallery and upload areas", async () => {
    server.use(
      http.get("*/api/v1/categories", () =>
        HttpResponse.json({ items: [{ id: "cat-1", name: "Necesario" }] })
      )
    )

    render(<CapturePage />)

    expect(screen.getByText("Captura")).toBeInTheDocument()
    expect(
      screen.getByRole("button", { name: "Tomar foto" })
    ).toBeInTheDocument()
    expect(
      screen.getByRole("button", { name: "Elegir imágenes" })
    ).toBeInTheDocument()
  })

  it("when an image is chosen then it shows the review drafts", async () => {
    server.use(
      http.get("*/api/v1/categories", () =>
        HttpResponse.json({ items: [{ id: "cat-1", name: "Necesario" }] })
      ),
      http.post("*/api/v1/captures", () =>
        HttpResponse.json({
          capture_id: "capture-1",
          model: "fake",
          elapsed_ms: 10,
          drafts: [
            {
              type: "expense",
              amount: "145.90",
              date: "2026-12-06",
              merchant: "Oxxo",
              note: null,
              category_name: "Necesario",
              category_id: "cat-1",
              confidence: { amount: 90, date: 95, merchant: 80 },
              needs_review: false,
              issues: [],
            },
          ],
        })
      )
    )

    render(<CapturePage />)
    const input = screen.getByLabelText("Elegir imágenes")
    const file = new File(["fake"], "shot.png", { type: "image/png" })
    fireEvent.change(input, { target: { files: [file] } })

    expect(
      await screen.findByText("Revisa antes de guardar")
    ).toBeInTheDocument()
    expect(screen.getByDisplayValue("145.90")).toBeInTheDocument()
    expect(
      screen.getByRole("button", { name: "Guardar 1 movimiento" })
    ).toBeInTheDocument()
  })
  it("when several images are chosen then drafts from all of them are reviewed and saved per capture", async () => {
    let extractions = 0
    const committed: string[] = []
    server.use(
      http.get("*/api/v1/categories", () =>
        HttpResponse.json({ items: [{ id: "cat-1", name: "Necesario" }] })
      ),
      http.post("*/api/v1/captures", () => {
        extractions += 1
        return HttpResponse.json({
          capture_id: `capture-${extractions}`,
          model: "fake",
          elapsed_ms: 5,
          drafts: [
            {
              type: "expense",
              amount: `${extractions}00.00`,
              date: "2026-12-06",
              merchant: `Comercio ${extractions}`,
              note: null,
              category_name: "Necesario",
              category_id: "cat-1",
              confidence: { amount: 90, date: 95, merchant: 80 },
              needs_review: false,
              issues: [],
            },
          ],
        })
      }),
      http.post("*/api/v1/captures/:id/commit", ({ params }) => {
        committed.push(String(params.id))
        return HttpResponse.json({
          created: [{ index: 0, transaction_id: `tx-${params.id}` }],
          rejected: [],
        })
      })
    )

    render(<CapturePage />)
    const input = screen.getByLabelText("Elegir imágenes")
    fireEvent.change(input, {
      target: {
        files: [
          new File(["a"], "a.png", { type: "image/png" }),
          new File(["b"], "b.png", { type: "image/png" }),
        ],
      },
    })

    expect(await screen.findByDisplayValue("100.00")).toBeInTheDocument()
    expect(await screen.findByDisplayValue("200.00")).toBeInTheDocument()
    expect(
      screen.getByRole("button", { name: "Guardar 2 movimientos" })
    ).toBeInTheDocument()

    fireEvent.click(screen.getByRole("button", { name: "Guardar 2 movimientos" }))

    await waitFor(() => {
      expect(committed).toEqual(["capture-1", "capture-2"])
    })
    await waitFor(() => {
      expect(
        screen.queryByText("Revisa antes de guardar")
      ).not.toBeInTheDocument()
    })
  })

})
