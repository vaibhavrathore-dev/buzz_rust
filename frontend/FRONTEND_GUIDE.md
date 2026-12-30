# BUZZ frontend guide

## Run locally

Use Node 22.12+ and npm. From the repository root, start the existing Axum server with `cargo run` in one terminal. Its development database should be `buzz_schema_audit`. Keep database settings in the backend. In another terminal run

```sh
cd frontend
npm ci
npm run dev -- --host 127.0.0.1
```

Open http://127.0.0.1:5173. Vite forwards requests to http://127.0.0.1:3000. To change the local HTTP backend, copy `.env.example` to `.env.local` inside frontend, edit `BUZZ_BACKEND` and restart Vite. The marketing page works without Axum. Registration, login, enrollment and logout can write to whichever server you configure.

## Read the code in this order

| File or directory | Responsibility |
| --- | --- |
| src/main.tsx | Mount React, configure Motion and TanStack Query, map URLs to pages and guard private routes |
| src/pages | Home, Auth, Onboarding and Dashboard |
| src/layouts | Public navigation and the signed-in Workspace |
| src/components | Shared controls, profile details and illustrative phone screens |
| src/types | TypeScript shapes matching the Rust DTOs and serialized response structs |
| src/api/client.ts | HTTP requests, authentication headers, result parsing and errors |
| src/auth/session.ts | Session storage and a subscription for React |
| src/state/academic.ts | Academic selections and enrollment snapshot |
| src/hooks/useChoices.ts | Queries for dependent lists |
| src/animations, src/*.css | Motion settings, Tailwind import and page styles |
| public, src/assets | WebP copy of the original logo and an original campus illustration |
| vite.config.ts | Development proxy, sections adapter and direct auth route handling |
| tests/frontend.spec.ts | Browser tests with isolated network responses |

The earlier static HTML, JS and CSS files are preserved. Vite routes direct visits to /login and /register through index.html so they use React. The original logo is on black. The SVG filter in main.tsx adapts its background and lettering for light surfaces. CSS frames the artwork at its original aspect ratio. The orange signal colour is sampled around #FD8907.

## Follow a login

1. React Router shows Auth at /register or /login. The register prop selects the form. Registration sends username, full_name, email, password and role set to student. A successful response leads to login.
2. The login form posts email and password. The current handler returns HTTP 201 with a plain-text sentence. The client extracts the final token after “Your token is”. If the wording changes, update api.login. A JSON response would make this easier to maintain.
3. The session helper stores only the token for authentication in sessionStorage under buzz.session. It notifies React through useSyncExternalStore. The router now allows /onboarding and /dashboard. The password stays out of storage and query keys.
4. Workspace calls GET /me with the Authorization header using the Bearer scheme. Axum checks the session and returns id, username and email. The UI uses username for the greeting. Server-side authorization remains essential because a browser route guard only controls the UI.
5. POST /logout revokes the session. Successful logout or a protected 401 clears local session and academic data, and React clears the query cache. Failed login shows a credentials error. If logout fails, retry it from the profile menu.

This is tab-scoped prototype storage. Scripts on the page can read it. Avoid untrusted scripts and never share tokens, screenshots of auth headers or exported network traces. For production, consider an HttpOnly cookie design with corresponding server protections.

## Trace college selection through React

Think of a component as a function of its inputs. Workspace loads the profile and its Student component owns the academic state. It passes the current record and an update function down to Onboarding. These arguments are called props. When a student picks a college, the click handler calls update and changes the step. React renders again with the new record.

- Step 1 fetches GET /colleges. Search filters the returned options locally.
- Step 2 enables GET /colleges/{college_id}/departments. The SQL query aliases college_departments.id as id. Each returned department therefore carries the college-specific association.
- Step 3 uses that association in GET /colleges/{cd_id}/programs. Changing college discards the previous department, program and their dependent values. Changing department drops the program and its dependent values.
- Each query key includes the relevant parent IDs. TanStack Query keeps results separate, passes an AbortSignal to fetch, and notifies React when loading, data or error changes. The component then replaces its skeleton with choices, an empty message or a retry action. A slow response for another college cannot populate the current list.

## Understand the write boundary

Step 4 opens a native review dialog. Only **Confirm enrollment** calls POST /enrollments. The client maps the profile id to student_id, selected association to college_d_id and program id to program_id. It also passes numeric batch_year and strings college_roll_no and uni_roll_no. Rust allows an optional university number, but the migration requires a non-null value. Both roll numbers are required here.

Check the JSON result even on HTTP 200. Only CREATED with an enrollment_id advances the flow. STUDENT_PROFILE_NOT_FOUND means the user UUID has no matching students row. Registration inserts a users row only. The current API has no student provisioning route. NO APPLICABLE CURRICULUM means no published curriculum matched the program, association and admission year. If the connection drops during submission, verify the outcome before retrying.

The record under buzz.academic includes the profile ID, selections, draft fields and returned enrollment ID. It survives reloads within the tab. There is no recovery endpoint. After logout, expiry or losing the tab, the frontend cannot tell whether an enrollment exists. Avoid submitting again to restore access.

Step 5 uses the program’s total_semesters. Changing semester clears the selected section. The browser requests GET /api/sections?enrollment_id=…&semester=…. Vite uses Node HTTP to forward GET /sections with those two numbers as a JSON body and the original Authorization header. Browser fetch cannot send that body directly. The returned objects use section_id and section_name. Selecting one updates the tab only. There is no membership write. Timetables, subjects, room assignments and announcements are previews.

## Inspect and extend

In browser DevTools open Network, filter by Fetch/XHR and select a college. Look for the departments URL, status and JSON response. Select a department and compare its id to the programs URL. Review enrollment before confirming and observe that no POST has occurred. Use an isolated database for write tests. The Network panel shows the browser side of the sections adapter.

For a new endpoint, first inspect the route, extractors, returned type and SQL aliases. Add the response type in src/types and a function in src/api/client.ts. Use request with the path and signal for a read, or supply a data object for a JSON POST. For reads, use useQuery with all inputs in the key and an enabled condition for any missing prerequisite. For writes, use useMutation, disable submit while pending and refresh affected queries on success. Render loading, empty, failure and success states separately. Add a matching intercepted response to the browser tests.

For deployment, serve dist with a history fallback to index.html and a same-origin /api reverse proxy that removes the prefix. The Vite adapter is absent from static builds. Provide equivalent sections translation on the server or change Axum to extract query parameters before deploying. The enrollment and sections handlers should also verify ownership against the authenticated session before production use.

## Reproduce checks

```sh
npm run check
npm run lint
npm run build
npx playwright install chromium --only-shell
npm test
```

The browser suite starts or reuses Vite and intercepts the API during form tests. It never needs development records. A separate integration check used a temporary copy of the Rust source and a private PostgreSQL cluster with the migrations, synthetic academic rows and a registered test user. The missing student profile was verified first. Adding the matching student only to that fixture enabled the successful enrollment and sections checks.
