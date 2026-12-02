# Trade-offs

Decisions and compromises, with rationale.

## Job market: Jobicy free API vs LinkedIn company search
The `/jobs` page needs remote jobs from outside our own posting store. LinkedIn's
company search would cover more of the market, but its API needs Marketing
Developer Platform approval, which is still blocked, so it cannot ship. Jobicy
(<https://jobicy.com/api>) is keyless, needs no account, and is searchable by
tag, which matches the `q` parameter directly. Cost: we depend on a
third-party's uptime and rate limits (a Jobicy outage is a 502, not stale
data), the salary field is whatever Jobicy sends for that posting, and Jobicy
requires visible attribution plus apply buttons that link to the original job
URL. Attribution lives on the frontend, so the backend only supplies `url`.

## Mail: demo sender default instead of a hard requirement
`MAILTRAP_FROM_EMAIL` defaults to `no-reply@demomailtrap.co`, so an API key
alone configures the provider. Mailtrap limits that demo domain to the
account's own registered address; real recipients need a verified domain and
a matching `MAILTRAP_FROM_EMAIL`. Cost: the first send to a foreign address
fails until the domain is verified, but the failure is Mailtrap's exact error
shown inline, not an opaque 503. The project now sets
`MAILTRAP_FROM_EMAIL=no-reply@kriko.cc` from the verified domain, keeping the
demo only as the code fallback.

## Auth mail: best-effort sends, hashed single-use reset tokens
Registration sends a welcome mail and `POST /api/v1/auth/forgot-password` sends
a reset link, both through `MailService`. Mail failures are logged and never
fail the request: a mail outage must not block sign-up, and a provider error
must not expose account data. Forgot-password always answers 204 so the
endpoint does not reveal whether an account exists.

The reset link carries a 32-byte random token, hex-encoded; the database keeps
only its SHA-256 hash as `_id` in `password_resets`, so a database leak does not
yield usable links. Tokens expire after 1 hour (TTL index on `expires_at`) and
`POST /api/v1/auth/reset-password` claims one with `find_one_and_delete`, which
makes it single-use even under concurrent requests. A successful reset also
deletes the user's remaining tokens and revokes all sessions, so a reset ends
every signed-in device. Cost: reset links live in mailboxes for an hour and a
forgotten password needs the mail provider; a provider outage means the person
must retry later, which the always-204 answer hides. The link base comes from
`APP_BASE_URL` (default `http://localhost`).

## Mail: provider inside alumni-api vs notifications microservice
Chose the provider/service layers inside `alumni-api` for now. The
`EmailProvider` trait keeps provider code swappable, so the move to
`services/notifications/` (backlog) becomes a copy, not a rewrite. Cost:
`alumni-api` carries an outbound HTTP dependency and the `reqwest` tree.

## Mail: trait object with boxed futures vs async-trait vs enum dispatch
Chose a plain trait returning `BoxFuture` (`futures-util` was already a
dependency). `async_trait` would add a proc-macro dependency for one method; an
enum would force the service to grow a match arm per provider. Boxed futures
keep `Box<dyn EmailProvider>` dyn-compatible, so the service swaps providers at
startup without touching call sites.

## Mail: sandbox switch via environment variable
`MAILTRAP_SANDBOX_ID` switches the endpoint to
`sandbox.api.mailtrap.io/api/send/{id}` instead of a build flag or a second
client. This matches Mailtrap's own recommendation to switch sandbox and
production with environment variables.

## User-specific workspaces and self-profile updates
Each role group has its own frontend workspace routed from `navigation.ts`:
`/account` (all signed-in roles), `/verification` (`unverified`), `/student`
(`undergrad`, `grad`, `phd`), `/graduate` (`alumni`), `/faculty` (`academic`,
`professor`, `admin`), and `/admin` (`admin`). Signed-in users update their own
name, phone number, graduation date, and password through `PATCH /api/v1/auth/me`
requiring `current_password` for password changes, rather than exposing user
edits on `/admin` routes. Non-admin job authors post under their own
`user._id` in `JobPostingForm` so `can_act_as_author` succeeds without needing a
pre-existing `alumni` row. Cost: users holding multiple roles (such as `alumni`
plus `professor`) see multiple workspace items in the menu rather than one
merged dashboard; each view stays focused on one role's workflow.

