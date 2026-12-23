import { spawnSync } from "node:child_process";
import { resolve } from "node:path";
import { expect, it } from "vitest";

// The TypeScript and JavaScript samples of the SDK documents, as
// scripts/doc-snippets.py writes them to doc-snippets/, type-check against
// these sources. A sample that no longer matches a signature fails here with
// the compiler's message; the comment above the function it names is the
// document and line of the sample.
it("type-checks the code samples of the SDK documents against the sources", () => {
  const packageRoot = resolve(__dirname, "..");
  const result = spawnSync(
    process.execPath,
    [
      resolve(packageRoot, "node_modules/typescript/bin/tsc"),
      "-p",
      "tsconfig.doc-snippets.json",
      "--pretty",
      "false",
    ],
    { cwd: packageRoot, encoding: "utf8" },
  );

  expect(result.error).toBeUndefined();
  expect(`${result.stdout}${result.stderr}`).toBe("");
  expect(result.status).toBe(0);
}, 120_000);
