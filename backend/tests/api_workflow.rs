use axum::{
    body::Body,
    http::{header, Request, StatusCode},
    Router,
};
use chrono::{Duration, Utc};
use http_body_util::BodyExt;
use serde_json::{json, Value};
use sqlx::SqlitePool;
use task_manager_api::{build_app, build_state, config::Config, init_db};
use tower::ServiceExt;

async fn setup_test_app() -> (Router, SqlitePool) {
    let mut config = Config::from_env();
    config.app_env = "test".to_string();
    config.database_url = "sqlite::memory:".to_string();
    config.jwt_secret = "test-jwt-secret-key-at-least-32-characters-long".to_string();
    config.two_fa_pepper = "test-two-fa-pepper-secret-key".to_string();
    config.two_fa_expiry_seconds = 300;
    config.cache_ttl_seconds = 300;

    let pool = init_db(&config.database_url)
        .await
        .expect("Failed to initialize in-memory SQLite DB");
    let state = build_state(pool.clone(), config);
    let app = build_app(state);
    (app, pool)
}

async fn send_json(
    app: &Router,
    method: &str,
    uri: &str,
    token: Option<&str>,
    body: Option<Value>,
) -> (StatusCode, Value) {
    let mut builder = Request::builder().method(method).uri(uri);
    if let Some(tok) = token {
        builder = builder.header(header::AUTHORIZATION, format!("Bearer {tok}"));
    }
    let req_body = if let Some(b) = body {
        builder = builder.header(header::CONTENT_TYPE, "application/json");
        Body::from(b.to_string())
    } else {
        Body::empty()
    };

    let response = app
        .clone()
        .oneshot(builder.body(req_body).unwrap())
        .await
        .unwrap();

    let status = response.status();
    let bytes = response.into_body().collect().await.unwrap().to_bytes();
    let json = if bytes.is_empty() {
        Value::Null
    } else {
        serde_json::from_slice(&bytes).unwrap_or(Value::Null)
    };
    (status, json)
}

async fn login_with_2fa(app: &Router, email: &str, password: &str) -> (String, String, String) {
    let (status, login_res) = send_json(
        app,
        "POST",
        "/auth/login",
        None,
        Some(json!({ "email": email, "password": password })),
    )
    .await;
    assert_eq!(status, StatusCode::OK, "login failed: {login_res}");
    assert!(
        login_res.get("access_token").is_none(),
        "login must NOT return JWT immediately"
    );

    let challenge_id = login_res["login_challenge_id"].as_str().unwrap().to_string();

    let (email_status, email_res) = send_json(
        app,
        "GET",
        &format!("/dev/email-logs/latest?email={email}"),
        None,
        None,
    )
    .await;
    assert_eq!(email_status, StatusCode::OK);
    let code = email_res["verification_code"].as_str().unwrap().to_string();
    assert_eq!(code.len(), 6);

    let (verify_status, verify_res) = send_json(
        app,
        "POST",
        "/auth/verify-2fa",
        None,
        Some(json!({
            "login_challenge_id": challenge_id,
            "code": code
        })),
    )
    .await;
    assert_eq!(verify_status, StatusCode::OK, "verify failed: {verify_res}");
    let token = verify_res["access_token"].as_str().unwrap().to_string();
    (token, challenge_id, code)
}

