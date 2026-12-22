import { useAuth } from "../context/AuthContext";
import { RoleBadge } from "./StatusBadge";

export function Header() {
  const { user, logout } = useAuth();

  return (
    <header className="header">
      <div className="header-brand">
        <h1>Task Manager</h1>
        <span className="muted">Rust API · 2FA · RBAC · Cache</span>
      </div>

      {user && (
        <div className="header-user">
          <span>
            <strong>{user.full_name}</strong>{" "}
            <span className="muted">({user.email})</span>
          </span>
          <RoleBadge role={user.role} />
          <button
            type="button"
            className="btn btn-secondary btn-sm"
            onClick={logout}
          >
            Sign out
          </button>
        </div>
      )}
    </header>
  );
}
