# Task Management App (Rust Axum API + React Frontend)

Repository: https://github.com/MANISRIKUMAR/Full-Stack-Rust-Developer-Coding-Assignment

A full-stack task management application demonstrating:
- **Rust Web API** (`axum`, `tokio`, `sqlx` with SQLite, `argon2`, `jsonwebtoken`, `hmac`/`sha2`)
- **Email-based Two-Factor Authentication (2FA)** with 5-minute expiry, one-time use, and hashed OTP storage
- **Role-Based Access Control (RBAC)** (`admin` vs `staff`)
- **Per-user Caching** on `GET /tasks/view-my-tasks` with automatic invalidation on task creation, assignment, update, and deletion
- **React + TypeScript Frontend** (`vite`) consuming the live Rust API

---

## Project Structure

```text
.
├── .env.example
├── .gitignore
├── AI_USAGE.md
├── README.md
├── backend/
│   ├── Cargo.toml
│   ├── migrations/
│   │   └── 20261222000001_init.sql
│   ├── src/
│   │   ├── auth.rs          # Argon2id, HMAC-SHA256 OTP, JWT, AuthUser & AdminUser extractors
│   │   ├── cache.rs         # TaskCache trait + InMemoryTaskCache with TTL & invalidation
│   │   ├── config.rs        # Environment configuration
│   │   ├── dto.rs           # Request/response Serde DTOs
│   │   ├── email.rs         # Dev email logger (masked DB audit log + dev mailbox)
│   │   ├── error.rs         # Centralized AppError -> HTTP status JSON mapping
│   │   ├── lib.rs           # Router, CORS, DB initialization & migration runner
│   │   ├── main.rs          # Binary entrypoint
│   │   ├── models.rs        # Domain enums & SQLx row models
│   │   ├── state.rs         # Shared AppState
│   │   └── routes/          # auth, dev, health, seed, tasks, users handlers
│   └── tests/
│       └── api_workflow.rs  # End-to-end integration tests
└── frontend/
    ├── index.html
    ├── package.json
    ├── tsconfig.json
    ├── vite.config.ts
    └── src/
        ├── api/             # Typed fetch client + authApi + tasksApi
        ├── components/      # LoginView, AdminView, StaffView, Header, Alert, StatusBadge
        ├── context/         # AuthContext (JWT persistence + /auth/me hydration)
        ├── App.tsx
        ├── index.css
        ├── main.tsx
        └── types.ts
```

---

## Prerequisites

- **Rust** (stable, edition 2021+)
- **Node.js** (18+ / 20+ / 24+) and **npm**

---

## Environment Setup

Copy `.env.example` to `backend/.env` (or `.env` in the repo root) and adjust if needed:

```bash
cp .env.example backend/.env
```

For the frontend, optionally create `frontend/.env` (defaults to `http://127.0.0.1:8080`):

```env
VITE_API_BASE_URL=http://127.0.0.1:8080
```

---

## Backend Setup, Migrations, and Run

SQLx embedded migrations (`backend/migrations/20261222000001_init.sql`) run automatically on startup against SQLite (`sqlite://task_manager.db?mode=rwc` by default).

```bash
cd backend
cargo run
```

The API listens on `http://127.0.0.1:8080` by default.

---

## Frontend Setup and Run

```bash
cd frontend
npm install
npm run dev
```

The frontend runs on `http://localhost:5173`.

---

## Running Tests & Lints

```bash
# Backend integration tests
cargo test --manifest-path backend/Cargo.toml

# Backend lints
cargo clippy --manifest-path backend/Cargo.toml --all-targets -- -D warnings

# Frontend typecheck & production build
npm --prefix frontend run build
```

---

## API Endpoints