#[tokio::test]
async fn full_assignment_workflow_rbac_and_caching() {
    let (app, pool) = setup_test_app().await;

    // 1. Seed Admin and James Bond (idempotent).
    let (status, seed_res) = send_json(&app, "POST", "/seed/users", None, None).await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(seed_res["users"].as_array().unwrap().len(), 2);

    let (status2, seed_res2) = send_json(&app, "POST", "/seed/users", None, None).await;
    assert_eq!(status2, StatusCode::OK);
    assert_eq!(seed_res2["users"].as_array().unwrap().len(), 2);

    // 2. Protected route without token returns 401.
    let (unauth_status, _) = send_json(&app, "GET", "/tasks/view-my-tasks", None, None).await;
    assert_eq!(unauth_status, StatusCode::UNAUTHORIZED);

    // 3. Admin login + 2FA.
    let (admin_token, admin_challenge_id, admin_code) =
        login_with_2fa(&app, "admin@example.com", "Admin123!").await;

    // Verify plaintext OTP is NOT stored in login_challenges or email_logs.
    let stored_hash: String =
        sqlx::query_scalar("SELECT code_hash FROM login_challenges WHERE id = ?")
            .bind(&admin_challenge_id)
            .fetch_one(&pool)
            .await
            .unwrap();
    assert!(!stored_hash.contains(&admin_code));

    let stored_email_body: String =
        sqlx::query_scalar("SELECT body FROM email_logs WHERE challenge_id = ?")
            .bind(&admin_challenge_id)
            .fetch_one(&pool)
            .await
            .unwrap();
    assert!(!stored_email_body.contains(&admin_code));

    // Reusing the same 2FA code must fail.
    let (reuse_status, _) = send_json(
        &app,
        "POST",
        "/auth/verify-2fa",
        None,
        Some(json!({
            "login_challenge_id": admin_challenge_id,
            "code": admin_code
        })),
    )
    .await;
    assert_eq!(reuse_status, StatusCode::UNAUTHORIZED);

    // 4. Create exactly 5 tasks as Admin.
    let specs = [
        ("Review MI6 dossier", "Analyze latest field report", "high"),
        ("Configure Q-Branch comms", "Verify encrypted satellite uplink", "medium"),
        ("Audit safe house inventory", "Check equipment checklist", "low"),
        ("Prepare quarterly budget", "Internal admin review", "medium"),
        ("Schedule team briefing", "Weekly status sync", "low"),
    ];

    let mut task_ids = Vec::new();
    for (title, description, priority) in specs {
        let (status, task) = send_json(
            &app,
            "POST",
            "/tasks",
            Some(&admin_token),
            Some(json!({
                "title": title,
                "description": description,
                "status": "todo",
                "priority": priority
            })),
        )
        .await;
        assert_eq!(status, StatusCode::CREATED, "create task failed: {task}");
        task_ids.push(task["id"].as_str().unwrap().to_string());
    }
    assert_eq!(task_ids.len(), 5);

    // 5. Assign exactly 3 tasks to James Bond.
    let (assign_status, assign_res) = send_json(
        &app,
        "POST",
        "/tasks/assign",
        Some(&admin_token),
        Some(json!({
            "task_ids": &task_ids[0..3],
            "assigned_to_email": "jamesbond@example.com"
        })),
    )
    .await;
    assert_eq!(assign_status, StatusCode::OK, "assign failed: {assign_res}");
    assert_eq!(assign_res["updated_count"], 3);

    // 6. Login as James Bond + 2FA.
    let (bond_token, _, _) = login_with_2fa(&app, "jamesbond@example.com", "Bond007!").await;

    // 7. James Bond attempts to create a task -> MUST be 403 Forbidden.
    let (forbid_create, _) = send_json(
        &app,
        "POST",
        "/tasks",
        Some(&bond_token),
        Some(json!({
            "title": "Unauthorized Task",
            "priority": "high"
        })),
    )
    .await;
    assert_eq!(forbid_create, StatusCode::FORBIDDEN);

    // James Bond cannot assign tasks or list all tasks either.
    let (forbid_assign, _) = send_json(
        &app,
        "POST",
        "/tasks/assign",
        Some(&bond_token),
        Some(json!({
            "task_ids": [&task_ids[3]],
            "assigned_to_email": "jamesbond@example.com"
        })),
    )
    .await;
    assert_eq!(forbid_assign, StatusCode::FORBIDDEN);

    let (forbid_list_all, _) = send_json(&app, "GET", "/tasks", Some(&bond_token), None).await;
    assert_eq!(forbid_list_all, StatusCode::FORBIDDEN);

    // 8. First GET /tasks/view-my-tasks -> cache.hit = false, 3 tasks.
    let (view1_status, view1) =
        send_json(&app, "GET", "/tasks/view-my-tasks", Some(&bond_token), None).await;
    assert_eq!(view1_status, StatusCode::OK);
    assert_eq!(view1["user"]["email"], "jamesbond@example.com");
    assert_eq!(view1["user"]["role"], "staff");
    assert_eq!(view1["summary"]["total_assigned_tasks"], 3);
    assert_eq!(view1["tasks"].as_array().unwrap().len(), 3);
    assert_eq!(view1["cache"]["hit"], false);

    // 9. Second GET /tasks/view-my-tasks -> cache.hit = true.
    let (view2_status, view2) =
        send_json(&app, "GET", "/tasks/view-my-tasks", Some(&bond_token), None).await;
    assert_eq!(view2_status, StatusCode::OK);
    assert_eq!(view2["summary"]["total_assigned_tasks"], 3);
    assert_eq!(view2["cache"]["hit"], true);

    // 10. Updating one of James Bond's tasks invalidates his cache.
    let (patch_status, _) = send_json(
        &app,
        "PATCH",
        &format!("/tasks/{}", task_ids[0]),
        Some(&admin_token),
        Some(json!({ "status": "in_progress" })),
    )
    .await;
    assert_eq!(patch_status, StatusCode::OK);

    let (view3_status, view3) =
        send_json(&app, "GET", "/tasks/view-my-tasks", Some(&bond_token), None).await;
    assert_eq!(view3_status, StatusCode::OK);
    assert_eq!(view3["cache"]["hit"], false);
    assert_eq!(view3["tasks"][0]["status"], "in_progress");

    // Next call hits cache again.
    let (_, view4) = send_json(&app, "GET", "/tasks/view-my-tasks", Some(&bond_token), None).await;
    assert_eq!(view4["cache"]["hit"], true);

    // Assigning another task to James Bond also invalidates his cache.
    let (reassign_status, _) = send_json(
        &app,
        "POST",
        "/tasks/assign",
        Some(&admin_token),
        Some(json!({
            "task_ids": [&task_ids[3]],
            "assigned_to_email": "jamesbond@example.com"
        })),
    )
    .await;
    assert_eq!(reassign_status, StatusCode::OK);

    let (_, view5) = send_json(&app, "GET", "/tasks/view-my-tasks", Some(&bond_token), None).await;
    assert_eq!(view5["cache"]["hit"], false);
    assert_eq!(view5["summary"]["total_assigned_tasks"], 4);
}

