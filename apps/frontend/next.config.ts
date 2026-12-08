import os from "node:os"

import type { NextConfig } from "next"

// Allow devices on the local network (e.g. a phone) to load dev-time resources.
// Next blocks cross-origin dev requests unless the host is listed here.
function allowedDevOrigins(): string[] {
  const origins = new Set<string>(["localhost", "127.0.0.1"])
  for (const interfaces of Object.values(os.networkInterfaces())) {
    for (const info of interfaces ?? []) {
      if (info.family === "IPv4" && !info.internal) {
        origins.add(info.address)
      }
    }
  }
  for (const extra of (process.env.NEXT_ALLOWED_DEV_ORIGINS ?? "").split(",")) {
    const trimmed = extra.trim()
    if (trimmed) origins.add(trimmed)
  }
  return [...origins]
}

const nextConfig: NextConfig = {
  // Hosted under /pro-1 in production (single-domain path-prefix routing).
  // Empty in development so the app stays at the root.
  basePath: process.env.NEXT_PUBLIC_BASE_PATH ?? "",
  allowedDevOrigins: allowedDevOrigins(),
  cacheComponents: true,
  partialPrefetching: true,
  turbopack: {
    rules: {
      "*.css": {
        loaders: ["@tailwindcss/turbopack"],
        as: "*.css",
      },
    },
  },
  async headers() {
    return [
      {
        source: "/sw.js",
        headers: [
          {
            key: "Cache-Control",
            value: "no-cache, no-store, must-revalidate",
          },
          { key: "Service-Worker-Allowed", value: "/" },
        ],
      },
      {
        source: "/manifest.webmanifest",
        headers: [
          {
            key: "Content-Type",
            value: "application/manifest+json",
          },
        ],
      },
    ]
  },
  async rewrites() {
    const target = (
      process.env.NEXT_PUBLIC_API_URL ?? "http://localhost:8080"
    ).replace(/\/$/, "")
    return [
      {
        source: "/api/:path*",
        destination: `${target}/api/:path*`,
      },
    ]
  },
}

export default nextConfig
