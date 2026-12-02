# Done

Completed work log, newest first.

## 2026-12-02 — Job market: keyless Jobicy search in the job layers
- `alumni-api`: added the job market layers next to mail. `src/providers/mod.rs`
  holds `JobMarketProvider` (`BoxFuture` search), `JobMarketError`
  (`Invalid`, `Upstream`) and a cfg(test) `FakeJobMarketProvider`;
  `src/providers/jobicy.rs` adds `JobicyProvider` against
  `https://jobicy.com/api/v2/remote-jobs` (15 s timeout, `count` + `tag`
  query) and maps the wire structs to `MarketJob`, including a salary string
  built only from the parts that exist.
- New `JobMarketService` (`src/services/job_market.rs`): trims `q`, requires
  2..=64 characters (400 otherwise), clamps `count` to 1..=25 with default
  10, then calls the provider.
- New endpoint `GET /api/v1/job-market?q=<query>&count=<1-25>`
  (`ApiJobMarketController::search`, route `routes/api_job_market.rs`,
  OpenAPI path/schemas/tag in `main.rs`): any signed-in user, answers
  `{source: "jobicy", jobs}`; `JobMarketError::Upstream` maps to 502 via
  `ApiError`. `is_protected_path` now covers the route. No new dependencies
  and no configuration; the provider is built in `main.rs` startup.
- Verified: `cargo fmt --check` clean, `cargo clippy --all-targets` clean,
  `cargo test` 64 passed (MongoDB on localhost:27017), including a Jobicy
  fixture parse test with and without salary and a route test for 200/401/400.

## 2026-12-02 — Mail sending: Mailtrap (Provider A), mail service, auth + admin mail
- `alumni-api`: built the email layers from the README design. `src/providers/`
  holds the `EmailProvider` trait (`BoxFuture` send, `is_configured` probe),
  `EmailMessage`/`EmailReceipt`/`EmailError`, Provider A `MailtrapProvider`
  (Bearer token, live + sandbox endpoints, 15 s timeout), and an
  `UnconfiguredProvider` stand-in. `src/services/` holds `MailService`
  (message rules: valid recipient, subject at most 200 chars, text at most
  10 000 chars; provider selection from config).
- New endpoints: `POST /api/v1/admin/mail` (`ApiAdminController::send_mail`;
  admin only, body `{to, subject, text}`, answers `{provider, message_ids}`;
  400/502/503) and `POST /api/v1/auth/forgot-password`
  (`ApiAuthController::forgot_password`; always 204, mails an active account
  only, so it does not reveal account existence). `register` now sends a
  welcome mail. Auth and admin mail failures are logged, never fatal. New
  `ApiError` variants `BadGateway` (502) and `ServiceUnavailable` (503).
