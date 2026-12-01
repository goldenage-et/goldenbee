export type Health = {
  status: string
  service: string
  version: string
}

export type FetchLike = (input: RequestInfo | URL, init?: RequestInit) => Promise<Response>

export type ClientOptions = {
  baseUrl?: string
  fetch?: FetchLike
}

export class GatewayClient {
  readonly #baseUrl: string
  readonly #fetch: FetchLike

  constructor(options: ClientOptions = {}) {
    this.#baseUrl = options.baseUrl ?? ""
    this.#fetch = options.fetch ?? fetch
  }

  async health(): Promise<Health> {
    const response = await this.#fetch(`${this.#baseUrl}/health`)
    if (!response.ok) {
      throw new Error(`Gateway health failed with ${response.status}`)
    }
    return (await response.json()) as Health
  }
}
