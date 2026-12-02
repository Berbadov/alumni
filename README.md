# Alumni Tracking System

This is an alumni tracking app for the Web Development class of fall 2026-2027.

## Writing style

Write the README and all files in `docs/` in Simplified Technical English (ASD-STE100).

- Use short sentences. Use the active voice.
- Use one term for one thing. Do not use synonyms.
- Use the imperative form for steps.
- Do not use idioms, contractions, or abbreviations that you do not define.

## Status

The backend is Rust and runs today. The frontend plan is a Rust WASM app built with Leptos.
The repository still contains the React frontend. It is temporary. The Leptos frontend replaces
it, and all `.ts` and `.tsx` files go away. The Stack, Layout and MVC sections describe the
planned frontend. The sections for the backend describe the code as it is today.

Today the stack provides: authentication and sessions, paper verification and role
management, alumni records, announcements, job postings, and a job market search.
Mail sending covers the admin send form, the welcome message at registration, and
single-use password reset links.

## Stack

- **Backend:** Rust, actix-web 4, MongoDB (official driver). Service: `alumni-api`.
- **Frontend (planned):** Rust compiled to WASM. Framework: Leptos in client-side rendering (CSR)
  mode. Build tool: Trunk. Styling: Tailwind CSS. nginx serves the built files.
- **Shared model (planned):** one Rust crate, `alumni-model`, used by the backend and the frontend.
- **Database:** MongoDB 7.
- **Runtime:** all parts run in Docker with `docker compose`.
- **External services:** Mailtrap for email (Provider A). Jobicy for the remote job
  market. Each one sits behind a Service and a Provider.

## Layout

```
alumni/
  services/alumni-api/    # Rust actix-web backend
  frontend/               # Rust + Leptos WASM client (planned; React client until then)
  crates/alumni-model/    # Shared Model structs (planned)
  docs/                   # backlog, done log, trade-offs, architecture diagrams
  docker-compose.yml
  AGENTS.md
```

## MVC structure

The system uses the Model-View-Controller (MVC) pattern across the whole stack.

| Layer | Job | Where it lives |
| --- | --- | --- |
| Model | Holds the data, the data rules and the data storage. | `alumni-model` crate, `alumni-api` data code, MongoDB |
| View | Shows data to the user. | Leptos pages and components, nginx |
| Controller | Receives input, calls the Model and selects the result. | `alumni-api` handlers, frontend `controllers/` module |

```mermaid
flowchart LR
    User["User"] --> View
    subgraph Frontend["Frontend: Rust WASM"]
        View["View: pages, components"] --> FC["Controller: controllers/"]
    end
    FC -->|"JSON over /api"| BC
    subgraph Backend["Backend: alumni-api"]
        BC["Controller: handlers"] --> Model["Model: structs, stores"]
    end
    Model --> DB[("MongoDB")]
    Shared["alumni-model crate"] -.-> View
    Shared -.-> Model
```

### Request flow: list the alumni

```mermaid
sequenceDiagram
    participant V as View (alumni page)
    participant FC as Frontend controller
    participant BC as Backend handler
    participant M as Model (MongoDB)
    V->>FC: Page opens
    FC->>BC: GET /api/v1/alumni
    BC->>M: find all alumni
    M-->>BC: Alumni documents
    BC-->>FC: JSON array
    FC-->>V: Signal with alumni
    V->>V: Render the table
```

### Backend mapping (current code)

Docker Compose starts all layers. It is the shared wiring and is not part of one layer.

