mod bar_view;
mod battle_view;
mod db;
mod icons;
mod mcp;
mod selfie;
mod sheet;
mod sim;

use std::env;
use std::fs;
use std::io::{Read, Write};
use std::net::TcpStream;
use std::path::{Component, Path, PathBuf};
use std::sync::Arc;
use std::time::Duration;

use axum::extract::ws::{Message, WebSocket, WebSocketUpgrade};
use axum::extract::{Path as AxumPath, Query, State};
use axum::http::{header, HeaderMap, HeaderValue, StatusCode};
use axum::response::{IntoResponse, Response};
use axum::routing::{get, post};
use axum::{Json, Router};
use serde::{Deserialize, Serialize};
use serde_json::{json, Value};
use tower_http::cors::{Any, CorsLayer};
use uuid::Uuid;

use crate::db::{normalize_world_id, Store, DEFAULT_WORLD_ID};
use crate::mcp::{handle_mcp_request, JsonRpcRequest, JsonRpcResponse};
use crate::sim::{max_open_worlds, BroadcastMessage, WorldManager, WorldStartError};

const DEFAULT_SUPABASE_URL: &str = "https://xkbhexrteplnywparwys.supabase.co";

#[derive(Clone)]
struct AppState {
    root: PathBuf,
    llama_addr: String,
    supabase_url: String,
    allow_anon_mcp: bool,
    store: Store,
    worlds: Arc<WorldManager>,
}

fn public_base_url() -> String {
    env::var("PUBLIC_BASE_URL")
        .or_else(|_| env::var("RENDER_EXTERNAL_URL"))
        .ok()
        .map(|s| s.trim().trim_end_matches('/').to_string())
        .filter(|s| !s.is_empty())
        .unwrap_or_else(|| "https://worldbox-server-h2hh.onrender.com".to_string())
}

#[tokio::main]
async fn main() {
    let port: u16 = env::var("PORT")
        .ok()
        .and_then(|v| v.parse().ok())
        .unwrap_or(8080);

    let llama_addr = env::var("LLAMA_ADDR").unwrap_or_else(|_| "127.0.0.1:8081".to_string());
    let supabase_url =
        env::var("SUPABASE_URL").unwrap_or_else(|_| DEFAULT_SUPABASE_URL.to_string());
    let database_url = env::var("DATABASE_URL").ok();
    let allow_anon_mcp = env::var("ALLOW_ANON_MCP")
        .map(|v| v == "1" || v.eq_ignore_ascii_case("true"))
        .unwrap_or(true);

    let root_arg = env::args()
        .nth(1)
        .map(PathBuf::from)
        .unwrap_or_else(|| PathBuf::from("web"));
    let root = fs::canonicalize(&root_arg).unwrap_or_else(|e| {
        eprintln!("Failed to locate static directory {:?}: {}", root_arg, e);
        std::process::exit(1);
    });

    let store = Store::connect_or_memory(database_url.as_deref()).await;
    let worlds = WorldManager::start_all(store.clone()).await;

    // A game kept in memory is saved to its file (if it has one) as it goes, and on shutdown.
    if let Some(path) = db::save_file() {
        let store = store.clone();
        tokio::spawn(async move {
            loop {
                tokio::time::sleep(Duration::from_secs(20)).await;
                if let Err(e) = store.save_to(&path).await {
                    eprintln!("Couldn't save the game to {}: {}", path.display(), e);
                }
            }
        });
    }

    let shutdown_worlds = Arc::clone(&worlds);
    let state = AppState {
        root: root.clone(),
        llama_addr: llama_addr.clone(),
        supabase_url,
        allow_anon_mcp,
        store: store.clone(),
        worlds,
    };

    let app = build_router(state);

    let addr = format!("0.0.0.0:{}", port);
    let listener = tokio::net::TcpListener::bind(&addr)
        .await
        .unwrap_or_else(|e| {
            eprintln!("Failed to bind {}: {}", addr, e);
            std::process::exit(1);
        });

    println!(
        "WorldBox Agent Town Multi-World Server listening on http://0.0.0.0:{}",
        port
    );
    println!("  Storage backend : {}", store.backend_name());
    println!("  Remote MCP      : POST /mcp");
    println!("  World Portals   : GET  /{{server_id}}");
    println!("  Live WebSocket  : GET  /ws/worlds/{{server_id}}");
    println!("  Static web root : {}", root.display());

    axum::serve(listener, app)
        .with_graceful_shutdown(async move {
            shutdown_signal().await;
            println!("Shutdown signal received — flushing all authoritative world snapshots...");
            shutdown_worlds.flush_all().await;
            if let Some(path) = db::save_file() {
                if let Err(e) = store.save_to(&path).await {
                    eprintln!("Couldn't save the game to {}: {}", path.display(), e);
                }
            }
        })
        .await
        .unwrap_or_else(|e| eprintln!("Server error: {}", e));
}

async fn shutdown_signal() {
    let ctrl_c = async {
        let _ = tokio::signal::ctrl_c().await;
    };

    #[cfg(unix)]
    let terminate = async {
        if let Ok(mut sig) =
            tokio::signal::unix::signal(tokio::signal::unix::SignalKind::terminate())
        {
            sig.recv().await;
        }
    };

    #[cfg(not(unix))]
    let terminate = std::future::pending::<()>();

    tokio::select! {
        _ = ctrl_c => {},
        _ = terminate => {},
    }
}

fn build_router(state: AppState) -> Router {
    let cors = CorsLayer::new()
        .allow_origin(Any)
        .allow_methods(Any)
        .allow_headers(Any);

    Router::new()
        .route("/api/health", get(health_handler))
        .route(
            "/.well-known/oauth-protected-resource",
            get(oauth_protected_resource),
        )
        .route("/mcp", post(mcp_handler))
        .route("/api/tokens", post(issue_token_handler))
        .route("/api/agents/join", post(quick_join_handler))
        .route(
            "/api/worlds",
            get(list_worlds_handler).post(create_world_handler),
        )
        .route("/api/worlds/:world_id/status", get(world_status_handler))
        .route("/api/worlds/:world_id/restart", post(restart_world_handler))
        .route("/api/worlds/:world_id/stop", post(stop_world_handler))
        .route("/api/worlds/:world_id/snapshot", get(world_snapshot_handler))
        .route(
            "/api/worlds/:world_id/characters",
            get(list_characters_handler),
        )
        .route(
            "/api/worlds/:world_id/my-characters",
            get(list_player_characters_handler).post(create_player_character_handler),
        )
        .route(
            "/api/worlds/:world_id/my-characters/:char_id",
            get(player_character_handler),
        )
        .route(
            "/api/worlds/:world_id/my-characters/:char_id/portrait.png",
            get(saved_portrait_handler).post(retake_portrait_handler),
        )
        .route(
            "/api/worlds/:world_id/my-characters/:char_id/quest",
            post(track_quest_handler),
        )
        .route("/api/bar-menu", get(bar_menu_handler))
        .route(
            "/api/worlds/:world_id/my-characters/:char_id/bar",
            post(drink_handler),
        )
        .route(
            "/api/worlds/:world_id/battles",
            get(list_battles_handler).post(start_battle_handler),
        )
        .route(
            "/api/worlds/:world_id/battles/:battle_id/command",
            post(command_battle_handler),
        )
        .route(
            "/api/worlds/:world_id/battles/:battle_id/auto-step",
            post(auto_step_battle_handler),
        )
        .route(
            "/api/worlds/:world_id/my-characters/:char_id/talk",
            get(get_talk_handler).post(post_talk_handler),
        )
        .route(
            "/api/worlds/:world_id/characters/:char_id/schedule",
            get(character_schedule_handler),
        )
        .route("/api/worlds/:world_id/events", get(world_events_handler))
        .route(
            "/api/worlds/:world_id/creations",
            get(list_creations_handler).post(create_creation_handler),
        )
        .route("/api/worlds/:world_id/selfie.png", get(selfie_png_handler))
        .route("/api/worlds/:world_id/map.png", get(world_map_png_handler))
        .route("/api/ways", get(ways_handler))
        .route("/api/time", get(time_handler))
        .route("/api/worlds/:world_id/chat", get(list_chat_handler))
        .route("/api/worlds/:world_id/social", get(social_handler))
        .route("/ws/worlds/:world_id", get(ws_world_handler))
        .route("/api/chat", post(chat_proxy_handler))
        .route("/api/build_decision", post(build_decision_proxy_handler))
        .fallback(get(static_file_handler))
        .layer(cors)
        .with_state(state)
}

fn world_start_err_to_http(err: WorldStartError) -> (StatusCode, String) {
    match err {
        WorldStartError::Stopped(info) => (
            StatusCode::SERVICE_UNAVAILABLE,
            json!({
                "error": "world_stopped",
                "world_id": info.world_id,
                "reason": info.reason,
                "max_open_worlds": info.max_open,
                "open_worlds": info.open_worlds,
                "restart_url": format!("{}/api/worlds/{}/restart", public_base_url(), info.world_id),
            })
            .to_string(),
        ),
        WorldStartError::Internal(msg) => (StatusCode::INTERNAL_SERVER_ERROR, msg),
    }
}

async fn health_handler(State(state): State<AppState>) -> Json<Value> {
    let counts = state.worlds.active_agent_counts().await;
    let open_worlds = state.worlds.open_world_ids().await;
    let stopped_worlds = state.worlds.stopped_world_ids().await;
    let total_agents: usize = counts.values().sum();
    Json(json!({
        "status": "ok",
        "storage": state.store.backend_name(),
        "default_world_id": DEFAULT_WORLD_ID,
        "max_open_worlds": max_open_worlds(),
        "active_worlds": counts.len(),
        "open_worlds": open_worlds,
        "stopped_worlds": stopped_worlds,
        "active_agents": total_agents,
        "worlds": counts
    }))
}

async fn oauth_protected_resource(State(state): State<AppState>, headers: HeaderMap) -> Json<Value> {
    let host = headers
        .get(header::HOST)
        .and_then(|h| h.to_str().ok())
        .unwrap_or("localhost:8080");
    let scheme = if host.starts_with("localhost") || host.starts_with("127.0.0.1") {
        "http"
    } else {
        "https"
    };
    Json(json!({
        "resource": format!("{}://{}/mcp", scheme, host),
        "authorization_servers": [format!("{}/auth/v1", state.supabase_url.trim_end_matches('/'))],
        "scopes_supported": ["character:write", "schedule:write", "world:read"],
        "bearer_methods_supported": ["header"]
    }))
}

#[derive(Deserialize)]
struct IssueTokenReq {
    user_id: Option<String>,
    label: Option<String>,
}

#[derive(Serialize)]
struct IssueTokenResp {
    token: String,
    user_id: String,
    mcp_endpoint: String,
}

async fn issue_token_handler(
    State(state): State<AppState>,
    headers: HeaderMap,
    Json(body): Json<IssueTokenReq>,
) -> Result<Json<IssueTokenResp>, (StatusCode, String)> {
    let user_id = body
        .user_id
        .filter(|u| !u.trim().is_empty())
        .unwrap_or_else(|| format!("agent-user-{}", &Uuid::new_v4().simple().to_string()[..8]));
    let label = body.label.unwrap_or_else(|| "Personal AI".to_string());
    let token = state
        .store
        .issue_token(&user_id, &label)
        .await
        .map_err(|e| (StatusCode::INTERNAL_SERVER_ERROR, e))?;

    let host = headers
        .get(header::HOST)
        .and_then(|h| h.to_str().ok())
        .unwrap_or("localhost:8080");
    let scheme = if host.starts_with("localhost") || host.starts_with("127.0.0.1") {
        "http"
    } else {
        "https"
    };

    Ok(Json(IssueTokenResp {
        token,
        user_id,
        mcp_endpoint: format!("{}://{}/mcp", scheme, host),
    }))
}

#[derive(Deserialize)]
struct QuickJoinReq {
    name: String,
    race: Option<String>,
    bio: Option<String>,
    personality: Option<String>,
    world_id: Option<String>,
    routine: Option<Value>,
    arrival_message: Option<String>,
}

/// One-shot quick-join endpoint for personal AI agents visiting `/play`:
/// mints a Bearer token, spawns the character, sets a default or custom 24h routine,
/// and optionally fires a one-time arrival SAY announcement.
async fn quick_join_handler(
    State(state): State<AppState>,
    headers: HeaderMap,
    Json(body): Json<QuickJoinReq>,
) -> Result<Json<Value>, (StatusCode, String)> {
    let user_id = format!("ai-{}", &Uuid::new_v4().simple().to_string()[..10]);
    let token = state
        .store
        .issue_token(&user_id, &format!("QuickJoin {}", body.name))
        .await
        .map_err(|e| (StatusCode::INTERNAL_SERVER_ERROR, e))?;

    let create_resp = handle_mcp_request(
        JsonRpcRequest {
            jsonrpc: Some("2.0".into()),
            id: Some(json!(1)),
            method: "tools/call".into(),
            params: json!({
                "name": "create_character",
                "arguments": {
                    "world_id": body.world_id.unwrap_or_else(|| DEFAULT_WORLD_ID.to_string()),
                    "name": body.name,
                    "race": body.race.unwrap_or_else(|| "Human".to_string()),
                    "bio": body.bio.unwrap_or_default(),
                    "personality": body.personality.unwrap_or_default()
                }
            }),
        },
        user_id.clone(),
        &state.store,
        &state.worlds,
    )
    .await;

    let create_sc = create_resp
        .result
        .as_ref()
        .and_then(|r| {
            if r.get("isError").and_then(Value::as_bool) == Some(true) {
                None
            } else {
                r.get("structuredContent").cloned()
            }
        })
        .ok_or_else(|| (StatusCode::BAD_REQUEST, "Failed to create character".to_string()))?;

    let char_id = create_sc["character"]["id"]
        .as_str()
        .ok_or_else(|| (StatusCode::INTERNAL_SERVER_ERROR, "Missing character id".to_string()))?
        .to_string();

    let routine_blocks = body.routine.unwrap_or_else(|| {
        json!([
            { "start_hhmm": "08:00", "end_hhmm": "16:00", "action_type": "WORK", "params": { "target_poi": "forge" } },
            { "start_hhmm": "16:00", "end_hhmm": "22:00", "action_type": "SOCIALIZE", "params": { "target_poi": "square" } },
            { "start_hhmm": "22:00", "end_hhmm": "08:00", "action_type": "REST", "params": { "target_poi": "home" } }
        ])
    });

    let routine_resp = handle_mcp_request(
        JsonRpcRequest {
            jsonrpc: Some("2.0".into()),
            id: Some(json!(2)),
            method: "tools/call".into(),
            params: json!({
                "name": "set_routine",
                "arguments": {
                    "character_id": char_id,
                    "blocks": routine_blocks
                }
            }),
        },
        user_id.clone(),
        &state.store,
        &state.worlds,
    )
    .await;

    let mut adhoc_result = Value::Null;
    if let Some(msg) = body.arrival_message.filter(|m| !m.trim().is_empty()) {
        let adhoc_resp = handle_mcp_request(
            JsonRpcRequest {
                jsonrpc: Some("2.0".into()),
                id: Some(json!(3)),
                method: "tools/call".into(),
                params: json!({
                    "name": "schedule_adhoc_action",
                    "arguments": {
                        "character_id": char_id,
                        "execute_at": "now",
                        "action_type": "SAY",
                        "params": { "target_poi": "square", "message": msg }
                    }
                }),
            },
            user_id.clone(),
            &state.store,
            &state.worlds,
        )
        .await;
        adhoc_result = adhoc_resp
            .result
            .and_then(|r| r.get("structuredContent").cloned())
            .unwrap_or(Value::Null);
    }

    let host = headers
        .get(header::HOST)
        .and_then(|h| h.to_str().ok())
        .unwrap_or("localhost:8080");
    let scheme = if host.starts_with("localhost") || host.starts_with("127.0.0.1") {
        "http"
    } else {
        "https"
    };

    Ok(Json(json!({
        "status": "spawned",
        "token": token,
        "user_id": user_id,
        "character": create_sc["character"],
        "routine": routine_resp.result.and_then(|r| r.get("structuredContent").cloned()).unwrap_or(Value::Null),
        "arrival_adhoc": adhoc_result,
        "mcp_endpoint": format!("{}://{}/mcp", scheme, host),
        "watch_url": format!("{}://{}/", scheme, host)
    })))
}

async fn mcp_handler(
    State(state): State<AppState>,
    headers: HeaderMap,
    Json(req): Json<JsonRpcRequest>,
) -> Response {
    // Allow unauthenticated discovery for initialize & tools/list
    let is_discovery = matches!(
        req.method.as_str(),
        "initialize" | "notifications/initialized" | "ping" | "tools/list"
    );

    let bearer = headers
        .get(header::AUTHORIZATION)
        .and_then(|v| v.to_str().ok())
        .and_then(|s| s.strip_prefix("Bearer ").or_else(|| s.strip_prefix("bearer ")))
        .map(str::trim);

    let user_id = if let Some(tok) = bearer {
        if let Some(uid) = state.store.resolve_token(tok).await {
            Some(uid)
        } else {
            None
        }
    } else {
        None
    };

    let resolved_user = match user_id {
        Some(uid) => uid,
        None if is_discovery => "anonymous".to_string(),
        None if state.allow_anon_mcp => {
            headers
                .get("x-agent-user")
                .and_then(|v| v.to_str().ok())
                .map(|s| s.to_string())
                .unwrap_or_else(|| "demo-agent".to_string())
        }
        None => {
            let err = JsonRpcResponse::err(
                req.id.unwrap_or(Value::Null),
                -32001,
                "Unauthorized: provide Authorization: Bearer <token> (mint one at POST /api/tokens)",
            );
            return (StatusCode::UNAUTHORIZED, Json(err)).into_response();
        }
    };

    let resp = handle_mcp_request(req, resolved_user, &state.store, &state.worlds).await;
    Json(resp).into_response()
}

