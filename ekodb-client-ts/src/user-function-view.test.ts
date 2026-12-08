import {
  afterEach,
  beforeEach,
  describe,
  expect,
  expectTypeOf,
  it,
  vi,
} from "vitest";
import { readFileSync } from "node:fs";
import { resolve } from "node:path";
import { EkoDBClient } from "./client";
import type { FunctionStageConfig, UserFunction } from "./functions";

interface ViewFixture {
  discovery_view: Record<string, unknown>;
  full_definition: Record<string, unknown>;
  empty_stage_list: Record<string, unknown>;
}

const fixture = JSON.parse(
  readFileSync(
    resolve(__dirname, "../../test-fixtures/user-function-view-contract.json"),
    "utf8",
  ),
) as ViewFixture;

const request = vi.fn<typeof fetch>();
const base = "https://example.test";

function response(body: unknown, status = 200) {
  return new Response(JSON.stringify(body), {
    status,
    headers: { "Content-Type": "application/json" },
  });
}

function sdk() {
  return new EkoDBClient({
    baseURL: base,
    apiKey: "synthetic-api-key-0123456789-abcdef",
    shouldRetry: false,
  });
}

function sentBody(): Record<string, unknown> {
  const calls = request.mock.calls;
  const [, options] = calls[calls.length - 1];
  return JSON.parse(String(options?.body));
}

beforeEach(() => {
  request.mockReset();
  vi.stubGlobal("fetch", request);
});

afterEach(() => {
  vi.restoreAllMocks();
  vi.unstubAllGlobals();
});

describe("read-only discovery views omit functions", () => {
  it("getUserFunction keeps an omitted stage list undefined, not empty", async () => {
    request.mockResolvedValueOnce(response({ token: "synthetic-jwt" }));
    request.mockResolvedValueOnce(response(fixture.discovery_view));

    const read = await sdk().getUserFunction("orders_lookup");

    expect(read.label).toBe("orders_lookup");
    expect(read.http_path).toBe("/orders/:id");
    expect(read.functions).toBeUndefined();
    expect("functions" in read).toBe(false);
  });

  it("listUserFunctions accepts a discovery view without functions", async () => {
    request.mockResolvedValueOnce(response({ token: "synthetic-jwt" }));
    request.mockResolvedValueOnce(response([fixture.discovery_view]));

    const listed = await sdk().listUserFunctions();

    expect(listed).toHaveLength(1);
    expect(listed[0].functions).toBeUndefined();
  });

  it("keeps a full definition's stage list", async () => {
    request.mockResolvedValueOnce(response({ token: "synthetic-jwt" }));
    request.mockResolvedValueOnce(response(fixture.full_definition));

    const read = await sdk().getUserFunction("orders_lookup");

    expect(read.functions).toEqual(fixture.full_definition.functions);
  });

  it("keeps an explicitly empty stage list as an empty array", async () => {
    request.mockResolvedValueOnce(response({ token: "synthetic-jwt" }));
    request.mockResolvedValueOnce(response(fixture.empty_stage_list));

    const read = await sdk().getUserFunction("orders_noop");

    expect(read.functions).toEqual([]);
  });

  it("types functions as optional so a discovery view type-checks", () => {
    const view: UserFunction = {
      label: "orders_view",
      name: "Orders view",
      parameters: {},
    };
    expect(view.functions).toBeUndefined();
    expectTypeOf<UserFunction["functions"]>().toEqualTypeOf<
      FunctionStageConfig[] | undefined
    >();
  });

  it("refuses a save or update with no stage list before any request is sent", async () => {
    const definition: UserFunction = {
      label: "orders_lookup",
      name: "Orders lookup",
      parameters: {},
    };
    const nullStages = {
      ...definition,
      functions: null,
    } as unknown as UserFunction;

    await expect(sdk().saveUserFunction(definition)).rejects.toThrow(
      /no stage list/,
    );
    await expect(sdk().saveFunction(definition)).rejects.toThrow(
      /no stage list/,
    );
    await expect(
      sdk().updateUserFunction("orders_lookup", definition),
    ).rejects.toThrow(/no stage list/);
    await expect(sdk().updateFunction("view-id", nullStages)).rejects.toThrow(
      /no stage list/,
    );

    expect(request).not.toHaveBeenCalled();
  });

  it("sends an explicitly empty stage list as an empty array on save", async () => {
    request.mockResolvedValueOnce(response({ token: "synthetic-jwt" }));
    request.mockResolvedValueOnce(
      response({ status: "success", id: "noop-id" }),
    );

    await sdk().saveUserFunction({
      label: "orders_noop",
      name: "No-op",
      parameters: {},
      functions: [],
    });

    expect(sentBody()).toHaveProperty("functions", []);
  });
});
