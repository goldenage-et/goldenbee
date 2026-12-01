import { expect, test } from "bun:test"
import { GatewayClient } from "./index"

test("health reads the Gateway payload", async () => {
  const client = new GatewayClient({
    fetch: async () =>
      new Response(JSON.stringify({ status: "ok", service: "gateway", version: "0.1.0" }), {
        status: 200,
        headers: { "content-type": "application/json" },
      }),
  })

  await expect(client.health()).resolves.toEqual({
    status: "ok",
    service: "gateway",
    version: "0.1.0",
  })
})

test("health rejects a failed response", async () => {
  const client = new GatewayClient({
    fetch: async () => new Response("", { status: 503 }),
  })

  await expect(client.health()).rejects.toThrow("503")
})
