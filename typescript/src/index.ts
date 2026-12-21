/**
 * Client for the Epochal API: web search and web fetch over the live web, and the time portal,
 * which holds web search, web fetch and sandboxes to a past instant, so nothing published or
 * crawled after it is used.
 *
 * ```ts
 * import { Epochal } from "@epochal-org/sdk";
 *
 * const client = new Epochal();
 * for (const hit of (await client.live().search("fed rate decision")).results) {
 *   console.log(hit.title, hit.url);
 * }
 * for (const hit of (await client.timePortal("2025-03-12").search("fed rate decision")).results) {
 *   console.log(hit.title, hit.url);
 * }
 * ```
 *
 * @packageDocumentation
 */
export {
  type ClientOptions,
  type CreateSandboxOptions,
  DEFAULT_BASE_URL,
  DEFAULT_MAX_RETRIES,
  DEFAULT_TIMEOUT_MS,
  Epochal,
  type ExecInput,
  type FetchOptions,
  Live,
  type LiveFetchOptions,
  type LiveSearchOptions,
  MAX_WAIT,
  type SearchOptions,
  type StartExecOptions,
  TimePortal,
} from "./client.js";
export type * from "./entities.js";
export { ENTITY_LAYOUTS } from "./entities.js";
export {
  APIError,
  DecodeError,
  EpochalError,
  InvalidArgumentError,
  MissingApiKeyError,
  TransportError,
} from "./errors.js";
export {
  CATEGORIES,
  type Category,
  type Document,
  type Entity,
  type ExecExit,
  type ExecFrame,
  type ExecOutput,
  type ExitReason,
  type FetchResponse,
  type FileList,
  type FileRange,
  type FileStat,
  type FileType,
  type Location,
  type Network,
  type PageError,
  type PageStatus,
  type SandboxApp,
  type SandboxFailure,
  type SandboxInfo,
  type SandboxList,
  type SandboxState,
  type SearchResponse,
  type SearchResult,
  type Stream,
  type TimePortalClock,
  typed,
} from "./types.js";
export { VERSION } from "./version.js";
export type { Bytes, Instant } from "./wire.js";
