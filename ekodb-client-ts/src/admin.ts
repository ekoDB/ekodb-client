/** API-key administration. Import from @ekodb/ekodb-client/admin. */
import { EkoDBClient, type ClientConfig } from "./client";
import { MIN_LEGACY_SERVER_VERSION_FOR_PERMISSION_EDITS } from "./admin-version";
export {
  MIN_SERVER_VERSION_FOR_PERMISSION_EDITS,
  MIN_LEGACY_SERVER_VERSION_FOR_PERMISSION_EDITS,
} from "./admin-version";

const permissionEditRequirement =
  "Permission updates need a newer ekoDB server because earlier servers remove a grant's field restrictions when it is updated";

function releaseParts(value: unknown): number[] | undefined {
  if (typeof value !== "string") return undefined;
  const match =
    /^(0|[1-9][0-9]*)\.(0|[1-9][0-9]*)\.(0|[1-9][0-9]*)(?:\+[0-9A-Za-z-]+(?:\.[0-9A-Za-z-]+)*)?$/.exec(
      value,
    );
  if (!match) return undefined;
  const parts = match.slice(1, 4).map(Number);
  return parts.every(Number.isSafeInteger) ? parts : undefined;
}

export type AdminClientConfig = Pick<ClientConfig, "baseURL" | "timeout"> & {
  /** The admin API key. An admin client takes no token source. */
  apiKey: string;
};
export type ApiKeyAction = "read" | "write";
/** The one right a function grant carries. */
export type FunctionAction = "call";
/** The longest function grant pattern the server accepts, in bytes. */
export const MAX_FUNCTION_PATTERN_BYTES = 256;
export interface CollectionPermissions {
  read: boolean;
  write: boolean;
  select_fields?: string[] | null;
  exclude_fields?: string[] | null;
  writable_fields?: string[] | null;
  [field: string]: unknown;
}
export interface KvPermission {
  prefix: string;
  read: boolean;
  write: boolean;
  [field: string]: unknown;
}
export interface KvGrant {
  prefix?: string;
  read: boolean;
  write: boolean;
  [field: string]: unknown;
}
/**
 * A stored-function call grant: `pattern` is a function label, a label prefix
 * ending in one `*`, or `*`. Holding the grant is the right to call.
 */
export interface FunctionPermission {
  pattern: string;
  [field: string]: unknown;
}
interface PermissionSet {
  is_admin: boolean;
  collection_permissions: { [collection: string]: CollectionPermissions };
  [field: string]: unknown;
}
export interface ApiKeyPermissions extends PermissionSet {
  kv_permissions: KvPermission[];
  /** Empty when the key holds none, and when the server predates function grants. */
  function_permissions: FunctionPermission[];
}
/** Contains a secret key; store securely and never log the returned object. */
export interface ApiKey extends PermissionSet {
  kv_permissions?: KvPermission[] | null;
  /**
   * Absent or null when the response carries none. Registration echoes the
   * request map and key listings return grants; both read as grants sorted by
   * pattern, and a pattern registered with no rights grants nothing.
   */
  function_permissions?: FunctionPermission[] | null;
  /** Absent on legacy server responses. Never derive this from the secret. */
  id?: string;
  key: string;
  label?: string | null;
  description?: string | null;
  created_at?: number | null;
  expires_at?: number | null;
  ripple_warning?: string;
}
export interface CreateApiKeyRequest {
  label?: string;
  description?: string;
  is_admin?: boolean;
  /** Registration accepts action arrays, not field restrictions. */
  collection_permissions?: { [collection: string]: ApiKeyAction[] };
  /**
   * Stored-function call grants: a function label, a label prefix ending in one
   * `*`, or `*`, each with `["call"]`. A pattern given `[]` grants nothing.
   * Omitted from the request when absent or empty.
   */
  function_permissions?: { [pattern: string]: FunctionAction[] };
}
export interface PutApiKeyCollectionPermissionsRequest {
  key_id: string;
  collection: string;
  read: boolean;
  write: boolean;
  select_fields?: string[] | null | undefined;
  exclude_fields?: string[] | null | undefined;
  writable_fields?: string[] | null | undefined;
}
export interface PatchApiKeyCollectionPermissionsRequest {
  key_id: string;
  collection: string;
  read?: boolean;
  write?: boolean;
  /** Omitted/undefined keeps; null clears; an array (including []) replaces. */
  select_fields?: string[] | null | undefined;
  exclude_fields?: string[] | null | undefined;
  writable_fields?: string[] | null | undefined;
}
export type UpdateApiKeyCollectionPermissionsRequest =
  PutApiKeyCollectionPermissionsRequest;
