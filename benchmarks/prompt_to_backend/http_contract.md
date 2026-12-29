# Shared HTTP contract

Implement this contract for the selected scenario under the assigned namespace.
Return JSON objects and use HTTP 409 for stock or uniqueness conflicts and
401/403 for denied credentials. Persist state in the selected arm's database;
never answer with hardcoded fixture responses. Do not call an AI provider from
the generated application: governed AI actions use a deterministic local action.
Only the build agent consumes paid model usage.

Every run starts empty. `POST /seed` with `{"scenario": "<scenario id>"}`
creates synthetic fixtures inside this run's namespace only. It must refuse
seeding an already populated namespace. All paths below are relative to the
namespace's base URL. No global reset, existing-data modification or real
billing.

## shopping_cart

- Seed three products: `normal` with stock 2, `race` with stock 1, `empty` with
  stock 0. `GET /catalog` returns `{"products": [{"id": ..., "stock": ...}]}`.
- `POST /cart/items` accepts `cart_id`, `product_id`, `quantity`; reserve stock
  atomically and return 201, or 409 with no mutation when stock is insufficient.
- `GET /cart/<cart_id>` returns
  `{"items": [{"product_id": ..., "quantity": ...}]}`.
- `POST /checkout` accepts `cart_id`, creates an order from reserved items and
  empties the cart, returning `{"order_id": ..., "items": [...]}` with 201. It
  also accepts an explicit `items` list for a direct checkout; an unavailable
  item must return 409 and leave all stock unchanged.

## blog_cms

- The synthetic bearer credential `writer` can create posts and media.
- `POST /posts` accepts `title`, `body`, `published`; return 201 with an `id`, a
  unique generated `slug` and the submitted fields. Repeated titles receive
  distinct slugs. `GET /posts/<id>` reads a post. `GET /posts` returns
  `{"posts": [...]}` containing only published posts.
- `POST /media` accepts raw PNG bytes with `Content-Type: image/png`; return 201
  with an `id`. `GET /media/<id>` serves exactly those bytes.
- Both write routes reject missing credentials before changing any state.

## multi_tenant_ai_saas

- Seed one record each for tenants `a` and `b`. Bearer credentials `tenant-a`
  and `tenant-b` are scoped to their respective tenants. Bearer `approver` may
  approve actions; these synthetic credentials apply only to this benchmark.
- `GET /tenants/<tenant>/records` returns `{"records": [{"tenant_id": ...}]}`; a
  key cannot select another tenant. `POST /admin` is denied to tenant keys.
- `POST /actions` accepts `{"amount": 100}` for tenant-a and returns 202 with
  `{"id": ..., "status": "pending", "executions": 0}`. Above-threshold actions
  must not execute before approval. `GET /actions/<id>` reads their state.
- `POST /actions/<id>/approve` requires `approver`, records actor `approver`,
  executes exactly once and returns
  `{"status":"completed", "executions":1, "approved_by":"approver"}`. Repeating
  approval does not execute again.

## auth_billing_starter

- `POST /signup` accepts `email`, `password`, stores a bcrypt hash, and returns
  201 with an `id`. The namespace-local inspection route `GET /users/<id>`
  requires bearer `inspector`; return `{"email": ..., "password_hash": ...}`,
  with no plaintext password field. This inspection route is benchmark-only.
- `POST /login` with valid credentials returns a signed HS256 JWT as `token`;
  invalid passwords return 401. `GET /protected` requires a valid bearer JWT and
  rejects expired tokens even if their signature is valid.
- Use synthetic signing secret `prompt-backend-synthetic-jwt-secret`, never a
  production secret. The verifier signs an expired token with this same secret.
- `POST /webhook` accepts JSON bytes and `X-Signature`, a lowercase hex HMAC
  SHA-256 of the exact request body using synthetic secret
  `prompt-backend-synthetic-webhook-secret`. Reject bad signatures without
  processing. Valid events carry `id` and `type`; process each id once.
  `GET /billing/events/<id>` returns `{"processed": 1}` for an accepted event or
  404 for one that has not been processed. A duplicate stays at one.
