export const API_KEY_ENV = "EPOCHAL_API_KEY";

const RETRYABLE_STATUSES = new Set([408, 429, 500, 502, 503, 504, 520, 521, 522, 523, 524]);
const MAX_RETRY_AFTER_SECONDS = 86_400;

/** Base class of every error this SDK throws. */
export class EpochalError extends Error {
  override name = "EpochalError";

  /** Whether the same call may succeed if repeated. */
  get retryable(): boolean {
    return false;
  }
}

/** No API key was given and `EPOCHAL_API_KEY` is unset or empty. */
export class MissingApiKeyError extends EpochalError {
  override name = "MissingApiKeyError";

  constructor() {
    super(`no API key: pass apiKey or set ${API_KEY_ENV}`);
  }
}

/** An argument the API can't take, refused before any request. */
export class InvalidArgumentError extends EpochalError {
  override name = "InvalidArgumentError";
}

/** The request got no complete response: a connection failure or a timeout. The original error is
 * the `cause`. */
export class TransportError extends EpochalError {
  override name = "TransportError";
  readonly #retryable: boolean;

  constructor(message: string, options: { cause?: unknown; retryable?: boolean } = {}) {
    super(message, { cause: options.cause });
    this.#retryable = options.retryable ?? true;
  }

  override get retryable(): boolean {
    return this.#retryable;
  }
}

/** A successful response whose body did not match the documented shape. */
export class DecodeError extends EpochalError {
  override name = "DecodeError";
}

/** The API, or a proxy in front of it, refused the request. */
export class APIError extends EpochalError {
  override name = "APIError";
  /** The HTTP status. */
  readonly status: number;
  /** A stable machine-readable code such as `invalid_api_key` or `conflict`; `unknown` when the
   * body is not the API's error envelope. */
  readonly kind: string;
  /** What went wrong, in one sentence. */
  readonly apiMessage: string;
  /** Identifies the request in Epochal's logs, if the API assigned one. */
  readonly requestId: string | null;
  /** How long to wait before retrying, in milliseconds, from `Retry-After`, when the API says. */
  readonly retryAfterMs: number | null;
  /** For an out-of-order exec input, the `seq` the command expects next. */
  readonly nextSeq: number | null;

  constructor(
    status: number,
    kind: string,
    message: string,
    options: { requestId?: string | null; retryAfterMs?: number | null; nextSeq?: number | null } = {},
  ) {
    super(`${message} (HTTP ${status})`);
    this.status = status;
    this.kind = kind;
    this.apiMessage = message;
    this.requestId = options.requestId ?? null;
    this.retryAfterMs = options.retryAfterMs ?? null;
    this.nextSeq = options.nextSeq ?? null;
  }

  override get retryable(): boolean {
    return RETRYABLE_STATUSES.has(this.status);
  }

  /** The error a non-2xx response stands for, from its status, headers and body text. */
  static fromResponse(status: number, statusText: string, headers: Headers, body: string): APIError {
    let kind = "unknown";
    let message = statusText || "request failed";
    let requestId: unknown = null;
    let nextSeq: unknown = null;
    try {
      const error = (JSON.parse(body) as { error?: Record<string, unknown> }).error;
      if (error && typeof error === "object" && "type" in error && "message" in error) {
        kind = String(error.type);
        message = String(error.message);
        requestId = error.request_id;
        nextSeq = error.next_seq;
      }
    } catch {
      // Not the API's envelope, such as a proxy's HTML page.
    }
    return new APIError(status, kind, message, {
      requestId: typeof requestId === "string" ? requestId : null,
      retryAfterMs: retryAfterMs(headers.get("retry-after")),
      nextSeq: Number.isInteger(nextSeq) ? (nextSeq as number) : null,
    });
  }
}

const DECIMAL = /^[+-]?(?:\d+\.?\d*|\.\d+)(?:e[+-]?\d+)?$/i;
const INFINITE = /^\+?inf(?:inity)?$/i;

/** Only the delay-seconds form; a date would need the server's clock to be trusted. A delay past a
 * day is held to a day, which is past any retry budget anyway. */
function retryAfterMs(value: string | null): number | null {
  const text = value?.trim() ?? "";
  const seconds = INFINITE.test(text) ? Infinity : DECIMAL.test(text) ? Number(text) : NaN;
  if (!(seconds >= 0)) return null;
  return Math.min(seconds, MAX_RETRY_AFTER_SECONDS) * 1000;
}