## Frontend dynamic navigation: single role-capability source of truth
The header menu (`Layout.tsx`), landing-page plates (`Home.tsx`), route guards
(`RequireAccess.tsx`), and job-posting controls (`Jobs.tsx`) all read from one
capability module (`frontend/src/navigation.ts`) aligned with the backend
`User` policy methods in `models.rs`. Guests see `Home`, `About`, `Register`,
and `Sign in`; signed-in `unverified` users see `Home`, `About`, and `Status`
(without triggering forbidden `/alumni` or `/job-postings` fetches); verified
members gain `Alumni` and `Jobs`; and `admin` users gain `Admin`. Cost: client
menus and guards only shape UX and can be edited in DevTools, so backend
`AuthMiddleware` and controller checks remain authoritative.

## Registration and sessions: `unverified` default, HttpOnly cookie, inactive SMS/email hooks
Every self-registered user receives `roles: ["unverified"]` and
`verification_status: "pending"`, storing the claimed `requested_role` until an
admin reviews government papers. `POST /api/v1/auth/login` sets an `HttpOnly`,
`SameSite=Lax` cookie (`alumni_session`) backed by SHA-256 token digests in
`sessions` (7-day TTL) rather than localStorage JWTs, keeping tokens out of JS
while working across the same-origin nginx proxy (`POST /api/v1/auth/logout`
revokes the digest and clears the cookie). `VerificationPolicy` and `REQUIRE_EMAIL_VERIFICATION` / `REQUIRE_SMS_VERIFICATION`
flags live in code defaulting to `false`, so email and SMS checks are ready
without blocking signup until provider wiring lands. `AuthMiddleware` protects
the resource prefixes (`alumni`, `announcements`, `job-postings`, `auth/me`) and
lets public and unmatched routes pass to handlers or `not_found`, preserving 404
guardian behavior; controllers extract `AuthenticatedUser` and call policy
methods on `User` in `models.rs` so authorization rules stay in the Model.
Passwords use PBKDF2-HMAC-SHA256 from crates already locked in `Cargo.lock`
instead of adding `argon2`. Cost: uploaded paper document files stay in the backlog; admins record
verification decisions (`government_papers`) directly.
An optional `BOOTSTRAP_ADMIN_EMAIL` / `BOOTSTRAP_ADMIN_PASSWORD` env pair seeds an
initial admin on startup without hardcoding credentials in the image.

## Brand: Pistachio Dream supersedes Mistral Classic
The 2026-09-23 restyle picked a cream canvas, teal accent, and Sora display type.
The new brand keeps that spec's operational decisions — self-hosted fontsource
packages, light-only app, no runtime font request — but replaces its visual layer:
the green palette (`#80EF80`, `#E3F0A3`, `#BADBA2`, `#42D674`), the editorial
reds (`#5D001E`, `#E3E2DF`, `#E3AFBC`, `#9A1750`, `#EE4C7C`), IBM Plex Serif for
titles, Inter for body, and a concrete hairline/ticks shape language. Cost: the
teal/cream tokens and Sora were already specified but not fully shipped, so the
migration restarts the visual work. Benefit: one coherent identity instead of
layering a third palette onto the old one. `BRAND.md` is the source of truth; the
old spec stays as a record of the rejected direction.

