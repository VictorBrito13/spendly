"use client";

import { useEffect } from "react";

/**
 * Registers the service worker in production builds. In development the SW is
 * skipped so hot reload and Turbopack output are never served from cache.
 */
export function PwaRegister() {
  useEffect(() => {
    if (!("serviceWorker" in navigator)) {
      return;
    }

    if (process.env.NODE_ENV !== "production") {
      return;
    }

    const register = () => {
      navigator.serviceWorker.register("/sw.js").catch((error) => {
        console.error("Service worker registration failed:", error);
      });
    };

    if (document.readyState === "complete") {
      register();
    } else {
      window.addEventListener("load", register);
    }

    return () => window.removeEventListener("load", register);
  }, []);

  return null;
}