| Layer | Part | File or container |
| --- | --- | --- |
| Model | Data shapes `User`, `RegisterUser`, `LoginRequest`, `AuthSession`, `UpdateOwnProfileRequest`, `VerifyUserRequest`, `AdminUpdateUserRequest`, `SendMailRequest`, `SendMailResponse`, `ForgotPasswordRequest`, `ResetPasswordRequest`, `JobMarketQuery`, `MarketJob`, `JobMarketResponse`, `Role`, `VerificationStatus`, `Alumni`, `CreateAlumni`, `UpdateAlumni`, `Announcement`, `CreateAnnouncement`, `UpdateAnnouncement`, `JobPosting`, `CreateJobPosting`, `UpdateJobPosting` | `services/alumni-api/src/models.rs` |
| Model | MongoDB stores for `users`, `sessions`, `alumni`, `announcements`, `job_postings`, and `password_resets` | `services/alumni-api/src/user_store.rs`, `services/alumni-api/src/session_store.rs`, `services/alumni-api/src/alumni_store.rs`, `services/alumni-api/src/announcement_store.rs`, `services/alumni-api/src/job_posting_store.rs`, `services/alumni-api/src/password_reset_store.rs` |
| Model | Atomic id counters (`users`, `alumni`, `announcements`, `job_postings`) | `counters` collection, used inside the stores |
| Model | Data rules and inactive email/SMS verification policy | `services/alumni-api/src/models.rs`, `services/alumni-api/src/verification.rs` |
| Model | Data rules: name, email, year, degree, title, body, and job posting checks plus the `ModelError` type | `services/alumni-api/src/models.rs` |
| Model | Database settings and bind address | `services/alumni-api/src/config.rs` |
| Model | Sample data and import | `seed/alumni.json`, `mongo-seed` container |
| Model | Database | `mongo` container |
| Controller | Route functions for health, hello and sum | `services/alumni-api/src/handlers.rs` |
| Controller | `ApiAuthController`: functions for register, login, logout, forgot-password, reset-password, current user, and own-profile updates | `services/alumni-api/src/controllers/api_auth_controller.rs` |
| Controller | `ApiAdminController`: functions for user listing, paper verification, roles, and session revocation | `services/alumni-api/src/controllers/api_admin_controller.rs` |
| Controller | `ApiAlumniController`: functions for the alumni JSON CRUD | `services/alumni-api/src/controllers/api_alumni_controller.rs` |
| Controller | `AnnouncementController`: functions for the announcement pages (list, create, show, edit, update, delete) | `services/alumni-api/src/controllers/announcement_controller.rs` |
| Controller | `ApiAnnouncementController`: functions for the announcement JSON CRUD | `services/alumni-api/src/controllers/api_announcement_controller.rs` |
| Controller | `ApiJobPostingController`: functions for the job posting JSON CRUD | `services/alumni-api/src/controllers/api_job_posting_controller.rs` |
| Controller | Route tables: `api_admin.rs` (JSON), `api_auth.rs` (JSON), `api_alumni.rs` (JSON), `announcement.rs` (pages), `api_announcement.rs` (JSON), `api_job_posting.rs` (JSON), and `api_job_market.rs` (JSON) | `services/alumni-api/src/routes/` |
| Controller | Error type and HTTP status mapping `ApiError` | `services/alumni-api/src/error.rs` |
| Middleware | Request logger (terminal line plus error log file) and the 404 guardian | `services/alumni-api/src/middleware.rs` |
| View | Generic HTML 404 page for unmatched non-API routes | `services/alumni-api/src/views/error.rs` |
| Controller | Request logger, 404 guardian, and auth middleware | `services/alumni-api/src/middleware.rs`, `services/alumni-api/src/auth_middleware.rs` |
| Controller | Stores, `/api/v1` scope, indexes, OpenAPI and Swagger UI | `services/alumni-api/src/main.rs` |
| Service | Mail service: message rules, message build, provider selection | `services/alumni-api/src/services/` |
| Service | Job market service: query rules, count clamp, provider selection | `services/alumni-api/src/services/job_market.rs` |
| Provider | `EmailProvider` trait, Provider A Mailtrap, unconfigured stand-in | `services/alumni-api/src/providers/` |
| Provider | `JobMarketProvider` trait and the Jobicy client | `services/alumni-api/src/providers/mod.rs`, `services/alumni-api/src/providers/jobicy.rs` |
| View | HTML pages for announcements (maud templates) | `services/alumni-api/src/views/` |
| View | JSON responses that the API returns | Serde derive on the Model structs |

### Frontend mapping (planned)

| Layer | Part | Planned location |
| --- | --- | --- |
| Model | `Alumni`, `Announcement`, and `JobPosting` structs | `crates/alumni-model/` |
| Controller | Functions and signals that call the API and hold the page state | `frontend/src/controllers/` |
| Controller | Route table | `frontend/src/app.rs` |
| View | Page components | `frontend/src/pages/` |
| View | Shared components (layout, table, job posting form) | `frontend/src/components/` |
| View | Tailwind CSS styles | `frontend/` stylesheet |
| View | Static file server | `frontend` container (nginx) |

