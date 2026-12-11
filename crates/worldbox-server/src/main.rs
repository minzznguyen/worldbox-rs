mod db;
mod mcp;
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
use crate::sim::WorldManager;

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
        .route("/api/worlds/:world_id/snapshot", get(world_snapshot_handler))
        .route(
            "/api/worlds/:world_id/characters",
            get(list_characters_handler),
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
        .route("/ws/worlds/:world_id", get(ws_world_handler))
        .route("/api/chat", post(chat_proxy_handler))
        .route("/api/build_decision", post(build_decision_proxy_handler))
        .fallback(get(static_file_handler))
        .layer(cors)
        .with_state(state)
}

async fn health_handler(State(state): State<AppState>) -> Json<Value> {
    let counts = state.worlds.active_agent_counts().await;
    let total_agents: usize = counts.values().sum();
    Json(json!({
        "status": "ok",
        "storage": state.store.backend_name(),
        "default_world_id": DEFAULT_WORLD_ID,
        "active_worlds": counts.len(),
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
    let rt = state
        .worlds
        .get_or_start(&body.world_id, body.name.as_deref())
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
    Ok(Json(json!({
        "world_id": rt.world_id,
        "portal_url": format!("{}://{}/{}", scheme, host, rt.world_id),
        "watch_url": format!("{}://{}/?world={}", scheme, host, rt.world_id)
    })))
}

async fn world_snapshot_handler(
    State(state): State<AppState>,
    AxumPath(world_id): AxumPath<String>,
) -> Result<Json<Value>, (StatusCode, String)> {
    let rt = state
        .worlds
        .get_or_start(&world_id, None)
        .await
        .map_err(|e| (StatusCode::INTERNAL_SERVER_ERROR, e))?;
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
        .get_or_start(&wid, None)
        .await
        .map_err(|e| (StatusCode::INTERNAL_SERVER_ERROR, e))?;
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
        .get_or_start(&character.world_id, None)
        .await
        .map_err(|e| (StatusCode::INTERNAL_SERVER_ERROR, e))?;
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
    /// For kind="animate": squash & stretch percentage 0..=30
    squash: Option<u8>,
    /// For kind="animate": duration in seconds (1..=120, default 10)
    duration_secs: Option<u16>,
    /// For kind="animate": loop until stopped
    #[serde(rename = "loop", default)]
    loop_forever: bool,
    /// For kind="drop_item"|"place_item": optional house name to place the item INSIDE that house!
    house_name: Option<String>,
    /// For kind="drop_item"|"place_item" inside a house: normalized room coords 0.15..=0.85 (default 0.5, 0.55)
    room_x: Option<f32>,
    room_y: Option<f32>,
}

async fn list_creations_handler(
    State(state): State<AppState>,
    AxumPath(world_id): AxumPath<String>,
) -> Result<Json<Value>, (StatusCode, String)> {
    let rt = state
        .worlds
        .get_or_start(&world_id, None)
        .await
        .map_err(|e| (StatusCode::INTERNAL_SERVER_ERROR, e))?;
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
    Ok(Json(json!({
        "world_id": rt.world_id,
        "structures": structures,
        "inventories": inventories,
        "world_items": world_items,
    })))
}

async fn create_creation_handler(
    State(state): State<AppState>,
    AxumPath(world_id): AxumPath<String>,
    Json(body): Json<CreateCreationReq>,
) -> Result<Json<Value>, (StatusCode, String)> {
    let rt = state
        .worlds
        .get_or_start(&world_id, None)
        .await
        .map_err(|e| (StatusCode::INTERNAL_SERVER_ERROR, e))?;
    rt.sync_from_db().await;

    let kind_norm = body.kind.trim().to_ascii_lowercase();
    let result_json = {
        let mut world = rt.world.write().await;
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
                let applied = world.units[ui]
                    .custom_items
                    .iter()
                    .find(|it| it.id == id)
                    .map(|it| (it.hold_style.clone(), it.anim_frames.len() + 1, it.anim_motion.clone()))
                    .unwrap_or_default();
                json!({
                    "ok": true,
                    "kind": "item",
                    "id": id,
                    "character_name": body.character_name,
                    "name": body.name,
                    "hold_style": applied.0,
                    "frames": applied.1,
                    "anim_motion": applied.2,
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
                let anim = world
                    .set_unit_animation(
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
                        "tilt_deg": a.tilt_deg,
                        "squash": a.squash,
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
                let has_item = !body.name.trim().is_empty()
                    && world.units[ui]
                        .custom_items
                        .iter()
                        .any(|it| it.name.eq_ignore_ascii_case(body.name.trim()));
                if !has_item && !body.art.trim().is_empty() {
                    world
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
                }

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
                        &body.name,
                        body.x.map(|v| v as f32 + 0.5),
                        body.y.map(|v| v as f32 + 0.5),
                        inside_home,
                    )
                    .map_err(|e| (StatusCode::BAD_REQUEST, e))?;
                let placed = world.world_items.iter().find(|w| w.id == wid);
                json!({
                    "ok": true,
                    "kind": "place_item",
                    "id": wid,
                    "character_name": body.character_name,
                    "name": placed.map(|w| w.item.name.clone()).unwrap_or(body.name.clone()),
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
            other => {
                return Err((
                    StatusCode::BAD_REQUEST,
                    format!(
                        "Unsupported creation kind '{}'. Use 'item', 'structure', 'equip', 'unequip', 'animate', 'enter_home', 'exit_home', 'place_item', 'drop_item', or 'pickup_item'",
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
    let Ok(rt) = state.worlds.get_or_start(&world_id, None).await else {
        return;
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
    let init_msg = json!({ "type": "snapshot", "data": snap }).to_string();
    if socket.send(Message::Text(init_msg)).await.is_err() {
        return;
    }

    let mut rx = rt.tx.subscribe();
    loop {
        tokio::select! {
            msg = rx.recv() => {
                match msg {
                    Ok(broadcast_msg) => {
                        if let Ok(txt) = serde_json::to_string(&broadcast_msg) {
                            if socket.send(Message::Text(txt)).await.is_err() {
                                break;
                            }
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

#[cfg(test)]
mod tests {
    use super::*;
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
}