export interface LegacyUpdateApiKeyCollectionPermissionsRequest {
  api_key: string;
  collection: string;
  read: boolean;
  write: boolean;
  select_fields?: string[] | null | undefined;
  exclude_fields?: string[] | null | undefined;
  writable_fields?: string[] | null | undefined;
}
export interface PutApiKeyKvPermissionsRequest {
  key_id: string;
  prefix: string;
  read: boolean;
  write: boolean;
}
export interface PatchApiKeyKvPermissionsRequest {
  key_id: string;
  prefix: string;
  read?: boolean;
  write?: boolean;
}
export interface PermissionChange<T> {
  before: T | null;
  after: T | null;
  [field: string]: unknown;
}
export type CollectionPermissionChange =
  PermissionChange<CollectionPermissions>;
export type KvPermissionChange = PermissionChange<KvGrant>;
export type FunctionPermissionChange = PermissionChange<FunctionPermission>;

function invalid(): never {
  throw new Error("Invalid admin response");
}
function object(value: unknown): value is { [field: string]: unknown } {
  return value !== null && typeof value === "object" && !Array.isArray(value);
}
const limitFields = [
  "select_fields",
  "exclude_fields",
  "writable_fields",
] as const;
function permissions(value: unknown): CollectionPermissions {
  if (Array.isArray(value)) {
    if (!value.every((action) => action === "read" || action === "write"))
      invalid();
    return { read: value.includes("read"), write: value.includes("write") };
  }
  if (
    !object(value) ||
    typeof value.read !== "boolean" ||
    typeof value.write !== "boolean"
  )
    invalid();
  for (const field of limitFields) {
    const restriction = value[field];
    if (
      restriction !== undefined &&
      restriction !== null &&
      (!Array.isArray(restriction) ||
        !restriction.every((item) => typeof item === "string"))
    )
      invalid();
  }
  return { ...value } as CollectionPermissions;
}
function kvGrant(value: unknown, requirePrefix = false): KvGrant {
  if (
    !object(value) ||
    typeof value.read !== "boolean" ||
    typeof value.write !== "boolean" ||
    (requirePrefix && (typeof value.prefix !== "string" || !value.prefix)) ||
    (value.prefix !== undefined && typeof value.prefix !== "string")
  )
    invalid();
  return { ...value } as KvGrant;
}
function functionGrant(value: unknown): FunctionPermission {
  if (!object(value) || typeof value.pattern !== "string" || !value.pattern)
    invalid();
  return { ...value } as FunctionPermission;
}
/**
 * Unicode code-point order, which is the UTF-8 byte order Rust and Go sort by.
 * The default string comparison orders UTF-16 code units instead, and puts a
 * character outside the Basic Multilingual Plane before U+E000..U+FFFF.
 */
function byCodePoint(a: string, b: string): number {
  const x = Array.from(a);
  const y = Array.from(b);
  for (let i = 0; i < Math.min(x.length, y.length); i++) {
    const difference = (x[i].codePointAt(0) ?? 0) - (y[i].codePointAt(0) ?? 0);
    if (difference !== 0) return difference;
  }
  return x.length - y.length;
}
/**
 * Reads the grants list, or the registration map `pattern -> ["call"]`. An
 * empty pattern is refused in either form, and both forms read as grants
 * sorted by pattern in code-point order.
 */