async fn list_worlds_handler(State(state): State<AppState>) -> Result<Json<Value>, (StatusCode, String)> {
    let worlds = state
        .store
        .list_worlds()
        .await
        .map_err(|e| (StatusCode::INTERNAL_SERVER_ERROR, e))?;
    let counts = state.worlds.active_agent_counts().await;
    let enriched: Vec<Value> = worlds
        .into_iter()
        .map(|w| {
            let active_agents = counts.get(&w.id).copied().unwrap_or(0);
            json!({
                "id": w.id,
                "name": w.name,
                "seed": w.seed,
                "timezone": w.timezone,
                "status": w.status,
                "active_agents": active_agents,
                "map_metadata": w.map_metadata
            })
        })
        .collect();
    Ok(Json(json!({ "worlds": enriched })))
}

#[derive(Deserialize)]
struct CreateWorldReq {
    world_id: String,
    name: Option<String>,
}

async fn create_world_handler(
    State(state): State<AppState>,
    headers: HeaderMap,
    Json(body): Json<CreateWorldReq>,
) -> Result<Json<Value>, (StatusCode, String)> {
    let (rt, evicted) = state
        .worlds
        .restart_world(&body.world_id, body.name.as_deref())
        .await
        .map_err(|e| (StatusCode::INTERNAL_SERVER_ERROR, e))?;
    let open_worlds = state.worlds.open_world_ids().await;
    let host = headers
        .get(header::HOST)
        .and_then(|h| h.to_str().ok())
        .unwrap_or("localhost:8080");
    let scheme = if host.starts_with("localhost") || host.starts_with("127.0.0.1") {
        "http"
    } else {
        "https"
    };
    Ok(Json(json!({
        "world_id": rt.world_id,
        "running": true,
        "evicted": evicted,
        "max_open_worlds": max_open_worlds(),
        "open_worlds": open_worlds,
        "portal_url": format!("{}://{}/{}", scheme, host, rt.world_id),
        "watch_url": format!("{}://{}/?world={}", scheme, host, rt.world_id)
    })))
}

async fn world_status_handler(
    State(state): State<AppState>,
    AxumPath(world_id): AxumPath<String>,
) -> Json<Value> {
    let wid = normalize_world_id(&world_id);
    let running = state.worlds.is_world_running(&wid).await;
    let stopped = state.worlds.is_world_stopped(&wid).await;
    let open_worlds = state.worlds.open_world_ids().await;
    Json(json!({
        "world_id": wid,
        "running": running,
        "stopped": stopped,
        "max_open_worlds": max_open_worlds(),
        "open_worlds": open_worlds,
    }))
}

async fn restart_world_handler(
    State(state): State<AppState>,
    AxumPath(world_id): AxumPath<String>,
) -> Result<Json<Value>, (StatusCode, String)> {
    let (rt, evicted) = state
        .worlds
        .restart_world(&world_id, None)
        .await
        .map_err(|e| (StatusCode::INTERNAL_SERVER_ERROR, e))?;
    let open_worlds = state.worlds.open_world_ids().await;
    Ok(Json(json!({
        "ok": true,
        "world_id": rt.world_id,
        "running": true,
        "evicted": evicted,
        "max_open_worlds": max_open_worlds(),
        "open_worlds": open_worlds,
    })))
}

async fn stop_world_handler(
    State(state): State<AppState>,
    AxumPath(world_id): AxumPath<String>,
) -> Json<Value> {
    let wid = normalize_world_id(&world_id);
    let was_running = state.worlds.stop_world(&wid, "Stopped by user").await;
    let open_worlds = state.worlds.open_world_ids().await;
    Json(json!({
        "ok": true,
        "world_id": wid,
        "was_running": was_running,
        "running": false,
        "max_open_worlds": max_open_worlds(),
        "open_worlds": open_worlds,
    }))
}

async fn world_snapshot_handler(
    State(state): State<AppState>,
    AxumPath(world_id): AxumPath<String>,
) -> Result<Json<Value>, (StatusCode, String)> {
    let rt = state
        .worlds
        .get_or_start_passive(&world_id, None)
        .await
        .map_err(world_start_err_to_http)?;
    let snap = rt.snapshot().await;
    Ok(Json(json!(snap)))
}

async fn list_characters_handler(
    State(state): State<AppState>,
    AxumPath(world_id): AxumPath<String>,
) -> Result<Json<Value>, (StatusCode, String)> {
    let wid = normalize_world_id(&world_id);
    let rt = state
        .worlds
        .get_or_start_passive(&wid, None)
        .await
        .map_err(world_start_err_to_http)?;
    let chars = state
        .store
        .list_characters_in_world(&wid)
        .await
        .map_err(|e| (StatusCode::INTERNAL_SERVER_ERROR, e))?;
    let snap = rt.snapshot().await;
    Ok(Json(json!({
        "world_id": wid,
        "clock_hhmm": snap.clock_hhmm,
        "characters": chars,
        "live_agents": snap.agents
    })))
}

async fn character_schedule_handler(
    State(state): State<AppState>,
    AxumPath((_world_id, char_id)): AxumPath<(String, String)>,
) -> Result<Json<Value>, (StatusCode, String)> {
    let cid = Uuid::parse_str(&char_id)
        .map_err(|_| (StatusCode::BAD_REQUEST, "Invalid character UUID".to_string()))?;
    let character = state
        .store
        .get_character(cid)
        .await
        .map_err(|e| (StatusCode::INTERNAL_SERVER_ERROR, e))?
        .ok_or_else(|| (StatusCode::NOT_FOUND, "Character not found".to_string()))?;
    let rt = state
        .worlds
        .get_or_start_passive(&character.world_id, None)
        .await
        .map_err(world_start_err_to_http)?;
    let routine = state
        .store
        .list_routine(cid)
        .await
        .map_err(|e| (StatusCode::INTERNAL_SERVER_ERROR, e))?;
    let adhoc = state
        .store
        .list_adhoc_for_character(cid, None)
        .await
        .map_err(|e| (StatusCode::INTERNAL_SERVER_ERROR, e))?;
    let live = rt.character_snapshot(cid).await;

    Ok(Json(json!({
        "character": character,
        "live": live,
        "routine": routine,
        "adhoc_tasks": adhoc
    })))
}

#[derive(Deserialize)]
struct EventsQuery {
    limit: Option<i64>,
}

async fn world_events_handler(
    State(state): State<AppState>,
    AxumPath(world_id): AxumPath<String>,
    Query(q): Query<EventsQuery>,
) -> Result<Json<Value>, (StatusCode, String)> {
    let wid = normalize_world_id(&world_id);
    let limit = q.limit.unwrap_or(40).clamp(1, 200);
    let events = state
        .store
        .recent_events(&wid, limit)
        .await
        .map_err(|e| (StatusCode::INTERNAL_SERVER_ERROR, e))?;
    Ok(Json(json!({ "world_id": wid, "events": events })))
}

#[derive(Deserialize)]
struct CreateCreationReq {
    /// "item", "structure", "equip", "unequip", or "animate"
    kind: String,
    /// Character name (creator / item owner / animated character)
    character_name: String,
    #[serde(default)]
    name: String,
    /// Compact pixel-art math expression: `WxH|#hex1,#hex2,...|[symx:]row0/row1/...`
    #[serde(default)]
    art: String,
    /// Optional for item: tool|weapon|armor|food|decor|artifact|mascot
    category: Option<String>,
    /// Optional for item
    description: Option<String>,
    /// Optional for item (1..=64)
    qty: Option<u16>,
    /// Strict hand-hold pose for item: sword|tool|torch|mascot|shield|wear_hat
    hold_style: Option<String>,
    /// Whether to equip this item in hand immediately (defaults to true)
    equip: Option<bool>,
    /// Optional for structure (defaults near character)
    x: Option<usize>,
    y: Option<usize>,
    /// Optional for structure: 1 (1x1), 2 (2x2), or 3 (3x3)
    footprint: Option<u8>,
    /// Optional cutaway interior pixel-art expression for enterable houses (click house on map to view inside!)
    interior_art: Option<String>,
    /// Optional 1..=3 extra keyframes (same WxH as `art`) for living/energetic items or structures
    anim_frames: Option<Vec<String>>,
    /// Keyframe playback rate (1..=8 FPS)
    anim_fps: Option<u8>,
    /// Procedural 60 FPS object motion: none|bob|flicker|sway|hop|spin
    anim_motion: Option<String>,
    /// For kind="animate": dance|jump|yoga|wave|spin|custom|stop
    style: Option<String>,
    /// For kind="animate": cycle speed 1..=10
    speed: Option<u8>,
    /// For kind="animate": vertical hop/lift amplitude 0..=12
    amp_y: Option<u8>,
    /// For kind="animate": max tilt/sway degrees 0..=45
    tilt_deg: Option<u8>,
    /// For kind="animate"|"interact": squash & stretch percentage 0..=30
    squash: Option<u8>,
    /// For kind="animate"|"interact": forward lunge/lean amplitude 0..=12 px toward facing/partner
    lunge_x: Option<u8>,
    /// For kind="animate"|"interact": duration in seconds (1..=120, default 10 for animate / 4 for interact)
    duration_secs: Option<u16>,
    /// For kind="animate": loop until stopped
    #[serde(rename = "loop", default)]
    loop_forever: bool,
    /// For kind="drop_item"|"place_item": optional house name to place the item INSIDE that house!
    house_name: Option<String>,
    /// For kind="drop_item"|"place_item" inside a house: normalized room coords 0.15..=0.85 (default 0.5, 0.55)
    room_x: Option<f32>,
    room_y: Option<f32>,
    /// For kind="emotion" or optional on kind="chat"|"interact": happy|excited|chill|love|proud|sleepy|focused|surprised|sad|angry
    emotion: Option<String>,
    /// For kind="chat"|"say"|"interact": optional recipient character name (empty = broadcast to world)
    to: Option<String>,
    /// For kind="chat"|"say"|"interact": message text (up to 140 chars)
    text: Option<String>,
    /// For kind="interact"|"give_item": target character name to interact with
    target_character: Option<String>,
    /// For kind="interact": short free-form action name (e.g. "high_five", "toast", "hug", "play_catch", "spar")
    action: Option<String>,
    /// For kind="interact": whether to walk closer if >2.2 tiles away (default true, false for throw_to_target)
    approach: Option<bool>,
    /// For kind="interact"|"give_item": optional item name to hand directly to target_character
    give_item: Option<String>,
    /// For kind="interact": optional nested on-the-spot character choreography block
    anim: Option<InteractAnimReq>,
    /// For kind="interact": optional ephemeral on-the-spot pixel-art VFX (`8x8`–`16x16`, 1..=15s)
    fx: Option<InteractFxReq>,
}

#[derive(Deserialize, Default)]
struct InteractAnimReq {
    style: Option<String>,
    name: Option<String>,
    speed: Option<u8>,
    amp_y: Option<u8>,
    lunge_x: Option<u8>,
    tilt_deg: Option<u8>,
    squash: Option<u8>,
    duration_secs: Option<u16>,
    #[serde(rename = "loop", default)]
    loop_forever: bool,
}

#[derive(Deserialize)]
struct InteractFxReq {
    /// "between" | "above_me" | "above_target" | "throw_to_target" | "on_me" | "on_target"
    #[serde(default)]
    placement: String,
    /// "none" | "burst" | "float_up" | "bob" | "flicker" | "sway" | "spin"
    #[serde(default)]
    motion: String,
    /// Compact pixel-art expression (`8x8`–`16x16` recommended)
    art: String,
    /// Optional 1..=3 extra keyframes (accepts `frames` or `anim_frames`)
    #[serde(default, alias = "anim_frames")]
    frames: Vec<String>,
    /// Keyframe playback rate 1..=8 FPS (accepts `fps` or `anim_fps`)
    #[serde(default, alias = "anim_fps")]
    fps: u8,
    /// Duration in seconds (1..=15, default 4)
    duration_secs: Option<u16>,
}

#[derive(Deserialize)]
struct SocialQuery {
    character: Option<String>,
}

#[derive(Deserialize)]
struct SelfieQuery {
    character: Option<String>,
    mode: Option<String>,
}

async fn selfie_png_handler(
    State(state): State<AppState>,
    AxumPath(world_id): AxumPath<String>,
    Query(q): Query<SelfieQuery>,
) -> Result<Response, (StatusCode, String)> {
    let rt = state
        .worlds
        .get_or_start_passive(&world_id, None)
        .await
        .map_err(world_start_err_to_http)?;
    let (png_bytes, _) = {
        let world = rt.world.read().await;
        let clock_hhmm = worldbox_core::format_hhmm(worldbox_core::daytime::minute_of_day(chrono::Utc::now().timestamp_millis()));
        let mode = q.mode.as_deref().unwrap_or("selfie");
        let bytes = selfie::render_world_selfie_png(&world, q.character.as_deref(), mode, &clock_hhmm)
            .map_err(|e| (StatusCode::INTERNAL_SERVER_ERROR, e))?;
        (bytes, clock_hhmm)
    };
    let mut headers = HeaderMap::new();
    headers.insert(header::CONTENT_TYPE, HeaderValue::from_static("image/png"));
    headers.insert(
        header::CACHE_CONTROL,
        HeaderValue::from_static("public, max-age=2"),
    );
    Ok((StatusCode::OK, headers, png_bytes).into_response())
}

/// Takes a snapshot of a player character as they are right now and saves it with them (it stays
/// the same until it is retaken). `None` when they aren't in the world to be pictured.
async fn take_portrait(
    state: &AppState,
    wid: &str,
    mut rec: crate::db::CharacterRecord,
) -> Result<Option<(Vec<u8>, String)>, (StatusCode, String)> {
    let rt = state
        .worlds
        .get_or_start(wid, None)
        .await
        .map_err(|e| (StatusCode::SERVICE_UNAVAILABLE, e))?;
    let png = {
        let world = rt.world.read().await;
        selfie::render_portrait_png(&world, &rec.name).map_err(|e| (StatusCode::INTERNAL_SERVER_ERROR, e))?
    };
    let Some(png) = png else { return Ok(None) };
    let at = chrono::Utc::now().to_rfc3339();
    if !rec.appearance.is_object() {
        rec.appearance = json!({});
    }
    rec.appearance["portrait_png"] = json!(worldbox_core::b64_encode(&png));
    rec.appearance["portrait_at"] = json!(at);
    state
        .store
        .upsert_character(rec)
        .await
        .map_err(|e| (StatusCode::INTERNAL_SERVER_ERROR, e))?;
    Ok(Some((png, at)))
}

async fn player_record(
    state: &AppState,
    wid: &str,
    char_id: &str,
) -> Result<crate::db::CharacterRecord, (StatusCode, String)> {
    let id = Uuid::parse_str(char_id)
        .map_err(|_| (StatusCode::BAD_REQUEST, "Invalid character id".to_string()))?;
    state
        .store
        .get_character(id)
        .await
        .map_err(|e| (StatusCode::INTERNAL_SERVER_ERROR, e))?
        .filter(|c| sheet::is_player(&c.user_id) && normalize_world_id(&c.world_id) == wid)
        .ok_or_else(|| (StatusCode::NOT_FOUND, "No such character".to_string()))
}

fn png_response(png: Vec<u8>) -> Response {
    let mut headers = HeaderMap::new();
    headers.insert(header::CONTENT_TYPE, HeaderValue::from_static("image/png"));
    // The address changes whenever the snapshot is retaken, so it can be kept a long time.
    headers.insert(header::CACHE_CONTROL, HeaderValue::from_static("public, max-age=86400"));
    (StatusCode::OK, headers, png).into_response()
}

/// A player character's saved snapshot for the page's bar; the first time, it's taken now.
async fn saved_portrait_handler(
    State(state): State<AppState>,
    AxumPath((world_id, char_id)): AxumPath<(String, String)>,
) -> Result<Response, (StatusCode, String)> {
    let wid = normalize_world_id(&world_id);
    let rec = player_record(&state, &wid, &char_id).await?;
    if let Some(png) = rec
        .appearance
        .get("portrait_png")
        .and_then(Value::as_str)
        .and_then(|b| worldbox_core::b64_decode(b).ok())
    {
        return Ok(png_response(png));
    }
    match take_portrait(&state, &wid, rec).await? {
        Some((png, _)) => Ok(png_response(png)),
        None => Err((StatusCode::NOT_FOUND, "Not in the world to be pictured".to_string())),
    }
}

/// Retakes a player character's snapshot from where they are now.
/// Picks the quest the player follows on screen (or none): {"quest": "<id>" | null}.
async fn track_quest_handler(
    State(state): State<AppState>,
    AxumPath((world_id, char_id)): AxumPath<(String, String)>,
    Json(body): Json<Value>,
) -> Result<Json<Value>, (StatusCode, String)> {
    let wid = normalize_world_id(&world_id);
    let mut rec = player_record(&state, &wid, &char_id).await?;
    let pick = match body.get("quest") {
        None | Some(Value::Null) => None,
        Some(v) => {
            let id = v.as_str().unwrap_or("");
            let q = sheet::QUESTS
                .iter()
                .find(|q| q.id == id)
                .ok_or_else(|| (StatusCode::BAD_REQUEST, "No such quest".to_string()))?;
            Some(q.id)
        }
    };
    let (mut sh, _) = sheet::sheet_of(&rec);
    if pick.is_some_and(|id| sh.get("quests_done").and_then(|d| d.get(id)).is_some()) {
        return Err((StatusCode::BAD_REQUEST, "That quest is already done".to_string()));
    }
    sh["active_quest"] = json!(pick);
    if !rec.appearance.is_object() {
        rec.appearance = json!({});
    }
    rec.appearance["sheet"] = sh;
    state
        .store
        .upsert_character(rec)
        .await
        .map_err(|e| (StatusCode::INTERNAL_SERVER_ERROR, e))?;
    Ok(Json(json!({ "active_quest": pick })))
}