### Rules

- A View must not call the API. It must call a controller.
- A controller must not hold data rules. It must call the Model.
- The Model must not know about HTTP, routes or pages.
- The backend and the frontend must import `Alumni` from `alumni-model`. Do not copy it.

### Known gaps

- The `alumni-model` crate and the `crates/` folder are not in the repository yet. `AGENTS.md`
  must list the `crates/` folder when you add it.
- Docker builds for `alumni-api` and the frontend must use the repository root as build context
  to read the shared crate.
- Filter queries scan: no indexes exist on `graduation_year`, `degree`, or `full_name` yet.
- `cargo test` needs MongoDB on `localhost:27017` (or sets `MONGO_URI`).
- `docs/ddd.md` defines the target database design. The code follows it.
- LinkedIn company search is not built. It needs Marketing Developer Platform
  approval and a token from an approved app. The Jobicy search covers the same
  need for now.

## Email sending layers

The email subsystem has three layers: Controller, Service, and Provider. All
three layers exist in `alumni-api` today. Provider B is a reserved slot.

```mermaid
flowchart LR
    C["Controller"] --> S["Service"]
    S --> PA["Provider A: Mailtrap"]
    S --> PB["Provider B: reserved"]
    PA --> MT["Mailtrap email API"]
```

| Layer | Job | Where it lives |
| --- | --- | --- |
| Controller | Decides when the app sends mail. Calls the Service. | `services/alumni-api/src/controllers/` |
| Service | Holds the message rules. Builds the message. Selects the provider. | `services/alumni-api/src/services/` |
| Provider | Sends the message through one external email API. | `services/alumni-api/src/providers/` |

The Service sees Provider A and Provider B through one provider interface
(`EmailProvider` in `providers/mod.rs`). Each provider implements this
interface. The admin controller sends mail from the admin panel through
`POST /api/v1/admin/mail`. The auth controller sends the welcome mail at
registration and the password reset link at forgot-password.

### Rules

- A Controller must not call a provider. It calls the Service.
- The Service must not know the request format of a provider.
- A provider must not read the database. The Service gives it a complete message.

### Provider A: Mailtrap

Mailtrap is Provider A. Documentation: <https://docs.mailtrap.io/api-docs>

| Item | Value |
| --- | --- |
| Send endpoint (live) | `POST https://send.api.mailtrap.io/api/send` |
| Send endpoint (bulk) | `POST https://bulk.api.mailtrap.io/api/send` |
| Send endpoint (sandbox) | `POST https://sandbox.api.mailtrap.io/api/send/{sandbox_id}` |
| Auth header | `Authorization: Bearer <token>` |
| API key | System environment variable `MAILTRAP_API_KEY` |
| Sender identity | `MAILTRAP_FROM_EMAIL` (set to `no-reply@kriko.cc` for this project; the code fallback is `no-reply@demomailtrap.co`, a demo domain that reaches only your own account address) and `MAILTRAP_FROM_NAME` (default `Alumni Office`) |
| Sandbox switch | `MAILTRAP_SANDBOX_ID`; set it to send into a sandbox inbox |

Set the API key:

1. Create an API token at <https://mailtrap.io/settings/api-tokens>.
2. Set the system environment variable `MAILTRAP_API_KEY` to the token value.
3. Set `MAILTRAP_FROM_EMAIL` to an address on a domain verified in Mailtrap;
   this project uses `no-reply@kriko.cc`, verified there. Without a verified
   domain, the demo fallback delivers only to your own account address. Compose
   passes the variables to the `alumni-api` container.

Without `MAILTRAP_API_KEY`, mail endpoints answer `503`. A provider failure
answers `502`. Test in the Mailtrap sandbox (set `MAILTRAP_SANDBOX_ID`)
before you use the live endpoint.

Provider B is not selected yet. It will implement the same provider interface.

## Service integrations

The system uses the same three layers for each external service: Controller → Service →
Provider. A new provider implements the interface and the service selects it.

