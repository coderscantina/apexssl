/**
 * The JSON API of docs/decisions/0005: REST resources under `/api/v1`. Request and response types
 * come from the Rust protocol crate: resource modules in this folder import them from
 * `@/generated/*` and pass them to the client, so no shape is written twice.
 */

import type { ErrorCode, ErrorDetail } from '@/generated'

/** The `error` member of every refusal. An answer that is not the API's own has the code `unknown`. */
export type ApiErrorBody = Omit<ErrorDetail, 'code'> & { code: ErrorCode | 'unknown' }

/** A proxy's HTML error page can be arbitrarily large; keep enough to identify it. */
const MAX_ERROR_TEXT = 500

/** Marks a request as the app's own, which the server requires for browser writes. */
const REQUEST_MARKER = { 'x-apexssl-request': '1' }

/** Every non-2xx answer. Screens branch on `code`, never on `message`. */
export class ApiError extends Error {
  constructor(
    readonly status: number,
    readonly body: ApiErrorBody
  ) {
    super(body.message)
    this.name = 'ApiError'
  }

  get code() {
    return this.body.code
  }
}

/** The request never got an answer: offline, DNS, refused connection. */
export class NetworkError extends Error {
  constructor(cause: unknown) {
    super('Network request failed', { cause })
    this.name = 'NetworkError'
  }
}

type FetchLike = (input: string, init: RequestInit) => Promise<Response>

export type QueryParams = Record<string, string | number | boolean | undefined>

export interface RequestOptions {
  query?: QueryParams
  /** Sent as JSON. */
  body?: unknown
  /** Sent as is with this media type instead of a JSON body, e.g. a CSV file. */
  raw?: { type: string; data: string }
  signal?: AbortSignal
}

// The code is the server's, from the generated `ErrorCode`: only its type is checked here.
const isErrorEnvelope = (value: unknown): value is { error: ApiErrorBody } => {
  if (typeof value !== 'object' || value === null || !('error' in value)) return false
  const { error } = value
  return (
    typeof error === 'object' &&
    error !== null &&
    'code' in error &&
    typeof error.code === 'string' &&
    'message' in error &&
    typeof error.message === 'string'
  )
}

/** An answer that is not the API's own, such as a proxy page, gets the code `unknown`. */
async function errorBody(response: Response): Promise<ApiErrorBody> {
  const text = await response.text().catch(() => '')
  try {
    const parsed: unknown = JSON.parse(text)
    if (isErrorEnvelope(parsed)) return parsed.error
  } catch {
    // Not JSON.
  }
  return { code: 'unknown', message: text.slice(0, MAX_ERROR_TEXT) || `HTTP ${response.status}` }
}

function queryString(query: QueryParams = {}): string {
  const params = new URLSearchParams()
  for (const [key, value] of Object.entries(query)) {
    if (value !== undefined) params.set(key, String(value))
  }
  return params.size > 0 ? `?${params}` : ''
}

/**
 * The one transport. Resources call it; pages and components never call `fetch`. The caller names
 * the response type: `api.request<Domain>('GET', '/domains/7')`.
 */
export class ApiClient {
  constructor(
    private readonly baseUrl = '/api/v1',
    private readonly send: FetchLike = (input, init) => fetch(input, init)
  ) {}

  async request<T>(
    method: 'GET' | 'POST' | 'PUT' | 'PATCH' | 'DELETE',
    path: string,
    { query, body, raw, signal }: RequestOptions = {}
  ): Promise<T> {
    let response: Response
    try {
      response = await this.send(`${this.baseUrl}${path}${queryString(query)}`, {
        method,
        signal,
        credentials: 'same-origin',
        headers: {
          Accept: 'application/json',
          ...REQUEST_MARKER,
          ...(raw ? { 'Content-Type': raw.type } : body === undefined ? {} : { 'Content-Type': 'application/json' }),
        },
        body: raw ? raw.data : body === undefined ? undefined : JSON.stringify(body),
      })
    } catch (error) {
      // An abort is the caller's own decision, not a network failure.
      if (error instanceof DOMException && error.name === 'AbortError') throw error
      throw new NetworkError(error)
    }

    if (!response.ok) throw new ApiError(response.status, await errorBody(response))
    if (response.status === 204) return undefined as T
    // The server is the type's source: `T` is generated from its protocol types.
    return (await response.json()) as T
  }
}
