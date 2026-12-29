# Prompt-to-Backend benchmark

A reproducible harness that measures what it costs to turn a plain-language
prompt into a working backend, comparing two arms per scenario:

- **ekodb**: the backend built from ekoDB stored functions, with no extra
  services.
- **traditional**: a multi-service backend built the conventional way.

For each arm it records tokens, USD LLM cost, wall-clock time to a live backend,
and how many live assertions passed. It then converts the saving into platform
credits (Lovable, Bolt.new, Cursor) using the methodology below.

## Status: live drivers implemented, measured runs pending authorization

Slice 1 ships the parts that can be verified without a live model or database:

| Part                                           | Where                                           |
| ---------------------------------------------- | ----------------------------------------------- |
| Artifact schema                                | `schema/prompt_to_backend.schema.json`          |
| Credit math and dated, sourced rates           | `credits.py`, `assumptions/platform_rates.json` |
| Starter scenarios (four)                       | `scenarios/*.json`                              |
| Runner, with injected build and verify drivers | `runner.py`, `drivers.py`                       |
| Unit and contract tests                        | `tests/` (run by `make test-benchmarks`)        |

Slice 2 adds `LiveBuildDriver`, `LiveVerifyDriver`, a shared REST contract and
the CLI below. **No paid benchmark has been run or published.** Live execution
requires separate explicit model-spend and instance-write opt-ins. CI supplies
injected CLI/provider responses and stateful loopback HTTP doubles; test
artifacts use `evidence: "fixture"`.

## Running the tests

```bash
make test-benchmarks
```

This is standard-library Python with loopback HTTP doubles and no external
network or model calls. It is part of `make test` and the existing Rust CI job,
so the repository's fully offline CI container executes it too.

## Artifact

`run_benchmark` returns a dict that is validated against the schema before it is
returned. Every artifact carries:

- `schema_version`, `generated_at`, and `evidence` (`live` or `fixture`). Never
  publish a `fixture` artifact as a result.
- `ekodb_version`, `skills_version`, `model`, and the `llm_pricing` used to
  compute cost.
- `rates`: the platform rates and their `as_of` date.
- `methodology`: the formulas, written out in full.
- `scenarios[]`: for each arm, every run (status, tokens, cost, time,
  assertions) and a summary. Summaries are over successful runs only.

A failed run, including one with a failed or missing assertion, is recorded as
`status: "error"` with its message. Known token usage and spend are retained. It
is excluded from every average and median, and it is never counted as a pass.

## Methodology

**Tokens and cost.** Each run reports input and output tokens from the model
provider. Cost is `(input × input_price + output × output_price) / 1,000,000`,
with prices supplied by the operator and recorded in the artifact.

**Tokens saved.**
`tokens_saved_avg = mean(total tokens, traditional) − mean(total tokens, ekodb)`.

**Platform credits saved.** Each platform's credit is priced in dollars, so the
dollar saving is converted into that platform's units:

```
usd_saved_avg    = mean_usd(traditional) − mean_usd(ekodb)
credits_saved[P] = usd_saved_avg / usd_per_unit[P]
```

A negative saving is reported as negative. It is never clamped to zero.

This normalizes dollar savings using the advertised plan price per unit; it does
not assume that a platform actually passes through LLM spend. Real builder
platforms also bill for hosting, retries and their own orchestration, which this
formula does not model. Treat `credits_saved` as "the LLM spend the saving would
represent, priced at the platform's rate", not as a measured platform bill.

**Rates** (`assumptions/platform_rates.json`, verified 2026-12-29). Primary
pages were read directly. Numeric rates are unchanged; their verification and
applicable scope have been refreshed:

