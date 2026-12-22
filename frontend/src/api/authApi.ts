import { apiRequest } from "./client";
import type {
  AuthTokenResponse,
  DevEmailEntry,
  LoginChallengeResponse,
  SeedUsersResponse,
  User,
} from "../types";

export function seedUsers(): Promise<SeedUsersResponse> {
  return apiRequest<SeedUsersResponse>("/seed/users", {
    method: "POST",
  });
}

export function startLogin(
  email: string,
  password: string
): Promise<LoginChallengeResponse> {
  return apiRequest<LoginChallengeResponse>("/auth/login", {
    method: "POST",
    body: { email, password },
  });
}

export function fetchLatestDevEmail(email?: string): Promise<DevEmailEntry> {
  const qs = email ? `?email=${encodeURIComponent(email)}` : "";
  return apiRequest<DevEmailEntry>(`/dev/email-logs/latest${qs}`);
}

export function verifyTwoFactor(
  loginChallengeId: string,
  code: string
): Promise<AuthTokenResponse> {
  return apiRequest<AuthTokenResponse>("/auth/verify-2fa", {
    method: "POST",
    body: {
      login_challenge_id: loginChallengeId,
      code,
    },
  });
}

export function getMe(token: string): Promise<User> {
  return apiRequest<User>("/auth/me", { token });
}