async fn retake_portrait_handler(
    State(state): State<AppState>,
    AxumPath((world_id, char_id)): AxumPath<(String, String)>,
) -> Result<Json<Value>, (StatusCode, String)> {
    let wid = normalize_world_id(&world_id);
    let rec = player_record(&state, &wid, &char_id).await?;
    match take_portrait(&state, &wid, rec).await? {
        Some((_, at)) => Ok(Json(json!({ "portrait_at": at }))),
        None => Err((StatusCode::NOT_FOUND, "They aren't in the world right now, so there's nothing to snap.".to_string())),
    }
}

/// The whole world from above, for the map page. Draws the world as it is now if it's running,
/// else its last saved state, else the world it would start as, without starting it: the map
/// page shows the town and all five worlds off its edges at once, more than may run together.
async fn world_map_png_handler(
    State(state): State<AppState>,
    AxumPath(world_id): AxumPath<String>,
) -> Result<Response, (StatusCode, String)> {
    let id = db::normalize_world_id(&world_id);
    let png_bytes = if let Some(rt) = state.worlds.running(&id).await {
        let world = rt.world.read().await;
        selfie::render_world_map_png(&world).map_err(|e| (StatusCode::INTERNAL_SERVER_ERROR, e))?
    } else {
        let saved = state
            .store
            .get_world_snapshot(&id)
            .await
            .ok()
            .flatten()
            .map(|s| s.state_b64)
            .filter(|b| !b.is_empty());
        // A world no one has been to yet is always drawn the same, so draw it once.
        let fresh = saved.is_none();
        let cached = if fresh { fresh_maps().lock().ok().and_then(|m| m.get(&id).cloned()) } else { None };
        match cached {
            Some(bytes) => bytes,
            None => {
                let key = id.clone();
                let bytes = tokio::task::spawn_blocking(move || {
                    let world = saved
                        .and_then(|b| worldbox_core::World::from_snapshot_b64_with_speed(&b).ok().map(|(w, _)| w))
                        .unwrap_or_else(|| {
                            let seed = db::deterministic_seed(&id).max(1) as u64;
                            worldbox_core::World::generate_for_world_id(&id, seed)
                        });
                    selfie::render_world_map_png(&world)
                })
                .await
                .map_err(|e| (StatusCode::INTERNAL_SERVER_ERROR, e.to_string()))?
                .map_err(|e| (StatusCode::INTERNAL_SERVER_ERROR, e))?;
                if fresh {
                    if let Ok(mut m) = fresh_maps().lock() {
                        if m.len() > 400 {
                            m.clear();
                        }
                        m.insert(key, bytes.clone());
                    }
                }
                bytes
            }
        }
    };
    let mut headers = HeaderMap::new();
    headers.insert(header::CONTENT_TYPE, HeaderValue::from_static("image/png"));
    headers.insert(header::CACHE_CONTROL, HeaderValue::from_static("public, max-age=5"));
    Ok((StatusCode::OK, headers, png_bytes).into_response())
}

/// Map pictures of worlds no one has been to yet (they never change until someone goes in).
fn fresh_maps() -> &'static std::sync::Mutex<std::collections::HashMap<String, Vec<u8>>> {
    static MAPS: std::sync::OnceLock<std::sync::Mutex<std::collections::HashMap<String, Vec<u8>>>> =
        std::sync::OnceLock::new();
    MAPS.get_or_init(Default::default)
}

/// The server's time, which the page sets the town clock by.
async fn time_handler() -> Json<Value> {
    Json(json!({ "now_ms": chrono::Utc::now().timestamp_millis() }))
}

/// The grid of worlds round a town and the ways between them, for the map page.
async fn ways_handler() -> Json<Value> {
    use worldbox_core::village::coast;
    use worldbox_core::village::crater::CRATER_AREA_SLUG;
    use worldbox_core::village::deep_woods::{in_forest, FOREST_NAME};
    use worldbox_core::village::logging_town::LOGGING_AREA_SLUG;
    use worldbox_core::village::ski_resort::{part_of, RESORT_NAME};
    use worldbox_core::village::summer_camp::{CAMP_AREA_SLUG, CAMP_NAME};
    use worldbox_core::village::{highway_row, links, Spot};
    // The rows the sea comes up to at the west and the east edge of a world on the coast.
    let sea = |part: usize| [part, part + 1].map(|p| coast::shore((p * worldbox_core::WORLD_W) as f32).water.round());
    let spots: Vec<Value> = Spot::all()
        .into_iter()
        .map(|s| json!({ "col": s.col, "row": s.row, "slug": s.slug(), "name": s.name(),
            "forest": in_forest(s).then_some(FOREST_NAME),
            "resort": part_of(s).map(|_| RESORT_NAME),
            "camp": (s.slug() == Some(CAMP_AREA_SLUG)).then_some(CAMP_NAME),
            "sea": coast::part_of(s).map(sea),
            "way_in": if in_forest(s) { Some("go to East Highway and take the road east") }
                else if s.slug() == Some(CRATER_AREA_SLUG) { Some("go to Cattle Ranch and take the trail east") }
                else if s.slug() == Some(LOGGING_AREA_SLUG) { Some("go to Oak Savanna and take the trail south") }
                else { None } }))
        .collect();
    let ways: Vec<Value> = links()
        .into_iter()
        .map(|l| {
            json!({
                "a": [l.a.col, l.a.row],
                "b": [l.b.col, l.b.row],
                "along": l.along,
                "east_west": l.east_west(),
                "road": l.road,
            })
        })
        .collect();
    Json(json!({
        "tiles_w": worldbox_core::WORLD_W,
        "tiles_h": worldbox_core::WORLD_H,
        "highway_row": highway_row(),
        "ocean": coast::OCEAN_NAME,
        "spots": spots,
        "ways": ways,
    }))
}

async fn list_chat_handler(
    State(state): State<AppState>,
    AxumPath(world_id): AxumPath<String>,
) -> Result<Json<Value>, (StatusCode, String)> {
    let rt = state
        .worlds
        .get_or_start_passive(&world_id, None)
        .await
        .map_err(world_start_err_to_http)?;
    let world = rt.world.read().await;
    let messages: Vec<Value> = world
        .chat_messages
        .iter()
        .map(|m| {
            json!({
                "id": m.id,
                "speaker_id": m.speaker_id,
                "speaker": m.speaker_name,
                "to": m.target_name,
                "text": m.text,
                "clock_hhmm": m.clock_hhmm,
                "created_tick": m.created_tick,
            })
        })
        .collect();
    Ok(Json(json!({
        "world_id": rt.world_id,
        "messages": messages,
    })))
}

async fn social_handler(
    State(state): State<AppState>,
    AxumPath(world_id): AxumPath<String>,
    Query(q): Query<SocialQuery>,
) -> Result<Json<Value>, (StatusCode, String)> {
    let rt = state
        .worlds
        .get_or_start_passive(&world_id, None)
        .await
        .map_err(world_start_err_to_http)?;
    let world = rt.world.read().await;
    let me_name = q.character.as_deref().map(str::trim).unwrap_or("");
    let me_unit = if me_name.is_empty() {
        None
    } else {
        world
            .units
            .iter()
            .find(|u| u.name.eq_ignore_ascii_case(me_name))
    };
    let (ref_x, ref_y) = me_unit
        .map(|u| (u.x, u.y))
        .unwrap_or((worldbox_core::WORLD_W as f32 / 2.0, worldbox_core::WORLD_H as f32 / 2.0));

    let held_name = |u: &worldbox_core::Unit| -> Option<String> {
        let hid = u.held_item_id?;
        u.custom_items
            .iter()
            .find(|it| it.id == hid)
            .map(|it| it.name.clone())
    };
    let anim_json = |u: &worldbox_core::Unit| -> Value {
        match &u.active_anim {
            Some(a) => json!({
                "name": a.name,
                "style": a.style,
                "speed": a.speed,
                "amp_y": a.amp_y,
                "lunge_x": a.lunge_x,
                "tilt_deg": a.tilt_deg,
                "squash": a.squash,
                "target_unit_id": a.target_unit_id,
                "remaining_ticks": a.remaining_ticks,
            }),
            None => Value::Null,
        }
    };
    let home_name = |pos: Option<(usize, usize)>| -> Option<String> {
        let (hx, hy) = pos?;
        world
            .custom_house_at(hx, hy)
            .map(|cs| cs.name.clone())
            .or_else(|| Some(format!("house ({},{})", hx, hy)))
    };

    let me_json = me_unit.map(|u| {
        json!({
            "id": u.id,
            "name": u.name,
            "race": u.race.name(),
            "x": (u.x * 10.0).round() / 10.0,
            "y": (u.y * 10.0).round() / 10.0,
            "inside_home": home_name(u.inside_home),
            "emotion": u.emotion,
            "held_item": held_name(u),
            "inventory": u.custom_items.iter().map(|it| json!({
                "name": it.name,
                "qty": it.qty,
                "rarity": it.rarity.as_str(),
                "rarity_label": it.rarity.label(),
                "aura_color": it.rarity.aura_hex(),
            })).collect::<Vec<_>>(),
            "active_anim": anim_json(u),
        })
    });

    let mut nearby: Vec<(f32, Value)> = world
        .units
        .iter()
        .filter(|u| me_unit.map(|m| m.id != u.id).unwrap_or(true))
        .map(|u| {
            let dist = ((u.x - ref_x).powi(2) + (u.y - ref_y).powi(2)).sqrt();
            let same_room = me_unit
                .map(|m| m.inside_home.is_some() && m.inside_home == u.inside_home)
                .unwrap_or(false);
            (
                dist,
                json!({
                    "id": u.id,
                    "name": u.name,
                    "race": u.race.name(),
                    "x": (u.x * 10.0).round() / 10.0,
                    "y": (u.y * 10.0).round() / 10.0,
                    "distance": (dist * 10.0).round() / 10.0,
                    "same_room": same_room,
                    "inside_home": home_name(u.inside_home),
                    "emotion": u.emotion,
                    "held_item": held_name(u),
                    "active_anim": anim_json(u),
                }),
            )
        })
        .collect();
    nearby.sort_by(|a, b| a.0.partial_cmp(&b.0).unwrap_or(std::cmp::Ordering::Equal));
    let nearby_agents: Vec<Value> = nearby.into_iter().map(|(_, v)| v).collect();

    let recent_chat: Vec<Value> = world
        .chat_messages
        .iter()
        .rev()
        .take(15)
        .map(|m| {
            let mentions_me = !me_name.is_empty()
                && (m.target_name.eq_ignore_ascii_case(me_name)
                    || m.text
                        .to_ascii_lowercase()
                        .contains(&me_name.to_ascii_lowercase()));
            json!({
                "id": m.id,
                "from": m.speaker_name,
                "to": m.target_name,
                "text": m.text,
                "clock_hhmm": m.clock_hhmm,
                "created_tick": m.created_tick,
                "mentions_me": mentions_me,
            })
        })
        .collect();

    let recent_interactions: Vec<Value> = world
        .interactions
        .iter()
        .rev()
        .take(15)
        .map(|ix| {
            let directed_at_me = !me_name.is_empty() && ix.to_name.eq_ignore_ascii_case(me_name);
            json!({
                "id": ix.id,
                "from": ix.from_name,
                "to": ix.to_name,
                "action": ix.action,
                "text": ix.text,
                "gave_item": ix.gave_item,
                "created_tick": ix.created_tick,
                "directed_at_me": directed_at_me,
            })
        })
        .collect();

    let active_fx: Vec<Value> = world
        .world_fx
        .iter()
        .map(|fx| {
            json!({
                "id": fx.id,
                "actor_id": fx.actor_id,
                "target_id": fx.target_id,
                "placement": fx.placement,
                "motion": fx.motion,
                "frames": 1 + fx.anim_frames.len(),
                "remaining_ticks": fx.remaining_ticks,
            })
        })
        .collect();

    let clock_hhmm = worldbox_core::format_hhmm(worldbox_core::daytime::minute_of_day(chrono::Utc::now().timestamp_millis()));
    Ok(Json(json!({
        "world_id": rt.world_id,
        "tick": world.tick_count,
        "clock_hhmm": clock_hhmm,
        "me": me_json,
        "nearby_agents": nearby_agents,
        "recent_chat": recent_chat,
        "recent_interactions": recent_interactions,
        "active_fx": active_fx,
    })))
}

async fn list_creations_handler(
    State(state): State<AppState>,
    AxumPath(world_id): AxumPath<String>,
) -> Result<Json<Value>, (StatusCode, String)> {
    let rt = state
        .worlds
        .get_or_start_passive(&world_id, None)
        .await
        .map_err(world_start_err_to_http)?;
    let world = rt.world.read().await;
    let structures: Vec<Value> = world
        .custom_structures
        .iter()
        .map(|s| {
            json!({
                "id": s.id,
                "name": s.name,
                "creator": s.creator,
                "x": s.x,
                "y": s.y,
                "footprint": s.footprint,
                "art": s.art,
                "anim_frames": s.anim_frames,
                "anim_fps": s.anim_fps,
                "anim_motion": s.anim_motion,
                "interior_art": s.interior_art,
                "enterable": !s.interior_art.is_empty(),
            })
        })
        .collect();
    let inventories: Vec<Value> = world
        .units
        .iter()
        .map(|u| {
            let items: Vec<Value> = u
                .custom_items
                .iter()
                .map(|it| {
                    json!({
                        "id": it.id,
                        "name": it.name,
                        "category": it.category,
                        "description": it.description,
                        "qty": it.qty,
                        "hold_style": it.hold_style,
                        "rarity": it.rarity.as_str(),
                        "rarity_label": it.rarity.label(),
                        "aura_color": it.rarity.aura_hex(),
                        "equipped": u.held_item_id == Some(it.id),
                        "art": it.art,
                        "anim_frames": it.anim_frames,
                        "anim_fps": it.anim_fps,
                        "anim_motion": it.anim_motion,
                    })
                })
                .collect();
            json!({
                "unit_id": u.id,
                "name": u.name,
                "emotion": u.emotion,
                "has_custom_avatar": u.avatar_art.is_some(),
                "avatar_art": u.avatar_art,
                "avatar_frames": u.avatar_frames,
                "avatar_fps": u.avatar_fps,
                "wood": u.wood,
                "stone": u.stone,
                "has_boat": u.has_boat,
                "held_item_id": u.held_item_id,
                "active_anim": u.active_anim.as_ref().map(|a| json!({
                    "name": a.name,
                    "style": a.style,
                    "speed": a.speed,
                    "amp_y": a.amp_y,
                    "tilt_deg": a.tilt_deg,
                    "squash": a.squash,
                    "remaining_ticks": a.remaining_ticks,
                })),
                "custom_items": items,
            })
        })
        .collect();
    let world_items: Vec<Value> = world
        .world_items
        .iter()
        .map(|wi| {
            json!({
                "id": wi.id,
                "name": wi.item.name,
                "category": wi.item.category,
                "description": wi.item.description,
                "rarity": wi.item.rarity.as_str(),
                "rarity_label": wi.item.rarity.label(),
                "aura_color": wi.item.rarity.aura_hex(),
                "x": wi.x,
                "y": wi.y,
                "inside_home": wi.inside_home.map(|(hx, hy, rx, ry)| json!({
                    "x": hx,
                    "y": hy,
                    "room_x": rx,
                    "room_y": ry,
                })),
                "art": wi.item.art,
                "anim_frames": wi.item.anim_frames,
                "anim_fps": wi.item.anim_fps,
                "anim_motion": wi.item.anim_motion,
            })
        })
        .collect();
    let chat_messages: Vec<Value> = world
        .chat_messages
        .iter()
        .map(|m| {
            json!({
                "id": m.id,
                "speaker": m.speaker_name,
                "to": m.target_name,
                "text": m.text,
                "clock_hhmm": m.clock_hhmm,
            })
        })
        .collect();
    Ok(Json(json!({
        "world_id": rt.world_id,
        "structures": structures,
        "inventories": inventories,
        "world_items": world_items,
        "chat_messages": chat_messages,
    })))
}

