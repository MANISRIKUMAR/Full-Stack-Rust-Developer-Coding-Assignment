# AI Usage Disclosure

## Tools Used
- **Antigravity AI coding assistant**: Used to scaffold the Rust Axum backend, SQLite SQLx migration, integration tests, React + TypeScript frontend, and documentation.

## What Was Generated vs. Manually Verified & Adjusted
1. **Backend (`backend/`)**:
   - Generated the modular Axum router, DTOs, SQLite schema (`backend/migrations/20261222000001_init.sql`), Argon2id password hashing, HMAC-SHA256 2FA challenge/verification flow, JWT extractors (`AuthUser` and `AdminUser`), `InMemoryTaskCache` (`TaskCache` trait), and integration tests (`backend/tests/api_workflow.rs`).
   - Refined `InMemoryTaskCache::get_user_tasks` in `backend/src/cache.rs` to satisfy `cargo clippy -- -D warnings`.
   - Verified with `cargo test`, `cargo clippy`, and a live HTTP end-to-end validation run against the compiled binary.

2. **Frontend (`frontend/`)**:
   - Generated the React + TypeScript + Vite application with separated API client modules (`src/api/client.ts`, `src/api/authApi.ts`, `src/api/tasksApi.ts`), `AuthContext`, `LoginView`, `AdminView`, and `StaffView`.
   - Added `frontend/src/vite-env.d.ts` after `tsc && vite build` flagged `import.meta.env` typing.
   - Verified with `npm run build` (`tsc && vite build`).
