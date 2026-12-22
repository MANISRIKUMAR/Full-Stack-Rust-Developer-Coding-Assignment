export type Role = "admin" | "staff";
export type TaskStatus = "todo" | "in_progress" | "done";
export type TaskPriority = "low" | "medium" | "high";

export interface User {
  id: string;
  full_name: string;
  email: string;
  role: Role;
  created_at: string;
  updated_at: string;
}

export interface LoginChallengeResponse {
  login_challenge_id: string;
  email: string;
  expires_in_seconds: number;
  message: string;
}

export interface DevEmailEntry {
  id: string;
  challenge_id: string;
  recipient_email: string;
  subject: string;
  verification_code: string;
  expires_at: string;
  created_at: string;
}

export interface AuthTokenResponse {
  access_token: string;
  token_type: string;
  expires_in_seconds: number;
  user: User;
}

export interface SeedUsersResponse {
  message: string;
  users: User[];
}

export interface Task {
  id: string;
  title: string;
  description: string;
  status: TaskStatus;
  priority: TaskPriority;
  created_by_id: string;
  assigned_to_id: string | null;
  assigned_to_email: string | null;
  assigned_to_name: string | null;
  created_at: string;
  updated_at: string;
}

export interface CreateTaskPayload {
  title: string;
  description: string;
  status: TaskStatus;
  priority: TaskPriority;
}

export interface UpdateTaskPayload {
  title?: string;
  description?: string;
  status?: TaskStatus;
  priority?: TaskPriority;
  assigned_to_email?: string;
  unassign?: boolean;
}

export interface AssignTasksResponse {
  message: string;
  assigned_to: string;
  updated_count: number;
  tasks: Task[];
}

export interface MyTaskItem {
  id: string;
  title: string;
  description: string;
  status: TaskStatus;
  priority: TaskPriority;
  assigned_to: string;
}

export interface ViewMyTasksResponse {
  user: {
    email: string;
    role: Role;
  };
  tasks: MyTaskItem[];
  summary: {
    total_assigned_tasks: number;
  };
  cache: {
    hit: boolean;
  };
}