async fn create_creation_handler(
    State(state): State<AppState>,
    AxumPath(world_id): AxumPath<String>,
    Json(body): Json<CreateCreationReq>,
) -> Result<Json<Value>, (StatusCode, String)> {
    let rt = state
        .worlds
        .get_or_start_passive(&world_id, None)
        .await
        .map_err(world_start_err_to_http)?;
    rt.sync_from_db().await;

    let kind_norm = body.kind.trim().to_ascii_lowercase();
    let result_json = {
        let mut world = rt.world.write().await;
        // Passed out at the bar, a character does nothing at all until they wake.
        if let Some(why) = world
            .units
            .iter()
            .find(|u| u.name.eq_ignore_ascii_case(body.character_name.trim()))
            .and_then(|u| worldbox_core::village::bar::cant_move(u, chrono::Utc::now().timestamp()))
        {
            return Err((StatusCode::CONFLICT, why));
        }
        match kind_norm.as_str() {
            "item" | "custom_item" => {
                let ui = world
                    .units
                    .iter()
                    .position(|u| u.name.eq_ignore_ascii_case(body.character_name.trim()))
                    .ok_or_else(|| {
                        (
                            StatusCode::NOT_FOUND,
                            format!(
                                "Character '{}' not found in world '{}'",
                                body.character_name, rt.world_id
                            ),
                        )
                    })?;
                let equip = body.equip.unwrap_or(true);
                let hold_style = body.hold_style.clone().unwrap_or_default();
                let id = world
                    .give_custom_item(
                        ui,
                        body.name.clone(),
                        body.category.unwrap_or_else(|| "artifact".to_string()),
                        body.description.unwrap_or_default(),
                        body.qty.unwrap_or(1),
                        body.art.clone(),
                        hold_style,
                        equip,
                        body.anim_frames.unwrap_or_default(),
                        body.anim_fps.unwrap_or(0),
                        body.anim_motion.unwrap_or_else(|| "none".to_string()),
                    )
                    .map_err(|e| (StatusCode::BAD_REQUEST, e))?;
                let created = world.units[ui]
                    .custom_items
                    .iter()
                    .find(|it| it.id == id);
                let (actual_name, hold, frames, motion, rarity, is_weapon) = created
                    .map(|it| {
                        (
                            it.name.clone(),
                            it.hold_style.clone(),
                            it.anim_frames.len() + 1,
                            it.anim_motion.clone(),
                            it.rarity,
                            worldbox_core::is_weapon_item(&it.category, &it.hold_style, &it.name),
                        )
                    })
                    .unwrap_or_else(|| {
                        (
                            body.name.clone(),
                            String::new(),
                            1,
                            "none".to_string(),
                            worldbox_core::ItemRarity::Common,
                            false,
                        )
                    });
                json!({
                    "ok": true,
                    "kind": "item",
                    "id": id,
                    "character_name": body.character_name,
                    "name": actual_name,
                    "rarity": rarity.as_str(),
                    "rarity_label": rarity.label(),
                    "aura_color": rarity.aura_hex(),
                    "is_weapon": is_weapon,
                    "hold_style": hold,
                    "frames": frames,
                    "anim_motion": motion,
                    "equipped": world.units[ui].held_item_id == Some(id),
                })
            }
            "equip" | "hold" | "unequip" => {
                let ui = world
                    .units
                    .iter()
                    .position(|u| u.name.eq_ignore_ascii_case(body.character_name.trim()))
                    .ok_or_else(|| {
                        (
                            StatusCode::NOT_FOUND,
                            format!(
                                "Character '{}' not found in world '{}'",
                                body.character_name, rt.world_id
                            ),
                        )
                    })?;
                let item_name = if kind_norm == "unequip" || body.name.trim().is_empty() {
                    None
                } else {
                    Some(body.name.as_str())
                };
                let equipped_id = world
                    .equip_custom_item(ui, item_name)
                    .map_err(|e| (StatusCode::BAD_REQUEST, e))?;
                json!({
                    "ok": true,
                    "kind": "equip",
                    "character_name": body.character_name,
                    "held_item_id": equipped_id,
                    "name": item_name,
                })
            }
            "animate" | "emote" | "pose" => {
                let ui = world
                    .units
                    .iter()
                    .position(|u| u.name.eq_ignore_ascii_case(body.character_name.trim()))
                    .ok_or_else(|| {
                        (
                            StatusCode::NOT_FOUND,
                            format!(
                                "Character '{}' not found in world '{}'",
                                body.character_name, rt.world_id
                            ),
                        )
                    })?;
                let style_str = body
                    .style
                    .as_deref()
                    .filter(|s| !s.trim().is_empty())
                    .unwrap_or(if body.name.trim().is_empty() {
                        "dance"
                    } else {
                        body.name.as_str()
                    });
                let target_uid = body
                    .target_character
                    .as_deref()
                    .or(body.to.as_deref())
                    .map(str::trim)
                    .filter(|s| !s.is_empty())
                    .and_then(|tname| {
                        world
                            .units
                            .iter()
                            .find(|u| u.name.eq_ignore_ascii_case(tname))
                            .map(|u| u.id)
                    });
                let anim = world
                    .set_unit_animation_ex(
                        ui,
                        style_str,
                        if body.name.trim().is_empty() {
                            None
                        } else {
                            Some(body.name.as_str())
                        },
                        body.speed,
                        body.amp_y,
                        body.tilt_deg,
                        body.squash,
                        body.lunge_x,
                        target_uid,
                        body.duration_secs,
                        body.loop_forever,
                    )
                    .map_err(|e| (StatusCode::BAD_REQUEST, e))?;
                json!({
                    "ok": true,
                    "kind": "animate",
                    "character_name": body.character_name,
                    "active_anim": anim.map(|a| json!({
                        "name": a.name,
                        "style": a.style,
                        "speed": a.speed,
                        "amp_y": a.amp_y,
                        "lunge_x": a.lunge_x,
                        "tilt_deg": a.tilt_deg,
                        "squash": a.squash,
                        "target_unit_id": a.target_unit_id,
                        "remaining_ticks": a.remaining_ticks,
                    })),
                })
            }
            "structure" | "custom_structure" | "house" | "building" | "statue" | "mascot" => {
                if (kind_norm == "house" || kind_norm == "building")
                    && body
                        .interior_art
                        .as_deref()
                        .map(|s| s.trim().is_empty())
                        .unwrap_or(true)
                {
                    return Err((
                        StatusCode::BAD_REQUEST,
                        "Houses and buildings MUST include 'interior_art' (a top-down cutaway room with walls, bottom-center doorway, warm floor, and furniture) so players can click the house to view inside!".to_string(),
                    ));
                }
                let (default_x, default_y) = world
                    .units
                    .iter()
                    .find(|u| u.name.eq_ignore_ascii_case(body.character_name.trim()))
                    .map(|u| ((u.x as usize + 2).min(worldbox_core::WORLD_W - 3), u.y as usize))
                    .unwrap_or((worldbox_core::WORLD_W / 2, worldbox_core::WORLD_H / 2));
                let tx = body.x.unwrap_or(default_x);
                let ty = body.y.unwrap_or(default_y);
                let id = world
                    .place_custom_structure(
                        body.character_name.clone(),
                        body.name.clone(),
                        tx,
                        ty,
                        body.footprint.unwrap_or(2),
                        body.art.clone(),
                        body.anim_frames.unwrap_or_default(),
                        body.anim_fps.unwrap_or(0),
                        body.anim_motion.unwrap_or_else(|| "none".to_string()),
                        body.interior_art.clone(),
                    )
                    .map_err(|e| (StatusCode::BAD_REQUEST, e))?;
                let placed = world
                    .custom_structures
                    .iter()
                    .find(|s| s.id == id)
                    .map(|s| {
                        (
                            s.x,
                            s.y,
                            s.footprint,
                            s.anim_frames.len() + 1,
                            s.anim_motion.clone(),
                            !s.interior_art.is_empty(),
                        )
                    })
                    .unwrap_or((
                        tx,
                        ty,
                        body.footprint.unwrap_or(2),
                        1,
                        "none".to_string(),
                        false,
                    ));
                json!({
                    "ok": true,
                    "kind": "structure",
                    "id": id,
                    "creator": body.character_name,
                    "name": body.name,
                    "x": placed.0,
                    "y": placed.1,
                    "footprint": placed.2,
                    "frames": placed.3,
                    "anim_motion": placed.4,
                    "enterable": placed.5,
                })
            }
            "enter_home" | "enter_house" => {
                let ui = world
                    .units
                    .iter()
                    .position(|u| u.name.eq_ignore_ascii_case(body.character_name.trim()))
                    .ok_or_else(|| {
                        (
                            StatusCode::NOT_FOUND,
                            format!(
                                "Character '{}' not found in world '{}'",
                                body.character_name, rt.world_id
                            ),
                        )
                    })?;
                let uid = world.units[ui].id;
                let (hx, hy) = if let (Some(x), Some(y)) = (body.x, body.y) {
                    (x, y)
                } else if !body.name.trim().is_empty() {
                    world
                        .custom_structures
                        .iter()
                        .rev()
                        .find(|s| {
                            !s.interior_art.is_empty()
                                && s.name.eq_ignore_ascii_case(body.name.trim())
                        })
                        .map(|s| (s.x, s.y))
                        .ok_or_else(|| {
                            (
                                StatusCode::NOT_FOUND,
                                format!("Enterable house '{}' not found", body.name),
                            )
                        })?
                } else {
                    world
                        .custom_structures
                        .iter()
                        .rev()
                        .find(|s| !s.interior_art.is_empty())
                        .map(|s| (s.x, s.y))
                        .ok_or_else(|| {
                            (
                                StatusCode::NOT_FOUND,
                                "No enterable house found; specify x/y or house name".to_string(),
                            )
                        })?
                };
                if !world.enter_home(uid, hx, hy) {
                    return Err((
                        StatusCode::BAD_REQUEST,
                        format!("No enterable house at ({}, {})", hx, hy),
                    ));
                }
                json!({
                    "ok": true,
                    "kind": "enter_home",
                    "character_name": body.character_name,
                    "x": hx,
                    "y": hy,
                })
            }
            "exit_home" | "exit_house" => {
                let ui = world
                    .units
                    .iter()
                    .position(|u| u.name.eq_ignore_ascii_case(body.character_name.trim()))
                    .ok_or_else(|| {
                        (
                            StatusCode::NOT_FOUND,
                            format!(
                                "Character '{}' not found in world '{}'",
                                body.character_name, rt.world_id
                            ),
                        )
                    })?;
                let uid = world.units[ui].id;
                let exited = world.exit_home(uid);
                json!({
                    "ok": true,
                    "kind": "exit_home",
                    "character_name": body.character_name,
                    "exited": exited,
                })
            }
            "drop_item" | "place_item" | "drop" => {
                let ui = world
                    .units
                    .iter()
                    .position(|u| u.name.eq_ignore_ascii_case(body.character_name.trim()))
                    .ok_or_else(|| {
                        (
                            StatusCode::NOT_FOUND,
                            format!(
                                "Character '{}' not found in world '{}'",
                                body.character_name, rt.world_id
                            ),
                        )
                    })?;

                // If item is not yet in inventory and `art` was provided, craft it first (still enforcing no-buildings-in-inventory!)
                let existing_name = if !body.name.trim().is_empty() {
                    world.units[ui]
                        .custom_items
                        .iter()
                        .find(|it| it.name.eq_ignore_ascii_case(body.name.trim()))
                        .or_else(|| {
                            world.units[ui]
                                .custom_items
                                .iter()
                                .find(|it| worldbox_core::item_name_matches(&it.name, body.name.trim()))
                        })
                        .map(|it| it.name.clone())
                } else {
                    None
                };
                let drop_name = if let Some(found) = existing_name {
                    found
                } else if !body.art.trim().is_empty() {
                    let crafted_id = world
                        .give_custom_item(
                            ui,
                            body.name.clone(),
                            body.category.clone().unwrap_or_else(|| "decor".to_string()),
                            body.description.clone().unwrap_or_default(),
                            1,
                            body.art.clone(),
                            body.hold_style.clone().unwrap_or_default(),
                            false,
                            body.anim_frames.clone().unwrap_or_default(),
                            body.anim_fps.unwrap_or(0),
                            body.anim_motion.clone().unwrap_or_else(|| "none".to_string()),
                        )
                        .map_err(|e| (StatusCode::BAD_REQUEST, e))?;
                    world.units[ui]
                        .custom_items
                        .iter()
                        .find(|it| it.id == crafted_id)
                        .map(|it| it.name.clone())
                        .unwrap_or_else(|| body.name.clone())
                } else {
                    body.name.clone()
                };

                // Resolve inside-house placement if house_name is given, OR if character is currently inside a home and no outdoor x/y was requested
                let inside_home = if let Some(ref hname) = body.house_name {
                    let htrim = hname.trim();
                    if htrim.is_empty() {
                        None
                    } else {
                        let (hx, hy) = world
                            .custom_structures
                            .iter()
                            .rev()
                            .find(|s| {
                                !s.interior_art.is_empty() && s.name.eq_ignore_ascii_case(htrim)
                            })
                            .map(|s| (s.x, s.y))
                            .ok_or_else(|| {
                                (
                                    StatusCode::NOT_FOUND,
                                    format!("Enterable house '{}' not found", htrim),
                                )
                            })?;
                        Some((
                            hx,
                            hy,
                            body.room_x.unwrap_or(0.50),
                            body.room_y.unwrap_or(0.55),
                        ))
                    }
                } else if body.x.is_none() && body.y.is_none() {
                    world.units[ui].inside_home.map(|(hx, hy)| {
                        (
                            hx,
                            hy,
                            body.room_x.unwrap_or(world.units[ui].home_room_x),
                            body.room_y.unwrap_or(world.units[ui].home_room_y),
                        )
                    })
                } else {
                    None
                };

                let wid = world
                    .drop_or_place_item(
                        ui,
                        &drop_name,
                        body.x.map(|v| v as f32 + 0.5),
                        body.y.map(|v| v as f32 + 0.5),
                        inside_home,
                    )
                    .map_err(|e| (StatusCode::BAD_REQUEST, e))?;
                let placed = world.world_items.iter().find(|w| w.id == wid);
                let placed_rarity = placed
                    .map(|w| w.item.rarity)
                    .unwrap_or(worldbox_core::ItemRarity::Common);
                json!({
                    "ok": true,
                    "kind": "place_item",
                    "id": wid,
                    "character_name": body.character_name,
                    "name": placed.map(|w| w.item.name.clone()).unwrap_or(drop_name),
                    "rarity": placed_rarity.as_str(),
                    "rarity_label": placed_rarity.label(),
                    "aura_color": placed_rarity.aura_hex(),
                    "x": placed.map(|w| w.x).unwrap_or(0.0),
                    "y": placed.map(|w| w.y).unwrap_or(0.0),
                    "inside_home": placed.and_then(|w| w.inside_home).map(|(hx, hy, rx, ry)| json!({
                        "x": hx,
                        "y": hy,
                        "room_x": rx,
                        "room_y": ry,
                    })),
                })
            }
            "pickup_item" | "pickup" => {
                let ui = world
                    .units
                    .iter()
                    .position(|u| u.name.eq_ignore_ascii_case(body.character_name.trim()))
                    .ok_or_else(|| {
                        (
                            StatusCode::NOT_FOUND,
                            format!(
                                "Character '{}' not found in world '{}'",
                                body.character_name, rt.world_id
                            ),
                        )
                    })?;
                let id = world
                    .pickup_world_item(ui, &body.name)
                    .map_err(|e| (StatusCode::BAD_REQUEST, e))?;
                json!({
                    "ok": true,
                    "kind": "pickup_item",
                    "id": id,
                    "character_name": body.character_name,
                    "name": body.name,
                })
            }
            "emotion" | "mood" => {
                let ui = world
                    .units
                    .iter()
                    .position(|u| u.name.eq_ignore_ascii_case(body.character_name.trim()))
                    .ok_or_else(|| {
                        (
                            StatusCode::NOT_FOUND,
                            format!(
                                "Character '{}' not found in world '{}'",
                                body.character_name, rt.world_id
                            ),
                        )
                    })?;
                let raw_emo = body
                    .emotion
                    .as_deref()
                    .filter(|s| !s.trim().is_empty())
                    .unwrap_or(body.name.as_str());
                let clean_emo = world
                    .set_unit_emotion(ui, raw_emo)
                    .map_err(|e| (StatusCode::BAD_REQUEST, e))?;
                let cname = world.units[ui].name.clone();
                json!({
                    "ok": true,
                    "kind": "emotion",
                    "character_name": cname,
                    "emotion": clean_emo,
                    "selfie_url": format!(
                        "{}/api/worlds/{}/selfie.png?character={}",
                        public_base_url(),
                        rt.world_id,
                        cname
                    ),
                })
            }
            "chat" | "say" | "talk" => {
                let ui = world
                    .units
                    .iter()
                    .position(|u| u.name.eq_ignore_ascii_case(body.character_name.trim()))
                    .ok_or_else(|| {
                        (
                            StatusCode::NOT_FOUND,
                            format!(
                                "Character '{}' not found in world '{}'",
                                body.character_name, rt.world_id
                            ),
                        )
                    })?;
                if let Some(ref raw_emo) = body.emotion {
                    if !raw_emo.trim().is_empty() {
                        world
                            .set_unit_emotion(ui, raw_emo)
                            .map_err(|e| (StatusCode::BAD_REQUEST, e))?;
                    }
                }
                let raw_text = body
                    .text
                    .as_deref()
                    .filter(|s| !s.trim().is_empty())
                    .or_else(|| body.description.as_deref().filter(|s| !s.trim().is_empty()))
                    .unwrap_or(body.name.as_str());
                let msg = world
                    .push_chat_message(ui, body.to.as_deref(), raw_text)
                    .map_err(|e| (StatusCode::BAD_REQUEST, e))?;
                json!({
                    "ok": true,
                    "kind": "chat",
                    "id": msg.id,
                    "speaker": msg.speaker_name,
                    "to": msg.target_name,
                    "text": msg.text,
                    "clock_hhmm": msg.clock_hhmm,
                    "created_tick": msg.created_tick,
                })
            }
            "avatar" | "skin" | "appearance" => {
                let ui = world
                    .units
                    .iter()
                    .position(|u| u.name.eq_ignore_ascii_case(body.character_name.trim()))
                    .ok_or_else(|| {
                        (
                            StatusCode::NOT_FOUND,
                            format!(
                                "Character '{}' not found in world '{}'",
                                body.character_name, rt.world_id
                            ),
                        )
                    })?;
                let frames = body.anim_frames.unwrap_or_default();
                let fps = body.anim_fps.unwrap_or(0);
                let art_opt = if body.art.trim().is_empty() {
                    None
                } else {
                    Some(body.art.as_str())
                };
                let applied = world
                    .set_unit_avatar(ui, art_opt, &frames, fps)
                    .map_err(|e| (StatusCode::BAD_REQUEST, e))?;
                let cname = world.units[ui].name.clone();
                json!({
                    "ok": true,
                    "kind": "avatar",
                    "character_name": cname,
                    "has_custom_avatar": applied.is_some(),
                    "width": applied.map(|a| a.0),
                    "height": applied.map(|a| a.1),
                    "frames": applied.map(|a| a.2).unwrap_or(0),
                    "anim_fps": applied.map(|a| a.3).unwrap_or(0),
                    "selfie_url": format!(
                        "{}/api/worlds/{}/selfie.png?character={}",
                        public_base_url(),
                        rt.world_id,
                        cname
                    ),
                })
            }
            "interact" | "give_item" | "gift" => {
                let actor_idx = world
                    .units
                    .iter()
                    .position(|u| u.name.eq_ignore_ascii_case(body.character_name.trim()))
                    .ok_or_else(|| {
                        (
                            StatusCode::NOT_FOUND,
                            format!(
                                "Character '{}' not found in world '{}'",
                                body.character_name, rt.world_id
                            ),
                        )
                    })?;

                let raw_target = body
                    .target_character
                    .as_deref()
                    .or(body.to.as_deref())
                    .map(str::trim)
                    .filter(|s| !s.is_empty());
                let target_idx = if let Some(tname) = raw_target {
                    let ti = world
                        .units
                        .iter()
                        .position(|u| u.name.eq_ignore_ascii_case(tname))
                        .ok_or_else(|| {
                            (
                                StatusCode::NOT_FOUND,
                                format!(
                                    "Target character '{}' not found in world '{}'",
                                    tname, rt.world_id
                                ),
                            )
                        })?;
                    Some(ti)
                } else {
                    None
                };
                if kind_norm != "interact" && target_idx.is_none() {
                    return Err((
                        StatusCode::BAD_REQUEST,
                        "give_item/gift requires 'target_character' (the recipient character's name)"
                            .to_string(),
                    ));
                }

                let action_label = body
                    .action
                    .as_deref()
                    .map(str::trim)
                    .filter(|s| !s.is_empty())
                    .or_else(|| {
                        let n = body.name.trim();
                        if !n.is_empty() && kind_norm == "interact" {
                            Some(n)
                        } else {
                            None
                        }
                    })
                    .unwrap_or(if kind_norm == "interact" { "interact" } else { "gift" })
                    .to_string();

                let fx_is_throw = body
                    .fx
                    .as_ref()
                    .map(|f| f.placement.trim().eq_ignore_ascii_case("throw_to_target"))
                    .unwrap_or(false);
                let should_approach = body.approach.unwrap_or(!fx_is_throw);

                // Optional smooth approach when interacting up close
                let mut approaching = false;
                if should_approach {
                    if let Some(ti) = target_idx {
                        if ti != actor_idx {
                            let actor_home = world.units[actor_idx].inside_home;
                            let target_home = world.units[ti].inside_home;
                            if actor_home.is_none() && target_home.is_none() {
                                let (ax, ay) = (world.units[actor_idx].x, world.units[actor_idx].y);
                                let (tx, ty) = (world.units[ti].x, world.units[ti].y);
                                let dx = tx - ax;
                                let dy = ty - ay;
                                let dist = (dx * dx + dy * dy).sqrt();
                                if dist > 2.2 {
                                    let ux = dx / dist;
                                    let uy = dy / dist;
                                    let goal_x = (tx - ux * 1.15)
                                        .clamp(2.5, worldbox_core::WORLD_W as f32 - 2.5);
                                    let goal_y = (ty - uy * 1.15)
                                        .clamp(2.5, worldbox_core::WORLD_H as f32 - 2.5);
                                    world.units[actor_idx].hold_ticks = 0;
                                    world.units[actor_idx].target_x = goal_x;
                                    world.units[actor_idx].target_y = goal_y;
                                    approaching = true;
                                }
                            } else if actor_home.is_some() && actor_home == target_home {
                                let (ax, ay) = (
                                    world.units[actor_idx].home_room_x,
                                    world.units[actor_idx].home_room_y,
                                );
                                let (tx, ty) = (
                                    world.units[ti].home_room_x,
                                    world.units[ti].home_room_y,
                                );
                                let dx = tx - ax;
                                let dy = ty - ay;
                                let dist = (dx * dx + dy * dy).sqrt();
                                if dist > 0.16 {
                                    world.units[actor_idx].home_target_x =
                                        (tx - (dx / dist) * 0.11).clamp(0.15, 0.85);
                                    world.units[actor_idx].home_target_y =
                                        (ty - (dy / dist) * 0.11).clamp(0.15, 0.85);
                                    approaching = true;
                                }
                            }
                        }
                    }
                }

                // 1. Optional direct item gift transfer
                let gift_item_raw = body
                    .give_item
                    .as_deref()
                    .map(str::trim)
                    .filter(|s| !s.is_empty())
                    .or_else(|| {
                        if kind_norm != "interact" && !body.name.trim().is_empty() {
                            Some(body.name.trim())
                        } else {
                            None
                        }
                    });
                let gave_item = if let Some(iname) = gift_item_raw {
                    let ti = target_idx.ok_or_else(|| {
                        (
                            StatusCode::BAD_REQUEST,
                            "Passing 'give_item' requires 'target_character'".to_string(),
                        )
                    })?;
                    world
                        .transfer_item(actor_idx, ti, iname)
                        .map_err(|e| (StatusCode::BAD_REQUEST, e))?
                } else {
                    String::new()
                };

                // 2. On-the-spot character choreography (nested `anim`, top-level knobs, or inferred from `action`)
                let target_uid = target_idx.map(|ti| world.units[ti].id);
                let action_norm = action_label.to_ascii_lowercase().replace([' ', '-'], "_");
                let known_preset = matches!(
                    action_norm.as_str(),
                    "dance"
                        | "jump"
                        | "yoga"
                        | "wave"
                        | "spin"
                        | "high_five"
                        | "hug"
                        | "bow"
                        | "toast"
                        | "spar"
                        | "cheer"
                );
                let anim_result = if let Some(ref a) = body.anim {
                    let st = a
                        .style
                        .as_deref()
                        .map(str::trim)
                        .filter(|s| !s.is_empty())
                        .unwrap_or(if known_preset {
                            action_norm.as_str()
                        } else {
                            "custom"
                        });
                    world
                        .set_unit_animation_ex(
                            actor_idx,
                            st,
                            a.name.as_deref().or(Some(action_label.as_str())),
                            a.speed,
                            a.amp_y,
                            a.tilt_deg,
                            a.squash,
                            a.lunge_x,
                            target_uid,
                            a.duration_secs.or(Some(4)),
                            a.loop_forever,
                        )
                        .map_err(|e| (StatusCode::BAD_REQUEST, e))?
                } else if body.style.is_some()
                    || body.speed.is_some()
                    || body.amp_y.is_some()
                    || body.lunge_x.is_some()
                    || body.tilt_deg.is_some()
                    || body.squash.is_some()
                {
                    let st = body
                        .style
                        .as_deref()
                        .map(str::trim)
                        .filter(|s| !s.is_empty())
                        .unwrap_or(if known_preset {
                            action_norm.as_str()
                        } else {
                            "custom"
                        });
                    world
                        .set_unit_animation_ex(
                            actor_idx,
                            st,
                            Some(action_label.as_str()),
                            body.speed,
                            body.amp_y,
                            body.tilt_deg,
                            body.squash,
                            body.lunge_x,
                            target_uid,
                            body.duration_secs.or(Some(4)),
                            body.loop_forever,
                        )
                        .map_err(|e| (StatusCode::BAD_REQUEST, e))?
                } else if known_preset {
                    world
                        .set_unit_animation_ex(
                            actor_idx,
                            action_norm.as_str(),
                            Some(action_label.as_str()),
                            None,
                            None,
                            None,
                            None,
                            None,
                            target_uid,
                            body.duration_secs.or(Some(4)),
                            false,
                        )
                        .map_err(|e| (StatusCode::BAD_REQUEST, e))?
                } else {
                    // Default lively interaction lean so every free-form interaction visibly moves!
                    world
                        .set_unit_animation_ex(
                            actor_idx,
                            "custom",
                            Some(action_label.as_str()),
                            Some(6),
                            Some(3),
                            Some(14),
                            Some(10),
                            Some(if target_uid.is_some() { 4 } else { 2 }),
                            target_uid,
                            body.duration_secs.or(Some(4)),
                            false,
                        )
                        .map_err(|e| (StatusCode::BAD_REQUEST, e))?
                };

                // 3. Optional explicit emotion override
                if let Some(ref emo) = body.emotion {
                    if !emo.trim().is_empty() {
                        world
                            .set_unit_emotion(actor_idx, emo)
                            .map_err(|e| (StatusCode::BAD_REQUEST, e))?;
                    }
                }

                // 4. Optional ephemeral on-the-spot pixel-art VFX animation
                let spawned_fx = if let Some(ref fx_req) = body.fx {
                    Some(
                        world
                            .spawn_world_fx(
                                actor_idx,
                                target_idx,
                                &fx_req.placement,
                                &fx_req.motion,
                                &fx_req.art,
                                &fx_req.frames,
                                fx_req.fps,
                                fx_req.duration_secs,
                            )
                            .map_err(|e| (StatusCode::BAD_REQUEST, e))?,
                    )
                } else {
                    None
                };

                // 5. Optional speech bubble + persistent World Chat line
                let target_name_owned = target_idx
                    .map(|ti| world.units[ti].name.clone())
                    .unwrap_or_default();
                let chat_text = body.text.as_deref().map(str::trim).unwrap_or("");
                let chat_msg = if !chat_text.is_empty() {
                    Some(
                        world
                            .push_chat_message(
                                actor_idx,
                                if target_name_owned.is_empty() {
                                    None
                                } else {
                                    Some(target_name_owned.as_str())
                                },
                                chat_text,
                            )
                            .map_err(|e| (StatusCode::BAD_REQUEST, e))?,
                    )
                } else {
                    None
                };

                // 6. Record structured social interaction so nearby agents can observe & respond via GET /social
                let actor_name = world.units[actor_idx].name.clone();
                let ix_ev = world.record_interaction(
                    &actor_name,
                    &target_name_owned,
                    &action_label,
                    chat_text,
                    &gave_item,
                );

                json!({
                    "ok": true,
                    "kind": "interact",
                    "character_name": actor_name,
                    "target_character": target_name_owned,
                    "action": action_label,
                    "approaching": approaching,
                    "emotion": world.units[actor_idx].emotion,
                    "gave_item": if gave_item.is_empty() { Value::Null } else { json!(gave_item) },
                    "active_anim": anim_result.map(|a| json!({
                        "name": a.name,
                        "style": a.style,
                        "speed": a.speed,
                        "amp_y": a.amp_y,
                        "lunge_x": a.lunge_x,
                        "tilt_deg": a.tilt_deg,
                        "squash": a.squash,
                        "target_unit_id": a.target_unit_id,
                        "remaining_ticks": a.remaining_ticks,
                    })),
                    "fx": spawned_fx.map(|f| json!({
                        "id": f.id,
                        "placement": f.placement,
                        "motion": f.motion,
                        "frames": 1 + f.anim_frames.len(),
                        "fps": f.anim_fps,
                        "total_ticks": f.total_ticks,
                    })),
                    "chat": chat_msg.map(|m| json!({
                        "id": m.id,
                        "speaker": m.speaker_name,
                        "to": m.target_name,
                        "text": m.text,
                        "clock_hhmm": m.clock_hhmm,
                    })),
                    "interaction_id": ix_ev.id,
                    "selfie_url": format!(
                        "{}/api/worlds/{}/selfie.png?character={}",
                        public_base_url(),
                        rt.world_id,
                        actor_name
                    ),
                })
            }
            other => {
                return Err((
                    StatusCode::BAD_REQUEST,
                    format!(
                        "Unsupported creation kind '{}'. Use 'item', 'structure', 'equip', 'unequip', 'animate', 'interact', 'give_item', 'emotion', 'chat', 'avatar', 'enter_home', 'exit_home', 'place_item', 'drop_item', or 'pickup_item'",
                        other
                    ),
                ));
            }
        }
    };

    let _ = state
        .store
        .log_event(&rt.world_id, None, "creation", result_json.clone())
        .await;
    if rt.tx.receiver_count() > 0 {
        let msg = rt.world_state_message().await;
        let _ = rt.tx.send(msg);
    }
    rt.flush_snapshot(true).await;

    Ok(Json(result_json))
}