- Config/compose: `MAILTRAP_API_KEY`, `MAILTRAP_FROM_EMAIL` (set to
  `no-reply@kriko.cc` from the Mailtrap-verified domain `kriko.cc`, replacing
  the demo sender; the code fallback remains `no-reply@demomailtrap.co`, which
  reaches only the account's own address), `MAILTRAP_FROM_NAME`
  (default `Alumni Office`), `MAILTRAP_SANDBOX_ID` (switches to the sandbox
  endpoint). Compose passes them to `alumni-api`; `.env.example` documents
  them; startup logs the provider status.
- Frontend: "Send mail" card on `/admin` (`src/pages/Admin.tsx`) with inline
  error/status lines next to the form (the page-top banner was out of view),
  a "Forgot password?" form on `/login` (`src/pages/Login.tsx`), new
  `src/components/ui/textarea.tsx`, API functions `sendAdminMail` and
  `requestPasswordReset`, and the matching types.
- Docker: `services/alumni-api/Dockerfile` uses `rust:1.98-slim` with BuildKit
  cache mounts for the cargo registry and `target/`, so dependency compiles
  survive between builds (rebuild dropped from ~15 min to ~40 s warm). `curl`
  stays installed for the `utoipa-swagger-ui` download, and
  `touch src/main.rs` still forces the real crate to rebuild after the dummy
  dependency pre-build.
- Verified: `cargo fmt --check` clean, `cargo clippy --all-targets` clean,
  `cargo test` 59 passed (MongoDB on localhost:27017), `npm run build` passes,
  `docker compose build` passes for both images, and the running stack serves
  `/` 200 and `/api/health` 200 through port 80 with startup log
  `mail provider: mailtrap`. Live Mailtrap send not exercised; the demo
  sender reached only the account's own address.

## 2026-12-02 — Password reset tokens: hashed single-use links and reset endpoint
- `alumni-api`: new `src/password_reset_store.rs` (`PasswordResetStore`) over
  the `password_resets` collection; a document is
  `{_id: sha256-hex(raw token), user_id, expires_at}` and `main.rs` adds a TTL
  index on `expires_at`. `create` deletes older tokens for the user and stores
  a fresh 32-byte random token (hex) valid for 1 hour; `consume` uses
  `find_one_and_delete` with `expires_at > now`, so a token works once and an
  expired one is a 400, not a 500.
- `forgot-password` now mails
  `{APP_BASE_URL}/reset-password?token={raw token}` instead of asking the person
  to contact the administration. Still 204 for every address and a mail
  failure is still logged, not fatal.
- New public `POST /api/v1/auth/reset-password` (`ResetPasswordRequest
  {token, new_password}`): validates the password rules first, consumes the
  token, sets the password via `UserStore::set_password` (reusing the pbkdf2
  helper), deletes the user's remaining tokens, revokes all sessions, answers
  204. Invalid token or password answers 400.
- Config: `APP_BASE_URL` (default `http://localhost`), trailing slash trimmed.
- Verified: `cargo fmt`, `cargo clippy --all-targets` clean, `cargo test` all
  pass.

## 2026-11-25 — User-specific pages and own-profile editing
- `alumni-api`: added `UpdateOwnProfileRequest` (`models.rs`),
  `UserStore::update_own_profile` (`user_store.rs`), and `PATCH /api/v1/auth/me`
  (`ApiAuthController::update_me` in `controllers/api_auth_controller.rs`,
  `routes/api_auth.rs`, OpenAPI registration in `main.rs`, and integration test
  `auth_update_me_updates_profile_and_password` in `routes/mod.rs`) so signed-in
  users can update their own name, phone number, graduation date, and password.
- `frontend`: created five user-specific pages following `BRAND.md`:
  - `/account` (`src/pages/Account.tsx`) — personal identity/verification ledger,
    profile editor, password change form, and sign-out across all signed-in roles.
  - `/verification` (`src/pages/Verification.tsx`) — pending/rejected paper
    verification checklist and inactive email/SMS readiness for `unverified` users.
  - `/student` (`src/pages/StudentPortal.tsx`) — track summary, announcements,
    and active job offers for `undergrad`, `grad`, and `phd` users.
  - `/graduate` (`src/pages/GraduateWorkspace.tsx`) — personal job-postings
    desk (create/edit/toggle/delete authored offers) and directory match for
    `alumni` users.
  - `/faculty` (`src/pages/FacultyWorkspace.tsx`) — announcements console
    (`GET/POST/PUT/DELETE /api/v1/announcements`) for `academic`, `professor`,
    and `admin` users.
- Updated `navigation.ts`, `RequireAccess.tsx`, `JobPostingForm.tsx`,
  `Layout.tsx`, `Login.tsx`, `Home.tsx`, `Jobs.tsx`, and `App.tsx` so menus,
  author attribution, and landing plates route every role to its workspace.

## 2026-11-25 — Dynamic role-based navigation
- `frontend/src/navigation.ts` + `src/components/RequireAccess.tsx`: added a
  shared role-and-access configuration (`getNavItems`, `canAccess`,
  `isVerifiedMember`, `isAdmin`, `canPostJobs`, `canModifyJobPosting`) and a
  route guard plate for verified-only views.
- `frontend/src/components/Layout.tsx` + `src/App.tsx` + `src/pages/Home.tsx` +
  `src/pages/Jobs.tsx`: primary menu items, home quick-access plates/hero CTAs,
  `/alumni` and `/jobs` route guards, and job authoring/edit buttons now adapt
  to the signed-in user's role (`guest`, `unverified`, verified members,
  job authors, and `admin`).

## 2026-11-25 — Authorization design, `/register`, `/login`, logout, and `unverified` workflow
- `docs/ddd.md`: added `users` and `sessions` collections, `Role` enum
  (`unverified`, `undergrad`, `grad`, `phd`, `alumni`, `academic`, `professor`,
  `admin`), `VerificationStatus` (`pending`, `verified`, `rejected`),
  government-paper verification rules, inactive email/SMS flags,
  role-and-ownership authorization matrix, indexes, `002_add_users_and_auth.js`
  migration plan, and updated ER diagram.