| Method | Path | Auth / Role | Purpose |
| :--- | :--- | :--- | :--- |
| `GET` | `/health` | Public | Health check |
| `POST` | `/seed/users` | Public | Idempotently create Admin (`admin@example.com`) and James Bond (`jamesbond@example.com`) |
| `POST` | `/auth/login` | Public | Validate email/password, create 2FA challenge (`login_challenge_id`), trigger email event |
| `GET` | `/dev/email-logs/latest` | Dev only | View latest dev 2FA verification code (optional `?email=...`) |
| `GET` | `/dev/email-logs` | Dev only | View masked `email_logs` table records |
| `POST` | `/auth/verify-2fa` | Public | Verify 6-digit OTP and issue JWT access token |
| `GET` | `/auth/me` | Authenticated | Return current user profile |
| `GET` | `/users` | Admin only | List users for task assignment |
| `POST` | `/tasks` | Admin only | Create a task |
| `GET` | `/tasks` | Admin only | List all tasks |
| `POST` | `/tasks/assign` | Admin only | Assign selected tasks to a user and invalidate their cache |
| `PATCH` | `/tasks/{id}` | Admin only | Update task and invalidate affected users' caches |
| `DELETE` | `/tasks/{id}` | Admin only | Delete task and invalidate assignee cache |
| `GET` | `/tasks/view-my-tasks` | Authenticated | Return tasks assigned to logged-in user with `cache.hit` metadata |

---

## Security & Architecture Notes

### Two-Factor Authentication (2FA)
- `POST /auth/login` validates the Argon2id password hash and returns `login_challenge_id` **without** a JWT.
- A uniform 6-digit OTP is generated using `OsRng`, expires in **5 minutes** (`TWO_FA_EXPIRY_SECONDS=300`), and can only be used **once** (enforced atomically via `UPDATE login_challenges SET used_at = ? WHERE id = ? AND used_at IS NULL`).
- The plaintext OTP is **never** persisted to SQLite: `login_challenges.code_hash` stores `HMAC-SHA256(pepper, challenge_id || ":" || code)` and is verified in constant time (`subtle::ConstantTimeEq`).
- `email_logs.body` masks the code (`******`), while in `APP_ENV=development` the code is printed to the backend console and held in an in-memory dev mailbox exposed via `GET /dev/email-logs/latest`.

### Caching (`InMemoryTaskCache`)
- `GET /tasks/view-my-tasks` checks `TaskCache` keyed by `user_id`.
- First request queries SQLite, stores the payload with a configurable TTL (`CACHE_TTL_SECONDS=300`), and returns `cache.hit = false`.
- Subsequent requests return the cached payload with `cache.hit = true`.
- Creating an assigned task, assigning tasks (`POST /tasks/assign`), updating a task (`PATCH /tasks/{id}`), or deleting a task (`DELETE /tasks/{id}`) invalidates the affected user(s)' cache entries.
- **Limitation:** The default `InMemoryTaskCache` is single-instance (not shared across horizontally scaled backend processes and cleared on restart). The `TaskCache` trait in `backend/src/cache.rs` is designed so a Redis implementation can be swapped in without changing route handlers.

---

## End-to-End Validation Workflow (`curl`)

```bash
# 1. Seed Admin and James Bond
curl -s -X POST http://127.0.0.1:8080/seed/users

# 2. Start Admin login (returns login_challenge_id, no JWT)
curl -s -X POST http://127.0.0.1:8080/auth/login \
  -H "Content-Type: application/json" \
  -d '{"email":"admin@example.com","password":"Admin123!"}'

# 3. Retrieve Admin 2FA code from dev email log
curl -s "http://127.0.0.1:8080/dev/email-logs/latest?email=admin@example.com"

# 4. Verify Admin 2FA to get ADMIN_TOKEN
curl -s -X POST http://127.0.0.1:8080/auth/verify-2fa \
  -H "Content-Type: application/json" \
  -d '{"login_challenge_id":"<ADMIN_CHALLENGE_ID>","code":"<ADMIN_CODE>"}'

# 5. Create 5 tasks as Admin (repeat 5 times with ADMIN_TOKEN)
curl -s -X POST http://127.0.0.1:8080/tasks \
  -H "Authorization: Bearer <ADMIN_TOKEN>" \
  -H "Content-Type: application/json" \
  -d '{"title":"Review MI6 dossier","description":"Analyze latest field report","status":"todo","priority":"high"}'

# 6. Assign 3 tasks to James Bond
curl -s -X POST http://127.0.0.1:8080/tasks/assign \
  -H "Authorization: Bearer <ADMIN_TOKEN>" \
  -H "Content-Type: application/json" \
  -d '{"task_ids":["<TASK_1>","<TASK_2>","<TASK_3>"],"assigned_to_email":"jamesbond@example.com"}'

# 7. Start James Bond login & retrieve his 2FA code
curl -s -X POST http://127.0.0.1:8080/auth/login \
  -H "Content-Type: application/json" \
  -d '{"email":"jamesbond@example.com","password":"Bond007!"}'

curl -s "http://127.0.0.1:8080/dev/email-logs/latest?email=jamesbond@example.com"

# 8. Verify James Bond 2FA to get JAMES_BOND_TOKEN
curl -s -X POST http://127.0.0.1:8080/auth/verify-2fa \
  -H "Content-Type: application/json" \
  -d '{"login_challenge_id":"<BOND_CHALLENGE_ID>","code":"<BOND_CODE>"}'

# 9. Attempt to create a task as James Bond (returns 403 Forbidden)
curl -i -X POST http://127.0.0.1:8080/tasks \
  -H "Authorization: Bearer <JAMES_BOND_TOKEN>" \
  -H "Content-Type: application/json" \
  -d '{"title":"Unauthorized task","priority":"high"}'

# 10. View James Bond's tasks (first call: cache.hit = false, second call: cache.hit = true)
curl -s http://127.0.0.1:8080/tasks/view-my-tasks \
  -H "Authorization: Bearer <JAMES_BOND_TOKEN>"
```