function functionGrants(value: unknown): FunctionPermission[] {
  if (Array.isArray(value))
    return value
      .map(functionGrant)
      .sort((a, b) => byCodePoint(a.pattern, b.pattern));
  if (!object(value)) invalid();
  return Object.entries(value)
    .filter(([pattern, rights]) => {
      if (
        !pattern ||
        !Array.isArray(rights) ||
        !rights.every((right) => right === "call")
      )
        invalid();
      return rights.length > 0;
    })
    .map(([pattern]) => pattern)
    .sort(byCodePoint)
    .map((pattern) => ({ pattern }));
}
function parsePermissions(value: unknown, modern = false): ApiKeyPermissions {
  if (!object(value)) invalid();
  const admin = modern ? value.admin : value.is_admin;
  const collections = modern ? value.collections : value.collection_permissions;
  const kv = modern ? value.kv : value.kv_permissions;
  const functions = modern ? value.functions : value.function_permissions;
  if (typeof admin !== "boolean" || !object(collections)) invalid();
  if ((modern || (kv !== undefined && kv !== null)) && !Array.isArray(kv))
    invalid();
  return {
    ...value,
    is_admin: admin,
    collection_permissions: Object.fromEntries(
      Object.entries(collections).map(([name, grant]) => [
        name,
        permissions(grant),
      ]),
    ),
    kv_permissions: Array.isArray(kv)
      ? kv.map((grant) => kvGrant(grant, true) as KvPermission)
      : [],
    function_permissions:
      functions === undefined || functions === null
        ? []
        : functionGrants(functions),
  };
}
function parseKey(value: unknown): ApiKey {
  const result = parsePermissions(value) as ApiKey;
  if (object(value) && value.kv_permissions === null)
    result.kv_permissions = null;
  else if (object(value) && value.kv_permissions === undefined)
    delete result.kv_permissions;
  if (object(value) && value.function_permissions === null)
    result.function_permissions = null;
  else if (object(value) && value.function_permissions === undefined)
    delete result.function_permissions;
  if (typeof result.key !== "string" || !result.key) invalid();
  if (
    result.id !== undefined &&
    (typeof result.id !== "string" || !/^[0-9a-f]{32}$/.test(result.id))
  )
    invalid();
  if (
    result.ripple_warning !== undefined &&
    typeof result.ripple_warning !== "string"
  )
    invalid();
  for (const field of ["label", "description"]) {
    if (
      result[field] !== undefined &&
      result[field] !== null &&
      typeof result[field] !== "string"
    )
      invalid();
  }
  for (const field of ["created_at", "expires_at"]) {
    if (
      result[field] !== undefined &&
      result[field] !== null &&
      !Number.isSafeInteger(result[field])
    )
      invalid();
  }
  return result as ApiKey;
}
function change<T>(
  value: unknown,
  parse: (entry: unknown) => T,
): PermissionChange<T> {
  if (!object(value) || !("before" in value) || !("after" in value)) invalid();
  return {
    ...value,
    before: value.before === null ? null : parse(value.before),
    after: value.after === null ? null : parse(value.after),
  };
}
function segment(value: unknown): string {
  if (
    typeof value !== "string" ||
    !value.length ||
    value === "." ||
    value === ".." ||
    /[\p{Cc}\u00ad\u061c\u180e\u200b-\u200f\u2028-\u202e\u2060-\u2064\u2066-\u2069\ufeff]/u.test(
      value,
    )
  )
    throw new Error("Invalid permission resource name");
  return encodedPermissionValue(value);
}
function encodedPermissionValue(value: unknown): string {
  if (typeof value !== "string")
    throw new Error("Invalid permission resource name");
  try {
    return encodeURIComponent(value).replace(
      /[!'()*]/g,
      (character) => `%${character.charCodeAt(0).toString(16).toUpperCase()}`,
    );
  } catch {
    throw new Error("Invalid permission resource name");
  }
}
/**
 * The pattern rules the server enforces, checked before any request: a label,
 * a label prefix ending in one `*`, or `*`; non-empty, at most
 * MAX_FUNCTION_PATTERN_BYTES bytes, no control or invisible formatting
 * character, and `*` nowhere but last.
 */
function functionPattern(value: unknown): string {
  if (
    typeof value !== "string" ||
    new TextEncoder().encode(value).length > MAX_FUNCTION_PATTERN_BYTES ||
    (value.endsWith("*") ? value.slice(0, -1) : value).includes("*")
  )
    throw new Error("Invalid function pattern");
  try {
    return segment(value);
  } catch {
    throw new Error("Invalid function pattern");
  }
}
function resource(keyId: string): string {
  if (
    typeof keyId !== "string" ||
    (keyId !== "me" && !/^[0-9a-f]{32}$/.test(keyId))
  )
    throw new Error("A key id or me is required; never pass a key value");
  return `/api/auth/keys/${keyId}/permissions`;
}
function editBody(
  request: unknown,
  facet: "collections" | "kv",
  patch: boolean,
  legacy = false,
): { [field: string]: unknown } {
  const noun = facet === "collections" ? "collection" : "prefix";
  const error =
    facet === "collections"
      ? "Invalid collection permission update"
      : "Invalid KV permission update";
  if (!object(request)) throw new Error(error);
  const idField = legacy ? "api_key" : "key_id";
  if (legacy) {
    if (typeof request.api_key !== "string" || !request.api_key.trim())
      throw new Error(error);
  } else resource(request.key_id as string);
  try {
    if (
      legacy &&
      (typeof request[noun] !== "string" || !(request[noun] as string).trim())
    )
      throw new Error(error);
    segment(request[noun]);
  } catch {
    throw new Error(error);
  }
  const allowed = [
    idField,
    noun,
    "read",
    "write",
    ...(facet === "collections" ? limitFields : []),
  ];
  if (!legacy && Object.keys(request).some((field) => !allowed.includes(field)))
    throw new Error(error);
  const body: { [field: string]: unknown } = {};
  for (const field of ["read", "write"] as const) {
    if (patch && !Object.prototype.hasOwnProperty.call(request, field))
      continue;
    if (request[field] === undefined && patch) continue;
    if (typeof request[field] !== "boolean") throw new Error(error);
    body[field] = request[field];
  }
  if (facet === "kv" && !patch && !body.read && !body.write)
    throw new Error(error);
  if (facet === "collections")
    for (const field of limitFields) {
      if (!Object.prototype.hasOwnProperty.call(request, field)) continue;
      const value = request[field];
      if (value === undefined) continue;
      if (
        value !== null &&
        (!Array.isArray(value) ||
          !Array.from(value).every(
            (item) => typeof item === "string" && item.trim().length > 0,
          ))
      )
        throw new Error(error);
      body[field] = value;
    }
  return body;
}

// Only this unexported adapter accesses the protected transport.
class AdminTransport extends EkoDBClient {
  protected override redactErrors = true;
  protected override originOnlyRefusals = true;
  async send<T>(
    method: string,
    path: string,
    body?: unknown,
    readDeleteResponse = false,
  ): Promise<T> {
    await this.getToken();
    return this.makeRequest<T>(method, path, body, 0, true, readDeleteResponse);
  }
  /**
   * Sends with no credential and no token exchange. The caller's key must be
   * in `body`. The request is sent once: it is never retried or replayed.
   */
  async sendUnauthenticated<T>(
    method: string,
    path: string,
    body?: unknown,
  ): Promise<T> {
    return this.makeRequest<T>(method, path, body, 0, true, false, true, true);
  }
}

/**
 * The registration body for `apiKey` and `request`, after the checks the
 * server's registration contract needs. Shared by the admin client and the
 * bootstrap registration so both send the same body.
 */
function registrationBody(
  apiKey: string,
  request: CreateApiKeyRequest,
): { [field: string]: unknown } {
  if (request.is_admin !== undefined && typeof request.is_admin !== "boolean")
    throw new Error("Invalid admin key request");
  const grants = request.collection_permissions ?? {};
  if (
    !object(grants) ||
    !Object.values(grants).every(
      (actions) =>
        Array.isArray(actions) &&
        // Array.from turns a hole into undefined; `every` alone skips holes.
        Array.from(actions).every(
          (action) => action === "read" || action === "write",
        ),
    )
  )
    throw new Error("Registration requires read/write action arrays");
  const functions = request.function_permissions;
  if (
    functions !== undefined &&
    (!object(functions) ||
      !Object.values(functions).every(
        (rights) =>
          Array.isArray(rights) &&
          Array.from(rights).every((right) => right === "call"),
      ))
  )
    throw new Error("Registration requires call action arrays");
  Object.keys(functions ?? {}).forEach(functionPattern);
  return {
    api_key: apiKey,
    label: request.label,
    description: request.description,
    is_admin: request.is_admin === true,
    collection_permissions: grants,
    ...(functions && Object.keys(functions).length
      ? { function_permissions: functions }
      : {}),
  };
}

/**
 * Refuses a base URL that is not an absolute http(s) URL with a host and no
 * embedded credentials. The message never echoes the value.
 */
function assertBootstrapBaseUrl(baseURL: unknown): void {
  let url: URL;
  try {
    url = new URL(typeof baseURL === "string" ? baseURL.trim() : "");
  } catch {
    throw new Error("A valid http or https base URL is required");
  }
  if (
    (url.protocol !== "http:" && url.protocol !== "https:") ||
    !url.host ||
    url.username ||
    url.password
  ) {
    throw new Error("A valid http or https base URL is required");
  }
}

/**
 * Registers a key with the bootstrap admin key, the one that works before any
 * admin key is registered. It takes the same request and returns the same
 * {@link ApiKey} as {@link EkoDBAdminClient.createApiKey}, but sends the
 * bootstrap key only in the body: there is no token exchange, no
 * Authorization header and no retry, so the registration is never replayed.
 * Use it once to create the first registered admin or service key. Any other
 * admin call needs a registered admin key and {@link EkoDBAdminClient}.
 *
 * Errors never include the bootstrap key or the response body.
 */
export async function registerBootstrapApiKey(
  config: AdminClientConfig,
  request: CreateApiKeyRequest = {},
): Promise<ApiKey> {
  // Refuse bad input before any request: `oneCredential` only rejects missing keys,
  // and a relative or non-http base URL would reach fetch as written.
  if (typeof config.apiKey !== "string" || config.apiKey.trim() === "") {
    throw new Error("A bootstrap API key is required");
  }
  assertBootstrapBaseUrl(config.baseURL);
  if (
    config.timeout !== undefined &&
    !(Number.isFinite(config.timeout) && config.timeout > 0)
  ) {
    throw new Error("timeout must be a positive finite number");
  }
  const transport = new AdminTransport({ ...config, shouldRetry: false });
  return parseKey(
    await transport.sendUnauthenticated(
      "POST",
      "/api/auth/register",
      registrationBody(config.apiKey, request),
    ),
  );
}

export class EkoDBAdminClient {
  private readonly transport: AdminTransport;
  private readonly apiKey: string;
  private serverVersion?: Promise<unknown>;
  private permissionRoutes?: Promise<boolean>;
  private probePermissions?: ApiKeyPermissions;

  constructor(config: AdminClientConfig) {
    this.apiKey = config.apiKey;
    this.transport = new AdminTransport({ ...config, shouldRetry: false });
  }
  /** Detect actual routes, including prerelease servers reporting an older version. */
  async usesKeyPermissionRoutes(): Promise<boolean> {
    if (!this.permissionRoutes) {
      this.permissionRoutes = (async () => {
        try {
          this.probePermissions = parsePermissions(
            await this.transport.send("GET", resource("me")),
            true,
          );
          return true;
        } catch (error) {
          if (
            error instanceof Error &&
            /^Admin request failed \(HTTP (404|405)\)$/.test(error.message)
          )
            return false;
          throw error;
        }
      })().catch((error) => {
        this.permissionRoutes = undefined;
        throw error;
      });
    }
    return this.permissionRoutes;
  }
  private async requireKeyPermissionRoutes(): Promise<void> {
    if (!(await this.usesKeyPermissionRoutes()))
      throw new Error(
        "This operation requires per-key permission routes (server 0.80.0)",
      );
  }
  private async requireLegacyPermissionEdits(): Promise<void> {
    const minimum = releaseParts(
      MIN_LEGACY_SERVER_VERSION_FOR_PERMISSION_EDITS,
    );
    if (!minimum) throw new Error(permissionEditRequirement);
    if (await this.usesKeyPermissionRoutes())
      throw new Error("Use key-id permission methods for this server");
    this.serverVersion ??= this.transport
      .send<unknown>("GET", "/api/health")
      .then((health) => {
        const version = object(health) ? health.version : undefined;
        if (!releaseParts(version)) throw new Error(permissionEditRequirement);
        return version;
      })
      .catch((error) => {
        this.serverVersion = undefined;
        throw error;
      });
    const current = releaseParts(await this.serverVersion);
    if (!current) throw new Error(permissionEditRequirement);
    for (let part = 0; part < minimum.length; part++) {
      if (current[part] > minimum[part]) return;
      if (current[part] < minimum[part])
        throw new Error(permissionEditRequirement);
    }
  }
  async createApiKey(request: CreateApiKeyRequest = {}): Promise<ApiKey> {
    return parseKey(
      await this.transport.send(
        "POST",
        "/api/auth/register",
        registrationBody(this.apiKey, request),
      ),
    );
  }
  async listApiKeys(): Promise<ApiKey[]> {
    const result = await this.transport.send<unknown>("GET", "/api/auth/keys");
    if (!Array.isArray(result)) invalid();
    return result.map(parseKey);
  }
  /** Prefer the server-generated id; legacy servers also accept a key value. */
  async revokeApiKey(keyIdOrValue: string): Promise<void> {
    if (!keyIdOrValue || typeof keyIdOrValue !== "string")
      throw new Error("An API key is required");
    let encoded: string;
    try {
      encoded = encodeURIComponent(keyIdOrValue);
    } catch {
      throw new Error("Invalid API key encoding");
    }
    await this.transport.send("DELETE", `/api/auth/keys/${encoded}`);
  }
  async getPermissions(): Promise<ApiKeyPermissions> {
    const first = !this.permissionRoutes;
    if (await this.usesKeyPermissionRoutes()) {
      if (first && this.probePermissions) return this.probePermissions;
      return parsePermissions(
        await this.transport.send("GET", resource("me")),
        true,
      );
    }
    return parsePermissions(
      await this.transport.send("GET", "/api/auth/permissions"),
    );
  }
  async getApiKeyPermissions(keyId: string): Promise<ApiKeyPermissions> {
    resource(keyId);
    if (keyId === "me") return this.getPermissions();
    await this.requireKeyPermissionRoutes();
    return parsePermissions(
      await this.transport.send("GET", resource(keyId)),
      true,
    );
  }
  async listApiKeyCollectionPermissions(
    keyId: string,
  ): Promise<{ [collection: string]: CollectionPermissions }> {
    const path = `${resource(keyId)}/collections`;
    await this.requireKeyPermissionRoutes();
    const result = await this.transport.send<unknown>("GET", path);
    if (!object(result)) invalid();
    return Object.fromEntries(
      Object.entries(result).map(([name, grant]) => [name, permissions(grant)]),
    );
  }
  async getApiKeyCollectionPermissions(
    keyId: string,
    collection: string,
  ): Promise<CollectionPermissions> {
    const path = `${resource(keyId)}/collections/${segment(collection)}`;
    await this.requireKeyPermissionRoutes();
    return permissions(await this.transport.send("GET", path));
  }
  async listApiKeyKvPermissions(
    keyId: string,
    prefix?: string,
  ): Promise<KvPermission[]> {
    let path = `${resource(keyId)}/kv`;
    if (prefix !== undefined)
      path += `?prefix=${encodedPermissionValue(prefix)}`;
    await this.requireKeyPermissionRoutes();
    const result = await this.transport.send<unknown>("GET", path);
    if (!Array.isArray(result)) invalid();
    return result.map((grant) => kvGrant(grant, true) as KvPermission);
  }
  async getApiKeyKvPermissions(
    keyId: string,
    prefix: string,
  ): Promise<KvGrant> {
    const path = `${resource(keyId)}/kv/${segment(prefix)}`;
    await this.requireKeyPermissionRoutes();
    return kvGrant(await this.transport.send("GET", path));
  }
  async listApiKeyFunctionPermissions(
    keyId: string,
  ): Promise<FunctionPermission[]> {
    const path = `${resource(keyId)}/functions`;
    await this.requireKeyPermissionRoutes();
    const result = await this.transport.send<unknown>("GET", path);
    if (!Array.isArray(result)) invalid();
    return result.map(functionGrant);
  }
  async getApiKeyFunctionPermissions(
    keyId: string,
    pattern: string,
  ): Promise<FunctionPermission> {
    const path = `${resource(keyId)}/functions/${functionPattern(pattern)}`;
    await this.requireKeyPermissionRoutes();
    return functionGrant(await this.transport.send("GET", path));
  }
  /** Gives the key the right to call the functions `pattern` covers. */
  async putApiKeyFunctionPermissions(
    keyId: string,
    pattern: string,
  ): Promise<FunctionPermissionChange> {
    const path = `${resource(keyId)}/functions/${functionPattern(pattern)}`;
    await this.requireKeyPermissionRoutes();
    return change(
      await this.transport.send("PUT", path, { call: true }),
      functionGrant,
    );
  }
  /** Removes the key's grant on exactly `pattern`. */
  async deleteApiKeyFunctionPermissions(
    keyId: string,
    pattern: string,
  ): Promise<FunctionPermissionChange> {
    const path = `${resource(keyId)}/functions/${functionPattern(pattern)}`;
    await this.requireKeyPermissionRoutes();
    return change(
      await this.transport.send("DELETE", path, undefined, true),
      functionGrant,
    );
  }
  async updateApiKeyCollectionPermissions(
    request: UpdateApiKeyCollectionPermissionsRequest,
  ): Promise<CollectionPermissionChange> {
    return this.patchApiKeyCollectionPermissions(request);
  }
  async putApiKeyCollectionPermissions(
    request: PutApiKeyCollectionPermissionsRequest,
  ): Promise<CollectionPermissionChange> {
    const body = editBody(request, "collections", false);
    const path = `${resource(request.key_id)}/collections/${segment(request.collection)}`;
    await this.requireKeyPermissionRoutes();
    return change(await this.transport.send("PUT", path, body), permissions);
  }
  async patchApiKeyCollectionPermissions(
    request: PatchApiKeyCollectionPermissionsRequest,
  ): Promise<CollectionPermissionChange> {
    const body = editBody(request, "collections", true);
    const path = `${resource(request.key_id)}/collections/${segment(request.collection)}`;
    await this.requireKeyPermissionRoutes();
    return change(await this.transport.send("PATCH", path, body), permissions);
  }
  async deleteApiKeyCollectionPermissions(
    keyId: string,
    collection: string,
  ): Promise<CollectionPermissionChange> {
    const path = `${resource(keyId)}/collections/${segment(collection)}`;
    await this.requireKeyPermissionRoutes();
    return change(
      await this.transport.send("DELETE", path, undefined, true),
      permissions,
    );
  }
  async putApiKeyKvPermissions(
    request: PutApiKeyKvPermissionsRequest,
  ): Promise<KvPermissionChange> {
    const body = editBody(request, "kv", false);
    const path = `${resource(request.key_id)}/kv/${segment(request.prefix)}`;
    await this.requireKeyPermissionRoutes();
    return change(await this.transport.send("PUT", path, body), kvGrant);
  }
  async patchApiKeyKvPermissions(
    request: PatchApiKeyKvPermissionsRequest,
  ): Promise<KvPermissionChange> {
    const body = editBody(request, "kv", true);
    const path = `${resource(request.key_id)}/kv/${segment(request.prefix)}`;
    await this.requireKeyPermissionRoutes();
    return change(await this.transport.send("PATCH", path, body), kvGrant);
  }
  async deleteApiKeyKvPermissions(
    keyId: string,
    prefix: string,
  ): Promise<KvPermissionChange> {
    const path = `${resource(keyId)}/kv/${segment(prefix)}`;
    await this.requireKeyPermissionRoutes();
    return change(
      await this.transport.send("DELETE", path, undefined, true),
      kvGrant,
    );
  }
  /** Only for detected legacy routes on servers >= 0.79.2. */
  async legacyUpdateApiKeyCollectionPermissions(
    request: LegacyUpdateApiKeyCollectionPermissionsRequest,
  ): Promise<ApiKey> {
    const body = editBody(request, "collections", false, true);
    await this.requireLegacyPermissionEdits();
    return parseKey(
      await this.transport.send("PUT", "/api/auth/permissions", {
        api_key: request.api_key,
        collection: request.collection,
        ...body,
      }),
    );
  }
}
