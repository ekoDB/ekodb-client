# Prompt-to-Backend benchmark

A reproducible harness that measures what it costs to turn a plain-language
prompt into a working backend, comparing two arms per scenario:

- **ekodb**: the backend built from ekoDB stored functions, with no extra
  services.
- **traditional**: a multi-service backend built the conventional way.

For each arm it records tokens, USD LLM cost, wall-clock time to a live backend,
and how many live assertions passed. It then converts the saving into platform
credits (Lovable, Bolt.new, Cursor) using the methodology below.

## Status: Slice 1

Slice 1 ships the parts that can be verified without a live model or database:

| Part                                           | Where                                           |
| ---------------------------------------------- | ----------------------------------------------- |
| Artifact schema                                | `schema/prompt_to_backend.schema.json`          |
| Credit math and dated, sourced rates           | `credits.py`, `assumptions/platform_rates.json` |
| Starter scenarios (four)                       | `scenarios/*.json`                              |
| Runner, with injected build and verify drivers | `runner.py`, `drivers.py`                       |
| Unit and contract tests                        | `tests/` (run by `make test-benchmarks`)        |

**Not in Slice 1 (Slice 2):** the live drivers that call the `eko` CLI and MCP
server, the command-line entry point, and live runs. A live run writes to an
ekoDB instance and makes paid model calls, so it runs only on an explicit go,
never in CI. Until Slice 2 lands, no artifact in this repository has been
measured against a live system, and none should be published as a result.

## Running the tests

```bash
make test-benchmarks
```

This is standard-library Python with no network and no model calls. It is part
of `make test`.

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