- `alumni-api`: added `ApiAdminController` (`GET /api/v1/admin/users`,
  `POST /api/v1/admin/users/{id}/verify`, `PATCH /api/v1/admin/users/{id}`,
  `POST /api/v1/admin/users/{id}/revoke-sessions`) and `routes/api_admin.rs`;
  added `VerifyUserRequest`, `AdminUpdateUserRequest`, `normalize_assigned_roles`,
  and `User::can_manage_users` in `models.rs`; added `UserStore::list`,
  `UserStore::verify_user`, `UserStore::admin_update`, and optional
  `BOOTSTRAP_ADMIN_EMAIL` / `BOOTSTRAP_ADMIN_PASSWORD` startup bootstrap in
  `config.rs` + `main.rs`; added `SessionStore::revoke_for_user`; added
  `AuthMiddleware` + `AuthenticatedUser` extractor (`src/auth_middleware.rs`)
  protecting `/api/v1/auth/me`, `/api/v1/admin/*`, `/api/v1/alumni*`,
  `/api/v1/announcements*`, `/api/announcements*`, `/api/v1/job-postings*`,
  and `/announcements*` (401 when unauthenticated, passing public and
  unmatched 404 routes through); added `User` role and ownership policy checks
  in `models.rs` and wired them into `ApiAlumniController`,
  `ApiAnnouncementController`, `AnnouncementController`, and
  `ApiJobPostingController`; added `Role`, `VerificationStatus`, `User`,
  `RegisterUser`, `LoginRequest`, `AuthSession`, and validation helpers in
  `models.rs`; `VerificationPolicy` (`src/verification.rs`) with
  `REQUIRE_EMAIL_VERIFICATION` and `REQUIRE_SMS_VERIFICATION` defaulting to
  `false` in `config.rs`; `UserStore` (`src/user_store.rs`) assigning
  `roles: ["unverified"]` and `verification_status: "pending"` on registration
  with salted PBKDF2-HMAC-SHA256 hashes; `SessionStore`
  (`src/session_store.rs`) storing SHA-256 token digests with 7-day expiry and
  TTL index; `ApiAuthController` (`POST /api/v1/auth/register`,
  `POST /api/v1/auth/login`, `POST /api/v1/auth/logout`, `GET /api/v1/auth/me`)
  and `routes/api_auth.rs`; `ModelError::Unauthenticated` (401) and
  `ModelError::Forbidden` (403) in `error.rs`; startup indexes on `users.email`
  (unique), `users.roles`, `sessions.user_id`, and `sessions.expires_at` (TTL).
- `frontend`: new `/register` (`src/pages/Register.tsx`), `/login`
  (`src/pages/Login.tsx`), and `/admin` (`src/pages/Admin.tsx`) pages,
  `AuthProvider` (`src/auth.tsx`), header `Admin` link and Sign in / Sign out
  state in `Layout.tsx`, routes in `App.tsx`, and auth/admin calls in
  `src/api.ts` + `src/types.ts`.
- Docs: updated `README.md`, `.env.example`, `docker-compose.yml`,
  `docs/backlog.md`, `docs/trade-offs.md`, and `docs/architecture/container.mmd`.

## 2026-11-18 — Pistachio Dream shipped in the frontend
- `frontend/src/index.css`: replaced the lime/navy shadcn tokens with the v1.1
  system — green and editorial families, derived neutrals, plate/slab/field/pill
  radii, motion tokens, and `@theme` mappings. Added the shared pattern classes:
  `type-*` scale, `surface-terminal`, `surface-cellar`, `grid-live`, `halftone`,
  `reel`, `ledger-frame`, `corner-ticks`, `live-dot`, `reveal`, `arrow-link`,
  `marquee`, plus the global reduced-motion rule.
- `frontend/src/main.tsx` + `package.json`: self-hosted IBM Plex Serif
  400/500/600/italic and Inter Variable through `@fontsource`; no runtime font
  request.
- `frontend/src/components/Layout.tsx`: 64px masthead, `alumni.` wordmark with
  rose period and 2×2 mark tile, mulberry active underline, label meta, and an
  editorial footer with a source line.
- `frontend/src/components/ui/*`: branded primitives — pill buttons, 20px slab
  cards, 48px field inputs, hairline tables with `type-label` headers.
- Removed `ThemeToggle`, the `.dark` block, and the `localStorage` theme script
  in `index.html`; the app is light-only. Added a description and theme-colour
  meta tag.
- Redesigned every page with one hy4-flash subagent per page:
  - Home — halftone hero, live instrument strip from the API, product-garden
    plates, Terminal chapter band with a node diagram and a live node.
  - Alumni — instrument strip, plate header, branded table with row index,
    mailto links, explicit "Not recorded.", skeleton and retry states.
  - Jobs — header band, pill filters, slab form, status dots, plate table,
    source line, dotted empty state.
  - About — Cellar chapter band, diagrammatic 21:9 reel, editorial rail, poem
    as archive typography, evidence blocks, Cellar afterword, Paper ending.
  - Not found — 5/7 editorial 404, ledger index nav with a `missing` row,
    halftone plate, source line.
- `docs/backlog.md`: removed the brand-migration item.
- Verified with `npx tsc --noEmit` and `npm run build` in `frontend/`, then in
  Docker: `docker compose up --build -d` rebuilt `alumni-api` and `frontend`;
  `/`, `/alumni`, `/jobs`, `/about`, `/404`, the CSS/JS bundles, a font file, and
  `/api/v1/alumni` all return 200. The API log shows no errors.

