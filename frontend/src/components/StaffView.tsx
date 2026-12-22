import { useCallback, useEffect, useState } from "react";
import { ApiError } from "../api/client";
import { createTask, viewMyTasks } from "../api/tasksApi";
import { useAuth } from "../context/AuthContext";
import type { ViewMyTasksResponse } from "../types";
import { Alert } from "./Alert";
import { CacheBadge, PriorityBadge, StatusBadge } from "./StatusBadge";

export function StaffView() {
  const { token } = useAuth();

  const [data, setData] = useState<ViewMyTasksResponse | null>(null);
  const [loading, setLoading] = useState(true);
  const [error, setError] = useState<string | null>(null);
  const [forbiddenMessage, setForbiddenMessage] = useState<string | null>(null);
  const [testingCreate, setTestingCreate] = useState(false);

  const loadMyTasks = useCallback(async () => {
    if (!token) return;
    setLoading(true);
    setError(null);
    try {
      const res = await viewMyTasks(token);
      setData(res);
    } catch (err) {
      setError(
        err instanceof ApiError ? err.message : "Failed to load your tasks."
      );
    } finally {
      setLoading(false);
    }
  }, [token]);

  useEffect(() => {
    loadMyTasks();
  }, [loadMyTasks]);

  const handleAttemptCreateTask = async () => {
    if (!token) return;
    setForbiddenMessage(null);
    setTestingCreate(true);
    try {
      await createTask(token, {
        title: "Unauthorized Staff Task",
        description: "Staff users should be blocked with 403 Forbidden.",
        status: "todo",
        priority: "low",
      });
      setForbiddenMessage(
        "Unexpected: task creation succeeded (expected 403 Forbidden)."
      );
    } catch (err) {
      if (err instanceof ApiError) {
        setForbiddenMessage(`Blocked (${err.status}): ${err.message}`);
      } else {
        setForbiddenMessage("Request failed unexpectedly.");
      }
    } finally {
      setTestingCreate(false);
    }
  };

  return (
    <main className="container">
      <div className="stats-row">
        <div className="stat-box">
          <div className="stat-label">Assigned Tasks</div>
          <div className="stat-value">
            {data ? data.summary.total_assigned_tasks : "-"}
          </div>
        </div>
        <div className="stat-box">
          <div className="stat-label">Last Response Cache</div>
          <div style={{ marginTop: 6 }}>
            {data ? (
              <CacheBadge hit={data.cache.hit} />
            ) : (
              <span className="muted">-</span>
            )}
          </div>
        </div>
        <div className="stat-box">
          <div className="stat-label">Role</div>
          <div className="stat-value" style={{ textTransform: "capitalize" }}>
            {data ? data.user.role : "staff"}
          </div>
        </div>
      </div>

      {error && <Alert variant="error">{error}</Alert>}

      <section className="card">
        <div className="card-header">
          <div>
            <h2>My Assigned Tasks</h2>
            <p className="muted" style={{ margin: "2px 0 0" }}>
              Fetched live from <code>GET /tasks/view-my-tasks</code>. Click
              Refresh to see <code>cache.hit</code> switch to <code>true</code>.
            </p>
          </div>
          <button
            type="button"
            className="btn btn-primary btn-sm"
            onClick={loadMyTasks}
            disabled={loading}
          >
            {loading ? "Loading..." : "Refresh (Test Cache)"}
          </button>
        </div>

        {loading && !data ? (
          <p className="muted">Loading assigned tasks...</p>
        ) : data && data.tasks.length === 0 ? (
          <div className="empty-state">
            No tasks are currently assigned to you.
          </div>
        ) : (
          <div className="task-card-list">
            {data?.tasks.map((task) => (
              <article key={task.id} className="task-item-card">
                <div>
                  <div className="task-title">{task.title}</div>
                  {task.description && (
                    <div className="task-desc">{task.description}</div>
                  )}
                  <div className="muted" style={{ fontSize: "0.78rem", marginTop: 6 }}>
                    Assigned to: {task.assigned_to}
                  </div>
                </div>
                <div className="btn-row">
                  <PriorityBadge priority={task.priority} />
                  <StatusBadge status={task.status} />
                </div>
              </article>
            ))}
          </div>
        )}

        {data && (
          <pre className="code-box">{JSON.stringify(data, null, 2)}</pre>
        )}
      </section>

      <section className="card">
        <h3>Role-Based Access Check</h3>
        <p className="muted" style={{ marginTop: 0 }}>
          Staff users cannot create tasks. Click below to call{" "}
          <code>POST /tasks</code> with your staff JWT and verify the API
          enforces <code>403 Forbidden</code>.
        </p>

        {forbiddenMessage && <Alert variant="error">{forbiddenMessage}</Alert>}

        <button
          type="button"
          className="btn btn-danger btn-sm"
          onClick={handleAttemptCreateTask}
          disabled={testingCreate}
        >
          {testingCreate ? "Testing..." : "Attempt to Create Task (Expect 403)"}
        </button>
      </section>
    </main>
  );
}