---

## Final Validation Response (`GET /tasks/view-my-tasks`)

First call (`cache.hit = false`):

```json
{
  "user": {
    "email": "jamesbond@example.com",
    "role": "staff"
  },
  "tasks": [
    {
      "id": "65c0417f-4899-4945-a637-de2d67b19b99",
      "title": "Review MI6 dossier",
      "description": "Analyze latest field report",
      "status": "todo",
      "priority": "high",
      "assigned_to": "jamesbond@example.com"
    },
    {
      "id": "5ae0876a-ac97-4cb5-9813-7e711e0ae686",
      "title": "Configure Q-Branch comms",
      "description": "Verify encrypted satellite uplink",
      "status": "todo",
      "priority": "medium",
      "assigned_to": "jamesbond@example.com"
    },
    {
      "id": "0ca3592b-53f3-408c-a079-d3292ecf9ae2",
      "title": "Audit safe house inventory",
      "description": "Check equipment checklist",
      "status": "todo",
      "priority": "low",
      "assigned_to": "jamesbond@example.com"
    }
  ],
  "summary": {
    "total_assigned_tasks": 3
  },
  "cache": {
    "hit": false
  }
}
```

Second call (`cache.hit = true`):

```json
{
  "user": {
    "email": "jamesbond@example.com",
    "role": "staff"
  },
  "tasks": [
    {
      "id": "65c0417f-4899-4945-a637-de2d67b19b99",
      "title": "Review MI6 dossier",
      "description": "Analyze latest field report",
      "status": "todo",
      "priority": "high",
      "assigned_to": "jamesbond@example.com"
    },
    {
      "id": "5ae0876a-ac97-4cb5-9813-7e711e0ae686",
      "title": "Configure Q-Branch comms",
      "description": "Verify encrypted satellite uplink",
      "status": "todo",
      "priority": "medium",
      "assigned_to": "jamesbond@example.com"
    },
    {
      "id": "0ca3592b-53f3-408c-a079-d3292ecf9ae2",
      "title": "Audit safe house inventory",
      "description": "Check equipment checklist",
      "status": "todo",
      "priority": "low",
      "assigned_to": "jamesbond@example.com"
    }
  ],
  "summary": {
    "total_assigned_tasks": 3
  },
  "cache": {
    "hit": true
  }
}
```

---

## Screenshots

### Sign In Screen
![Sign In Screen](screenshots/login-screen.png)

### Seed Users Confirmation (`POST /seed/users`)
![Seed Users](screenshots/seed-users.png)

### Two-Factor Authentication Verification (`POST /auth/verify-2fa`)
![Two-Factor Verification](screenshots/two-factor-verification.png)

### Admin Dashboard & Task Creation
![Admin Dashboard](screenshots/admin-dashboard.png)

### Admin Task Assignment (5 Tasks Created, 3 Assigned to James Bond)
![Admin Task Assignment](screenshots/admin-tasks-assignment.png)

### Staff View (James Bond's 3 Assigned Tasks & Cache Hit)
![Staff My Tasks and Cache Hit](screenshots/staff-my-tasks-cache.png)

### Staff View JSON Response & RBAC 403 Check
![Staff JSON Output and RBAC Check](screenshots/staff-json-rbac.png)
