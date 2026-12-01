import { expect, test } from "bun:test"
import { healthLabel } from "./health"

test("healthy service is labelled online", () => {
  expect(healthLabel({ status: "ok", service: "gateway", version: "0.1.0" })).toBe(
    "gateway 0.1.0 online",
  )
})

test("unhealthy service keeps its state", () => {
  expect(healthLabel({ status: "degraded", service: "gateway", version: "0.1.0" })).toBe(
    "gateway degraded",
  )
})