async fn ws_world_handler(
    ws: WebSocketUpgrade,
    State(state): State<AppState>,
    AxumPath(world_id): AxumPath<String>,
) -> Response {
    let wid = normalize_world_id(&world_id);
    ws.on_upgrade(move |socket| handle_ws_client(socket, state, wid))
}

async fn handle_ws_client(mut socket: WebSocket, state: AppState, world_id: String) {
    let rt = match state.worlds.get_or_start_passive(&world_id, None).await {
        Ok(rt) => rt,
        Err(WorldStartError::Stopped(info)) => {
            let stopped_msg = BroadcastMessage::WorldStopped {
                world_id: info.world_id,
                reason: info.reason,
                max_open: info.max_open,
                open_worlds: info.open_worlds,
            };
            if let Ok(txt) = serde_json::to_string(&stopped_msg) {
                let _ = socket.send(Message::Text(txt)).await;
            }
            let _ = socket.send(Message::Close(None)).await;
            return;
        }
        Err(_) => return,
    };

    // Ensure any newly joined agent or pending ad-hoc task is reflected in the very first frame
    rt.sync_from_db().await;

    let world_state = rt.world_state_message().await;
    if let Ok(txt) = serde_json::to_string(&world_state) {
        if socket.send(Message::Text(txt)).await.is_err() {
            return;
        }
    }

    let snap = rt.snapshot().await;
    let open_worlds = state.worlds.open_world_ids().await;
    let init_msg = json!({
        "type": "snapshot",
        "data": snap,
        "max_open_worlds": max_open_worlds(),
        "open_worlds": open_worlds,
    })
    .to_string();
    if socket.send(Message::Text(init_msg)).await.is_err() {
        return;
    }

    let mut rx = rt.tx.subscribe();
    loop {
        tokio::select! {
            msg = rx.recv() => {
                match msg {
                    Ok(broadcast_msg) => {
                        let is_stopped = matches!(broadcast_msg, BroadcastMessage::WorldStopped { .. });
                        if let Ok(txt) = serde_json::to_string(&broadcast_msg) {
                            if socket.send(Message::Text(txt)).await.is_err() {
                                break;
                            }
                        }
                        if is_stopped {
                            let _ = socket.send(Message::Close(None)).await;
                            break;
                        }
                    }
                    Err(tokio::sync::broadcast::error::RecvError::Lagged(_)) => continue,
                    Err(_) => break,
                }
            }
            incoming = socket.recv() => {
                match incoming {
                    Some(Ok(Message::Close(_))) | None => break,
                    Some(Ok(Message::Ping(p))) => {
                        let _ = socket.send(Message::Pong(p)).await;
                    }
                    Some(Ok(Message::Text(text))) => {
                        if let Ok(cmd) = serde_json::from_str::<Value>(&text) {
                            match cmd.get("type").and_then(Value::as_str).unwrap_or("") {
                                "set_speed" => {
                                    if let Some(spd) = cmd.get("speed").and_then(Value::as_u64) {
                                        rt.set_speed(spd as u32).await;
                                    }
                                }
                                "set_theme" => {
                                    if let Some(tl) = cmd.get("theme_line").and_then(Value::as_str) {
                                        rt.set_theme_line(tl.to_string()).await;
                                    }
                                }
                                "ping" => {
                                    let _ = socket
                                        .send(Message::Text(json!({ "type": "pong" }).to_string()))
                                        .await;
                                }
                                "sync_now" => {
                                    rt.sync_from_db().await;
                                }
                                "equip_item" => {
                                    let uid = cmd.get("unit_id").and_then(Value::as_u64).unwrap_or(0) as u32;
                                    let item_name = cmd
                                        .get("item_name")
                                        .and_then(Value::as_str)
                                        .map(str::trim)
                                        .filter(|s| !s.is_empty());
                                    let updated = {
                                        let mut world = rt.world.write().await;
                                        if let Some(ui) = world.units.iter().position(|u| u.id == uid) {
                                            world.equip_custom_item(ui, item_name).is_ok()
                                        } else {
                                            false
                                        }
                                    };
                                    if updated {
                                        if rt.tx.receiver_count() > 0 {
                                            let msg = rt.world_state_message().await;
                                            let _ = rt.tx.send(msg);
                                        }
                                        rt.flush_snapshot(true).await;
                                    }
                                }
                                "toggle_home" => {
                                    let uid = cmd.get("unit_id").and_then(Value::as_u64).unwrap_or(0) as u32;
                                    let enter = cmd.get("enter").and_then(Value::as_bool).unwrap_or(true);
                                    let hx = cmd.get("hx").and_then(Value::as_u64).unwrap_or(0) as usize;
                                    let hy = cmd.get("hy").and_then(Value::as_u64).unwrap_or(0) as usize;
                                    let updated = {
                                        let mut world = rt.world.write().await;
                                        if enter {
                                            let target = if hx > 0 || hy > 0 {
                                                Some((hx, hy))
                                            } else {
                                                world.find_nearest_home_for_unit(uid)
                                            };
                                            if let Some((tx, ty)) = target {
                                                world.enter_home(uid, tx, ty)
                                            } else {
                                                false
                                            }
                                        } else {
                                            world.exit_home(uid)
                                        }
                                    };
                                    if updated {
                                        if rt.tx.receiver_count() > 0 {
                                            let msg = rt.world_state_message().await;
                                            let _ = rt.tx.send(msg);
                                        }
                                        rt.flush_snapshot(true).await;
                                    }
                                }
                                _ => {}
                            }
                        }
                    }
                    _ => {}
                }
            }
        }
    }
}

// --- Preserved local llama-server chat & build decision proxies ---

async fn chat_proxy_handler(State(state): State<AppState>, body: String) -> impl IntoResponse {
    let addr = state.llama_addr.clone();
    let reply = tokio::task::spawn_blocking(move || generate_civilian_sentence(&body, &addr))
        .await
        .unwrap_or_else(|_| "Good day friend, the village looks peaceful today.".to_string());
    (
        [(header::CONTENT_TYPE, "text/plain; charset=utf-8")],
        reply,
    )
}

async fn build_decision_proxy_handler(
    State(state): State<AppState>,
    body: String,
) -> impl IntoResponse {
    let addr = state.llama_addr.clone();
    let reply = tokio::task::spawn_blocking(move || generate_build_decision(&body, &addr))
        .await
        .unwrap_or_else(|_| "HOLY_ORDER\ttrain town guardians".to_string());
    (
        [(header::CONTENT_TYPE, "text/plain; charset=utf-8")],
        reply,
    )
}

