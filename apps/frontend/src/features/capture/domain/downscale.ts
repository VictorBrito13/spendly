const MAX_EDGE = 1600
const QUALITY = 0.85
const SKIP_BELOW_BYTES = 1_500_000

/**
 * Resizes an image on the client before upload so OpenRouter payloads stay small.
 * Falls back to the original file when the browser cannot decode/resize it.
 */
export async function downscaleImage(
  file: File,
  maxEdge = MAX_EDGE,
  quality = QUALITY
): Promise<File> {
  if (!file.type.startsWith("image/")) return file
  if (typeof createImageBitmap !== "function") return file

  try {
    const bitmap = await createImageBitmap(file)
    const scale = Math.min(1, maxEdge / Math.max(bitmap.width, bitmap.height))
    if (scale >= 1 && file.size <= SKIP_BELOW_BYTES) {
      bitmap.close()
      return file
    }

    const canvas = document.createElement("canvas")
    canvas.width = Math.max(1, Math.round(bitmap.width * scale))
    canvas.height = Math.max(1, Math.round(bitmap.height * scale))
    const context = canvas.getContext("2d")
    if (!context) {
      bitmap.close()
      return file
    }
    context.drawImage(bitmap, 0, 0, canvas.width, canvas.height)
    bitmap.close()

    const blob = await new Promise<Blob | null>((resolve) => {
      canvas.toBlob(resolve, "image/jpeg", quality)
    })
    if (!blob) return file

    return new File([blob], "capture.jpg", { type: "image/jpeg" })
  } catch {
    return file
  }
}
