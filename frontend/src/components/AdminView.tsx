import { useCallback, useEffect, useMemo, useState, type FormEvent } from "react";
import { ApiError } from "../api/client";
import {
  assignTasks,
  createTask,
  deleteTask,
  listAllTasks,
  listUsers,
  updateTask,
} from "../api/tasksApi";
import { useAuth } from "../context/AuthContext";
import type { Task, TaskPriority, TaskStatus, User } from "../types";
import { Alert } from "./Alert";
import { PriorityBadge } from "./StatusBadge";

export function AdminView() {
  const { token } = useAuth();

  const [tasks, setTasks] = useState<Task[]>([]);
  const [users, setUsers] = useState<User[]>([]);
  const [selectedIds, setSelectedIds] = useState<string[]>([]);
  const [assigneeEmail, setAssigneeEmail] = useState("jamesbond@example.com");

  const [title, setTitle] = useState("");
  const [description, setDescription] = useState("");
  const [priority, setPriority] = useState<TaskPriority>("medium");
  const [status, setStatus] = useState<TaskStatus>("todo");

  const [loading, setLoading] = useState(true);
  const [submitting, setSubmitting] = useState(false);
  const [error, setError] = useState<string | null>(null);
  const [success, setSuccess] = useState<string | null>(null);

  const loadData = useCallback(async () => {
    if (!token) return;
    setLoading(true);
    setError(null);
    try {
      const [taskList, userList] = await Promise.all([
        listAllTasks(token),
        listUsers(token),
      ]);
      setTasks(taskList);
      setUsers(userList);

      const staffUser = userList.find((u) => u.role === "staff");
      if (staffUser) {
        setAssigneeEmail(staffUser.email);
      }
    } catch (err) {
      setError(
        err instanceof ApiError ? err.message : "Failed to load admin data."
      );
    } finally {
      setLoading(false);
    }
  }, [token]);

  useEffect(() => {
    loadData();
  }, [loadData]);

  const assignedToBondCount = useMemo(
    () =>
      tasks.filter(
        (t) => t.assigned_to_email?.toLowerCase() === "jamesbond@example.com"
      ).length,
    [tasks]
  );

  const handleCreateTask = async (e: FormEvent) => {
    e.preventDefault();
    if (!token) return;
    setError(null);
    setSuccess(null);
    setSubmitting(true);
    try {
      const created = await createTask(token, {
        title: title.trim(),
        description: description.trim(),
        status,
        priority,
      });
      setTasks((prev) => [...prev, created]);
      setTitle("");
      setDescription("");
      setPriority("medium");
      setStatus("todo");
      setSuccess(`Created task "${created.title}".`);
    } catch (err) {
      setError(
        err instanceof ApiError ? err.message : "Failed to create task."
      );
    } finally {
      setSubmitting(false);
    }
  };

  const toggleSelect = (taskId: string) => {
    setSelectedIds((prev) =>
      prev.includes(taskId)
        ? prev.filter((id) => id !== taskId)
        : [...prev, taskId]
    );
  };

  const handleAssignSelected = async () => {
    if (!token || selectedIds.length === 0) return;
    setError(null);
    setSuccess(null);
    setSubmitting(true);
    try {
      const res = await assignTasks(token, selectedIds, assigneeEmail);
      setSelectedIds([]);
      await loadData();
      setSuccess(
        `${res.message} Affected user's task cache has been invalidated.`
      );
    } catch (err) {
      setError(
        err instanceof ApiError ? err.message : "Failed to assign tasks."
      );
    } finally {
      setSubmitting(false);
    }
  };

  const handleStatusChange = async (taskId: string, newStatus: TaskStatus) => {
    if (!token) return;
    setError(null);
    setSuccess(null);
    try {
      const updated = await updateTask(token, taskId, { status: newStatus });
      setTasks((prev) => prev.map((t) => (t.id === taskId ? updated : t)));
      setSuccess(`Updated status for "${updated.title}" to ${newStatus}.`);
    } catch (err) {
      setError(
        err instanceof ApiError ? err.message : "Failed to update task."
      );
    }
  };

  const handleDeleteTask = async (task: Task) => {
    if (!token) return;
    setError(null);
    setSuccess(null);
    try {
      await deleteTask(token, task.id);
      setTasks((prev) => prev.filter((t) => t.id !== task.id));
      setSelectedIds((prev) => prev.filter((id) => id !== task.id));
      setSuccess(`Deleted task "${task.title}".`);
    } catch (err) {
      setError(
        err instanceof ApiError ? err.message : "Failed to delete task."
      );
    }
  };

  const staffOptions = users.filter((u) => u.role === "staff");

  return (
    <main className="container">
      <div className="stats-row">
        <div className="stat-box">
          <div className="stat-label">Total Tasks</div>
          <div className="stat-value">{tasks.length}</div>
        </div>
        <div className="stat-box">
          <div className="stat-label">Assigned to James Bond</div>
          <div className="stat-value">{assignedToBondCount}</div>
        </div>
        <div className="stat-box">
          <div className="stat-label">Selected for Assignment</div>
          <div className="stat-value">{selectedIds.length}</div>
        </div>
      </div>

      {error && <Alert variant="error">{error}</Alert>}
      {success && <Alert variant="success">{success}</Alert>}

      <section className="card">
        <div className="card-header">
          <div>
            <h2>Create Task (Admin Only)</h2>
            <p className="muted" style={{ margin: "2px 0 0" }}>
              Calls <code>POST /tasks</code> with your Admin JWT
            </p>
          </div>
        </div>

        <form onSubmit={handleCreateTask} className="form-grid">
          <div className="field">
            <label htmlFor="task-title">Title</label>
            <input
              id="task-title"
              type="text"
              placeholder="e.g. Review MI6 dossier"
              value={title}
              onChange={(e) => setTitle(e.target.value)}
              required
            />
          </div>

          <div className="field">
            <label htmlFor="task-priority">Priority</label>
            <select
              id="task-priority"
              value={priority}
              onChange={(e) => setPriority(e.target.value as TaskPriority)}
            >
              <option value="high">High</option>
              <option value="medium">Medium</option>
              <option value="low">Low</option>
            </select>
          </div>

          <div className="field full-width">
            <label htmlFor="task-description">Description</label>
            <textarea
              id="task-description"
              rows={2}
              placeholder="Optional details..."
              value={description}
              onChange={(e) => setDescription(e.target.value)}
            />
          </div>

          <div className="field">
            <label htmlFor="task-status">Status</label>
            <select
              id="task-status"
              value={status}
              onChange={(e) => setStatus(e.target.value as TaskStatus)}
            >
              <option value="todo">Todo</option>
              <option value="in_progress">In Progress</option>
              <option value="done">Done</option>
            </select>
          </div>

          <div
            className="field"
            style={{ justifyContent: "flex-end", alignItems: "flex-start" }}
          >
            <button
              type="submit"
              className="btn btn-primary"
              disabled={submitting}
            >
              {submitting ? "Creating..." : "Create Task"}
            </button>
          </div>
        </form>
      </section>

      <section className="card">
        <div className="card-header">
          <div>
            <h2>All Tasks & Assignment</h2>
            <p className="muted" style={{ margin: "2px 0 0" }}>
              Select tasks and assign them via <code>POST /tasks/assign</code>
            </p>
          </div>

          <div className="btn-row">
            <select
              aria-label="Assignee"
              value={assigneeEmail}
              onChange={(e) => setAssigneeEmail(e.target.value)}
              style={{ width: "auto", minWidth: 210 }}
            >
              {(staffOptions.length > 0 ? staffOptions : users).map((u) => (
                <option key={u.id} value={u.email}>
                  {u.full_name} ({u.email})
                </option>
              ))}
            </select>
            <button
              type="button"
              className="btn btn-primary btn-sm"
              onClick={handleAssignSelected}
              disabled={selectedIds.length === 0 || submitting}
            >
              Assign Selected ({selectedIds.length})
            </button>
            <button
              type="button"
              className="btn btn-secondary btn-sm"
              onClick={loadData}
              disabled={loading}
            >
              Refresh
            </button>
          </div>
        </div>

        {loading ? (
          <p className="muted">Loading tasks from Rust API...</p>
        ) : tasks.length === 0 ? (
          <div className="empty-state">
            No tasks created yet. Use the form above to create tasks.
          </div>
        ) : (
          <div className="table-wrap">
            <table>
              <thead>
                <tr>
                  <th style={{ width: 38 }}>Pick</th>
                  <th>Task</th>
                  <th>Priority</th>
                  <th>Status</th>
                  <th>Assigned To</th>
                  <th>Actions</th>
                </tr>
              </thead>
              <tbody>
                {tasks.map((task) => {
                  const checked = selectedIds.includes(task.id);
                  return (
                    <tr key={task.id}>
                      <td>
                        <input
                          type="checkbox"
                          checked={checked}
                          onChange={() => toggleSelect(task.id)}
                          aria-label={`Select ${task.title}`}
                          style={{ width: "auto" }}
                        />
                      </td>
                      <td>
                        <div className="task-title">{task.title}</div>
                        {task.description && (
                          <div className="task-desc">{task.description}</div>
                        )}
                      </td>
                      <td>
                        <PriorityBadge priority={task.priority} />
                      </td>
                      <td>
                        <select
                          aria-label={`Status for ${task.title}`}
                          value={task.status}
                          onChange={(e) =>
                            handleStatusChange(
                              task.id,
                              e.target.value as TaskStatus
                            )
                          }
                          style={{ width: "auto", padding: "4px 8px" }}
                        >
                          <option value="todo">todo</option>
                          <option value="in_progress">in_progress</option>
                          <option value="done">done</option>
                        </select>
                      </td>
                      <td>
                        {task.assigned_to_email ? (
                          <span>{task.assigned_to_email}</span>
                        ) : (
                          <span className="muted">Unassigned</span>
                        )}
                      </td>
                      <td>
                        <button
                          type="button"
                          className="btn btn-danger btn-sm"
                          onClick={() => handleDeleteTask(task)}
                        >
                          Delete
                        </button>
                      </td>
                    </tr>
                  );
                })}
              </tbody>
            </table>
          </div>
        )}
      </section>
    </main>
  );
}