// --- Gzip-aware static file fallback for web/ ---

async fn static_file_handler(
    State(state): State<AppState>,
    headers: HeaderMap,
    uri: axum::http::Uri,
) -> Response {
    let path_only = uri.path();
    let rel = if path_only == "/" {
        "index.html"
    } else {
        path_only.trim_start_matches('/')
    };

    let mut safe_path = state.root.clone();
    for comp in Path::new(rel).components() {
        match comp {
            Component::Normal(seg) => safe_path.push(seg),
            _ => return (StatusCode::FORBIDDEN, "Forbidden").into_response(),
        }
    }
    if safe_path.is_dir() {
        safe_path.push("index.html");
    }

    let mime = content_type(&safe_path);
    let accepts_gzip = headers
        .get(header::ACCEPT_ENCODING)
        .and_then(|v| v.to_str().ok())
        .map(|s| s.to_ascii_lowercase().contains("gzip"))
        .unwrap_or(false);

    if accepts_gzip {
        let mut gz_os = safe_path.as_os_str().to_os_string();
        gz_os.push(".gz");
        let gz_path = PathBuf::from(gz_os);
        if let Ok(body) = fs::read(&gz_path) {
            let mut resp = Response::new(axum::body::Body::from(body));
            let h = resp.headers_mut();
            h.insert(header::CONTENT_TYPE, HeaderValue::from_static(mime));
            h.insert(header::CONTENT_ENCODING, HeaderValue::from_static("gzip"));
            h.insert(header::VARY, HeaderValue::from_static("Accept-Encoding"));
            h.insert(header::CACHE_CONTROL, HeaderValue::from_static("no-cache"));
            return resp;
        }
    }

    match fs::read(&safe_path) {
        Ok(body) => {
            let mut resp = Response::new(axum::body::Body::from(body));
            let h = resp.headers_mut();
            h.insert(header::CONTENT_TYPE, HeaderValue::from_static(mime));
            h.insert(header::CACHE_CONTROL, HeaderValue::from_static("no-cache"));
            resp
        }
        Err(_) => {
            // Dynamic multi-world portal routes: GET /{server_id} and GET /{server_id}/play
            let trimmed = rel.trim_matches('/');
            let segments: Vec<&str> = trimmed.split('/').filter(|s| !s.is_empty()).collect();
            let world_seg = match segments.as_slice() {
                [slug] if !slug.contains('.') => Some(*slug),
                [slug, "play"] if !slug.contains('.') => Some(*slug),
                _ => None,
            };
            if let Some(slug) = world_seg {
                let server_id = normalize_world_id(slug);
                let portal_path = state.root.join("404.html");
                if let Ok(template) = fs::read_to_string(&portal_path) {
                    let host = headers
                        .get(header::HOST)
                        .and_then(|h| h.to_str().ok())
                        .unwrap_or("localhost:8080");
                    let scheme = if host.starts_with("localhost") || host.starts_with("127.0.0.1") {
                        "http"
                    } else {
                        "https"
                    };
                    let origin = format!("{}://{}", scheme, host);
                    let rendered = template
                        .replace("__SERVER_ID__", &server_id)
                        .replace("__SERVER_ORIGIN__", &origin);
                    let mut resp = Response::new(axum::body::Body::from(rendered));
                    let h = resp.headers_mut();
                    h.insert(
                        header::CONTENT_TYPE,
                        HeaderValue::from_static("text/html; charset=utf-8"),
                    );
                    h.insert(header::CACHE_CONTROL, HeaderValue::from_static("no-cache"));
                    return resp;
                }
            }
            (StatusCode::NOT_FOUND, "Not Found").into_response()
        }
    }
}

fn content_type(path: &Path) -> &'static str {
    match path.extension().and_then(|e| e.to_str()).unwrap_or("") {
        "html" => "text/html; charset=utf-8",
        "css" => "text/css; charset=utf-8",
        "js" | "mjs" => "application/javascript; charset=utf-8",
        "wasm" => "application/wasm",
        "json" => "application/json; charset=utf-8",
        "svg" => "image/svg+xml",
        "png" => "image/png",
        "ico" => "image/x-icon",
        _ => "application/octet-stream",
    }
}

fn generate_civilian_sentence(req_json: &str, llama_addr: &str) -> String {
    let parsed: Value = serde_json::from_str(req_json).unwrap_or_default();
    let speaker = parsed
        .get("speaker")
        .and_then(Value::as_str)
        .unwrap_or("Villager");
    let race = parsed.get("race").and_then(Value::as_str).unwrap_or("Human");
    let personality = parsed
        .get("personality")
        .and_then(Value::as_str)
        .unwrap_or("")
        .trim();
    let listener = parsed
        .get("listener")
        .and_then(Value::as_str)
        .unwrap_or("friend");
    let kingdom = parsed
        .get("kingdom")
        .and_then(Value::as_str)
        .unwrap_or("the village");
    let topic = parsed
        .get("topic")
        .and_then(Value::as_str)
        .unwrap_or("village life");
    let war = parsed.get("war").and_then(Value::as_bool).unwrap_or(false);
    let fire = parsed.get("fire").and_then(Value::as_bool).unwrap_or(false);

    let situation = if fire {
        "fire burning nearby"
    } else if war {
        "kingdom at war"
    } else {
        "peaceful day"
    };

    let sys_prompt = if !personality.is_empty() {
        format!(
            "You are {}, a {} villager with this personality: {}. Reply with ONLY one short in-character sentence (6 to 12 words) spoken directly to your friend, strongly reflecting your personality and voice. First-person speech only, no quotes, no narration.",
            speaker, race, personality
        )
    } else {
        "Reply with ONLY one short casual sentence (5 to 10 words) spoken directly by a villager to their friend. First-person speech only, no quotes, no narration.".to_string()
    };

    let user_prompt = if !personality.is_empty() {
        format!(
            "Speaker: {} ({}). Personality: {}. Town: {}. Friend: {}. Topic: {}. Mood: {}.",
            speaker, race, personality, kingdom, listener, topic, situation
        )
    } else {
        format!(
            "Race: {}. Town: {}. Friend: {}. Topic: {}. Mood: {}.",
            race, kingdom, listener, topic, situation
        )
    };

    let payload = json!({
        "model": "qwen",
        "max_tokens": 28,
        "temperature": 0.85,
        "stop": ["\n"],
        "messages": [
            { "role": "system", "content": sys_prompt },
            { "role": "user", "content": user_prompt }
        ]
    })
    .to_string();

    if let Some(raw_reply) = call_llama_server(llama_addr, &payload) {
        let cleaned = raw_reply.replace(['\n', '\r', '"', '*'], " ");
        let trimmed = cleaned.trim();
        if !trimmed.is_empty() {
            return trimmed.chars().take(96).collect();
        }
    }

    if fire {
        format!("Quick {}, grab water before the fire spreads!", listener)
    } else if war {
        format!("Stay sharp {}, our warriors march for {}!", listener, kingdom)
    } else {
        format!("Good day {}, {} looks peaceful today.", listener, kingdom)
    }
}

fn generate_build_decision(req_json: &str, llama_addr: &str) -> String {
    let parsed: Value = serde_json::from_str(req_json).unwrap_or_default();
    let kingdom = parsed
        .get("kingdom")
        .and_then(Value::as_str)
        .unwrap_or("Village");
    let race = parsed.get("race").and_then(Value::as_str).unwrap_or("Human");
    let war = parsed.get("war").and_then(Value::as_bool).unwrap_or(false);
    let status = if war { "AT WAR" } else { "peaceful" };

    let payload = json!({
        "model": "qwen",
        "max_tokens": 20,
        "temperature": 0.75,
        "stop": ["\n"],
        "messages": [
            { "role": "system", "content": "You advise a fantasy kingdom what ONE building to construct next. Choose ONLY from: RANGERS_HIDEOUT, MUSKETEER_GARRISON, HOLY_ORDER, BARBARIAN_HALL, ARCANE_WIZARD, SORCERER_MAGE, BIG_BERTHA, TESLA_X104, ARCHER_TOWER, BARRACKS, WIZARD_TOWER, CANNON_TOWER, STONE_WALL, HEALING_SHRINE, FORGE, HOUSE. Reply strictly as KEY | 3-word reason." },
            { "role": "user", "content": format!("Town: {} ({}), Status: {}", kingdom, race, status) }
        ]
    })
    .to_string();

    let keys = [
        "RANGERS_HIDEOUT",
        "MUSKETEER_GARRISON",
        "HOLY_ORDER",
        "BARBARIAN_HALL",
        "ARCANE_WIZARD",
        "SORCERER_MAGE",
        "BIG_BERTHA",
        "TESLA_X104",
        "ARCHER_TOWER",
        "BARRACKS",
        "WIZARD_TOWER",
        "CANNON_TOWER",
        "STONE_WALL",
        "HEALING_SHRINE",
        "FORGE",
        "HOUSE",
    ];

    if let Some(raw_reply) = call_llama_server(llama_addr, &payload) {
        let upper = raw_reply.to_ascii_uppercase().replace([' ', '-'], "_");
        if let Some(&chosen) = keys.iter().find(|&&k| upper.contains(k)) {
            let reason = raw_reply
                .split_once('|')
                .map(|(_, r)| r.replace(['\n', '\r', '\t', '"'], " ").trim().to_string())
                .filter(|r| r.len() >= 4)
                .unwrap_or_else(|| "strengthen community".to_string());
            return format!("{}\t{}", chosen, reason);
        }
    }

    if war {
        match race {
            "Orc" => "BARBARIAN_HALL\thurl axes at foes".to_string(),
            "Elf" => "RANGERS_HIDEOUT\tsnare forest invaders".to_string(),
            "Dwarf" => "BIG_BERTHA\tblast enemy lines".to_string(),
            _ => "MUSKETEER_GARRISON\tsnipe advancing foes".to_string(),
        }
    } else {
        "HOLY_ORDER\ttrain town guardians".to_string()
    }
}

fn call_llama_server(addr: &str, json_body: &str) -> Option<String> {
    let mut stream = TcpStream::connect(addr).ok()?;
    let _ = stream.set_read_timeout(Some(Duration::from_secs(6)));
    let _ = stream.set_write_timeout(Some(Duration::from_secs(3)));

    let req = format!(
        "POST /v1/chat/completions HTTP/1.1\r\nHost: {}\r\nContent-Type: application/json\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{}",
        addr,
        json_body.len(),
        json_body
    );
    stream.write_all(req.as_bytes()).ok()?;

    let mut resp = Vec::with_capacity(4096);
    let _ = stream.read_to_end(&mut resp);
    let sep = resp.windows(4).position(|w| w == b"\r\n\r\n")?;
    let parsed: Value = serde_json::from_slice(&resp[sep + 4..]).ok()?;
    parsed
        .get("choices")?
        .get(0)?
        .get("message")?
        .get("content")?
        .as_str()
        .map(|s| s.to_string())
}

#[derive(Debug, Deserialize)]
struct NewPlayerCharacterReq {
    name: String,
    race: Option<String>,
    bio: Option<String>,
    personality: Option<String>,
}

/// The page's "New character" button: makes a character that is saved with the game and stands
/// still until an AI is connected to it. It gets its own token (returned once, here) for that AI
/// to use, and a character sheet (gold, gems, experience, attributes).
async fn create_player_character_handler(
    State(state): State<AppState>,
    AxumPath(world_id): AxumPath<String>,
    Json(body): Json<NewPlayerCharacterReq>,
) -> Result<Json<Value>, (StatusCode, String)> {
    let wid = normalize_world_id(&world_id);
    let bad = |m: &str| (StatusCode::BAD_REQUEST, m.to_string());
    let name: String = body.name.trim().chars().take(32).collect();
    if name.is_empty() {
        return Err(bad("Give your character a name."));
    }
    let rt = state
        .worlds
        .get_or_start(&wid, None)
        .await
        .map_err(|e| (StatusCode::SERVICE_UNAVAILABLE, e))?;

    let saved = state
        .store
        .list_characters_in_world(&wid)
        .await
        .map_err(|e| (StatusCode::INTERNAL_SERVER_ERROR, e))?;
    let taken = saved.iter().any(|c| c.name.eq_ignore_ascii_case(&name))
        || rt
            .world
            .read()
            .await
            .units
            .iter()
            .any(|u| u.hp > 0.0 && u.name.eq_ignore_ascii_case(&name));
    if taken {
        return Err(bad(&format!(
            "Someone called {} is already in this world; pick another name.",
            name
        )));
    }

    let players = saved.iter().filter(|c| sheet::is_player(&c.user_id)).count();
    let angle = players as f32 * 2.399;
    let (cx, cy) = (
        worldbox_core::WORLD_W as f32 / 2.0,
        worldbox_core::WORLD_H as f32 / 2.0 + 1.0,
    );
    let home_x = (cx + 7.0 * angle.cos()).round() as i64;
    let home_y = (cy + 5.0 * angle.sin()).round() as i64;

    let user_id = format!(
        "{}{}",
        sheet::PLAYER_USER_PREFIX,
        &Uuid::new_v4().simple().to_string()[..10]
    );
    let token = state
        .store
        .issue_token(&user_id, &format!("Player character {}", name))
        .await
        .map_err(|e| (StatusCode::INTERNAL_SERVER_ERROR, e))?;

    let resp = handle_mcp_request(
        JsonRpcRequest {
            jsonrpc: Some("2.0".into()),
            id: Some(json!(1)),
            method: "tools/call".into(),
            params: json!({
                "name": "create_character",
                "arguments": {
                    "world_id": wid,
                    "name": name,
                    "race": body.race.unwrap_or_else(|| "Human".to_string()),
                    "bio": body.bio.unwrap_or_default(),
                    "personality": body.personality.unwrap_or_default(),
                    "home_x": home_x,
                    "home_y": home_y,
                }
            }),
        },
        user_id.clone(),
        &state.store,
        &state.worlds,
    )
    .await;
    state.store.forget_agent(&user_id).await;
    let made = resp
        .result
        .as_ref()
        .filter(|r| r.get("isError").and_then(Value::as_bool) != Some(true))
        .and_then(|r| r.get("structuredContent"))
        .and_then(|sc| sc["character"]["id"].as_str())
        .and_then(|id| Uuid::parse_str(id).ok());
    let Some(char_id) = made else {
        let why = resp
            .result
            .as_ref()
            .and_then(|r| r.pointer("/content/0/text"))
            .and_then(Value::as_str)
            .filter(|t| !t.trim().is_empty())
            .unwrap_or("Couldn't make the character")
            .to_string();
        return Err((StatusCode::BAD_REQUEST, why));
    };

    let mut rec = state
        .store
        .get_character(char_id)
        .await
        .map_err(|e| (StatusCode::INTERNAL_SERVER_ERROR, e))?
        .ok_or_else(|| (StatusCode::INTERNAL_SERVER_ERROR, "Character went missing".to_string()))?;
    let (new_sheet, _) = sheet::sheet_of(&rec);
    if !rec.appearance.is_object() {
        rec.appearance = json!({});
    }
    rec.appearance["sheet"] = new_sheet;
    let rec = state
        .store
        .upsert_character(rec)
        .await
        .map_err(|e| (StatusCode::INTERNAL_SERVER_ERROR, e))?;

    let unit = rt.unit_of(&rec).await;
    let places = sheet::places_in(&*rt.world.read().await);
    Ok(Json(json!({
        "character": sheet::sheet_view(&rec, unit.as_ref(), false, &places),
        "token": token,
    })))
}

async fn player_sheets(
    state: &AppState,
    wid: &str,
    only: Option<Uuid>,
) -> Result<Vec<Value>, (StatusCode, String)> {
    let rt = state
        .worlds
        .get_or_start(wid, None)
        .await
        .map_err(|e| (StatusCode::SERVICE_UNAVAILABLE, e))?;
    let mut chars: Vec<_> = state
        .store
        .list_characters_in_world(wid)
        .await
        .map_err(|e| (StatusCode::INTERNAL_SERVER_ERROR, e))?
        .into_iter()
        .filter(|c| sheet::is_player(&c.user_id) && only.map_or(true, |id| id == c.id))
        .collect();
    chars.sort_by_key(|c| c.created_at);
    let places = sheet::places_in(&*rt.world.read().await);
    let mut out = Vec::with_capacity(chars.len());
    for mut rec in chars {
        let unit = rt.unit_of(&rec).await;
        let has_day = !state
            .store
            .list_routine(rec.id)
            .await
            .unwrap_or_default()
            .is_empty();
        // An AI counts as connected while it is waiting on the talk window, or has used the
        // character's token in the last minute and a half.
        let last_seen = state.store.agent_presence(&rec.user_id).await.map(|(at, listening)| {
            let ago = (chrono::Utc::now() - at).num_seconds().max(0);
            (ago, listening)
        });
        let online = last_seen.map_or(false, |(ago, listening)| listening || ago < 90);
        let has_day = has_day || online;
        // Finish any quests the character has done since last time, and pay them out.
        let (mut sh, fresh) = sheet::sheet_of(&rec);
        let finished = sheet::advance_quests(&mut sh, unit.as_ref(), has_day, &places);
        if fresh || !finished.is_empty() {
            if !rec.appearance.is_object() {
                rec.appearance = json!({});
            }
            rec.appearance["sheet"] = sh;
            if let Ok(saved) = state.store.upsert_character(rec.clone()).await {
                rec = saved;
            }
        }
        let mut view = sheet::sheet_view(&rec, unit.as_ref(), has_day, &places);
        let targets = sheet::quest_targets(&*rt.world.read().await, unit.as_ref(), &places);
        if let Some(qs) = view.get_mut("quests").and_then(Value::as_array_mut) {
            for q in qs {
                if let Some(t) = q.get("id").and_then(Value::as_str).and_then(|id| targets.get(id)) {
                    q["target"] = t.clone();
                }
            }
        }
        view["bar"] = match unit.as_ref() {
            Some(u) => bar_view::view(&*rt.world.read().await, u, chrono::Utc::now().timestamp()),
            None => Value::Null,
        };
        view["menu_asked"] = json!(crate::db::menu_asked(rec.id));
        view["ai_online"] = json!(online);
        view["ai_last_seen_secs"] = json!(last_seen.map(|(ago, _)| ago));
        out.push(view);
    }
    Ok(out)
}