## 2026-11-18 — Brand book + reference synthesis: Pistachio Dream
- `BRAND.md` (new, repo root): the design system for the frontend. Concept "The
  Living Ledger" — a botanical archive printed in wine ink. Version 1.1 adds the
  second palette and the two-accent law.
- Colour: green family `#80EF80` (mint), `#E3F0A3` (hay), `#BADBA2` (sage),
  `#42D674` (signal) for data and live state; editorial family `#5D001E`
  (oxblood), `#E3E2DF` (bone), `#E3AFBC` (blush), `#9A1750` (mulberry),
  `#EE4C7C` (rose) for voice and action. Includes role rules, measured contrast
  pairs, and forbidden pairings (white on signal, rose on oxblood).
- Type: IBM Plex Serif 400/500/600 + real italic for headings and voice; Inter for
  body, UI, and labels. Full clamp-based scale, two-tone headline rule, and a
  deliberate rejection of the reference sites' mono faces.
- Shape: concrete borders — 1px hairlines, plate/slab/pill/field radii, corner
  ticks, 3×3 node ticks, right-angle connectors, circular arrows, 21:9 reel
  frames, no blurred shadows.
- Motion: "alive and moving" spec — ambient grid/halftone/reel drift, 800ms
  hairline draw, 1.8s live-node pulse, 640ms type reveal, cursor blush field,
  chapter wipe, rail progress, marquee, with reduced-motion and performance rules.
- `DESIGN.md` (new, repo root): reference synthesis for Mistral, Google for
  Developers, Inception Labs, Kriko, Fortiche, and the wine/rose poster. Records
  take/leave per source, palette and type translation, a 12-pattern library,
  page recipes, motion budget, and rejected moves.
- Also covers logo/mark, 12-column grid, components, Paper/Terminal/Cellar
  surfaces, iconography, evidence/source formatting, accessibility, copy-paste
  Tailwind v4 tokens, and a review checklist.
- `docs/backlog.md`: added the frontend migration as the next item.
- `docs/trade-offs.md`: recorded why this supersedes Mistral Classic, why terminal
  bands are not a theme, and why the dual palette is split by role.

## 2026-11-11 — Request logging, 404 guardian, error log, JobPosting rules
- `services/alumni-api/src/middleware.rs` (new): `RequestLogger` middleware prints one
  line per request on the terminal: `HH:MM:SS METHOD PATH STATUS DURATIONms`
  (example: `10:15:30 POST /api/v1/job-postings 201 18ms`). Responses with status 400
  or higher also append the same line to the error log file (`ERROR_LOG`, default
  `logs/error.log`). Compose mounts the `api-logs` volume at `/app/logs`.
- 404 guardian: `default_service` sends unmatched routes to `middleware::not_found`.
  Paths under `/api` get status 404 with JSON `{"error": "no route matches GET /api/nope"}`;
  every other path gets the generic HTML 404 page (`views/error.rs`).
- JobPosting rules in `models.rs` and `ddd.md`: `title` required, max 120 characters
  (`MAX_JOB_TITLE_LEN`, `validate_job_title`); `company` required; `description` and
  `location` optional (`Option<String>` on `CreateJobPosting`, stored as empty strings
  when absent). `JobPostingStore` validates with the new rules on create, replace, and
  patch.
- Invalid requests exercised against the API: blank title, title over 120 characters,
  blank company, bad `apply_url`, unknown `author_id`, and unknown routes. They return
  400 with the reason or 404 with `no route matches ...` (model and middleware unit
  tests cover these without MongoDB).
- Frontend: unknown SPA paths redirect to `/404` (`App.tsx`); the posting form makes
  Location and Description optional and caps Title at 120 characters (`maxLength`).
- Tests: 12 model/middleware unit tests pass; `cargo clippy --all-targets -- -D warnings`
  clean; `cargo build` clean; `npm run build` passes. The route tests need MongoDB on
  `localhost:27017`; the Docker daemon was down in this environment, so they were not
  run here.

## 2026-10-23 — Job postings UI
- `frontend`: new `/jobs` page (`src/pages/Jobs.tsx`). The table lists job
  postings with All, Active, and Inactive filters. Each row has Apply, Edit,
  Deactivate or Activate, and Delete. The list calls
  `GET /api/v1/job-postings` with `?active=true|false` for the filtered views.
- `src/components/JobPostingForm.tsx`: one form for create and edit. Fields:
  title, company, location, employment type, author, apply URL, description,
  and active. The author picker loads `/api/v1/alumni`, so a posting cannot
  send an unknown `author_id`. Create uses `POST`; edit sends `PUT` with every
  field; the active toggle sends `PATCH {is_active}`.
- `src/api.ts` and `src/types.ts`: typed `JobPosting` and `JobPostingInput`,
  the job posting client calls, and backend `{"error": ...}` messages shown on
  the page.
