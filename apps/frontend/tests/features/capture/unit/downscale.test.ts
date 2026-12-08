import { describe, expect, it } from "vitest"

import { downscaleImage } from "@/features/capture/domain/downscale"

describe("given the capture downscaler", () => {
  it("when the file is not an image then it returns it unchanged", async () => {
    const file = new File(["hola"], "nota.txt", { type: "text/plain" })
    const result = await downscaleImage(file)
    expect(result).toBe(file)
  })

  it("when the browser cannot decode images then it returns it unchanged", async () => {
    const file = new File(["fake"], "shot.png", { type: "image/png" })
    const result = await downscaleImage(file)
    expect(result).toBe(file)
  })
})
