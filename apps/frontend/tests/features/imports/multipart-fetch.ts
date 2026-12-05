const BOUNDARY = "----spendly-vitest-boundary"

function escapeName(value: string) {
  return value.replace(/"/g, "%22")
}

export async function serialize(form: FormData) {
  const encoder = new TextEncoder()
  const chunks: Uint8Array[] = []

  for (const [name, value] of form.entries()) {
    if (typeof value === "string") {
      chunks.push(
        encoder.encode(
          `--${BOUNDARY}\r\nContent-Disposition: form-data; name="${escapeName(
            name
          )}"\r\n\r\n${value}\r\n`
        )
      )
      continue
    }

    const file = value as File
    chunks.push(
      encoder.encode(
        `--${BOUNDARY}\r\nContent-Disposition: form-data; name="${escapeName(
          name
        )}"; filename="${escapeName(file.name)}"\r\nContent-Type: ${
          file.type || "application/octet-stream"
        }\r\n\r\n`
      )
    )
    chunks.push(new Uint8Array(await file.arrayBuffer()))
    chunks.push(encoder.encode("\r\n"))
  }

  chunks.push(encoder.encode(`--${BOUNDARY}--\r\n`))
  const length = chunks.reduce((total, chunk) => total + chunk.byteLength, 0)
  const body = new Uint8Array(length)
  let offset = 0
  for (const chunk of chunks) {
    body.set(chunk, offset)
    offset += chunk.byteLength
  }

  return {
    body,
    contentType: `multipart/form-data; boundary=${BOUNDARY}`,
  }
}

export function installMultipartFetch() {
  if (typeof window === "undefined") return

  const original = globalThis.fetch.bind(globalThis)
  globalThis.fetch = async (input, init) => {
    const body = init?.body
    if (body instanceof FormData) {
      const serialized = await serialize(body)
      const headers = new Headers(init?.headers)
      headers.set("Content-Type", serialized.contentType)
      return original(input, {
        ...init,
        headers,
        body: serialized.body,
      })
    }
    return original(input, init)
  }
}