- Navigation: `Jobs` link in `Layout.tsx`, `/jobs` route in `App.tsx`, and a
  `Browse jobs` button on Home.
- Styling: form fields use `border-foreground/25` and `bg-background/40` so the
  borders stay visible on the card in both themes. `color-scheme` is set for
  native controls. The shared `Input` component gets the same field style.
- Verified: `npm run build` passes; `docker compose up --build` serves `/jobs`
  with status 200. With three sample rows (2 active, 1 inactive), the filter
  counts were 3/2/1. A headless Chrome (CDP) run created, filtered, edited,
  deactivated, and deleted a posting, and reported no console errors. The page
  was checked in light and dark themes.

## 2026-10-21 — Job postings: schema, migration, and JSON CRUD
- `docs/ddd.md`: new `job_postings` collection. Fields: `title`, `company`,
  `description`, `location`, `employment_type`, `apply_url`, `author_id`,
  `is_active`, `created_at`, `updated_at`. `author_id` links to `alumni._id`
  and blocks alumni delete. Counters and the ER diagram include the collection.
- `services/alumni-api/migrations/001_add_job_postings.js`: idempotent
  `mongosh` migration. It creates the collection, the `author_id` and
  `is_active` indexes, and the `job_postings` counter. The counter uses
  `$setOnInsert` and starts from the largest existing `_id` to prevent
  duplicate ids.
- `alumni-api`: `JobPosting`, `CreateJobPosting`, and `UpdateJobPosting` in
  `models.rs`, with trim, non-empty, URL-prefix, and author checks.
  `JobPostingStore` runs the MongoDB CRUD on the `job_postings` counter.
- `ApiJobPostingController` serves JSON CRUD under `/api/v1/job-postings`.
  `is_active` defaults to `true`. `?active=true|false` filters the list.
  Unknown `author_id` fails with 400. Startup creates both indexes.
  Swagger lists the six operations under `ApiJobPostingController`.
- Delete of an alumni record with job postings fails with 400.
- Tests: 30 pass (2 new model tests, 4 new route tests). Clippy passes with
  `-D warnings`. Verified in Docker (`rust:1.98`) against `mongo:7`.
- Open: frontend job posting page.

## 2026-10-14 — MongoDB migration per `docs/ddd.md`
- `users` merges into `alumni`. `UserStore`, `UserController`,
  `ApiUserController`, the `/users` pages, and the `/api/v1/users` plus
  `/api/users` routes are gone. The gateway `/users` proxy is gone too.
- `alumni-api`: `AlumniStore` and `AnnouncementStore` run on MongoDB with
  atomic `counters` (`findOneAndUpdate` with `$inc`, upsert). Ids start at 1.
  Seed rows are `1/2/3` with BSON dates and int types.
- `ApiAlumniController`: JSON CRUD under `/api/v1/alumni` only. Duplicate
  email fails with 400. Delete of alumni with announcements fails with 400.
- `Announcement.author_id` replaces the free-text `author`. Unknown author
  fails with 400. HTML forms take `author_id`.
- Data rules stay in the Model (`models.rs` pure functions plus unit tests).
  Timestamps are RFC3339 strings in JSON and BSON dates in storage.
- Startup creates the unique `alumni.email` index and the
  `announcements.author_id` index. Compose starts the API after `mongo-seed`
  finishes: the first boot built the index while `--drop` ran and MongoDB
  aborted the build.
- Tests: 24 pass. `cargo test` needs MongoDB on `localhost:27017` (or sets
  `MONGO_URI`). Each test uses its own database and drops it after. Clippy
  shows zero warnings.
- Verified in Docker: seed import plus counters, full alumni and announcement
  CRUD, block delete, old user routes return 404, gateway on :80 serves the
  frontend with numeric alumni ids.

## 2026-10-07 — Announcements: model, controllers, routes, web CRUD
- `alumni-api`: new `Announcement` model (`id`, `title`, `body`, `author`) with
  `CreateAnnouncement` / `UpdateAnnouncement` DTOs in `models.rs`, and an in-memory
  `AnnouncementStore` (`src/announcement_store.rs`) mirroring `UserStore`: sequential ids,
  trim-on-save, non-empty validation, `AnnouncementError` (`Invalid`, `NotFound`, `Poisoned`)
  mapped to `ApiError` via `From`.
- Two controllers, same shape as the user pair:
  - `AnnouncementController` — HTML pages under `/announcements` (index + create form,
    show, edit, update, delete), form posts with 303 redirects, 400 re-render on invalid
    input, HTML 404 page on a missing id. Views in `src/views/announcements.rs` (maud).
  - `ApiAnnouncementController` — JSON CRUD under `/api/v1/announcements` (alias
    `/api/announcements`): POST 201, GET list/get, PUT replace, PATCH partial, DELETE 204.