| Service | Purpose | Credential | Where it lives |
| --- | --- | --- | --- |
| Mailtrap (Provider A) | Sends the welcome mail, the password reset link, and admin mail. | `MAILTRAP_API_KEY`; sender `MAILTRAP_FROM_EMAIL=no-reply@kriko.cc` on the verified `kriko.cc` domain | `providers/mailtrap.rs`, `services/mod.rs`, `POST /api/v1/admin/mail` |
| Jobicy | Searches public remote jobs for the Jobs page. | None (keyless) | `providers/jobicy.rs`, `services/job_market.rs`, `GET /api/v1/job-market` |

Mailtrap is the first provider. The admin panel sends one message at a time. Forgot-password
sends a single-use link that resets the password and revokes sessions. The Jobs page shows
external listings from Jobicy next to the alumni postings and credits Jobicy with a link.

## Run

All services run in Docker. You do not need a host toolchain.

```bash
docker compose up --build
```

Then open these addresses:

- Frontend: http://localhost (nginx serves the built app on port 80)
- API: http://localhost:8080/api/v1/alumni

The first `up` command fills MongoDB with sample alumni. The `mongo-seed` container does this.

Copy `.env.example` to `.env` before you start Compose if you want an initial admin account or custom settings:

- `BOOTSTRAP_ADMIN_EMAIL` and `BOOTSTRAP_ADMIN_PASSWORD`: create or promote an initial `admin` user at API startup.
- `REQUIRE_EMAIL_VERIFICATION` and `REQUIRE_SMS_VERIFICATION`: keep `false` until email and SMS providers are wired.
- `MAILTRAP_API_KEY`: the Mailtrap API key for email Provider A. Set it in the system environment or in `.env`.
- `MAILTRAP_FROM_EMAIL` and `MAILTRAP_FROM_NAME`: the sender identity for outgoing mail. `MAILTRAP_FROM_EMAIL` needs a domain that Mailtrap verified.
- `MAILTRAP_SANDBOX_ID`: set it to send into a Mailtrap sandbox instead of live inboxes.
- `APP_BASE_URL`: the public base address used in password reset links, e.g. `http://localhost`. Default `http://localhost`.

## Routes

The SPA has these pages: `/` (home), `/alumni` (list), `/jobs` (job postings),
`/about` (project and poem), `/register` (account registration), `/login`
(sign in and sign out), `/account` (personal profile and password),
`/verification` (unverified paper status), `/student` (student workspace),
`/graduate` (alumni workspace), `/faculty` (announcements console), `/admin`
(admin panel for paper verification and roles), and `/reset-password` (password
reset from an email link). Navigation items and route
access adapt to the user's role: guests see `Home`, `About`, `Register`, and
`Sign in`; `unverified` users see `Home`, `Verification`, `Account`, and
`About`; verified students unlock `Student`, `Alumni`, `Jobs`, and `Account`;
verified alumni unlock `Graduate`, `Alumni`, `Jobs`, and `Account`; academic and
professor roles unlock `Faculty`, `Alumni`, `Jobs`, and `Account`; and `admin`
unlocks `Faculty` and `Admin`. For an unknown path, the SPA redirects to `/404`
and shows the 404 page.

The `/jobs` page lists job postings with All, Active, and Inactive filters. It creates postings
with `POST`, edits them with `PUT`, activates or deactivates them with `PATCH`, and deletes them
with `DELETE`. Non-admin authors publish under their own account id; admins can select an account
or an alumni record from `/api/v1/alumni`. The list reloads after each write.

The page also has a "Remote openings" search. The search calls Jobicy and shows external
listings. It credits Jobicy with a link. The first search uses the query `developer`.

The API has these routes under `/api/v1`. Use port 8080 for the API or port 80 for the gateway.

| Route | Returns |
| --- | --- |
| `GET /api/v1/alumni` | The alumni from MongoDB |
| `GET /api/v1/hello` | `"hello, world"` |
| `GET /api/v1/hello/{variable}` | `"hello, {variable}!"` |
| `GET /api/v1/sum/{num1}/{num2}` | `num1 + num2` as a bare JSON number (f64) |

`ApiAlumniController` serves the alumni JSON routes under `/api/v1/alumni`.
All data lives in MongoDB. A duplicate email fails with status 400. Delete of
an alumni record with announcements fails with status 400.
See `docs/trade-offs.md`.