## Brand: two accent families, split by job
The palette now has two colour families, which risks muddiness. The rule that
prevents it: green means data/live, red means voice/action. Signal `#42D674` is
reserved for live state and never becomes a button; mulberry `#9A1750` is the
only body-safe red and becomes links/primary actions; rose `#EE4C7C` is large
display or decoration only. Oxblood `#5D001E` adds a second dark band (`Cellar`)
beside the near-black `Terminal`. Cost: designers must consult the role table
before choosing an accent. Benefit: the brand reads as botanical data plus
editorial ink, not as a christmas combination. A view that uses red for status or
green for a headline is off-brand.

## Design references: principles, not a collage
`DESIGN.md` records what is taken from Mistral, Google for Developers, Inception
Labs, Kriko, Fortiche, and the wine/rose poster. Each source contributes a
principle or pattern — Mistral's node chips and bands, Google's docs clarity and
card garden, Inception's instrumentation, Kriko's evidence lines, Fortiche's reel
frames, the poster's rail and halftone. No reference hue, logo, or font ships.
Cost: every screen must name its pattern instead of copying a reference layout.
Benefit: the references improve structure without diluting the identity.

## Brand: dark bands are Terminal and Cellar, not a theme
The reference imagery includes near-black and oxblood canvases, but the app stays
light-only. Instead of a theme toggle, dark appears as full-bleed chapter bands:
`Terminal #0B120E` for data and `Cellar #5D001E` for editorial interludes. This
preserves contrast and the "paper first" concept without maintaining two full
token sets or a toggle. Cost: components used inside a band need a scoped class
(`.surface-terminal`, `.surface-cellar`). Benefit: no duplicated theme surface, no
OS-preference surprises.

## Brand applied as shared utilities, not per-page tokens
The migration put the palette, type scale, surfaces, textures, and motion in
`src/index.css` as classes (`type-*`, `surface-*`, `grid-live`, `halftone`,
`corner-ticks`, `live-dot`, `arrow-link`). Pages compose those classes and the
token utilities instead of declaring their own values. Cost: the CSS layer is
larger than a pure utility setup, and a page can still misuse a token. Benefit:
the five pages and the shared chrome built in parallel share one visual contract,
and a palette or motion change lands in one file. The `.dark` block, `ThemeToggle`, and the theme
bootstrap script were deleted rather than kept dormant: a hidden dark mode would
drift from the two dark surfaces (`Terminal`, `Cellar`) that the brand defines.
Fonts ship through `@fontsource`, so the build grows by the font subsets but the
app makes no runtime request to a font host.

## Brand: motion budget
The brand is explicitly "alive and moving", but ambient motion is capped at one
focal loop per viewport, 18–48s and 4–16px amplitude (scale ≤1.03), with
interface motion at 120–240ms and `prefers-reduced-motion` disabling loops. This
keeps the system feeling live without hurting readability or low-end devices. It
also rules out bounce/spring easings, heavy grain, and blurred shadows, which
conflict with the concrete, technical reference language.

## Request logger middleware, error log file, and the 404 guardian
The terminal line `time | method | route | status | duration` comes from a custom
`RequestLogger` middleware (`middleware.rs`), not from actix `Logger` format codes,
so the line matches the requested format exactly (`10:15:30 POST /api/job 201 18ms`).
The default `Logger` stays on the app per `AGENTS.md`. Error responses (status 400
or higher) also append to `logs/error.log` (`ERROR_LOG`); in Compose the file lives
on the `api-logs` volume, so it survives container restarts, while a host run writes
to a relative `logs/` path. The 404 guardian is `default_service`, not a
response-rewriting middleware: inside `wrap` an unmatched route cannot be told apart
from a handler's own 404, and `default_service` only sees unmatched routes, so
handler 404s keep their JSON body. API paths get JSON with a reason; other paths get
the generic HTML 404 page. The SPA redirects unknown paths to `/404` instead of
rendering the 404 page in place, so the address bar always shows `/404`.