- Routes: `routes/announcement.rs` and `routes/api_announcement.rs`, wired into
  `routes::configure`; store registered in `main.rs`. Swagger lists all 12 operations with
  the new schemas and tags.
- Gateway: `frontend/nginx.conf` proxies `/announcements` and `/announcements/...` to the API.
- Tests: 42 pass (6 announcement model tests, 6 JSON route tests per prefix, 9 page tests;
  user tests unchanged). Clippy shows only the 2 pre-existing `io_other_error` warnings in
  `main.rs`.
- Design spec: `docs/superpowers/specs/2026-10-07-announcements-design.md`.
- Verified natively with `cargo test` + `cargo clippy` (the Docker engine was down);
  a Docker build and a gateway check on port 80 are still open.

## 2026-10-07 — User routes, view layer and web CRUD
- `UserController` now serves HTML pages. Routes: `GET /users` (list and create form),
  `POST /users` (create), `GET /users/{id}` (show), `GET /users/{id}/edit` (edit form),
  `POST /users/{id}` (update), `POST /users/{id}/delete` (delete). HTML forms send only GET
  and POST. Success redirects with 303. Invalid input shows the page again with status 400,
  the error and the typed values. A missing user shows an HTML 404 page.
- `ApiUserController` keeps the JSON CRUD under `/api/v1/users`. The unversioned `/api/users`
  stays as an alias of the same handlers.
- New `src/routes/`: `user.rs` and `api_user.rs` define the paths. Controllers hold only
  handlers. `main.rs` calls `routes::configure` before the `/api/v1` scope.
- New `src/views/` (maud): `layout.rs` and `users.rs` (index, show, edit, not found).
- Swagger: all 12 user operations are listed. Tags `UserController` (HTML pages) and
  `ApiUserController` (JSON) have descriptions. The HTML routes show `text/html` and form
  request bodies.
- Gateway: `frontend/nginx.conf` proxies `/users` and `/users/...` to the API.
- Tests: 21 pass (6 model tests, 6 JSON route tests, 9 page tests).
  Clippy shows only the 2 existing `io_other_error` warnings in `main.rs`.
- Verified on a native run of the API (the Docker engine was down): all 6 page routes
  (200, 303, 400, 404), the JSON routes, `/api/openapi.json` and the Swagger UI. A Docker
  build and a check through the gateway on port 80 are still open.

## 2026-10-07 — UserController and ApiUserController
- `alumni-api`: new `src/controllers/` with two controllers, each holding the six CRUD
  route functions (`create`, `list`, `get`, `replace`, `update`, `delete`) and a `configure`:
  - `user_controller`: `/api/users` (the existing unversioned routes).
  - `api_user_controller`: `/api/v1/users` (versioned, registered in the `/api/v1` scope).
- Both call the shared `UserStore`. `src/users.rs` is removed.
- Swagger lists both route sets, grouped by the tags `UserController` and `ApiUserController`.
- Tests: 7 route tests (lifecycle, ordered list and invalid input for each prefix, plus one
  that checks both prefixes share one store) and 6 model tests. `cargo test` passes (13);
  clippy shows only the 2 existing `io_other_error` warnings in `main.rs`.
- Verified in Docker: full CRUD on `/api/v1/users`, cross-prefix reads (create on one prefix,
  read on the other), 400 and 404 errors, nginx gateway, `/api/openapi.json` lists all paths.

## 2026-10-07 — User model extracted from the handlers
- `alumni-api`: new `src/user_store.rs` with the in-memory `UserStore` model (no database,
  no actix types): `create`, `get`, `list`, `replace`, `update`, `delete`, plus the data
  rules (`validate_name`, `validate_email`, trim and lowercase).
- Model errors use `UserError` (`Invalid`, `NotFound`, `Poisoned`). `error.rs` maps it to
  `ApiError` with `From<UserError>`, so the Model does not know about HTTP.
- `src/users.rs` now holds only the route functions. Each one calls one `UserStore` method.
  Routes, status codes and OpenAPI output are unchanged.
- Tests: 6 unit tests on `UserStore` (no actix) plus the 3 existing route tests.
  `cargo test` passes (9); clippy shows only the 2 existing `io_other_error` warnings in
  `main.rs`.

## 2026-09-30 — `/api/health`, in-memory user CRUD, Swagger UI
- `alumni-api`: `GET /api/health` returns `{"status":"ok"}`.
- `alumni-api`: user CRUD in `src/users.rs` with a `UserStore` (`AtomicU64` ids +
  `Mutex<BTreeMap<u64, User>>`) — no database, data resets on restart:
  - `POST /api/users` → 201 (name trimmed, email lowercased), `GET /api/users`,
    `GET /api/users/{id}`, `PUT /api/users/{id}` (full replace), `PATCH /api/users/{id}`
    (partial), `DELETE /api/users/{id}` → 204.
  - Validation: non-empty name, email with non-empty local part and domain → 400 on failure.
