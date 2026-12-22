import { apiRequest } from "./client";
import type {
  AssignTasksResponse,
  CreateTaskPayload,
  Task,
  UpdateTaskPayload,
  User,
  ViewMyTasksResponse,
} from "../types";

export function listUsers(token: string): Promise<User[]> {
  return apiRequest<User[]>("/users", { token });
}

export function listAllTasks(token: string): Promise<Task[]> {
  return apiRequest<Task[]>("/tasks", { token });
}

export function createTask(
  token: string,
  payload: CreateTaskPayload
): Promise<Task> {
  return apiRequest<Task>("/tasks", {
    method: "POST",
    token,
    body: payload,
  });
}

export function assignTasks(
  token: string,
  taskIds: string[],
  assignedToEmail: string
): Promise<AssignTasksResponse> {
  return apiRequest<AssignTasksResponse>("/tasks/assign", {
    method: "POST",
    token,
    body: {
      task_ids: taskIds,
      assigned_to_email: assignedToEmail,
    },
  });
}

export function updateTask(
  token: string,
  taskId: string,
  payload: UpdateTaskPayload
): Promise<Task> {
  return apiRequest<Task>(`/tasks/${encodeURIComponent(taskId)}`, {
    method: "PATCH",
    token,
    body: payload,
  });
}

export function deleteTask(token: string, taskId: string): Promise<void> {
  return apiRequest<void>(`/tasks/${encodeURIComponent(taskId)}`, {
    method: "DELETE",
    token,
  });
}

export function viewMyTasks(token: string): Promise<ViewMyTasksResponse> {
  return apiRequest<ViewMyTasksResponse>("/tasks/view-my-tasks", { token });
}