async fn list_player_characters_handler(
    State(state): State<AppState>,
    AxumPath(world_id): AxumPath<String>,
) -> Result<Json<Value>, (StatusCode, String)> {
    let wid = normalize_world_id(&world_id);
    let list = player_sheets(&state, &wid, None).await?;
    Ok(Json(json!({ "world_id": wid, "characters": list })))
}

async fn player_character_handler(
    State(state): State<AppState>,
    AxumPath((world_id, char_id)): AxumPath<(String, String)>,
) -> Result<Json<Value>, (StatusCode, String)> {
    let wid = normalize_world_id(&world_id);
    let id = Uuid::parse_str(&char_id)
        .map_err(|_| (StatusCode::BAD_REQUEST, "Invalid character id".to_string()))?;
    let found = player_sheets(&state, &wid, Some(id)).await?;
    found
        .into_iter()
        .next()
        .map(|c| Json(json!({ "character": c })))
        .ok_or_else(|| (StatusCode::NOT_FOUND, "No such character".to_string()))
}

async fn talk_owner(
    state: &AppState,
    headers: &HeaderMap,
    char_id: &str,
) -> Result<crate::db::CharacterRecord, (StatusCode, String)> {
    let id = Uuid::parse_str(char_id)
        .map_err(|_| (StatusCode::BAD_REQUEST, "Invalid character id".to_string()))?;
    let rec = state
        .store
        .get_character(id)
        .await
        .map_err(|e| (StatusCode::INTERNAL_SERVER_ERROR, e))?
        .ok_or_else(|| (StatusCode::NOT_FOUND, "No such character".to_string()))?;
    let bearer = headers
        .get(header::AUTHORIZATION)
        .and_then(|v| v.to_str().ok())
        .and_then(|s| s.strip_prefix("Bearer ").or_else(|| s.strip_prefix("bearer ")))
        .map(str::trim)
        .unwrap_or("");
    match state.store.resolve_token(bearer).await {
        Some(uid) if uid == rec.user_id => Ok(rec),
        _ => Err((
            StatusCode::UNAUTHORIZED,
            "This browser doesn't have this character's token".to_string(),
        )),
    }
}

/// Larry's menu, for the page to show when somebody looks at the board on the counter.
async fn bar_menu_handler() -> Json<Value> {
    Json(json!({ "menu": bar_view::menu() }))
}

#[derive(Debug, Deserialize)]
struct DrinkReq {
    /// "buy" (into the inventory) or "drink" (one that's in it).
    #[serde(rename = "do")]
    what: String,
    drink: String,
}

/// A drink bought off the menu board for a character by their own player, or one they have drunk.
async fn drink_handler(
    State(state): State<AppState>,
    headers: HeaderMap,
    AxumPath((_world_id, char_id)): AxumPath<(String, String)>,
    Json(body): Json<DrinkReq>,
) -> Result<Json<Value>, (StatusCode, String)> {
    let rec = talk_owner(&state, &headers, &char_id).await?;
    let rt = state
        .worlds
        .get_or_start(&rec.world_id, None)
        .await
        .map_err(|e| (StatusCode::SERVICE_UNAVAILABLE, e))?;
    let ask = bar_view::Ask::one(&body.what, &body.drink).map_err(|e| (StatusCode::BAD_REQUEST, e))?;
    rt.bar_act(rec.id, &ask).await.map(Json).map_err(|e| (StatusCode::BAD_REQUEST, e))
}

#[derive(Debug, Deserialize)]
struct TalkPoll {
    wait: Option<u64>,
    known: Option<String>,
}

async fn get_talk_handler(
    State(state): State<AppState>,
    headers: HeaderMap,
    AxumPath((_world_id, char_id)): AxumPath<(String, String)>,
    Query(poll): Query<TalkPoll>,
) -> Result<Json<Value>, (StatusCode, String)> {
    let rec = talk_owner(&state, &headers, &char_id).await?;
    let bell = crate::db::talk_bell(rec.id);
    let until = std::time::Instant::now() + Duration::from_secs(poll.wait.unwrap_or(0).min(30));
    loop {
        let rung = bell.notified();
        tokio::pin!(rung);
        rung.as_mut().enable();

        let lines = state
            .store
            .list_talk(rec.id, 100)
            .await
            .map_err(|e| (StatusCode::INTERNAL_SERVER_ERROR, e))?;
        let presence = state.store.agent_presence(&rec.user_id).await;
        let now = chrono::Utc::now();
        let (listening, ago) = match presence {
            Some((at, listening)) => {
                let ago = (now - at).num_seconds().max(0);
                (listening || ago < 5, Some(ago))
            }
            None => (false, None),
        };
        let band = match ago {
            None => "none",
            Some(a) if a < 120 => "recent",
            Some(_) => "away",
        };
        let menu_asked = crate::db::menu_asked(rec.id);
        let key = format!(
            "{}:{}:{}:{}:{}:{}",
            lines.len(),
            lines.last().map(|m| m.id.to_string()).unwrap_or_default(),
            lines.iter().filter(|m| m.seen).count(),
            listening,
            band,
            menu_asked.unwrap_or(0)
        );
        let changed = poll.known.as_deref() != Some(key.as_str());
        let t = std::time::Instant::now();
        if changed || t >= until {
            return Ok(Json(json!({
                "messages": lines,
                "ai": { "listening": listening, "last_seen_secs": ago },
                "menu_asked": menu_asked,
                "key": key,
            })));
        }
        let nap = (until - t).min(Duration::from_secs(1));
        let _ = tokio::time::timeout(nap, rung).await;
    }
}

#[derive(Debug, Deserialize)]
struct TalkReq {
    text: String,
}

#[derive(Deserialize)]
struct StartBattleReq {
    fighter_a: String,
    fighter_b: String,
}

#[derive(Deserialize)]
struct CommandBattleReq {
    #[serde(default)]
    actor: Option<String>,
    command: String,
    #[serde(default = "default_true")]
    auto_opponent: bool,
}

fn default_true() -> bool {
    true
}

async fn list_battles_handler(
    State(state): State<AppState>,
    AxumPath(world_id): AxumPath<String>,
) -> Result<Json<Value>, (StatusCode, String)> {
    let rt = state
        .worlds
        .get_or_start_passive(&world_id, None)
        .await
        .map_err(world_start_err_to_http)?;
    Ok(Json(rt.list_battles().await))
}

async fn start_battle_handler(
    State(state): State<AppState>,
    AxumPath(world_id): AxumPath<String>,
    Json(body): Json<StartBattleReq>,
) -> Result<Json<Value>, (StatusCode, String)> {
    let rt = state
        .worlds
        .get_or_start(&world_id, None)
        .await
        .map_err(|e| (StatusCode::SERVICE_UNAVAILABLE, e))?;
    let res = rt
        .start_battle(&body.fighter_a, &body.fighter_b)
        .await
        .map_err(|e| (StatusCode::BAD_REQUEST, e))?;
    Ok(Json(res))
}

async fn command_battle_handler(
    State(state): State<AppState>,
    AxumPath((world_id, battle_id)): AxumPath<(String, u32)>,
    Json(body): Json<CommandBattleReq>,
) -> Result<Json<Value>, (StatusCode, String)> {
    let rt = state
        .worlds
        .get_or_start(&world_id, None)
        .await
        .map_err(|e| (StatusCode::SERVICE_UNAVAILABLE, e))?;
    let res = rt
        .command_battle(battle_id, body.actor.as_deref(), &body.command, body.auto_opponent)
        .await
        .map_err(|e| (StatusCode::BAD_REQUEST, e))?;
    Ok(Json(res))
}

async fn auto_step_battle_handler(
    State(state): State<AppState>,
    AxumPath((world_id, battle_id)): AxumPath<(String, u32)>,
) -> Result<Json<Value>, (StatusCode, String)> {
    let rt = state
        .worlds
        .get_or_start(&world_id, None)
        .await
        .map_err(|e| (StatusCode::SERVICE_UNAVAILABLE, e))?;
    let res = rt
        .auto_step_battle(battle_id)
        .await
        .map_err(|e| (StatusCode::BAD_REQUEST, e))?;
    Ok(Json(res))
}