- Swagger: `utoipa` 5 + `utoipa-swagger-ui` 9; OpenAPI at `/api/openapi.json`,
  UI at `/api/swagger/` (`GET /api/swagger` 302-redirects to it). Paths use `/api/...`
  per request, not `/api/v1` (see `trade-offs.md`).
- `error.rs`: new `BadRequest(String)` (400) and `Internal(String)` (500) `ApiError` variants.
- `Dockerfile` now copies `Cargo.lock` into the dependency layer (lock was committed for
  reproducible builds but never copied).
- Tests: 3 actix-web integration tests in `src/users.rs` (lifecycle, ordered list,
  invalid input) — `cargo test` passes; clippy clean (2 pre-existing `io_other_error`
  warnings in `main.rs` unchanged).
- Verified in Docker (`docker compose up --build`): health 200, POST 201, PATCH/PUT 200,
  DELETE 204 then 404, bad email 400, Swagger UI 200, old `/api/v1` routes unaffected;
  all also reachable through the nginx gateway on :80 (`/api/users`, `/api/swagger/`).
- Tooling: Postman 12.30.3 installed on the host via winget.

## 2026-09-23 — `/about` page with Prufrock poem
- `frontend`: new `src/pages/About.tsx` — T.S. Eliot's "The Love Song of J. Alfred Prufrock"
  (1915, public domain) excerpts in a shadcn `Card` (`CardTitle`/`CardDescription`/`CardContent`),
  poem stanzas in `font-serif italic` on the theme's `card-foreground` token, with
  `whitespace-pre-line` to keep the line breaks.
- Routing: `about` route in `App.tsx`, "About" `NavLink` in `Layout.tsx` header (active state
  styled like Home/Alumni). Works at `/about` and `/about/` (router treats the trailing slash
  as optional).
- Verified: `npm run build` (tsc + vite) passes; `docker compose up --build frontend` —
  `/about` → `200 text/html`, and the served bundle (hash `index-Dh8X5DxM.js`, same as the
  host build) contains the poem text. Diagrams unchanged — they don't enumerate SPA routes.

## 2026-09-23 — `GET /api/v1/sum/{num1}/{num2}` bare JSON sum
- `alumni-api`: `handlers::sum` takes `web::Path<(f64, f64)>` and returns `web::Json(num1 + num2)`
  — bare JSON number, no wrapper. Floats after an i64 first cut (sums like `1.5 + 2` were 404s);
  plain `+` since f64 overflow is `inf`, not a panic.
- Gateway: `frontend/nginx.conf` adds prefix `location /sum/` proxying to `/api/v1/sum/`,
  same pattern as `/hello/`.
- Verified in Docker: `5.0 [200 application/json]` from `127.0.0.1/sum/2/3`,
  `127.0.0.1/api/v1/sum/2/3`, and `127.0.0.1:8080/api/v1/sum/2/3`; decimals work
  (`/sum/1.5/2` → `3.5`); negatives (`/sum/-5/3` → `-2.0`); non-numeric input (`/sum/2/abc`)
  and missing segments (`/sum/2`) → 404 (actix `Path` parse errors).

## 2026-09-23 — `GET /api/v1/hello/{variable}` parameterized greeting
- `alumni-api`: `handlers::hello_name` takes `web::Path<String>` and returns
  `web::Json(format!("hello, {variable}!"))`, registered alongside `hello` in the `/api/v1` scope.
- Gateway: `frontend/nginx.conf` adds prefix `location /hello/` proxying to the API's
  `/api/v1/hello/`, so `http://127.0.0.1/hello/beraat` works on port 80 too; the exact-match
  `location = /hello` is unchanged.
- Verified in Docker: `"hello, beraat!" [200 application/json]` from `127.0.0.1/hello/beraat`,
  `127.0.0.1/api/v1/hello/beraat`, and `127.0.0.1:8080/api/v1/hello/beraat`; URL-encoded
  segments decode (`world%20123` → `"hello, world 123!"`); plain `/hello` and SPA fallback
  (`/hello-world` → index.html) unaffected.

## 2026-09-23 — `GET /hello` / `GET /api/v1/hello` smoke-test endpoint
- `alumni-api`: `handlers::hello` returns `web::Json("hello, world")` (`200 application/json`,
  bare JSON string, no wrapper), registered in the existing `/api/v1` scope.
- Gateway: `frontend/nginx.conf` adds an exact-match `location = /hello` proxying to the API's
  `/api/v1/hello`, so `http://127.0.0.1/hello` returns it on the gateway port too (see
  `trade-offs.md` for the convention deviation).