## Job postings UI: one page, author picker, full-replace edit
The `/jobs` page is one table plus one create/edit form. The author is a picker
loaded from `/api/v1/alumni`. This adds a second request and couples the page to
alumni, but it prevents the 400 that a free numeric id invites and shows a name
instead of `author_id`. Edit sends `PUT` with every field because that endpoint
replaces the whole posting; activate/deactivate sends `PATCH {is_active}` so a
status change does not resend the form. Delete uses `window.confirm`; a dialog
component is deferred. Cost: no pagination, no detail route, and the list
reloads after each write.

## Job postings: mongosh migration, API-only CRUD, counter seeded from the largest id
The repo has no migration tool yet, so `job_postings` ships as an idempotent
`mongosh` script (`services/alumni-api/migrations/001_add_job_postings.js`).
It creates the collection, the `author_id` and `is_active` indexes, and the
counter. `$setOnInsert` keeps an existing counter unchanged; a new counter
starts at the largest existing `_id` instead of `0`. This prevents duplicate
ids when rows outlive the counter. Cost: migrations run by hand, each new
migration needs its own script, and a full migration runner stays future work.
The API also creates both indexes at startup, so the schema works even when the
migration was not run.
`ApiJobPostingController` serves JSON only under `/api/v1/job-postings`. The
existing HTML controllers are legacy; the React/Leptos frontend is the planned
View. `is_active` defaults to `true`, and the list route filters with
`?active=true|false` instead of hiding rows in the store. `employment_type`
stays free text and `apply_url` gets a prefix check only; stricter validation
waits for the shared Model crate.

## Migration: tests need a live MongoDB
Route tests connect to MongoDB (`MONGO_URI` or `localhost:27017`) and use one
fresh database per test, dropped after. Pure data rules stay unit-tested with
no database. Cost: `cargo test` fails with no MongoDB; leftover `alumni_test_*`
databases stay behind when a test panics before cleanup.

## Migration: RFC3339 strings in JSON, BSON dates in storage
One struct serves the View and the JSON API, so timestamps travel as RFC3339
strings (`created_at`, `updated_at`). Stores convert to BSON dates on write
and back on read. Cost: two conversions per round trip; hand-written docs
instead of derived BSON serde.

## Migration: failed writes consume counter ids
`next_id` runs before the insert, so a duplicate email burns one id. Ids stay
unique but not gapless. Filling gaps would need a free-list and removes the
one-call atomic counter.

## Migration: the reader tolerates doubles
`mongoimport` stores bare JSON numbers as doubles. `from_doc` accepts
int32, int64, and integral doubles. The seed still uses extended JSON int
types (`$numberLong`, `$numberInt`, `$date`) so stored data matches `ddd.md`.

## Migration: the API starts after the seed
`alumni-api` waits for `mongo-seed` (`service_completed_successfully`).
The first boot built the email index while `--drop` ran, and MongoDB aborted
the index build, which killed startup. Cost: every `up` runs seed then API
in strict order, even when the seed changes nothing.

## Announcements mirror the user feature instead of a shared abstraction
`AnnouncementStore` repeats the shape of `UserStore` (AtomicU64 ids, `Mutex<BTreeMap>`,
validation, the same error trio) instead of a generic store keyed by entity. A generic store
would deduplicate ~100 lines but couple two features that will diverge (announcements gain
dates/publish state; users gain auth) and force a rewrite of the working user code. The
announcements are also in-memory: they reset on restart, consistent with users — persistence
is a backlog item for both.

## User store: in-memory vs database
`/api/users` CRUD keeps users in a `Mutex<BTreeMap>` inside the API process — a direct
request to not use a database yet. Zero infra cost and trivially testable, but data dies
with the container and ids restart at 1. Persistence is the top backlog item. The CRUD
functions live in `UserStore` (`src/user_store.rs`), separate from the route functions, so a
database-backed store replaces one file and the routes stay. The methods are synchronous
(`std::sync::Mutex`); a database store needs `async fn` methods, so the routes will gain
`.await` calls at that point.