#[tokio::test]
async fn rejects_invalid_and_expired_2fa_codes() {
    let (app, pool) = setup_test_app().await;
    send_json(&app, "POST", "/seed/users", None, None).await;

    // Wrong password rejected.
    let (bad_login, _) = send_json(
        &app,
        "POST",
        "/auth/login",
        None,
        Some(json!({ "email": "admin@example.com", "password": "wrong" })),
    )
    .await;
    assert_eq!(bad_login, StatusCode::UNAUTHORIZED);

    // Valid login creates challenge.
    let (_, login_res) = send_json(
        &app,
        "POST",
        "/auth/login",
        None,
        Some(json!({ "email": "admin@example.com", "password": "Admin123!" })),
    )
    .await;
    let challenge_id = login_res["login_challenge_id"].as_str().unwrap().to_string();

    // Wrong OTP rejected.
    let (wrong_otp, _) = send_json(
        &app,
        "POST",
        "/auth/verify-2fa",
        None,
        Some(json!({
            "login_challenge_id": challenge_id,
            "code": "000000"
        })),
    )
    .await;
    assert_eq!(wrong_otp, StatusCode::UNAUTHORIZED);

    // Fetch real code, then manually expire challenge in DB.
    let (_, email_res) = send_json(
        &app,
        "GET",
        "/dev/email-logs/latest?email=admin@example.com",
        None,
        None,
    )
    .await;
    let real_code = email_res["verification_code"].as_str().unwrap().to_string();

    let expired_at = (Utc::now() - Duration::minutes(1)).to_rfc3339();
    sqlx::query("UPDATE login_challenges SET expires_at = ? WHERE id = ?")
        .bind(&expired_at)
        .bind(&challenge_id)
        .execute(&pool)
        .await
        .unwrap();

    // Expired OTP must be rejected even if the code itself is correct.
    let (expired_status, expired_res) = send_json(
        &app,
        "POST",
        "/auth/verify-2fa",
        None,
        Some(json!({
            "login_challenge_id": challenge_id,
            "code": real_code
        })),
    )
    .await;
    assert_eq!(expired_status, StatusCode::UNAUTHORIZED);
    assert!(expired_res["message"]
        .as_str()
        .unwrap()
        .to_lowercase()
        .contains("expired"));
}
