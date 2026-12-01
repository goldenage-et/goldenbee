import type { Health } from "@goldenbee/gateway-sdk"

export function healthLabel(health: Health): string {
  if (health.status === "ok") {
    return `${health.service} ${health.version} online`
  }
  return `${health.service} ${health.status}`
}