| Route | Returns |
| --- | --- |
| `POST /api/v1/alumni` | The new alumni record (status 201). Fields: `full_name`, `email`, `graduation_year`, `degree` |
| `GET /api/v1/alumni` | All alumni records, ordered by id |
| `GET /api/v1/alumni/{id}` | One alumni record, or status 404 |
| `PUT /api/v1/alumni/{id}` | Full replacement, or status 404 |
| `PATCH /api/v1/alumni/{id}` | Partial update, or status 404 |
| `DELETE /api/v1/alumni/{id}` | Status 204, 400, or 404 |
| `GET /api/health` | `{"status": "ok"}` |
| `GET /api/swagger` | Swagger UI (redirects to `/api/swagger/`) |

`ApiAnnouncementController` serves the announcement JSON routes under
`/api/v1/announcements`. The same routes also work under `/api/announcements`.
Each announcement links to a user or alumni record through `author_id`. An unknown
`author_id` fails with status 400.

| Route | Returns |
| --- | --- |
| `POST /api/v1/announcements` | The new announcement (status 201). Fields: `title`, `body`, `author_id` |
| `GET /api/v1/announcements` | All announcements, ordered by id |
| `GET /api/v1/announcements/{id}` | One announcement, or status 404 |
| `PUT /api/v1/announcements/{id}` | Full replacement, or status 404 |
| `PATCH /api/v1/announcements/{id}` | Partial update, or status 404 |
| `DELETE /api/v1/announcements/{id}` | Status 204, or status 404 |

`ApiJobPostingController` serves the job posting JSON routes under
`/api/v1/job-postings`. Each posting links to a user or alumni record through
`author_id`. An unknown `author_id` fails with status 400. `is_active`
defaults to `true`; use `GET /api/v1/job-postings?active=true` to hide
inactive rows. Delete of an alumni record with job postings fails with
status 400. Validation rules: `title` is required and at most 120
characters, `company` is required, and `description` and `location` are
optional (absent values store as empty strings).

| Route | Returns |
| --- | --- |
| `POST /api/v1/job-postings` | The new job posting (status 201). Fields: `title` (required, max 120 characters), `company` (required), `employment_type`, `apply_url`, `author_id`, optional `description`, `location`, `is_active` |
| `GET /api/v1/job-postings` | All job postings, ordered by id. Optional query: `active=true` or `active=false` |
| `GET /api/v1/job-postings/{id}` | One job posting, or status 404 |
| `PUT /api/v1/job-postings/{id}` | Full replacement, or status 404 |
| `PATCH /api/v1/job-postings/{id}` | Partial update, or status 404 |
| `DELETE /api/v1/job-postings/{id}` | Status 204, or status 404 |