| Platform | Unit                 | USD per unit | Basis and primary sources                                                                                                                                                                                                                                                          |
| -------- | -------------------- | ------------ | ---------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| Lovable  | credit               | 0.25         | Monthly Pro: $25 / 100 credits. [Pricing](https://lovable.dev/pricing), [credits](https://docs.lovable.dev/introduction/credits-and-usage) (the old plans-and-credits URL redirects). Credits vary by action and plan; this is a plan-price equivalent.                            |
| Bolt.new | token                | 0.0000025    | Monthly Pro: $25 / 10M tokens. [Pricing](https://bolt.new/pricing) now loads directly; secondary summaries are no longer needed. Hosting and other included features are not separately valued.                                                                                    |
| Cursor   | USD-equivalent usage | 1.00         | [Pricing](https://cursor.com/pricing) redirects to Grok; [model pricing docs](https://cursor.com/docs/account/pricing) describe prepaid third-party models at API list price for individual Premium and above. This unit is our dollar normalization, not a vendor-defined credit. |

Cursor's former Pro allowance is not the basis for this conversion. The
conversion excludes subscriptions, included models, legacy plans and
Teams/Enterprise token fees. Lovable and Bolt equivalents likewise are not
measured bills, predicted credit consumption or measured token reductions on
those platforms. No benchmark arm runs Lovable, Bolt or Cursor.

Re-check the primary pages before every published refresh; record what was
actually read in each source's `retrieved`, `note` and `verification` fields.

## Scenarios

Four starter prompts, each with named assertions the verify driver must answer:
shopping cart, blog with binary uploads, multi-tenant AI SaaS, and an auth and
billing starter. The assertion ids are the contract between a scenario and its
verifier; a missing id counts as failed.

## Driver interface

`drivers.py` defines two protocols the runner depends on:

- `BuildDriver.build(scenario, arm) -> BuildOutcome(input_tokens, output_tokens)`
- `VerifyDriver.verify(scenario, arm) -> {assertion_id: passed}`

Wall-clock time is measured by the runner around both calls, using an injectable
clock. A driver never times itself, so every arm is timed the same way.

## Preview and authorization

From the repository root, preview every full prompt and the budget without
invoking a process, model, endpoint or artifact write:

```bash
python3 -m benchmarks.prompt_to_backend --config benchmarks/prompt_to_backend/live.example.json --dry-run
```

The example schedules eight builds (four scenarios, both arms, one run), with
80,000 input and 20,000 output tokens assumed per build: 640,000 input and
160,000 output tokens, or **$4.32** at $3/$15 per million tokens. These are
planning assumptions, not measurements. Sonnet 4.6 example rates were checked
2026-12-29 against the
[primary model table](https://platform.claude.com/docs/en/models/overview).
Recheck availability and rates before authorization. The agent budget threshold
is $2 per build ($16 aggregate); it is checked after responses and can
overshoot. Configure a provider-side spending limit for an actual cap.

Only after maintainer authorization, use a private configuration copy and run:

```bash
python3 -m benchmarks.prompt_to_backend --config /absolute/path/to/private-benchmark.json --execute --allow-paid-model-calls --allow-live-writes --output benchmarks/prompt_to_backend.json
```

Both opt-ins are required. Without `--execute`, the CLI defaults to dry-run.
Execution reports flushed progress on `stderr`: preflight, each numbered run's
start, and completion status, assertion count, elapsed seconds and USD cost
(`unknown` when usage is unavailable). `stdout` contains only the final artifact
path message; dry-run `stdout` remains JSON. Keep credentials out of
configuration and prompts. Set `ANTHROPIC_API_KEY` privately in the execution
environment. Configure the named eko CLI profile through its existing credential
store. Targets must be empty, owner-controlled disposable instances, with no
customer data.

## Live execution and refresh

Install existing eko and Claude Code CLIs and Docker Compose. Claude Code must
support bare mode, additional skill directories, JSON usage and budget flags;
see the [headless documentation](https://code.claude.com/docs/en/headless) and
[CLI reference](https://code.claude.com/docs/en/cli-reference). Bare mode
excludes ambient instructions, hooks and MCP servers. The eko arm explicitly
reads its fresh project skills and uses the existing eko CLI; the traditional
arm builds Node.js, PostgreSQL and MinIO. Both receive the same scenario prompt
and HTTP contract, followed by their recorded arm-specific instructions. No
custom provider client is implemented.

Preflight reads actual ekoDB health/version, installs the bundled skills with
`eko skills update --offline --scope project --agent claude-code`, and records
skills and agent versions. Each build has a fresh UUID namespace and workspace
outside this checkout. The eko arm exposes `/api/route/<namespace>`; the
traditional arm starts an independent Compose project at the configured loopback
port. One verifier seeds and tests all 19 named assertions across the four
scenarios. It stops only the run's registered Compose containers. Generated
workspaces, volumes and ekoDB resources remain for inspection; remove only those
recorded UUID projects/resources after review. Synthetic application credentials
and inspection routes in `http_contract.md` are for this disposable test only.

The example workspace root is `~/.cache/ekodb-prompt-to-backend`. Missing
directories are created individually with mode `0700`. Existing root, run and
workspace directories must be owned by the current user with mode `0700`;
symlinked components and non-sticky group/world-writable parents are refused.
Use a canonical path, including on systems with symlinked temporary directories.
Cleanup refuses symlinked or non-regular `compose.yaml` files and preserves the
registered project when these checks fail. Non-loopback targets require HTTPS;
model and profile identifiers cannot contain whitespace or control characters.

Schema **1.1** adds each run's exact `build_prompt`, provider `usage_metadata`
and named `assertion_results`. Each scenario's `prompt` contains its full shared
HTTP contract. Counts come from the CLI's provider envelope, never generated
result text. Raw uncached input, cache-read, cache-write and output counters are
preserved; total input sums its three categories. Cost normalizes every input
category at the supplied input price: a reproducible list-price equivalent, not
a cache-discounted invoice. Known usage survives unsuccessful builds and
verification failures. Timeouts or malformed usage can leave spend unknown
(`null`); they never invent a zero. Failed runs cannot enter success
comparisons.

Order is fixed: scenarios sorted by id, ekoDB then traditional. Timing includes
per-run skill installation, model orchestration and seed/assertions. It excludes
one-time preflight and post-timing container shutdown. ekoDB is pre-provisioned;
traditional service startup is timed. Docker caches and dependency downloads
affect wall time. These are backend construction measurements, not a comparison
of database provisioning from scratch, production readiness, or builder-platform
bills.

On a major server release, rerun offline tests, refresh dated platform and model
rates, prepare the new disposable target, and obtain explicit spend/write
authorization. Run the live command, inspect assertion results and errors, then
review the artifact before publishing. A nonzero run can leave a validated
partial artifact for diagnosis; it is not a fully verified successful benchmark.
Operational logs and generated backend workspaces stay outside the source repo.
