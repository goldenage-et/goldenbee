import { GatewayClient, type Health } from "@goldenbee/gateway-sdk"
import { useEffect, useState } from "react"
import { healthLabel } from "./lib/health"

const client = new GatewayClient()

export function App() {
  const [health, setHealth] = useState<Health | null>(null)
  const [error, setError] = useState<string | null>(null)

  useEffect(() => {
    let active = true

    async function load() {
      try {
        const next = await client.health()
        if (active) {
          setHealth(next)
        }
      } catch (cause) {
        if (active) {
          setError(cause instanceof Error ? cause.message : "health check failed")
        }
      }
    }

    void load()

    return () => {
      active = false
    }
  }, [])

  return (
    <main className="shell">
      <header className="header">
        <p className="kicker">Self-hosted agent workspace</p>
        <h1>Goldenbee</h1>
        <p className="lede">
          Channels, Chats, Threads and Agents. The Gateway is starting; the Worker and conversation
          surfaces arrive in Phase 0.
        </p>
      </header>

      <section className="panel" aria-live="polite">
        <div>
          <p className="label">Gateway</p>
          <p className="state">
            {error ? `offline: ${error}` : health ? healthLabel(health) : "checking"}
          </p>
        </div>
        <div>
          <p className="label">Phase</p>
          <p className="state">0 · walking skeleton</p>
        </div>
      </section>

      <footer className="footer">
        <span>Pre-alpha</span>
        <span>Apache-2.0</span>
      </footer>
    </main>
  )
}