- Verified in Docker: `"hello, world" [200 application/json]` from `127.0.0.1/hello`,
  `127.0.0.1/api/v1/hello`, and `127.0.0.1:8080/api/v1/hello`; SPA routes (`/`, `/alumni`,
  unknown paths) unaffected.

## 2026-09-23 — alumni-api Docker build fix (latent, surfaced by first compose build)
The API image had never been built (no cargo/docker on the authoring host), and its first
real build failed:
- `rust:1.85` + lockless resolve picks `yoke-derive 0.8.3`, whose `str::from_utf8` does not
  compile on 1.85 — build image bumped to `rust:1.98`.
- App code was written against the mongodb 2.x API and an actix signature that never existed:
  `find(None, None)` → `find(doc! {})` (mongodb 3.6 single-filter signature);
  `shutdown_timeout(Duration::from_secs(5))` → `shutdown_timeout(5)` (takes `u64` seconds);
  `server.handle()` on `HttpServer` → `run()` first, then `handle()` on the returned `Server`,
  `server.await` to completion.
- Committed `services/alumni-api/Cargo.lock` (binary crate — reproducible image builds) and
  `services/alumni-api/.gitignore` (`/target`).
- Verified: `cargo build --release` clean in `rust:1.98` container (one pre-existing
  `dead_code` warning: unused `ApiError::NotFound`, kept for the planned detail endpoint).

## 2026-09-23 — Routing, theme, and production serving on :80
- `frontend`: client-side routing via `react-router-dom` v7 — `BrowserRouter` in `main.tsx`,
  `Routes` in `App.tsx`: `/` → Home, `/alumni` → Alumni (list moved from `App`), `*` → NotFound.
- `src/components/Layout.tsx`: header (nav Home/Alumni + `ThemeToggle`) and footer around an
  `Outlet`; `src/components/ThemeToggle.tsx` toggles `.dark` on `<html>`, persists to
  `localStorage('alumni-theme')`; inline pre-paint script in `index.html` applies the class
  before first paint (defaults to `prefers-color-scheme`).
- Theme tokens in `src/index.css` rewritten onto the green→blue palette
  (`d9ed92 … 184e77`): light background `#d9ed92` / dark `#184e77`, primary `#34a0a4` / `#76c893`.
- Production serving: multi-stage `frontend/Dockerfile` (node:24-alpine build → nginx:alpine),
  `frontend/nginx.conf` serves `dist/` on :80 with `try_files` SPA fallback and `/api/` proxied
  to `alumni-api:8080`; `docker-compose.yml` publishes `80:80` (was dev server on :5173).
  Vite dev server remains for host-side development.
- Architecture diagrams updated: `container.mmd` (nginx + static SPA on :80, /api proxied),
  `read-flow.mmd` (frontend is nginx + SPA). Backlog item "production frontend serving" closed.
- Verified: `npm run build` passes; `docker compose up --build` then `curl` checks —
  `/alumni` 200, `/` 200, `/api/v1/alumni` 200 (proxied), unknown paths fall back to the SPA.

## 2026-09-23 — shadcn/ui adoption
- `frontend`: Tailwind CSS v4 via `@tailwindcss/vite`; shadcn/ui (new-york style, neutral
  base color, CSS variables, `components.json` for the CLI).
- Base components in `src/components/ui/`: button, card, input, table
  (`npx shadcn add ...`). Runtime deps: `cn`, `radix-ui`, `class-variance-authority`,
  `lucide-react`.
- `@/*` path alias wired in `vite.config.ts` + `tsconfig.json`; theme in `src/index.css`.
- `App` renders the list in a shadcn `Card` + `Table`; inline styles removed.
- Verified: `npm run build` (tsc + vite build) passes. Docker image build not run here
  (daemon not available); `docker compose build frontend` covers it.

## 2026-09-16 — MVP bootstrap
- Mono-repo scaffold: `services/alumni-api/`, `frontend/`, `docs/`.
- `alumni-api`: actix-web 4 service, edition 2024, rust-version 1.85, pedantic clippy lints.
  - `GET /api/v1/alumni` returns seeded alumni from MongoDB.
  - `AppState { collection }` shared via `web::Data`; `thiserror` `ApiError` + `ResponseError`.
  - Graceful shutdown via `ctrl_c` + 5s timeout; env-driven config with defaults.
- `frontend`: React + Vite + TypeScript; `App` fetches `/api/v1/alumni`, renders `AlumniList`.
  - Vite dev proxy forwards `/api` to `http://alumni-api:8080`.
- `docker-compose.yml`: `mongo` (volume), `mongo-seed` (one-shot `mongoimport`), `alumni-api`, `frontend`.
- Architecture diagrams: `docs/architecture/system-context.mmd`, `container.mmd`, `read-flow.mmd`.
- Docs: `backlog.md`, `done.md` (this), `trade-offs.md`.