## User routes under `/api` instead of `/api/v1`
`/api/users`, `/api/health`, and `/api/swagger` were requested without the version prefix,
which deviates from the "REST under `/api/v1`" rule. `ApiUserController` serves the versioned
JSON routes under `/api/v1/users` and follows the rule. It also serves `/api/users` as an alias
of the same handlers, so the requested URL keeps working. Swagger documents only
`/api/v1/users`, because one handler carries one `#[utoipa::path]` annotation. When clients use
`/api/v1`, remove the alias (`BASES` in `routes/api_user.rs`).

## UserController serves HTML, ApiUserController serves JSON
`UserController` renders HTML pages under `/users`: list, create, show, edit, update and
delete. `ApiUserController` returns JSON under `/api/v1/users`. Both call the same `UserStore`.
Cost: the two controllers repeat the same six operations in two formats. HTML forms send only
GET and POST, so the pages use `POST /users/{id}` to update and `POST /users/{id}/delete` to
delete, not PUT and DELETE. A missing user shows an HTML 404 page, not the JSON error. Create
and update redirect (303) after success, so a page reload does not send the form again.

## Route tables apart from controllers
Paths live in `routes/` (`user.rs` for pages, `api_user.rs` for JSON). Controllers hold only
handlers. One file per controller shows every path. Cost: each path also appears in the
`#[utoipa::path]` annotation, because the annotation needs a literal string. Keep both in sync.
The route tests in `routes/mod.rs` catch a mismatch for the paths they use.

## Controllers as modules, not structs
`#[utoipa::path]` does not work on methods inside an `impl` block (compile error), and the
actix route macros have the same limit. Each controller is therefore a module of free
functions (`controllers/user_controller.rs`, `controllers/api_user_controller.rs`), not a
struct with methods. Swagger groups the routes by `tag` (`UserController`, `ApiUserController`).

## HTML views: maud templates
The views (`src/views/`) use `maud`: templates are Rust code that the compiler checks, and
maud escapes every value by default, so a user name such as `<b>x</b>` cannot inject HTML.
`format!` strings would need hand-written escaping. `askama` would add separate template
files. Cost: one more dependency, and the HTML lives in Rust code, not in `.html` files.
The page style is a small inline CSS string in `views/layout.rs`, separate from the React
frontend's Tailwind theme (the colours match).

## Swagger UI: utoipa + utoipa-swagger-ui at `/api/swagger/`
OpenAPI docs generated from `#[utoipa::path]` annotations via `utoipa` 5 + `utoipa-swagger-ui` 9 —
the mainstream Rust choice, served as static assets inside the API (no extra container).
Costs: annotations are duplicated knowledge next to the actix macros, and the UI's canonical
URL is `/api/swagger/` (with slash) — a small handler 302-redirects `/api/swagger` there
so the requested URL works. The OpenAPI document itself is at `/api/openapi.json`.

## PUT semantics for `/api/users/{id}`: replace + 404, not upsert
`PUT` requires the id to already exist (404 otherwise) instead of upserting. Upserting from
a client-supplied id is a footgun here since ids are server-generated; a create-via-PUT
path would also make `POST` redundant. `PATCH` covers partial updates.

## Bare smoke-test routes at the gateway (`/hello`, `/sum`) vs `/api/v1` only
`GET /hello` on port 80 is a requested convenience: a one-URL smoke check without the API
prefix. It deviates from the "REST under `/api/v1`" rule, so the deviation lives at the edge —
nginx's exact-match `location = /hello` rewrites to the API's canonical `/api/v1/hello`, and the
API itself keeps everything scoped. Exact match (not a prefix location) so it cannot shadow
future SPA routes like `/hello-world`. The parameterized routes (`/hello/{variable}`,
`/sum/{num1}/{num2}`) get bare-gateway twins via prefix locations with a trailing slash
(`/hello/`, `/sum/`) — the trailing slash keeps `/hello-world`-style SPA routes out of their
reach, so only SPA paths literally under those prefixes (none today) would be shadowed.

