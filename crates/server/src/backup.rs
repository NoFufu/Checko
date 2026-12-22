//! Automatic server-side backups: a daily snapshot of all of a user's live
//! records, kept for 14 days. Manual backups and the safety copy taken right
//! before a restore are kept too (the newest five).

use std::time::Duration;

use axum::{
    extract::{Path, State},
    http::{HeaderMap, StatusCode},
    Json,
};
use chrono::{DateTime, Utc};
use serde::Serialize;
use sqlx::{PgPool, Row};
use uuid::Uuid;

use crate::{user_from, ApiError, ApiResult, Shared};

pub async fn migrate(db: &PgPool) -> Result<(), sqlx::Error> {
    for stmt in [
        "CREATE TABLE IF NOT EXISTS backups (
            id BIGSERIAL PRIMARY KEY,
            user_id UUID NOT NULL REFERENCES users(id) ON DELETE CASCADE,
            kind TEXT NOT NULL,
            created_at TIMESTAMPTZ NOT NULL DEFAULT now(),
            count BIGINT NOT NULL,
            data JSONB NOT NULL)",
        "CREATE INDEX IF NOT EXISTS backups_user ON backups (user_id, created_at DESC)",
    ] {
        sqlx::query(stmt).execute(db).await?;
    }
    Ok(())
}

/// Store a snapshot of everything that is not deleted. Returns its id,
/// or `None` when there is nothing to save yet.
async fn snapshot(db: &PgPool, user: Uuid, kind: &str) -> Result<Option<i64>, sqlx::Error> {
    let row = sqlx::query(
        "INSERT INTO backups (user_id, kind, count, data)
         SELECT $1, $2, count(*),
                coalesce(jsonb_agg(jsonb_build_object('kind', kind, 'id', id, 'data', data)), '[]'::jsonb)
         FROM records WHERE user_id = $1 AND data IS NOT NULL
         HAVING count(*) > 0
         RETURNING id",
    )
    .bind(user)
    .bind(kind)
    .fetch_optional(db)
    .await?;
    Ok(row.map(|r| r.get("id")))
}

async fn prune(db: &PgPool, user: Uuid) -> Result<(), sqlx::Error> {
    sqlx::query(
        "DELETE FROM backups WHERE user_id = $1 AND (
            (kind = 'auto' AND created_at < now() - interval '7 days')
            OR (kind <> 'auto' AND id NOT IN (
                SELECT id FROM backups WHERE user_id = $1 AND kind <> 'auto'
                ORDER BY created_at DESC LIMIT 5)))",
    )
    .bind(user)
    .execute(db)
    .await?;
    Ok(())
}

#[derive(Serialize)]
pub struct BackupInfo {
    id: i64,
    kind: String,
    created_at: DateTime<Utc>,
    count: i64,
}

pub async fn list(State(s): State<Shared>, headers: HeaderMap) -> ApiResult<Vec<BackupInfo>> {
    let user = user_from(&headers, &s.db).await?;
    let rows = sqlx::query(
        "SELECT id, kind, created_at, count FROM backups WHERE user_id = $1
         ORDER BY created_at DESC LIMIT 40",
    )
    .bind(user)
    .fetch_all(&s.db)
    .await?;
    Ok(Json(
        rows.into_iter()
            .map(|r| BackupInfo {
                id: r.get("id"),
                kind: r.get("kind"),
                created_at: r.get("created_at"),
                count: r.get("count"),
            })
            .collect(),
    ))
}

pub async fn create(State(s): State<Shared>, headers: HeaderMap) -> ApiResult<Option<i64>> {
    let user = user_from(&headers, &s.db).await?;
    let id = snapshot(&s.db, user, "manual").await?;
    prune(&s.db, user).await?;
    Ok(Json(id))
}

/// Put every record of the backup back (as a fresh change, so all devices
/// pick it up on the next sync). Records created later stay untouched.
pub async fn restore(
    State(s): State<Shared>,
    headers: HeaderMap,
    Path(id): Path<i64>,
) -> ApiResult<i64> {
    let user = user_from(&headers, &s.db).await?;
    let exists = sqlx::query("SELECT 1 FROM backups WHERE id = $1 AND user_id = $2")
        .bind(id)
        .bind(user)
        .fetch_optional(&s.db)
        .await?;
    if exists.is_none() {
        return Err(ApiError(StatusCode::NOT_FOUND, "Sicherung nicht gefunden"));
    }
    snapshot(&s.db, user, "before-restore").await?;
    let done = sqlx::query(
        "INSERT INTO records (user_id, kind, id, updated_at, data)
         SELECT $1, e->>'kind', (e->>'id')::uuid, now(), e->'data'
         FROM backups b, jsonb_array_elements(b.data) e
         WHERE b.id = $2 AND b.user_id = $1
         ON CONFLICT (user_id, kind, id) DO UPDATE
           SET updated_at = EXCLUDED.updated_at, data = EXCLUDED.data, seq = nextval('record_seq')",
    )
    .bind(user)
    .bind(id)
    .execute(&s.db)
    .await?;
    crate::data_changed();
    prune(&s.db, user).await?;
    Ok(Json(done.rows_affected() as i64))
}

/// Once an hour: every user without a daily backup from the last 20 hours gets one.
pub fn spawn_daily(state: Shared) {
    tokio::spawn(async move {
        let mut tick = tokio::time::interval(Duration::from_secs(6 * 3600));
        loop {
            tick.tick().await;
            if let Err(e) = run_daily(&state.db).await {
                eprintln!("backup: {e}");
            }
        }
    });
}

async fn run_daily(db: &PgPool) -> Result<(), sqlx::Error> {
    let users = sqlx::query(
        "SELECT id FROM users u WHERE NOT EXISTS (
            SELECT 1 FROM backups b WHERE b.user_id = u.id AND b.kind = 'auto'
              AND b.created_at > now() - interval '20 hours')",
    )
    .fetch_all(db)
    .await?;
    for u in users {
        let user: Uuid = u.get("id");
        snapshot(db, user, "auto").await?;
        prune(db, user).await?;
    }
    Ok(())
}