`ApiJobMarketController` serves `GET /api/v1/job-market`, a keyless search of
the public Jobicy remote job API (<https://jobicy.com/api>). Any signed-in
member may call it. `q` accepts 2 to 64 characters and is sent as the Jobicy
tag; `count` is clamped to 1..=25 (default 10). The answer is
`{source: "jobicy", jobs}`, and each job carries `id`, `title`, `company`,
`location`, `level`, `job_type`, optional `salary`, `url`, and
`published_at`. A query that breaks the length rule answers 400 and a Jobicy
failure answers 502. Jobicy asks for visible attribution and requires every
apply button to link to the original job URL, so the Jobs page must credit
Jobicy with a link.

| Route | Returns |
| --- | --- |
| `GET /api/v1/job-market?q=<query>&count=<1-25>` | Signed in. `{source, jobs}` from Jobicy; `q` is 2 to 64 characters, `count` defaults to 10 |

`AnnouncementController` serves the announcement pages as HTML. An HTML form sends only GET and POST. For this
reason, update and delete are POST routes. After a successful change, the page redirects
(status 303). If the input is not valid, the page shows the error with status 400. If the announcement
does not exist, the page shows an HTML 404 page.

| Route | Returns |
| --- | --- |
| `GET /announcements` | The announcement list and the create form |
| `POST /announcements` | Creates an announcement from the form fields `title`, `body` and `author_id` |
| `GET /announcements/{id}` | The page for one announcement |
| `GET /announcements/{id}/edit` | The edit form for one announcement |
| `POST /announcements/{id}` | Replaces `title`, `body` and `author_id` of one announcement |
| `POST /announcements/{id}/delete` | Deletes one announcement |

`ApiAuthController` serves registration and sessions under `/api/v1/auth`.
New accounts start with the `unverified` role until government papers are
verified.

| Route | Returns |
| --- | --- |
| `POST /api/v1/auth/register` | The new `unverified` user record (status 201), 400 on invalid input or duplicate email, or 403 for `admin`. Sends a welcome email |
| `POST /api/v1/auth/forgot-password` | Status 204 always. Sends a reset link when the account is active, so the answer never reveals whether the account exists |
| `POST /api/v1/auth/reset-password` | Body `{token, new_password}`. Sets the password, revokes all sessions, and answers 204, or 400 on an invalid/expired/reused token or a password that breaks the rules |
| `POST /api/v1/auth/login` | `AuthSession` JSON and `alumni_session` HttpOnly cookie (status 200), or 401 on wrong credentials |
| `POST /api/v1/auth/logout` | Revokes the session and clears `alumni_session` (status 204) |
| `GET /api/v1/auth/me` | Current `User` for the active session (status 200), or 401 when absent or expired |
| `PATCH /api/v1/auth/me` | Updates own profile fields or password after checking `current_password` (status 200) |

Register and forgot-password send mail through Provider A. A mail failure
never fails the request: the API logs a warning and answers as usual. The
reset link is `{APP_BASE_URL}/reset-password?token={raw token}` and works once
for one hour. The database stores only the SHA-256 hash of the token and
removes it when it is used or expires, and a successful reset revokes every
session of that user.

`ApiAdminController` serves administrator endpoints under `/api/v1/admin`.
Every route requires an active session with the `admin` role.

| Route | Returns |
| --- | --- |
| `GET /api/v1/admin/users` | All user accounts, ordered by id |
| `POST /api/v1/admin/users/{id}/verify` | Approves or rejects government-paper verification and revokes active sessions |
| `PATCH /api/v1/admin/users/{id}` | Updates `roles` or `is_active` and revokes active sessions |
| `POST /api/v1/admin/users/{id}/revoke-sessions` | Revokes all active sessions for one user (status 204) |
| `POST /api/v1/admin/mail` | Sends one email through Provider A (Mailtrap). Fields: `to`, `subject`, `text`. Returns `{provider, message_ids}`. Status 400 on invalid fields, 503 without a configured provider, 502 when the provider fails |

The Swagger UI shows all routes, grouped by the tags `ApiAuthController`,
`ApiAdminController`, `ApiAlumniController`, `AnnouncementController`,
`ApiAnnouncementController`, `ApiJobPostingController`, and
`ApiJobMarketController`:
http://localhost:8080/api/swagger. The gateway also serves it at
http://localhost/api/swagger. The gateway proxies `/announcements` to the API.

The gateway on port 80 proxies these short routes to the API: `/hello`, `/hello/{variable}` and
`/sum/{num1}/{num2}`. They return the same responses as the routes without the `/api/v1` prefix.
See `docs/trade-offs.md`.

## Middleware, logs and errors

- The request logger middleware prints one line per request on the terminal:
  `HH:MM:SS METHOD PATH STATUS DURATIONms`. Example:
  `10:15:30 POST /api/v1/job-postings 201 18ms`.
- Responses with status 400 or higher also append the same line to the error log
  file `logs/error.log` (env `ERROR_LOG`). Docker Compose mounts the `api-logs`
  volume at `/app/logs`, so the file survives container restarts.
- The 404 guardian (`default_service` in `services/alumni-api/src/middleware.rs`)
  answers unmatched routes with status 404 and a reason: JSON
  `{"error": "no route matches GET /api/nope"}` under `/api`, and the generic
  HTML 404 page for every other path.
- The SPA redirects unknown paths to `/404`.

## Documentation

- [`BRAND.md`](BRAND.md) - the Pistachio Dream identity: colour, type, borders, motion, tokens.
- [`DESIGN.md`](DESIGN.md) - reference synthesis: what we take from each site, pattern library,
  page recipes.
- `docs/architecture/` - Mermaid diagrams (system context, containers, read flow) and how to view them.
- `docs/backlog.md` - planned work, in priority order.
- `docs/done.md` - log of completed work.
- `docs/trade-offs.md` - decisions and compromises.
- `docs/ddd.md` - target database design (collections, indexes, data rules).

Read `AGENTS.md` for the rules that agents and contributors must obey.