## alumni-api build: rust 1.98 image + committed Cargo.lock vs rust-version 1.85
The API's first real Docker build failed on both toolchain and code (see `done.md`): a fresh
dependency resolve pulls `yoke-derive 0.8.3`, which does not compile on rustc 1.85, and the app
code targeted the mongodb 2.x API. Bumped the build image to `rust:1.98` and committed
`Cargo.lock` so image builds are reproducible instead of re-resolving on every build.
Caveat: `Cargo.toml` keeps `rust-version = "1.85"` per the rust-skills guide, but the locked
dependency tree now effectively requires the newer toolchain — a host rustc pinned to 1.85
will not build the service. Revisit the declared MSRV when the guide's floor moves.

## Frontend serving: nginx inside the frontend image vs separate proxy service
Chose nginx in the frontend image (multi-stage build: node compiles `dist/`, nginx serves it).
A separate proxy container would decouple routing config from the app image and allow
proxying future microservices without rebuilding the frontend, but for one backend it adds
a container and a config surface for no gain. The `/api/` proxy rule lives in
`frontend/nginx.conf` and can move out if services multiply.

## Dropping the Vite dev server from compose
Compose now runs the production build on :80 instead of `vite dev` on :5173. The dev
container gave hot reload in Docker, but it served unminified dev assets as "the deployment"
and masked build breakage — `npm run dev` on the host (with the Vite `/api` proxy) covers
iteration, and compose now exercises the artifact that actually ships. Cost: no in-Docker
hot reload; API is still reachable directly on :8080 for host-side dev.

## UI kit: shadcn/ui vs ObsidianUI vs hand-rolled CSS
Chose shadcn/ui. ObsidianUI (evaluated 2026-09-23) is an effects library — cursor trails,
WebGL backgrounds, text animations — with no forms, tables, or dialogs, so it cannot carry
a CRUD-heavy tracking app. shadcn/ui ships app components, copies MIT source into the repo
(no runtime dependency lock-in), and adds components on demand via the shadcn CLI. Costs:
Tailwind in the build chain and a larger bundle (~58 kB gz JS vs a plain HTML list).
ObsidianUI remains an option later for landing-page flourishes via the same CLI.

## Frontend: React + Vite vs htmx
Chose React + Vite. Larger bundle and a client-side stack, but it is the most common
agent-friendly setup: typed TS, large ecosystem, clear component model. htmx would be
smaller and server-driven, but ties the UI to server-rendered HTML and is harder to grow
into a richer client. For a class project meant to grow, the ecosystem wins.

## MVP scope: read-only list vs full CRUD
Shipped only `GET /api/v1/alumni`. Read-only deliberately minimizes surface area while
exercising the full Mongo + Docker + actix stack (connect, query, serialize, serve,
container networking, seed). CRUD is the top backlog item — the foundation it lands on
is already proven.

## Database: MongoDB vs SQL
MongoDB. Alumni records are flexible documents (varying degrees, optional fields) and
the official Rust driver integrates cleanly with serde/bson. SQL would add migrations
and a stricter schema earlier than the MVP needs. Schema discipline is tracked in backlog.

## Single service vs premature microservices
One backend service `alumni-api`. Microservices are scaffolded for (layout is
`services/<name>/` with per-service Dockerfile and a compose entry), but none created yet.
Splitting now would add operational cost without a real boundary; `notifications` is the
first candidate when the need is concrete.

## Diagrams: Mermaid vs external tools
Mermaid `.mmd` text diagrams. Slightly less polished than draw.io/PlantUML, but text-based:
agents can edit them in-tree, diff cleanly, and GitHub renders them inline. Diagram-first
documentation is the user priority, and Mermaid best fits that within this workflow.

## Rust edition 2024 + rust-version 1.85
Required by the rust-skills guide. Edition 2024 is newer; pins `rust-version = "1.85"` in
`Cargo.toml` so toolchain expectations are explicit. The host here lacks cargo, so the Rust
build was not run in this environment — see verification notes in the implementation summary.
