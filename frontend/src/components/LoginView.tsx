import { useState, type FormEvent } from "react";
import {
  fetchLatestDevEmail,
  seedUsers,
  startLogin,
  verifyTwoFactor,
} from "../api/authApi";
import { ApiError } from "../api/client";
import { useAuth } from "../context/AuthContext";
import type { LoginChallengeResponse } from "../types";
import { Alert } from "./Alert";

export function LoginView() {
  const { setSession } = useAuth();

  const [email, setEmail] = useState("admin@example.com");
  const [password, setPassword] = useState("Admin123!");
  const [challenge, setChallenge] = useState<LoginChallengeResponse | null>(
    null
  );
  const [otpCode, setOtpCode] = useState("");
  const [devCodeHint, setDevCodeHint] = useState<string | null>(null);

  const [loading, setLoading] = useState(false);
  const [error, setError] = useState<string | null>(null);
  const [success, setSuccess] = useState<string | null>(null);

  const handleSeed = async () => {
    setError(null);
    setSuccess(null);
    setLoading(true);
    try {
      const res = await seedUsers();
      setSuccess(
        `${res.message} (${res.users.map((u) => u.email).join(", ")})`
      );
    } catch (err) {
      setError(err instanceof ApiError ? err.message : "Failed to seed users.");
    } finally {
      setLoading(false);
    }
  };

  const handleStartLogin = async (e: FormEvent) => {
    e.preventDefault();
    setError(null);
    setSuccess(null);
    setDevCodeHint(null);
    setLoading(true);
    try {
      const res = await startLogin(email.trim(), password);
      setChallenge(res);
      setOtpCode("");
      setSuccess(
        `2FA challenge created (expires in ${res.expires_in_seconds}s). No JWT was issued yet.`
      );
    } catch (err) {
      setError(err instanceof ApiError ? err.message : "Login failed.");
    } finally {
      setLoading(false);
    }
  };

  const handleFetchDevCode = async () => {
    if (!challenge) return;
    setError(null);
    setLoading(true);
    try {
      const latest = await fetchLatestDevEmail(challenge.email);
      setOtpCode(latest.verification_code);
      setDevCodeHint(
        `Loaded from GET /dev/email-logs/latest for ${latest.recipient_email}`
      );
    } catch (err) {
      setError(
        err instanceof ApiError
          ? err.message
          : "Could not fetch dev email log."
      );
    } finally {
      setLoading(false);
    }
  };

  const handleVerify2fa = async (e: FormEvent) => {
    e.preventDefault();
    if (!challenge) return;
    setError(null);
    setSuccess(null);
    setLoading(true);
    try {
      const auth = await verifyTwoFactor(
        challenge.login_challenge_id,
        otpCode.trim()
      );
      setSession(auth);
    } catch (err) {
      setError(
        err instanceof ApiError ? err.message : "2FA verification failed."
      );
    } finally {
      setLoading(false);
    }
  };

  const resetChallenge = () => {
    setChallenge(null);
    setOtpCode("");
    setDevCodeHint(null);
    setError(null);
    setSuccess(null);
  };

  const fillAccount = (targetEmail: string, targetPassword: string) => {
    resetChallenge();
    setEmail(targetEmail);
    setPassword(targetPassword);
  };

  return (
    <main className="container container-narrow">
      <div className="card">
        <div className="card-header">
          <div>
            <h2>{challenge ? "Verify Two-Factor Code" : "Sign In"}</h2>
            <p className="muted" style={{ margin: "4px 0 0" }}>
              {challenge
                ? `Step 2 of 2: Enter the 6-digit code sent to ${challenge.email}`
                : "Step 1 of 2: Validate credentials to trigger a 2FA email challenge"}
            </p>
          </div>
          {!challenge && (
            <button
              type="button"
              className="btn btn-secondary btn-sm"
              onClick={handleSeed}
              disabled={loading}
            >
              Seed Users
            </button>
          )}
        </div>

        {error && <Alert variant="error">{error}</Alert>}
        {success && <Alert variant="success">{success}</Alert>}

        {!challenge ? (
          <form onSubmit={handleStartLogin}>
            <div className="field">
              <label htmlFor="email">Email</label>
              <input
                id="email"
                type="email"
                value={email}
                onChange={(e) => setEmail(e.target.value)}
                required
                autoComplete="username"
              />
            </div>

            <div className="field">
              <label htmlFor="password">Password</label>
              <input
                id="password"
                type="password"
                value={password}
                onChange={(e) => setPassword(e.target.value)}
                required
                autoComplete="current-password"
              />
            </div>

            <button
              type="submit"
              className="btn btn-primary"
              style={{ width: "100%", marginTop: 6 }}
              disabled={loading}
            >
              {loading ? "Starting login..." : "Continue to 2FA"}
            </button>

            <div className="quick-fill-box">
              <div className="muted" style={{ marginBottom: 8 }}>
                Local dev validation accounts (click Seed Users first):
              </div>
              <div className="btn-row">
                <button
                  type="button"
                  className="btn btn-secondary btn-sm"
                  onClick={() => fillAccount("admin@example.com", "Admin123!")}
                >
                  Fill Admin
                </button>
                <button
                  type="button"
                  className="btn btn-secondary btn-sm"
                  onClick={() =>
                    fillAccount("jamesbond@example.com", "Bond007!")
                  }
                >
                  Fill James Bond
                </button>
              </div>
            </div>
          </form>
        ) : (
          <form onSubmit={handleVerify2fa}>
            <div className="alert alert-info">
              <div>
                <strong>login_challenge_id:</strong>
              </div>
              <div className="mono">{challenge.login_challenge_id}</div>
            </div>

            <div className="field">
              <label htmlFor="otp-code">6-digit verification code</label>
              <input
                id="otp-code"
                type="text"
                inputMode="numeric"
                maxLength={6}
                placeholder="123456"
                value={otpCode}
                onChange={(e) => setOtpCode(e.target.value)}
                required
              />
              {devCodeHint && (
                <span className="muted" style={{ fontSize: "0.78rem" }}>
                  {devCodeHint}
                </span>
              )}
            </div>

            <div className="btn-row" style={{ marginTop: 12 }}>
              <button
                type="submit"
                className="btn btn-primary"
                disabled={loading}
              >
                {loading ? "Verifying..." : "Verify & Sign In"}
              </button>
              <button
                type="button"
                className="btn btn-secondary"
                onClick={handleFetchDevCode}
                disabled={loading}
              >
                Fetch Dev Email Code
              </button>
              <button
                type="button"
                className="btn btn-secondary"
                onClick={resetChallenge}
                disabled={loading}
              >
                Back
              </button>
            </div>
          </form>
        )}
      </div>
    </main>
  );
}
