import type { Role, TaskPriority, TaskStatus } from "../types";

export function RoleBadge({ role }: { role: Role }) {
  return <span className={`badge badge-${role}`}>{role}</span>;
}

export function PriorityBadge({ priority }: { priority: TaskPriority }) {
  return <span className={`badge badge-priority-${priority}`}>{priority}</span>;
}

export function StatusBadge({ status }: { status: TaskStatus }) {
  const label = status.replace("_", " ");
  return <span className={`badge badge-status-${status}`}>{label}</span>;
}

export function CacheBadge({ hit }: { hit: boolean }) {
  return (
    <span className={`badge ${hit ? "badge-cache-hit" : "badge-cache-miss"}`}>
      cache.hit: {hit ? "true" : "false"}
    </span>
  );
}