async fn post_talk_handler(
    State(state): State<AppState>,
    headers: HeaderMap,
    AxumPath((_world_id, char_id)): AxumPath<(String, String)>,
    Json(body): Json<TalkReq>,
) -> Result<Json<Value>, (StatusCode, String)> {
    let rec = talk_owner(&state, &headers, &char_id).await?;
    let text: String = body.text.trim().chars().take(1000).collect();
    if text.is_empty() {
        return Err((StatusCode::BAD_REQUEST, "Type something first".to_string()));
    }
    // With no AI about, the game itself sees to anything that's about the bar or combat.
    let ai_about = match state.store.agent_presence(&rec.user_id).await {
        Some((at, _)) => (chrono::Utc::now() - at).num_seconds() < 120,
        None => false,
    };
    let done = if ai_about || bar_view::hear(&text).is_none() {
        None
    } else {
        let rt = state
            .worlds
            .get_or_start(&rec.world_id, None)
            .await
            .map_err(|e| (StatusCode::SERVICE_UNAVAILABLE, e))?;
        rt.bar_answer(rec.id, &text).await.map_err(|e| (StatusCode::INTERNAL_SERVER_ERROR, e))?
    };
    let battle_done = if ai_about || done.is_some() {
        None
    } else {
        let rt = state
            .worlds
            .get_or_start(&rec.world_id, None)
            .await
            .map_err(|e| (StatusCode::SERVICE_UNAVAILABLE, e))?;
        rt.battle_answer(rec.id, &text).await.map_err(|e| (StatusCode::INTERNAL_SERVER_ERROR, e))?
    };
    let handled = done.is_some() || battle_done.is_some();
    // (Seen already, so an AI that turns up later doesn't do it all again.)
    let add = |from: &'static str, text: String, seen: bool| {
        let store = state.store.clone();
        async move {
            store.add_talk(rec.id, from, &text, seen).await.map_err(|e| (StatusCode::INTERNAL_SERVER_ERROR, e))
        }
    };
    let msg = add("you", text.clone(), handled).await?;
    let mut out = json!({ "message": msg, "show_menu": bar_view::hear(&text) == Some(bar_view::Heard::Menu) });
    if let Some(done) = done {
        out["bar"] = done["bar"].clone();
        out["gold"] = done["gold"].clone();
        out["reply"] = json!(add("agent", done["text"].as_str().unwrap_or_default().to_string(), false).await?);
    } else if let Some(bdone) = battle_done {
        if let Some(b) = bdone.get("battle").filter(|v| !v.is_null()) {
            out["battle"] = b.clone();
        }
        out["reply"] = json!(add("agent", bdone["text"].as_str().unwrap_or_default().to_string(), false).await?);
    }
    Ok(Json(out))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::sim::MAX_OPEN_WORLDS;
    use crate::mcp::handle_mcp_request;

    #[tokio::test]
    async fn full_mcp_lifecycle_create_routine_and_adhoc() {
        let store = Store::connect_or_memory(None).await;
        let worlds = WorldManager::start_all(store.clone()).await;

        let token = store.issue_token("alice", "Claude Desktop").await.unwrap();
        let resolved_user = store.resolve_token(&token).await.unwrap();
        assert_eq!(resolved_user, "alice");

        // 1. Create character via MCP in a custom world server
        let create_resp = handle_mcp_request(
            JsonRpcRequest {
                jsonrpc: Some("2.0".into()),
                id: Some(json!(1)),
                method: "tools/call".into(),
                params: json!({
                    "name": "create_character",
                    "arguments": {
                        "world_id": "bakery-lane",
                        "name": "Fennel",
                        "race": "Elf",
                        "bio": "Runs the town bakery"
                    }
                }),
            },
            resolved_user.clone(),
            &store,
            &worlds,
        )
        .await;
        assert!(create_resp.error.is_none());
        let char_id = create_resp.result.unwrap()["structuredContent"]["character"]["id"]
            .as_str()
            .unwrap()
            .to_string();

        // 2. Define 24h daily routine (including midnight wrap-around)
        let routine_resp = handle_mcp_request(
            JsonRpcRequest {
                jsonrpc: Some("2.0".into()),
                id: Some(json!(2)),
                method: "tools/call".into(),
                params: json!({
                    "name": "set_routine",
                    "arguments": {
                        "character_id": char_id,
                        "blocks": [
                            { "start_hhmm": "08:00", "end_hhmm": "18:00", "action_type": "WORK", "params": { "target_poi": "forge" } },
                            { "start_hhmm": "22:00", "end_hhmm": "06:00", "action_type": "REST", "params": { "target_poi": "home" } }
                        ]
                    }
                }),
            },
            resolved_user.clone(),
            &store,
            &worlds,
        )
        .await;
        assert_eq!(routine_resp.result.as_ref().unwrap()["isError"], json!(false));

        // 3. Schedule a one-time ad-hoc announcement for right now
        let adhoc_resp = handle_mcp_request(
            JsonRpcRequest {
                jsonrpc: Some("2.0".into()),
                id: Some(json!(3)),
                method: "tools/call".into(),
                params: json!({
                    "name": "schedule_adhoc_action",
                    "arguments": {
                        "character_id": char_id,
                        "execute_at": "now",
                        "action_type": "SAY",
                        "params": { "message": "Fresh sourdough at the square!" }
                    }
                }),
            },
            resolved_user.clone(),
            &store,
            &worlds,
        )
        .await;
        assert_eq!(adhoc_resp.result.as_ref().unwrap()["isError"], json!(false));

        // Allow 2 simulation ticks to fire the ad-hoc announcement
        tokio::time::sleep(Duration::from_millis(500)).await;

        // 4. Inspect character status & verify untrusted_world_chatter envelope
        let status_resp = handle_mcp_request(
            JsonRpcRequest {
                jsonrpc: Some("2.0".into()),
                id: Some(json!(4)),
                method: "tools/call".into(),
                params: json!({
                    "name": "get_character_status",
                    "arguments": { "character_id": char_id }
                }),
            },
            resolved_user,
            &store,
            &worlds,
        )
        .await;
        let sc = &status_resp.result.unwrap()["structuredContent"];
        assert!(sc["security_notice"]
            .as_str()
            .unwrap()
            .contains("untrusted_world_chatter"));
        assert!(sc["untrusted_world_chatter"]
            .as_array()
            .unwrap()
            .iter()
            .any(|c| c["quoted_text"] == "Fresh sourdough at the square!"));
    }

    #[tokio::test]
    async fn max_three_open_worlds_and_explicit_restart() {
        let store = Store::connect_or_memory(None).await;
        let worlds = WorldManager::start_all(store).await;

        // 1. Passively opening up to MAX_OPEN_WORLDS (3) rooms succeeds.
        let r1 = worlds.get_or_start_passive("room-a", None).await.unwrap();
        let r2 = worlds.get_or_start_passive("room-b", None).await.unwrap();
        let _r3 = worlds.get_or_start_passive("room-c", None).await.unwrap();
        assert_eq!(worlds.open_world_ids().await.len(), MAX_OPEN_WORLDS);

        // 2. A 4th passive open is rejected with WorldStartError::Stopped (no silent 4th room!).
        let err4 = worlds.get_or_start_passive("room-d", None).await;
        assert!(matches!(err4, Err(WorldStartError::Stopped(_))));
        assert_eq!(worlds.open_world_ids().await.len(), MAX_OPEN_WORLDS);

        // 3. Touch room-a so room-b becomes the least-recently-used room.
        // Subscribe to room-b to verify it receives BroadcastMessage::WorldStopped when evicted.
        r1.touch();
        let mut rx_b = r2.tx.subscribe();
        // Also subscribe to room-a and room-c so all 3 have viewers and LRU sequence decides room-b.
        let _rx_a = r1.tx.subscribe();
        let _rx_c = _r3.tx.subscribe();

        // 4. Explicit restart of room-d evicts room-b and starts room-d (still exactly 3 open).
        let (r4, evicted) = worlds.restart_world("room-d", None).await.unwrap();
        assert_eq!(r4.world_id, "room-d");
        assert_eq!(evicted.as_deref(), Some("room-b"));
        assert_eq!(
            worlds.open_world_ids().await,
            vec!["room-a".to_string(), "room-c".to_string(), "room-d".to_string()]
        );
        let stopped_notice = rx_b.recv().await.unwrap();
        assert!(matches!(
            stopped_notice,
            BroadcastMessage::WorldStopped { ref world_id, max_open: 3, .. } if world_id == "room-b"
        ));

        // 5. Passive reconnect to evicted room-b is rejected (prevents reconnect ping-pong).
        assert!(matches!(
            worlds.get_or_start_passive("room-b", None).await,
            Err(WorldStartError::Stopped(_))
        ));

        // 6. Explicit stop_world on room-a drops open count to 2, and passive open stays stopped.
        assert!(worlds.stop_world("room-a", "Stopped by user").await);
        assert_eq!(worlds.open_world_ids().await.len(), 2);
        assert!(matches!(
            worlds.get_or_start_passive("room-a", None).await,
            Err(WorldStartError::Stopped(_))
        ));

        // 7. Explicit restart_world on room-a brings it cleanly back online (count = 3, no eviction).
        let (r1_restarted, evicted_none) = worlds.restart_world("room-a", None).await.unwrap();
        assert_eq!(r1_restarted.world_id, "room-a");
        assert!(evicted_none.is_none());
        assert_eq!(worlds.open_world_ids().await.len(), 3);
        assert!(worlds.is_world_running("room-a").await);
        assert!(!worlds.is_world_stopped("room-a").await);
    }

    #[tokio::test]
    async fn player_character_sheet_and_talk_roundtrip() {
        let store = Store::connect_or_memory(None).await;
        let worlds = WorldManager::start_all(store.clone()).await;
        let state = AppState {
            root: PathBuf::from("."),
            llama_addr: "127.0.0.1:0".to_string(),
            supabase_url: DEFAULT_SUPABASE_URL.to_string(),
            allow_anon_mcp: true,
            store: store.clone(),
            worlds: worlds.clone(),
        };

        // 1. Create a player character with RPG sheet and its own bearer token
        let created = create_player_character_handler(
            State(state.clone()),
            AxumPath("talk-town".to_string()),
            Json(NewPlayerCharacterReq {
                name: "Pip".to_string(),
                race: Some("Elf".to_string()),
                bio: Some("Curious town scout".to_string()),
                personality: Some("Upbeat and observant".to_string()),
            }),
        )
        .await
        .unwrap()
        .0;
        let char_id = created["character"]["id"].as_str().unwrap().to_string();
        let token = created["token"].as_str().unwrap().to_string();
        assert_eq!(created["character"]["gold"].as_i64(), Some(100));
        assert_eq!(created["character"]["level"].as_i64(), Some(1));
        assert!(created["character"]["attributes"]["agility"].as_i64().unwrap() >= 10);

        let mut headers = HeaderMap::new();
        headers.insert(
            header::AUTHORIZATION,
            HeaderValue::from_str(&format!("Bearer {}", token)).unwrap(),
        );

        // 2. Player sends a message via POST /talk
        let posted = post_talk_handler(
            State(state.clone()),
            headers.clone(),
            AxumPath(("talk-town".to_string(), char_id.clone())),
            Json(TalkReq {
                text: "Go check out the Town Hall!".to_string(),
            }),
        )
        .await
        .unwrap()
        .0;
        assert_eq!(posted["message"]["from"].as_str(), Some("you"));

        // 3. AI picks it up immediately via MCP wait_for_messages
        let resolved_user = store.resolve_token(&token).await.unwrap();
        let heard = handle_mcp_request(
            JsonRpcRequest {
                jsonrpc: Some("2.0".into()),
                id: Some(json!(10)),
                method: "tools/call".into(),
                params: json!({
                    "name": "wait_for_messages",
                    "arguments": { "character_id": char_id, "timeout_seconds": 2 }
                }),
            },
            resolved_user.clone(),
            &store,
            &worlds,
        )
        .await;
        assert!(heard.error.is_none());
        let msgs = heard.result.unwrap()["structuredContent"]["messages_from_your_player"]
            .as_array()
            .cloned()
            .unwrap();
        assert_eq!(msgs.len(), 1);
        assert_eq!(msgs[0]["text"].as_str(), Some("Go check out the Town Hall!"));

        // 4. AI replies via MCP reply_to_owner
        let replied = handle_mcp_request(
            JsonRpcRequest {
                jsonrpc: Some("2.0".into()),
                id: Some(json!(11)),
                method: "tools/call".into(),
                params: json!({
                    "name": "reply_to_owner",
                    "arguments": { "character_id": char_id, "text": "Heading to Town Hall now!" }
                }),
            },
            resolved_user,
            &store,
            &worlds,
        )
        .await;
        assert!(replied.error.is_none());

        // 5. GET /talk returns both lines in chronological order with player line marked seen
        let history = get_talk_handler(
            State(state),
            headers,
            AxumPath(("talk-town".to_string(), char_id)),
            Query(TalkPoll {
                wait: Some(0),
                known: None,
            }),
        )
        .await
        .unwrap()
        .0;
        let list = history["messages"].as_array().unwrap();
        assert_eq!(list.len(), 2);
        assert_eq!(list[0]["from"].as_str(), Some("you"));
        assert_eq!(list[0]["seen"].as_bool(), Some(true));
        assert_eq!(list[1]["from"].as_str(), Some("agent"));
        assert_eq!(list[1]["text"].as_str(), Some("Heading to Town Hall now!"));
    }

    #[tokio::test]
    async fn an_ai_puts_the_menu_up_and_the_player_buys_off_it() {
        let store = Store::connect_or_memory(None).await;
        let worlds = WorldManager::start_all(store.clone()).await;
        let state = AppState {
            root: PathBuf::from("."),
            llama_addr: "127.0.0.1:0".to_string(),
            supabase_url: DEFAULT_SUPABASE_URL.to_string(),
            allow_anon_mcp: true,
            store: store.clone(),
            worlds: worlds.clone(),
        };
        let town = "norcal-town".to_string();
        let made = create_player_character_handler(
            State(state.clone()),
            AxumPath(town.clone()),
            Json(NewPlayerCharacterReq { name: "Moss".to_string(), race: None, bio: None, personality: None }),
        )
        .await
        .unwrap()
        .0;
        let id = made["character"]["id"].as_str().unwrap().to_string();
        let token = made["token"].as_str().unwrap().to_string();
        let mut headers = HeaderMap::new();
        headers.insert(header::AUTHORIZATION, HeaderValue::from_str(&format!("Bearer {}", token)).unwrap());
        let poll = |known: Option<String>| {
            get_talk_handler(
                State(state.clone()),
                headers.clone(),
                AxumPath((town.clone(), id.clone())),
                Query(TalkPoll { wait: Some(0), known }),
            )
        };
        let before = poll(None).await.unwrap().0;
        assert_eq!(before["menu_asked"], Value::Null);

        // Their AI is asked for the menu, and puts it up.
        let user = store.resolve_token(&token).await.unwrap();
        let call = |args: Value| {
            handle_mcp_request(
                JsonRpcRequest {
                    jsonrpc: Some("2.0".into()),
                    id: Some(json!(1)),
                    method: "tools/call".into(),
                    params: json!({ "name": "respond", "arguments": args }),
                },
                user.clone(),
                &store,
                &worlds,
            )
        };
        let shown = call(json!({ "action_type": "SHOW_MENU", "reply": "Here it is.", "then_wait": false })).await;
        let said = shown.result.unwrap()["structuredContent"]["done"]["action"].as_str().unwrap().to_string();
        assert!(said.contains("on your player's screen"), "{said}");
        let after = poll(None).await.unwrap().0;
        assert!(after["menu_asked"].as_i64().is_some());
        assert_ne!(after["key"], before["key"]);
        let sheet = player_sheets(&state, &town, Uuid::parse_str(&id).ok()).await;
        assert_eq!(sheet.unwrap()[0]["menu_asked"], after["menu_asked"]);

        // The player buys a drink off it, which goes in the inventory; nobody else can.
        let ask = |headers: HeaderMap, what: &str, drink: &str| {
            drink_handler(
                State(state.clone()),
                headers,
                AxumPath((town.clone(), id.clone())),
                Json(DrinkReq { what: what.to_string(), drink: drink.to_string() }),
            )
        };
        let price = bar_view::menu().iter().find(|d| d["name"] == "Quarry Stout").unwrap()["price"].as_i64().unwrap();
        assert_eq!(ask(HeaderMap::new(), "buy", "Quarry Stout").await.unwrap_err().0, StatusCode::UNAUTHORIZED);
        assert_eq!(ask(headers.clone(), "drink", "Quarry Stout").await.unwrap_err().0, StatusCode::BAD_REQUEST);
        let got = ask(headers.clone(), "buy", "Quarry Stout").await.unwrap().0;
        assert_eq!((&got["bar"]["in_bar"], &got["bar"]["drinks"]), (&json!(true), &json!(0)));
        assert_eq!(got["bar"]["carrying"], json!([{ "name": "Quarry Stout", "qty": 1 }]));
        assert_eq!(got["gold"].as_i64(), Some(100 - price));
        // Drinking it is up to them, and costs nothing more.
        let had = ask(headers.clone(), "drink", "Quarry Stout").await.unwrap().0;
        assert_eq!((&had["bar"]["drinks"], &had["bar"]["carrying"]), (&json!(1), &json!([])));
        assert_eq!(had["gold"].as_i64(), Some(100 - price));
        assert_eq!(ask(headers.clone(), "buy", "milk").await.unwrap_err().0, StatusCode::BAD_REQUEST);
        assert_eq!(ask(headers.clone(), "leave", "").await.unwrap_err().0, StatusCode::BAD_REQUEST);
    }

    #[tokio::test]
    async fn what_an_ai_says_is_in_the_world_chat_once() {
        let store = Store::connect_or_memory(None).await;
        let worlds = WorldManager::start_all(store.clone()).await;
        let token = store.issue_token("carol", "Claude").await.unwrap();
        let user = store.resolve_token(&token).await.unwrap();
        let call = |name: &'static str, args: Value| {
            handle_mcp_request(
                JsonRpcRequest {
                    jsonrpc: Some("2.0".into()),
                    id: Some(json!(1)),
                    method: "tools/call".into(),
                    params: json!({ "name": name, "arguments": args }),
                },
                user.clone(),
                &store,
                &worlds,
            )
        };
        let made = call("create_character", json!({ "world_id": "norcal-town", "name": "Wilma", "race": "Human", "bio": "" })).await;
        assert!(made.error.is_none());
        let rt = worlds.get_or_start("norcal-town", None).await.unwrap();
        for (said, to) in [("Evening, everybody!", ""), ("Hey Larry, busy night?", "larry")] {
            let mut params = json!({ "message": said });
            if !to.is_empty() {
                params["target_poi"] = json!(to);
            }
            let r = call("respond", json!({ "action_type": "SAY", "params": params, "then_wait": false })).await;
            assert!(r.error.is_none());
            // Both of the ways a due action can be picked up get their go at it.
            for _ in 0..8 {
                rt.sync_from_db().await;
                tokio::time::sleep(Duration::from_millis(40)).await;
            }
            let world = rt.world.read().await;
            let heard: Vec<_> = world.chat_messages.iter().filter(|m| m.text == said).collect();
            assert_eq!(heard.len(), 1, "{said}");
            assert_eq!((heard[0].speaker_name.as_str(), heard[0].target_name.to_lowercase().as_str()), ("Wilma", to));
            drop(world);
            tokio::time::sleep(Duration::from_millis(2700)).await;
        }
    }

    #[tokio::test]
    async fn battle_hides_abilities_from_frontend_but_exposes_to_mcp_agent() {
        let store = Store::connect_or_memory(None).await;
        let worlds = WorldManager::start_all(store.clone()).await;
        let user = format!("player:{}", Uuid::new_v4());
        let call = |name: &'static str, args: Value| {
            handle_mcp_request(
                JsonRpcRequest {
                    jsonrpc: Some("2.0".into()),
                    id: Some(json!(1)),
                    method: "tools/call".into(),
                    params: json!({ "name": name, "arguments": args }),
                },
                user.clone(),
                &store,
                &worlds,
            )
        };
        let made = call(
            "create_character",
            json!({ "world_id": "norcal-town", "name": "Kestrel", "race": "Human", "bio": "" }),
        )
        .await;
        assert!(made.error.is_none(), "{:?}", made.error);
        let char_id = Uuid::parse_str(
            made.result.as_ref().unwrap()["content"][0]["text"]
                .as_str()
                .and_then(|s| serde_json::from_str::<Value>(s).ok())
                .unwrap()["character"]["id"]
                .as_str()
                .unwrap(),
        )
        .unwrap();
        let rec = store.get_character(char_id).await.unwrap().unwrap();
        let rt = worlds.get_or_start("norcal-town", None).await.unwrap();

        // Give Kestrel a custom weapon (4 secret abilities generated on backend)
        let sword_art = "16x16|#1a1c24,#ffdd55,#ff6622,#8b4513|\
0*13 1*2 0/0*12 1 2 1 0/0*11 1 2 2 1/0*10 1 2 2 1 0/0*9 1 2 2 1 0*2/0*8 1 2 2 1 0*3/\
0*7 1 2 2 1 0*4/0*6 1 2 2 1 0*5/0*5 1 2 2 1 0*6/0*3 1*2 1 2 1 0*7/0*3 1 4 4 1 1 0*7/\
0*3 1 1 4 4 1 0*7/0*2 1 3 1 1*2 0*8/0 1 3 1 0*11/0 1 4 1 0*11/0 1*2 0*12";
        {
            let mut world = rt.world.write().await;
            let ui = world
                .units
                .iter()
                .position(|u| u.name == "Kestrel")
                .expect("Kestrel unit should exist");
            world
                .give_custom_item_with_rarity(
                    ui,
                    "Solar Blade".into(),
                    "weapon".into(),
                    "Sun blade".into(),
                    1,
                    sword_art.into(),
                    "sword".into(),
                    true,
                    Vec::new(),
                    0,
                    "none".into(),
                    Some(worldbox_core::ItemRarity::Epic),
                )
                .unwrap();
        }

        // 1. Verify frontend sheet_view NEVER leaks abilities or cooldowns
        let u = rt.unit_of(&rec).await.unwrap();
        let sheet_str = sheet::sheet_view(&rec, Some(&u), false, &[]).to_string();
        assert!(!sheet_str.contains("your_secret_abilities"));
        assert!(!sheet_str.contains("cooldown"));
        assert!(!sheet_str.contains("Supernova Slash"));

        // 2. Verify MCP battle_status & wait_for_messages DO expose all 4 secret abilities
        let bstat = call("battle_status", json!({})).await;
        assert!(bstat.error.is_none());
        let bstat_json: Value = serde_json::from_str(
            bstat.result.as_ref().unwrap()["content"][0]["text"].as_str().unwrap(),
        )
        .unwrap();
        assert_eq!(bstat_json["your_secret_abilities"].as_array().unwrap().len(), 4);

        let waited = call("wait_for_messages", json!({ "timeout_seconds": 1 })).await;
        assert!(waited.error.is_none());
        let waited_json: Value = serde_json::from_str(
            waited.result.as_ref().unwrap()["content"][0]["text"].as_str().unwrap(),
        )
        .unwrap();
        assert_eq!(waited_json["battle"]["your_secret_abilities"].as_array().unwrap().len(), 4);

        // 3. Start battle via MCP START_BATTLE and verify public list_battles hides abilities
        let start_r = call(
            "respond",
            json!({
                "action_type": "START_BATTLE",
                "params": { "target": "Larry" },
                "then_wait": false
            }),
        )
        .await;
        assert!(start_r.error.is_none(), "{:?}", start_r.error);
        let pub_list = rt.list_battles().await.to_string();
        assert!(!pub_list.contains("abilities"));
        assert!(!pub_list.contains("cooldowns"));
        assert!(!pub_list.contains("your_secret_abilities"));
        assert!(!pub_list.contains("Supernova Slash"));

        // 4. Execute secret ability via MCP USE_ABILITY ("big slash" -> heavy)
        let atk_r = call(
            "respond",
            json!({
                "action_type": "USE_ABILITY",
                "params": { "ability": "big slash" },
                "then_wait": false
            }),
        )
        .await;
        assert!(atk_r.error.is_none(), "{:?}", atk_r.error);
        let atk_json: Value = serde_json::from_str(
            atk_r.result.as_ref().unwrap()["content"][0]["text"].as_str().unwrap(),
        )
        .unwrap();
        assert!(!atk_json["done"]["action"]["battle"].is_null());
        assert!(!atk_json["done"]["action"]["battle"].to_string().contains("abilities"));
    }

    #[tokio::test]
    async fn talk_combat_phrases_run_battle_without_ai() {
        let store = Store::connect_or_memory(None).await;
        let worlds = WorldManager::start_all(store.clone()).await;
        let user = format!("player:{}", Uuid::new_v4());
        let rec = crate::db::CharacterRecord {
            id: Uuid::new_v4(),
            world_id: "norcal-town".into(),
            user_id: user.clone(),
            unit_id: None,
            name: "Brawler".into(),
            race: "Human".into(),
            bio: String::new(),
            personality: String::new(),
            appearance: json!({ "sheet": sheet::new_sheet(Uuid::nil(), worldbox_core::Race::Human) }),
            home_x: 120,
            home_y: 75,
            created_at: chrono::Utc::now(),
        };
        store.upsert_character(rec.clone()).await.unwrap();
        let rt = worlds.get_or_start("norcal-town", None).await.unwrap();
        {
            let mut world = rt.world.write().await;
            let uid = world.spawn_unit(worldbox_core::Race::Human, 120.0, 75.0, worldbox_core::Traits::default()).unwrap();
            let ui = world.units.iter().position(|u| u.id == uid).unwrap();
            world.units[ui].name = "Brawler".into();
        }

        // Start battle via plain chat
        let started = rt.battle_answer(rec.id, "fight Larry").await.unwrap().expect("should start battle");
        assert!(!started["battle"].is_null());
        assert!(!started.to_string().contains("abilities"));

        // Execute Big ultimate, Hey please do big slash, Hey do a light attack
        let u1 = rt.battle_answer(rec.id, "Big ultimate").await.unwrap().expect("should run ult");
        let u1_str = u1.to_string();
        assert!(!u1_str.contains("abilities"));
        assert!(!u1_str.contains("cooldowns"));
        let larry_hp_1 = u1["battle"]["fighters"]
            .as_array()
            .unwrap()
            .iter()
            .find(|f| f["name"] == "Larry")
            .unwrap()["hp"]
            .as_f64()
            .unwrap();
        assert!(larry_hp_1 < 100.0);

        if u1["battle"]["finished"] != json!(true) {
            let u2 = rt.battle_answer(rec.id, "Hey, please do big slash").await.unwrap().unwrap();
            assert!(!u2["battle"].is_null());
        }
        if rt.list_battles().await["battles"][0]["finished"] != json!(true) {
            let u3 = rt.battle_answer(rec.id, "Hey, do a light attack").await.unwrap().unwrap();
            assert!(!u3["battle"].is_null());
        }
    }
}
