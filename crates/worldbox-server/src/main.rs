#![recursion_limit = "256"]
mod auction_view;
mod bar_view;
mod bank_view;
mod battle_view;
mod casino_view;
mod car_view;
mod errand_view;
mod grocer_view;
mod shop_view;
mod storage_view;
mod pet_view;
mod quest_view;
mod db;
mod icons;
mod home_view;
mod music_view;
mod land_view;
mod look_view;
mod hospital_view;
mod journal_view;
mod friends;
mod friends_view;
mod mcp;
mod selfie;
mod sheet;
mod sim;
mod travel_view;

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
use worldbox_core::village::{indoors, seats, travel, Spot};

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
        .route("/api/gun-shop", get(gun_shop_handler))
        .route("/api/groceries", get(groceries_handler))
        .route("/api/worlds/:world_id/my-characters/:char_id/grocer", post(grocer_handler))
        .route("/api/worlds/:world_id/auction", get(auction_board_handler))
        .route("/api/worlds/:world_id/my-characters/:char_id/auction", post(auction_handler))
        .route("/api/worlds/:world_id/my-characters/:char_id/storage", post(storage_handler))
        .route("/api/land/house", get(house_picture_handler))
        .route("/api/worlds/:world_id/land", get(land_board_handler))
        .route("/api/worlds/:world_id/my-characters/:char_id/land", post(land_handler))
        .route("/api/cars", get(cars_handler))
        .route("/api/pets", get(pets_handler))
        .route("/api/worlds/:world_id/my-characters/:char_id/pets", post(pet_handler))
        .route("/api/worlds/:world_id/my-characters/:char_id/friends", post(friends_handler))
        .route("/api/worlds/:world_id/my-characters/:char_id/home", post(home_handler))
        .route("/api/worlds/:world_id/my-characters/:char_id/car", post(car_handler))
        .route("/api/worlds/:world_id/my-characters/:char_id/sit", post(sit_handler))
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
            "/api/worlds/:world_id/my-characters/:char_id/shop",
            post(gear_handler),
        )
        .route(
            "/api/worlds/:world_id/my-characters/:char_id/bank",
            post(bank_handler),
        )
        .route(
            "/api/worlds/:world_id/my-characters/:char_id/casino",
            post(casino_handler),
        )
        .route(
            "/api/worlds/:world_id/my-characters/:char_id/travel",
            post(travel_handler),
        )
        .route(
            "/api/worlds/:world_id/my-characters/:char_id/step",
            post(step_handler),
        )
        .route("/api/casino", get(casino_games_handler))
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
        .route("/api/worlds/:world_id/sprite.png", get(sprite_png_handler))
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
/// mints a Bearer token, spawns the character, sets their 24h routine if they've planned one,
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

    // (No plan for the day unless they've made one: where to go is theirs to decide.)
    let routine_blocks = body.routine.unwrap_or_else(|| json!([]));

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
        .open_world(&body.world_id, body.name.as_deref())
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

async fn sprite_png_handler(
    State(state): State<AppState>,
    AxumPath(world_id): AxumPath<String>,
    Query(q): Query<SocialQuery>,
) -> Result<Response, (StatusCode, String)> {
    let character = q.character.as_deref().map(str::trim).unwrap_or("");
    if character.is_empty() {
        return Err((StatusCode::BAD_REQUEST, "Missing character parameter".to_string()));
    }
    let rt = state
        .worlds
        .get_or_start_passive(&world_id, None)
        .await
        .map_err(world_start_err_to_http)?;
    let maybe_png = {
        let world = rt.world.read().await;
        selfie::render_fighter_sprite_png(&world, character)
            .map_err(|e| (StatusCode::INTERNAL_SERVER_ERROR, e))?
    };
    let Some(png_bytes) = maybe_png else {
        return Err((StatusCode::NOT_FOUND, "Character not found".to_string()));
    };
    let mut headers = HeaderMap::new();
    headers.insert(header::CONTENT_TYPE, HeaderValue::from_static("image/png"));
    headers.insert(
        header::CACHE_CONTROL,
        HeaderValue::from_static("public, max-age=3"),
    );
    Ok((StatusCode::OK, headers, png_bytes).into_response())
}

/// (`WorldManager::take_portrait`, for the page.)
async fn take_portrait(state: &AppState, rec: crate::db::CharacterRecord) -> Result<Option<(Vec<u8>, String)>, (StatusCode, String)> {
    state.worlds.take_portrait(rec).await.map_err(|e| (StatusCode::INTERNAL_SERVER_ERROR, e))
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
        .filter(|c| sheet::is_player(&c.user_id) && (normalize_world_id(&c.world_id) == wid || sheet::town_of(c) == wid))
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
    match take_portrait(&state, rec).await? {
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
    // (Nothing they're doing meanwhile is to be forgotten.)
    let _still = sim::TILL.lock().await;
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
    match take_portrait(&state, rec).await? {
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
                if world.units.iter().any(|u| u.id == uid && worldbox_core::village::land::locked_to(&world, u, (hx, hy))) {
                    return Err((StatusCode::BAD_REQUEST, "That house is locked. Only its owner can go in.".to_string()));
                }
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
                // (Somebody's own character changes skin once, and it's them that asks: `look_view`.)
                if world.units[ui].own_mind {
                    return Err((StatusCode::FORBIDDEN, "A player's character changes skin with CHANGE_SKIN, and only once.".to_string()));
                }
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
    let mut still_running = tokio::time::interval(std::time::Duration::from_secs(1));
    loop {
        tokio::select! {
            _ = still_running.tick() => {
                // (Started afresh, or put away: they're let go, and their page comes back to the one that's running.)
                if rt.is_over() {
                    while let Ok(last) = rx.try_recv() {
                        if let Ok(txt) = serde_json::to_string(&last) {
                            let _ = socket.send(Message::Text(txt)).await;
                        }
                    }
                    let _ = socket.send(Message::Close(None)).await;
                    break;
                }
            }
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
    let away = state.store.list_characters_in_worlds(&sheet::worlds_round(&wid)).await.unwrap_or_default();
    let taken = saved.iter().chain(&away).any(|c| c.name.eq_ignore_ascii_case(&name))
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
    let mut view = sheet::sheet_view(&rec, unit.as_ref(), false, &places);
    let quest = match unit.as_ref() {
        Some(_) => quest_view::view(&*rt.world.read().await, Spot::from_world_id(&rec.world_id), &Default::default()),
        None => Value::Null,
    };
    let has_the_quest = !quest.is_null();
    sheet::tell_the_story(&mut view, quest, has_the_quest);
    Ok(Json(json!({ "character": view, "token": token })))
}

async fn player_sheets(
    state: &AppState,
    wid: &str,
    only: Option<Uuid>,
) -> Result<Vec<Value>, (StatusCode, String)> {
    let town = state
        .worlds
        .get_or_start(wid, None)
        .await
        .map_err(|e| (StatusCode::SERVICE_UNAVAILABLE, e))?;
    // (Nobody's halfway between two places while they're being counted.)
    let still = sim::TILL.lock().await;
    // The town's own who are off somewhere else on the map are still the town's.
    let mut round = vec![wid.to_string()];
    if !wid.contains("__") {
        round.extend(sheet::worlds_round(wid));
    }
    let mut chars = state.store.list_characters_in_worlds(&round).await.map_err(|e| (StatusCode::INTERNAL_SERVER_ERROR, e))?;
    chars.retain(|c| c.world_id == wid || sheet::town_of(c) == wid);
    drop(still);
    // (Whoever's looked at by themselves is shown with their friends, and who else there is.)
    let everyone = if only.is_some() { chars.clone() } else { Vec::new() };
    chars.retain(|c| sheet::is_player(&c.user_id) && only.map_or(true, |id| id == c.id));
    chars.sort_by_key(|c| c.created_at);
    let mut out = Vec::with_capacity(chars.len());
    for mut rec in chars {
        // (Anything the Auction House owes them comes first.)
        if state.worlds.settle(rec.id).await.is_ok_and(|told| !told.is_empty()) {
            if let Ok(Some(now)) = state.store.get_character(rec.id).await {
                rec = now;
            }
        }
        let rt = if rec.world_id == wid { town.clone() } else { state.worlds.get_or_start(&rec.world_id, None).await.unwrap_or_else(|_| town.clone()) };
        let places = sheet::places_in(&*rt.world.read().await);
        let unit = if rt.world_id == rec.world_id { rt.unit_of(&rec).await } else { None };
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
        let had = rec.appearance.clone();
        let (mut sh, fresh) = sheet::sheet_of(&rec);
        let finished = sheet::advance_quests(&mut sh, unit.as_ref(), has_day, &places);
        if fresh || !finished.is_empty() {
            if !rec.appearance.is_object() {
                rec.appearance = json!({});
            }
            rec.appearance["sheet"] = sh;
            let _still = sim::TILL.lock().await;
            let now = state.store.get_character(rec.id).await.ok().flatten();
            // (If they've bought something, made a friend or gone somewhere since, it'll do next time.)
            if now.is_some_and(|n| n.world_id == rec.world_id && n.appearance == had) {
                if let Ok(saved) = state.store.upsert_character(rec.clone()).await {
                    rec = saved;
                }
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
        let story = quest_view::load(&rec.appearance["sheet"]["story"]);
        let here = Spot::from_world_id(&rec.world_id);
        let has_the_quest = worldbox_core::village::quest::offered(&*town.world.read().await, Spot::from_world_id(wid));
        let quest = match unit.as_ref().filter(|_| has_the_quest) {
            Some(_) => quest_view::view(&*rt.world.read().await, here, &story),
            None => Value::Null,
        };
        sheet::tell_the_story(&mut view, quest, has_the_quest);
        view["bar"] = match unit.as_ref() {
            Some(u) => bar_view::view(&*rt.world.read().await, u, chrono::Utc::now().timestamp()),
            None => Value::Null,
        };
        view["shop"] = match unit.as_ref() {
            Some(u) => shop_view::view(&*rt.world.read().await, u),
            None => Value::Null,
        };
        view["sitting"] = match unit.as_ref() {
            Some(u) => json!(seats::sitting(&*rt.world.read().await, u)),
            None => Value::Null,
        };
        view["cars"] = match unit.as_ref() {
            Some(u) => car_view::view(&*rt.world.read().await, u),
            None => Value::Null,
        };
        view["pets"] = match unit.as_ref() {
            Some(u) => pet_view::view(&*rt.world.read().await, u),
            None => Value::Null,
        };
        view["journal"] = unit.as_ref().map_or(Value::Null, journal_view::view);
        if only.is_some() {
            view["friends"] = state.worlds.friends_among(&rec, everyone.clone()).await;
        }
        view["grocer"] = match unit.as_ref() {
            Some(u) => grocer_view::view(&*rt.world.read().await, u),
            None => Value::Null,
        };
        view["auction"] = match unit.as_ref() {
            Some(u) => auction_view::view(&*rt.world.read().await, u, &auction_tag(rec.id), chrono::Utc::now().timestamp()),
            None => Value::Null,
        };
        view["land"] = match unit.as_ref() {
            Some(u) => land_view::view(&*rt.world.read().await, u, &auction_tag(rec.id), chrono::Utc::now().timestamp()),
            None => Value::Null,
        };
        view["home"] = match unit.as_ref() {
            Some(u) => home_view::view(&*rt.world.read().await, u, &auction_tag(rec.id), &home_view::load(&rec.appearance["sheet"]["home"]), chrono::Utc::now().timestamp()),
            None => Value::Null,
        };
        // (Their locker's in town, wherever they are.)
        let their_town = sheet::town_of(&rec);
        view["storage"] = match state.worlds.running(&their_town).await {
            Some(town) => rt.storage_of(&rec, &town).await,
            None => Value::Null,
        };
        view["bank"] = match unit.as_ref() {
            Some(u) => {
                let account = bank_view::load(&rec.appearance["sheet"]["bank"]);
                bank_view::view(&*rt.world.read().await, u, &account, chrono::Utc::now().timestamp())
            }
            None => Value::Null,
        };
        view["casino"] = match unit.as_ref() {
            Some(u) => casino_view::view(&*rt.world.read().await, u, &casino_view::load(&rec.appearance["sheet"]["casino"])),
            None => Value::Null,
        };
        view["auction_word"] = sim::auction_word(rec.id);
        view["journey_word"] = sim::journey_word(rec.id);
        view["on_the_way"] = json!(state.worlds.on_the_way(rec.id).await);
        view["at"] = sheet::at(&rec);
        view["menu_asked"] = json!(crate::db::board_asked(rec.id, crate::db::Board::BarMenu));
        view["shop_asked"] = json!(crate::db::board_asked(rec.id, crate::db::Board::GunShop));
        view["bank_asked"] = json!(crate::db::board_asked(rec.id, crate::db::Board::Bank));
        view["casino_asked"] = json!(crate::db::board_asked(rec.id, crate::db::Board::Casino));
        view["cars_asked"] = json!(crate::db::board_asked(rec.id, crate::db::Board::Cars));
        view["grocer_asked"] = json!(crate::db::board_asked(rec.id, crate::db::Board::Grocer));
        view["cafe_asked"] = json!(crate::db::board_asked(rec.id, crate::db::Board::Cafe));
        view["music_asked"] = json!(crate::db::board_asked(rec.id, crate::db::Board::Music));
        view["auction_asked"] = json!(crate::db::board_asked(rec.id, crate::db::Board::Auction));
        view["land_asked"] = json!(crate::db::board_asked(rec.id, crate::db::Board::Land));
        view["home_asked"] = json!(crate::db::board_asked(rec.id, crate::db::Board::Home));
        view["storage_asked"] = json!(crate::db::board_asked(rec.id, crate::db::Board::Storage));
        view["pets_asked"] = json!(crate::db::board_asked(rec.id, crate::db::Board::Pets));
        view["journal_asked"] = json!(crate::db::board_asked(rec.id, crate::db::Board::Journal));
        view["friends_asked"] = json!(crate::db::board_asked(rec.id, crate::db::Board::Friends));
        view["map_asked"] = json!(crate::db::board_asked(rec.id, crate::db::Board::Map));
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
    let ask = bar_view::Ask::one(&body.what, &body.drink).map_err(|e| (StatusCode::BAD_REQUEST, e))?;
    state.worlds.bar_act(rec.id, &ask).await.map(Json).map_err(|e| (StatusCode::BAD_REQUEST, e))
}

/// What Harry sells, for the page to show when somebody looks at his price board.
async fn gun_shop_handler() -> Json<Value> {
    Json(json!({ "stock": shop_view::stock() }))
}

#[derive(Debug, Deserialize)]
struct GearReq {
    /// "buy" (into the inventory), "sell", "equip" (hold it, or put it on) or "unequip".
    #[serde(rename = "do")]
    what: String,
    item: String,
}

/// A weapon or armour bought off the price board for a character by their own player, or one of
/// theirs picked up, put on or put away.
async fn gear_handler(
    State(state): State<AppState>,
    headers: HeaderMap,
    AxumPath((_world_id, char_id)): AxumPath<(String, String)>,
    Json(body): Json<GearReq>,
) -> Result<Json<Value>, (StatusCode, String)> {
    let rec = talk_owner(&state, &headers, &char_id).await?;
    let ask = shop_view::Ask::one(&body.what, &body.item).map_err(|e| (StatusCode::BAD_REQUEST, e))?;
    state.worlds.shop_act(rec.id, &ask).await.map(Json).map_err(|e| (StatusCode::BAD_REQUEST, e))
}

/// Who a character is at the Auction House.
fn auction_tag(id: Uuid) -> String {
    worldbox_core::village::auction::tag(&id.to_string())
}

/// What Gwen sells, for the page to show when somebody looks at her price list.
async fn groceries_handler() -> Json<Value> {
    Json(json!({ "stock": grocer_view::stock() }))
}

#[derive(Debug, Deserialize)]
struct GrocerReq {
    /// "buy" (into the inventory) or "eat" (one that's in it).
    #[serde(rename = "do")]
    what: String,
    #[serde(default)]
    item: String,
    #[serde(default)]
    qty: u16,
    /// What it's played on, and the notes, for "play" and "jam".
    #[serde(default)]
    on: String,
    #[serde(default)]
    notes: String,
}

/// Groceries bought off the price list for a character by their own player, or something eaten.
async fn grocer_handler(
    State(state): State<AppState>,
    headers: HeaderMap,
    AxumPath((_world_id, char_id)): AxumPath<(String, String)>,
    Json(body): Json<GrocerReq>,
) -> Result<Json<Value>, (StatusCode, String)> {
    let rec = talk_owner(&state, &headers, &char_id).await?;
    let ask = grocer_view::Ask::with(&body.what, &body.item, body.qty, &body.on, &body.notes).map_err(|e| (StatusCode::BAD_REQUEST, e))?;
    state.worlds.grocer_act(rec.id, &ask).await.map(Json).map_err(|e| (StatusCode::BAD_REQUEST, e))
}

#[derive(Debug, Deserialize)]
struct AuctionView {
    /// Whose own lots and bids to mark.
    #[serde(rename = "for")]
    who: Option<Uuid>,
}

/// What's up at a town's Auction House, for the page's board.
async fn auction_board_handler(State(state): State<AppState>, AxumPath(world_id): AxumPath<String>, Query(q): Query<AuctionView>) -> Result<Json<Value>, (StatusCode, String)> {
    let mut wid = normalize_world_id(&world_id);
    // (It's in town, wherever on the map they're looking from.)
    if let Some((town, _)) = wid.clone().split_once("__") {
        wid = town.to_string();
    }
    if let Some(id) = q.who {
        if let Ok(Some(rec)) = state.store.get_character(id).await {
            wid = sheet::town_of(&rec);
            let _ = state.worlds.settle(id).await;
        }
    }
    let rt = state.worlds.get_or_start(&wid, None).await.map_err(|e| (StatusCode::SERVICE_UNAVAILABLE, e))?;
    let who = q.who.map(auction_tag);
    let board = auction_view::board(&*rt.world.read().await, who.as_deref(), chrono::Utc::now().timestamp());
    Ok(Json(board))
}

/// Something of a character's put up for auction by their own player, a bid, or a lot taken down.
async fn auction_handler(
    State(state): State<AppState>,
    headers: HeaderMap,
    AxumPath((_world_id, char_id)): AxumPath<(String, String)>,
    Json(body): Json<Value>,
) -> Result<Json<Value>, (StatusCode, String)> {
    let rec = talk_owner(&state, &headers, &char_id).await?;
    let ask = auction_view::Ask::from(body["do"].as_str().unwrap_or(""), &body).map_err(|e| (StatusCode::BAD_REQUEST, e))?;
    state.worlds.auction_act(rec.id, &ask).await.map(Json).map_err(|e| (StatusCode::BAD_REQUEST, e))
}

/// A character's locker, for their own player: a look at it ("look"), or something done with it.
async fn storage_handler(
    State(state): State<AppState>,
    headers: HeaderMap,
    AxumPath((_world_id, char_id)): AxumPath<(String, String)>,
    Json(body): Json<Value>,
) -> Result<Json<Value>, (StatusCode, String)> {
    let rec = talk_owner(&state, &headers, &char_id).await?;
    let what = body["do"].as_str().unwrap_or("");
    if what == "look" {
        let _ = state.worlds.settle(rec.id).await;
        let view = state.worlds.storage_of(&rec).await.map_err(|e| (StatusCode::SERVICE_UNAVAILABLE, e))?;
        return Ok(Json(json!({ "storage": view })));
    }
    let ask = storage_view::Ask::from(what, &body).map_err(|e| (StatusCode::BAD_REQUEST, e))?;
    state.worlds.storage_act(rec.id, &ask).await.map(Json).map_err(|e| (StatusCode::BAD_REQUEST, e))
}

#[derive(Debug, Deserialize)]
struct HouseLook {
    #[serde(default)]
    plan: usize,
    #[serde(default)]
    wall: usize,
    #[serde(default)]
    roof: usize,
}

/// What a house would look like in these colours.
async fn house_picture_handler(Query(q): Query<HouseLook>) -> Json<Value> {
    Json(json!({ "picture": land_view::house_picture(q.plan, q.wall, q.roof) }))
}

/// The land for sale round a town and the houses that can go on it, for the page's board.
async fn land_board_handler(State(state): State<AppState>, AxumPath(world_id): AxumPath<String>, Query(q): Query<AuctionView>) -> Result<Json<Value>, (StatusCode, String)> {
    let mut wid = normalize_world_id(&world_id);
    // (It's in town, wherever on the map they're looking from.)
    if let Some((town, _)) = wid.clone().split_once("__") {
        wid = town.to_string();
    }
    if let Some(id) = q.who {
        if let Ok(Some(rec)) = state.store.get_character(id).await {
            wid = sheet::town_of(&rec);
        }
    }
    state.worlds.land_board(&wid, q.who).await.map(Json).map_err(|e| (StatusCode::SERVICE_UNAVAILABLE, e))
}

/// Land bought for a character by their own player, a house built on it, or off to see it.
async fn land_handler(
    State(state): State<AppState>,
    headers: HeaderMap,
    AxumPath((_world_id, char_id)): AxumPath<(String, String)>,
    Json(body): Json<Value>,
) -> Result<Json<Value>, (StatusCode, String)> {
    let rec = talk_owner(&state, &headers, &char_id).await?;
    let ask = land_view::Ask::from(body["do"].as_str().unwrap_or(""), &body).map_err(|e| (StatusCode::BAD_REQUEST, e))?;
    state.worlds.land_act(rec.id, &ask).await.map(Json).map_err(|e| (StatusCode::BAD_REQUEST, e))
}

/// The safe, the chest and the furniture, for a character's own player.
async fn home_handler(
    State(state): State<AppState>,
    headers: HeaderMap,
    AxumPath((_world_id, char_id)): AxumPath<(String, String)>,
    Json(body): Json<Value>,
) -> Result<Json<Value>, (StatusCode, String)> {
    let rec = talk_owner(&state, &headers, &char_id).await?;
    let ask = home_view::Ask::from(body["do"].as_str().unwrap_or(""), &body).map_err(|e| (StatusCode::BAD_REQUEST, e))?;
    state.worlds.home_act(rec.id, &ask).await.map(Json).map_err(|e| (StatusCode::BAD_REQUEST, e))
}

/// Who Kit's finding homes for, for the page to show when somebody looks at the price board.
async fn pets_handler() -> Json<Value> {
    Json(json!({ "stock": pet_view::stock() }))
}

/// A pet bought, named, brought along, made a fuss of or given back for a character by their own player.
async fn pet_handler(
    State(state): State<AppState>,
    headers: HeaderMap,
    AxumPath((_world_id, char_id)): AxumPath<(String, String)>,
    Json(body): Json<Value>,
) -> Result<Json<Value>, (StatusCode, String)> {
    let rec = talk_owner(&state, &headers, &char_id).await?;
    let ask = pet_view::Ask::from(body["do"].as_str().unwrap_or(""), &body).map_err(|e| (StatusCode::BAD_REQUEST, e))?;
    state.worlds.pet_act(rec.id, &ask).await.map(Json).map_err(|e| (StatusCode::BAD_REQUEST, e))
}

/// Somebody asked to be friends, answered, or taken off the list, for a character by their own player.
async fn friends_handler(
    State(state): State<AppState>,
    headers: HeaderMap,
    AxumPath((_world_id, char_id)): AxumPath<(String, String)>,
    Json(body): Json<Value>,
) -> Result<Json<Value>, (StatusCode, String)> {
    let rec = talk_owner(&state, &headers, &char_id).await?;
    let ask = friends_view::Ask::one(body["do"].as_str().unwrap_or(""), body["who"].as_str().unwrap_or("")).map_err(|e| (StatusCode::BAD_REQUEST, e))?;
    state.worlds.friends_act(rec.id, &ask).await.map(Json).map_err(|e| (StatusCode::BAD_REQUEST, e))
}

/// What Dave sells, for the page to show when somebody looks at his price board.
async fn cars_handler() -> Json<Value> {
    Json(json!({ "stock": car_view::stock() }))
}

#[derive(Debug, Deserialize)]
struct CarReq {
    /// "buy", "sell", "drive" or "park" (back at the dealership).
    #[serde(rename = "do")]
    what: String,
    /// Which car.
    #[serde(default)]
    item: String,
    /// Where to drive to; nothing just gets the car out.
    #[serde(default)]
    to: String,
}

/// A car bought, sold, driven somewhere or put back for a character by their own player.
async fn car_handler(
    State(state): State<AppState>,
    headers: HeaderMap,
    AxumPath((_world_id, char_id)): AxumPath<(String, String)>,
    Json(body): Json<CarReq>,
) -> Result<Json<Value>, (StatusCode, String)> {
    let rec = talk_owner(&state, &headers, &char_id).await?;
    let to: String = body.to.chars().take(80).collect();
    let ask = car_view::Ask::one(&body.what, &body.item, &to).map_err(|e| (StatusCode::BAD_REQUEST, e))?;
    state.worlds.car_act(rec.id, &ask).await.map(Json).map_err(|e| (StatusCode::BAD_REQUEST, e))
}

#[derive(Debug, Deserialize)]
struct SitReq {
    /// The kind of seat, or nothing for the nearest.
    #[serde(default)]
    seat: String,
    /// The building or place it's to be in, if that matters.
    #[serde(default)]
    to: String,
}

/// A character sat down on something by their own player.
async fn sit_handler(
    State(state): State<AppState>,
    headers: HeaderMap,
    AxumPath((_world_id, char_id)): AxumPath<(String, String)>,
    Json(body): Json<SitReq>,
) -> Result<Json<Value>, (StatusCode, String)> {
    let rec = talk_owner(&state, &headers, &char_id).await?;
    let short = |s: &str| s.chars().take(80).collect::<String>();
    state.worlds.sit(rec.id, &short(&body.seat), &short(&body.to)).await.map(Json).map_err(|e| (StatusCode::BAD_REQUEST, e))
}

#[derive(Debug, Deserialize)]
struct BankReq {
    /// "open", "deposit", "withdraw", "borrow" or "repay".
    #[serde(rename = "do")]
    what: String,
    /// How many coins, or "all".
    #[serde(default)]
    amount: Value,
}

/// Coins put in or taken out of the bank for a character by their own player, an account opened,
/// or a loan taken or paid back.
async fn bank_handler(
    State(state): State<AppState>,
    headers: HeaderMap,
    AxumPath((_world_id, char_id)): AxumPath<(String, String)>,
    Json(body): Json<BankReq>,
) -> Result<Json<Value>, (StatusCode, String)> {
    let rec = talk_owner(&state, &headers, &char_id).await?;
    let ask = bank_view::Ask::one(&body.what, &body.amount).map_err(|e| (StatusCode::BAD_REQUEST, e))?;
    state.worlds.bank_act(rec.id, &ask).await.map(Json).map_err(|e| (StatusCode::BAD_REQUEST, e))
}

/// The casinos' games, for the page's board.
async fn casino_games_handler() -> Json<Value> {
    Json(casino_view::games())
}

#[derive(Debug, Deserialize)]
struct CasinoReq {
    /// "bet", "hit", "stand", "double", "play", "fold", "sell_gems", "go" or "home".
    #[serde(rename = "do")]
    what: String,
    #[serde(default)]
    game: String,
    /// What the bet's on, at the games that have a choice.
    #[serde(default)]
    on: String,
    #[serde(default)]
    amount: Value,
    /// Gems, rather than coins.
    #[serde(default)]
    gems: bool,
}

/// A bet at the casinos made for a character by their own player, a hand played on, gems
/// sold, or the trip there or back.
async fn casino_handler(
    State(state): State<AppState>,
    headers: HeaderMap,
    AxumPath((_world_id, char_id)): AxumPath<(String, String)>,
    Json(body): Json<CasinoReq>,
) -> Result<Json<Value>, (StatusCode, String)> {
    let rec = talk_owner(&state, &headers, &char_id).await?;
    let ask = casino_view::Ask::one(&body.what, &body.game, &body.on, &body.amount, body.gems).map_err(|e| (StatusCode::BAD_REQUEST, e))?;
    state.worlds.casino_act(rec.id, &ask).await.map(Json).map_err(|e| (StatusCode::BAD_REQUEST, e))
}

#[derive(Debug, Deserialize)]
struct TravelReq {
    /// Somewhere on the map: its name or slug, something in it, a side, or "home".
    to: String,
    /// Put down there at once, rather than walking there: fast travel, from a click on the map.
    #[serde(default)]
    teleport: bool,
}

/// A character sent somewhere on the map by their own player, or put straight down there if that's
/// what they asked for. (Only they can: there's no such thing for an AI.)
async fn travel_handler(
    State(state): State<AppState>,
    headers: HeaderMap,
    AxumPath((_world_id, char_id)): AxumPath<(String, String)>,
    Json(body): Json<TravelReq>,
) -> Result<Json<Value>, (StatusCode, String)> {
    let rec = talk_owner(&state, &headers, &char_id).await?;
    let to: String = body.to.chars().take(80).collect();
    let go = travel_view::place(&to, Spot::from_world_id(&rec.world_id), &state.worlds.town_places(&rec).await).map_err(|e| (StatusCode::BAD_REQUEST, e))?;
    let done = if body.teleport { state.worlds.teleport(rec.id, &go).await } else { state.worlds.go(rec.id, &go).await };
    done.map(Json).map_err(|e| (StatusCode::BAD_REQUEST, e))
}

#[derive(Debug, Deserialize)]
struct StepReq {
    /// The world that was on the screen: where they are, unless they've just left it.
    world: String,
    /// "in", "to", "across" or "out" (`travel_view::Step`).
    #[serde(rename = "do")]
    what: String,
    #[serde(default)]
    x: f64,
    #[serde(default)]
    y: f64,
}

/// A building, the ground or the floor clicked on by a character's own player: they walk there.
async fn step_handler(
    State(state): State<AppState>,
    headers: HeaderMap,
    AxumPath((_world_id, char_id)): AxumPath<(String, String)>,
    Json(body): Json<StepReq>,
) -> Result<Json<Value>, (StatusCode, String)> {
    let rec = talk_owner(&state, &headers, &char_id).await?;
    let bad = |e| (StatusCode::BAD_REQUEST, e);
    let step = travel_view::Step::from_click(&body.what, body.x, body.y).map_err(bad)?;
    state.worlds.step_to(rec.id, &body.world, step).await.map(Json).map_err(bad)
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
        let menu_asked = crate::db::board_asked(rec.id, crate::db::Board::BarMenu);
        let shop_asked = crate::db::board_asked(rec.id, crate::db::Board::GunShop);
        let bank_asked = crate::db::board_asked(rec.id, crate::db::Board::Bank);
        let casino_asked = crate::db::board_asked(rec.id, crate::db::Board::Casino);
        let map_asked = crate::db::board_asked(rec.id, crate::db::Board::Map);
        let cars_asked = crate::db::board_asked(rec.id, crate::db::Board::Cars);
        let grocer_asked = crate::db::board_asked(rec.id, crate::db::Board::Grocer);
        let cafe_asked = crate::db::board_asked(rec.id, crate::db::Board::Cafe);
        let auction_asked = crate::db::board_asked(rec.id, crate::db::Board::Auction);
        let land_asked = crate::db::board_asked(rec.id, crate::db::Board::Land);
        let home_asked = crate::db::board_asked(rec.id, crate::db::Board::Home);
        let storage_asked = crate::db::board_asked(rec.id, crate::db::Board::Storage);
        let pets_asked = crate::db::board_asked(rec.id, crate::db::Board::Pets);
        let journal_asked = crate::db::board_asked(rec.id, crate::db::Board::Journal);
        let music_asked = crate::db::board_asked(rec.id, crate::db::Board::Music);
        let friends_asked = crate::db::board_asked(rec.id, crate::db::Board::Friends);
        let key = format!(
            "{}:{}:{}:{}:{}:{}:{}:{}:{}:{}:{}:{}:{}:{}:{}:{}:{}:{}:{}:{}:{}",
            lines.len(),
            lines.last().map(|m| m.id.to_string()).unwrap_or_default(),
            lines.iter().filter(|m| m.seen).count(),
            listening,
            band,
            menu_asked.unwrap_or(0),
            shop_asked.unwrap_or(0),
            bank_asked.unwrap_or(0),
            casino_asked.unwrap_or(0),
            map_asked.unwrap_or(0),
            cars_asked.unwrap_or(0),
            grocer_asked.unwrap_or(0),
            cafe_asked.unwrap_or(0),
            auction_asked.unwrap_or(0),
            land_asked.unwrap_or(0),
            home_asked.unwrap_or(0),
            storage_asked.unwrap_or(0),
            pets_asked.unwrap_or(0),
            journal_asked.unwrap_or(0),
            friends_asked.unwrap_or(0),
            music_asked.unwrap_or(0)
        );
        let changed = poll.known.as_deref() != Some(key.as_str());
        let t = std::time::Instant::now();
        if changed || t >= until {
            return Ok(Json(json!({
                "messages": lines,
                "ai": { "listening": listening, "last_seen_secs": ago },
                "menu_asked": menu_asked,
                "shop_asked": shop_asked,
                "bank_asked": bank_asked,
                "casino_asked": casino_asked,
                "map_asked": map_asked,
                "cars_asked": cars_asked,
                "grocer_asked": grocer_asked,
                "cafe_asked": cafe_asked,
                "auction_asked": auction_asked,
                "land_asked": land_asked,
                "home_asked": home_asked,
                "storage_asked": storage_asked,
                "pets_asked": pets_asked,
                "journal_asked": journal_asked,
                "friends_asked": friends_asked,
                "music_asked": music_asked,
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
    // With no AI about, the game itself sees to anything that's about combat, going somewhere,
    // the casinos, the bank, the gun shop or the bar.
    let ai_about = match state.store.agent_presence(&rec.user_id).await {
        Some((at, _)) => (chrono::Utc::now() - at).num_seconds() < 120,
        None => false,
    };
    // (Fast travel is done by clicking the map, so asked for here it's the map they get, AI or no AI.)
    let fast = travel::wants_fast_travel(&text);
    let ai_about = ai_about && !fast;
    let away = rec.appearance.pointer("/sheet/trip").is_some();
    let dealt = casino_view::load(&rec.appearance["sheet"]["casino"]).hand.is_some();
    // ("Hit" and "go home" only mean anything in the middle of a hand, or away from it.)
    let about_map = fast || travel_view::wants_map(&text);
    let here = Spot::from_world_id(&rec.world_id);
    let town = if ai_about { Vec::new() } else { state.worlds.town_places(&rec).await };
    // If this character is already in an active 1v1 battle, handle combat commands immediately
    // so casual phrases like "go", "fire", "bonk", "recharge", or "flee" aren't hijacked.
    if !ai_about && !about_map {
        let rt_opt = match state.worlds.world_of(rec.id).await {
            Ok(rt) => Some(rt),
            Err(_) => state.worlds.running(&rec.world_id).await,
        };
        if let Some(rt) = rt_opt {
            let in_active_battle = {
                let w = rt.world.read().await;
                worldbox_core::combat::active_battle_for_unit(
                    &w,
                    w.units
                        .iter()
                        .find(|u| u.name.eq_ignore_ascii_case(&rec.name))
                        .map(|u| u.id)
                        .unwrap_or(0),
                )
                .is_some()
            };
            if in_active_battle {
                if let Some(bdone) = rt
                    .battle_answer(rec.id, &text)
                    .await
                    .map_err(|e| (StatusCode::INTERNAL_SERVER_ERROR, e))?
                {
                    let bad = |e| (StatusCode::INTERNAL_SERVER_ERROR, e);
                    let msg = state.store.add_talk(rec.id, "you", &text, true).await.map_err(bad)?;
                    let reply = state
                        .store
                        .add_talk(rec.id, "agent", bdone["text"].as_str().unwrap_or_default(), false)
                        .await
                        .map_err(bad)?;
                    let mut out = json!({ "message": msg, "reply": reply });
                    if let Some(b) = bdone.get("battle").filter(|v| !v.is_null()) {
                        out["battle"] = b.clone();
                    }
                    return Ok(Json(out));
                }
            }
        }
    }
    // (Who they're friends with is nobody's business but theirs, and there's nowhere to go for it.)
    if !ai_about && !about_map && friends_view::might_be(&text) {
        if let Some(ask) = friends_view::hear(&text, &state.worlds.others_names(&rec).await) {
            let done = state.worlds.friends_act(rec.id, &ask).await.unwrap_or_else(|why| json!({ "text": why }));
            let bad = |e| (StatusCode::INTERNAL_SERVER_ERROR, e);
            let msg = state.store.add_talk(rec.id, "you", &text, true).await.map_err(bad)?;
            let reply = state.store.add_talk(rec.id, "agent", done["text"].as_str().unwrap_or_default(), false).await.map_err(bad)?;
            return Ok(Json(json!({ "message": msg, "reply": reply, "show_friends": ask.what == "list", "friends": done["friends"] })));
        }
    }
    // (The main quest first: "talk to Larry" is about nothing else.)
    let about_quest = match quest_view::hear(&text, &quest_view::load(&rec.appearance["sheet"]["story"])) {
        Some(ask) if !about_map && !ai_about && state.worlds.has_the_quest(&rec).await => Some(ask),
        _ => None,
    };
    if let Some(ask) = about_quest {
        let done = state.worlds.quest_act(rec.id, &ask).await.unwrap_or_else(|why| json!({ "text": why }));
        let bad = |e| (StatusCode::INTERNAL_SERVER_ERROR, e);
        let msg = state.store.add_talk(rec.id, "you", &text, true).await.map_err(bad)?;
        let reply = state.store.add_talk(rec.id, "agent", done["text"].as_str().unwrap_or_default(), false).await.map_err(bad)?;
        return Ok(Json(json!({ "message": msg, "reply": reply, "journal": done["journal"], "story": done["story"], "at": done["at"], "trip": done["trip"], "sitting": done["sitting"], "bar": done["bar"], "gold": done["gold"], "gems": done["gems"] })));
    }
    // (How they look is changed wherever they are, there and then.)
    if let Some(ask) = look_view::hear(&text).filter(|_| !about_map && !ai_about) {
        let done = state.worlds.look_act(rec.id, &ask).await.unwrap_or_else(|why| json!({ "text": why }));
        let bad = |e| (StatusCode::INTERNAL_SERVER_ERROR, e);
        let msg = state.store.add_talk(rec.id, "you", &text, true).await.map_err(bad)?;
        let reply = state.store.add_talk(rec.id, "agent", done["text"].as_str().unwrap_or_default(), false).await.map_err(bad)?;
        return Ok(Json(json!({ "message": msg, "reply": reply, "portrait_at": done["portrait_at"], "bar": done["bar"], "gold": done["gold"], "gems": done["gems"] })));
    }
    // (And Jojo, who's there for anybody who asks.)
    if let Some(ask) = hospital_view::hear(&text).filter(|_| !about_map && !ai_about && town.iter().any(|n| n == worldbox_core::village::hospital::SHOP)) {
        let done = state.worlds.hospital_act(rec.id, &ask).await.unwrap_or_else(|why| json!({ "text": why }));
        let bad = |e| (StatusCode::INTERNAL_SERVER_ERROR, e);
        let msg = state.store.add_talk(rec.id, "you", &text, true).await.map_err(bad)?;
        let reply = state.store.add_talk(rec.id, "agent", done["text"].as_str().unwrap_or_default(), false).await.map_err(bad)?;
        return Ok(Json(json!({ "message": msg, "reply": reply, "journal": done["journal"], "at": done["at"], "trip": done["trip"], "bar": done["bar"], "gold": done["gold"], "gems": done["gems"] })));
    }
    // (And everybody else who lives here: "talk to the barista", "who have you met?")
    let about_people = journal_view::hear(&text).filter(|a| !about_map && (!a.somebody() || !town.is_empty()));
    let show_journal = about_people.as_ref().is_some_and(|a| a.what == "journal");
    if let Some(ask) = about_people.filter(|_| !ai_about) {
        let done = state.worlds.people_act(rec.id, &ask).await.unwrap_or_else(|why| json!({ "text": why }));
        let bad = |e| (StatusCode::INTERNAL_SERVER_ERROR, e);
        let msg = state.store.add_talk(rec.id, "you", &text, true).await.map_err(bad)?;
        let reply = state.store.add_talk(rec.id, "agent", done["text"].as_str().unwrap_or_default(), false).await.map_err(bad)?;
        return Ok(Json(json!({ "message": msg, "reply": reply, "show_journal": show_journal, "journal": done["journal"], "at": done["at"], "trip": done["trip"], "sitting": done["sitting"], "bar": done["bar"], "gold": done["gold"], "gems": done["gems"] })));
    }
    // (An instrument they've got, or one of Gwen's, before the furniture and the tables: "play".)
    let about_music = match music_view::might_be(&text) && !about_map {
        true => {
            let (has, piano) = state.worlds.has_to_play(&rec).await;
            music_view::hear(&text, has, piano)
        }
        false => None,
    };
    if let Some(heard) = about_music.filter(|h| !ai_about || matches!(h, music_view::Heard::Board | music_view::Heard::Stock)) {
        let done = match &heard {
            music_view::Heard::Board => json!({ "text": music_view::BOARD_LINE }),
            music_view::Heard::Stock => json!({ "text": grocer_view::LIST_LINE }),
            music_view::Heard::Price(i) => json!({ "text": music_view::price_line(*i) }),
            music_view::Heard::Do(ask) => state.worlds.grocer_act(rec.id, ask).await.unwrap_or_else(|why| json!({ "text": why })),
        };
        let bad = |e| (StatusCode::INTERNAL_SERVER_ERROR, e);
        let msg = state.store.add_talk(rec.id, "you", &text, true).await.map_err(bad)?;
        let reply = state.store.add_talk(rec.id, "agent", done["text"].as_str().unwrap_or_default(), false).await.map_err(bad)?;
        return Ok(Json(json!({
            "message": msg, "reply": reply, "show_music": if heard == music_view::Heard::Board { music_view::board_for(&text) } else { json!(false) }, "show_grocer": heard == music_view::Heard::Stock,
            "grocer": done["grocer"], "home": done["home"], "at": done["at"], "trip": done["trip"], "sitting": done["sitting"], "bar": done["bar"], "gold": done["gold"], "gems": done["gems"],
        })));
    }
    // (At home, or about home, comes before the rest: "go to my house and put 50 coins in the safe".)
    let (inside, owns) = match home_view::hear(&text, true, true) {
        Some(_) if !about_map => state.worlds.at_home(&rec).await,
        _ => (false, false),
    };
    // (But a locker's a locker, and "storage" is one for somebody with no house to keep a chest in.)
    let about_storage = if about_map { None } else { storage_view::hear(&text, owns) };
    let about_pets = if about_map || about_storage.is_some() { None } else { pet_view::hear(&text, &state.worlds.pets_of(&rec).await) };
    let about_home = if about_map || about_storage.is_some() || about_pets.is_some() { None } else { home_view::hear(&text, inside, owns) };
    // (Sitting down comes first: "go to the park and sit on a bench" is both.)
    let about_seat = if about_map || ai_about || about_home.is_some() || about_storage.is_some() || about_pets.is_some() { None } else {
        let mut places = match state.worlds.running(&rec.world_id).await {
            Some(rt) => rt.world.read().await.custom_structures.iter().map(|c| c.name.clone()).collect(),
            None => Vec::new(),
        };
        places.extend(town.iter().cloned());
        seats::hear(&text, &places)
    };
    let about_land = if about_map || about_pets.is_some() || about_home.is_some() || about_storage.is_some() || about_seat.is_some() { None } else { land_view::hear(&text, &state.worlds.houses(&rec).await) };
    let about_auction = if about_map || about_pets.is_some() || about_home.is_some() || about_storage.is_some() || about_seat.is_some() || about_land.is_some() { None } else { auction_view::hear(&text) };
    let about_food = if about_map || about_pets.is_some() || about_home.is_some() || about_storage.is_some() || about_seat.is_some() || about_auction.is_some() || about_land.is_some() { None } else { grocer_view::hear_at(&text, state.worlds.in_cafe(&rec).await) };
    let shopping = about_pets.is_some() || about_home.is_some() || about_storage.is_some() || about_auction.is_some() || about_food.is_some() || about_land.is_some();
    let about_cars = if about_map || about_seat.is_some() || shopping { None } else { car_view::hear(&text) };
    let going = if about_map || ai_about || about_cars.is_some() || shopping { None } else { travel::hear(&text, here, &town) };
    // (Across the room, if it's nowhere on the map: "walk over to the fireplace".)
    let across = if about_map || ai_about || about_cars.is_some() || about_seat.is_some() || shopping || going.is_some() { None } else { indoors::hear(&text) };
    let across = match (across, state.worlds.running(&rec.world_id).await) {
        (Some(to), Some(rt)) => rt.across_the_room(rec.id, &to).await,
        _ => None,
    };
    let about_casino = if about_map || shopping || across.is_some() || going.is_some() || about_seat.is_some() || about_cars.is_some() { None } else { casino_view::hear(&text) }.filter(|h| match h {
        casino_view::Heard::Do(casino_view::Ask::Home) => away,
        casino_view::Heard::Do(casino_view::Ask::Decide(_)) => dealt,
        _ => true,
    });
    let elsewhere = about_map || across.is_some() || shopping || going.is_some() || about_casino.is_some() || about_seat.is_some() || about_cars.is_some();
    let about_bank = if elsewhere { None } else { bank_view::hear(&text) };
    let about_shop = if elsewhere || about_bank.is_some() { None } else { shop_view::hear(&text) };
    let about_bar = if elsewhere || about_bank.is_some() || about_shop.is_some() { None } else { bar_view::hear(&text) };
    let done = if ai_about {
        None
    } else if about_map {
        Some(json!({ "text": if fast { travel_view::FAST_LINE } else { travel_view::MAP_LINE } }))
    } else if let Some(done) = across {
        Some(json!({ "text": done.unwrap_or_else(|why| why) }))
    } else if let Some(heard) = &about_storage {
        Some(match heard {
            storage_view::Heard::Board => json!({ "text": storage_view::BOARD_LINE }),
            storage_view::Heard::Do(ask) => state.worlds.storage_act(rec.id, ask).await.unwrap_or_else(|why| json!({ "text": why })),
        })
    } else if let Some(heard) = &about_pets {
        match heard {
            pet_view::Heard::Do(ask) => Some(state.worlds.pet_act(rec.id, ask).await.unwrap_or_else(|why| json!({ "text": why }))),
            _ => state.worlds.hear(rec.id, &text).await,
        }
    } else if let Some(heard) = &about_home {
        Some(match heard {
            home_view::Heard::Board(tab) => json!({ "text": home_view::board_line(tab) }),
            home_view::Heard::Do(ask) => state.worlds.home_act(rec.id, ask).await.unwrap_or_else(|why| json!({ "text": why })),
        })
    } else if let Some(land_view::Heard::Do(ask)) = &about_land {
        Some(state.worlds.land_act(rec.id, ask).await.unwrap_or_else(|why| json!({ "text": why })))
    } else if let Some(auction_view::Heard::Do(ask)) = about_auction.as_ref().filter(|h| !h.shows()) {
        Some(state.worlds.auction_act(rec.id, ask).await.unwrap_or_else(|why| json!({ "text": why })))
    } else if let Some(heard) = &about_seat {
        Some(match heard {
            seats::Heard::Up => state.worlds.bar_act(rec.id, &bar_view::Ask { what: "stand".to_string(), ..Default::default() }).await,
            seats::Heard::Sit(want, Some(place)) => state.worlds.sit(rec.id, want, place).await,
            // ("Go to the lighthouse and sit on a bench": there, then sit.)
            seats::Heard::Sit(want, None) => match travel::hear(&text, here, &town) {
                Some(travel::Go::To(spot, _)) if spot != here => state.worlds.sit(rec.id, want, travel_view::name(spot)).await,
                _ => state.worlds.sit(rec.id, want, "").await,
            },
        }
        .unwrap_or_else(|why| json!({ "text": why })))
    } else if let Some(heard) = &about_cars {
        match heard {
            car_view::Heard::Do(ask) => Some(state.worlds.car_act(rec.id, ask).await.unwrap_or_else(|why| json!({ "text": why }))),
            _ => state.worlds.hear(rec.id, &text).await,
        }
    } else if let Some(go) = &going {
        if car_view::on_foot(&text) {
            state.worlds.on_foot(rec.id).await;
        }
        Some(state.worlds.go(rec.id, go).await.unwrap_or_else(|why| json!({ "text": why })))
    } else if let Some(heard) = &about_casino {
        Some(match heard {
            casino_view::Heard::Board(game) => json!({ "text": casino_view::board_line(*game) }),
            casino_view::Heard::Do(ask) => state.worlds.casino_act(rec.id, ask).await.unwrap_or_else(|why| json!({ "text": why })),
        })
    } else if about_bank.is_none() && !shopping && about_shop.is_none() && about_bar.is_none() {
        None
    } else {
        state.worlds.hear(rec.id, &text).await
    };
    let battle_done = if ai_about || about_map || done.is_some() {
        None
    } else {
        let rt = match state.worlds.world_of(rec.id).await {
            Ok(rt) => rt,
            Err(_) => state
                .worlds
                .get_or_start(&rec.world_id, None)
                .await
                .map_err(|e| (StatusCode::SERVICE_UNAVAILABLE, e))?,
        };
        rt.battle_answer(rec.id, &text).await.map_err(|e| (StatusCode::INTERNAL_SERVER_ERROR, e))?
    };
    // (Seen already, so an AI that turns up later doesn't do it all again.)
    let add = |from: &'static str, text: String, seen: bool| {
        let store = state.store.clone();
        async move {
            store.add_talk(rec.id, from, &text, seen).await.map_err(|e| (StatusCode::INTERNAL_SERVER_ERROR, e))
        }
    };
    let msg = add("you", text.clone(), done.is_some() || battle_done.is_some()).await?;
    let mut out = json!({
        "message": msg,
        "show_map": about_map,
        "show_journal": show_journal,
        "show_menu": about_bar == Some(bar_view::Heard::Menu),
        "show_shop": about_shop == Some(shop_view::Heard::Stock),
        "show_cars": about_cars == Some(car_view::Heard::Stock),
        "show_grocer": about_food.as_ref().map_or(json!(false), grocer_view::Heard::shows),
        "show_auction": match &about_auction {
            Some(auction_view::Heard::Do(a)) if a.what == "list" && (a.secs == 0 || a.item.is_empty()) => json!({ "sell": a.item, "qty": a.qty, "start": a.start, "secs": a.secs, "gems": a.gems }),
            Some(auction_view::Heard::Board) => json!({}),
            _ => Value::Null,
        },
        "show_land": match &about_land {
            Some(land_view::Heard::Board { build }) => json!({ "build": build }),
            _ => Value::Null,
        },
        "show_home": about_home.as_ref().and_then(home_view::Heard::tab),
        "show_pets": about_pets == Some(pet_view::Heard::Board),
        "show_storage": about_storage == Some(storage_view::Heard::Board),
        "show_bank": about_bank.is_some_and(|b| b.shows()),
        "show_casino": match &about_casino {
            Some(casino_view::Heard::Board(game)) => json!(game.map_or("", |g| g.key())),
            _ => Value::Null,
        },
    });
    if let Some(done) = done {
        for k in ["gems", "casino", "cars", "grocer", "auction", "land", "home", "storage", "pets", "sitting", "at", "trip", "teleported"] {
            out[k] = done[k].clone();
        }
        out["bar"] = done["bar"].clone();
        out["shop"] = done["shop"].clone();
        out["bank"] = done["bank"].clone();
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
        // Somebody else opening it leaves it as it is, for whoever's watching already.
        let (same, _) = worlds.open_world("room-d", None).await.unwrap();
        assert!(Arc::ptr_eq(&same, &r4) && !r4.is_over());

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
                text: "What do you think of the Town Hall?".to_string(),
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
        assert_eq!(msgs[0]["text"].as_str(), Some("What do you think of the Town Hall?"));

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
        let uid = Uuid::parse_str(&id).unwrap();
        let as_is = || async { player_sheets(&state, &town, Some(uid)).await.unwrap()[0].clone() };
        // (They aren't in the bar yet: off they go, and nothing's bought till they're there.)
        let got = ask(headers.clone(), "buy", "Quarry Stout").await.unwrap().0;
        assert_eq!(as_is().await["on_the_way"], json!("the Loggers Bar"));
        assert!(got["text"].as_str().unwrap().contains("Moss is walking to the Loggers Bar"), "{got}");
        assert_eq!((got["gold"].as_i64(), &got["bar"]["in_bar"], &got["bar"]["carrying"]), (Some(100), &json!(false), &json!([])));
        let told = worlds.hurry(uid).await;
        assert!(told.contains("Quarry Stout"), "{told}");
        assert_eq!(store.list_talk(uid, 50).await.unwrap().last().map(|m| m.text.clone()), Some(told));
        let got = as_is().await;
        assert_eq!((&got["bar"]["in_bar"], &got["bar"]["drinks"]), (&json!(true), &json!(0)));
        assert_eq!(got["bar"]["carrying"], json!([{ "name": "Quarry Stout", "qty": 1 }]));
        assert_eq!(got["gold"].as_i64(), Some(100 - price));
        // Drinking it is up to them, and costs nothing more.
        let had = ask(headers.clone(), "drink", "Quarry Stout").await.unwrap().0;
        assert_eq!((&had["bar"]["drinks"], &had["bar"]["carrying"]), (&json!(1), &json!([])));
        assert_eq!(had["gold"].as_i64(), Some(100 - price));
        assert_eq!(ask(headers.clone(), "buy", "milk").await.unwrap_err().0, StatusCode::BAD_REQUEST);
        assert_eq!(ask(headers.clone(), "leave", "").await.unwrap_err().0, StatusCode::BAD_REQUEST);

        // Harry's price board goes up the same way, and isn't the bar's.
        let menu_at = poll(None).await.unwrap().0["menu_asked"].clone();
        assert_eq!(after["shop_asked"], Value::Null);
        let shown = call(json!({ "action_type": "SHOW_GUN_SHOP", "reply": "Have a look.", "then_wait": false })).await;
        assert!(shown.result.unwrap()["structuredContent"]["done"]["action"].as_str().unwrap().contains("on your player's screen"));
        let now = poll(None).await.unwrap().0;
        assert!(now["shop_asked"].as_i64().is_some());
        assert_eq!(now["menu_asked"], menu_at);

        // Buying off it, by its player only, and wearing what's bought.
        let gear = |headers: HeaderMap, what: &str, item: &str| {
            gear_handler(
                State(state.clone()),
                headers,
                AxumPath((town.clone(), id.clone())),
                Json(GearReq { what: what.to_string(), item: item.to_string() }),
            )
        };
        assert_eq!(gear(HeaderMap::new(), "buy", "Quarry Hard Hat").await.unwrap_err().0, StatusCode::UNAUTHORIZED);
        assert_eq!(gear(headers.clone(), "equip", "Quarry Hard Hat").await.unwrap_err().0, StatusCode::BAD_REQUEST);
        assert_eq!(gear(headers.clone(), "buy", "Nephilim Slayer").await.unwrap_err().0, StatusCode::BAD_REQUEST);
        let _ = gear(headers.clone(), "buy", "Quarry Hard Hat").await.unwrap();
        worlds.hurry(uid).await;
        let got = as_is().await;
        assert_eq!((&got["shop"]["in_shop"], &got["bar"]["in_bar"]), (&json!(true), &json!(false)));
        assert_eq!(got["gold"].as_i64(), Some(100 - price - 12));
        let got = gear(headers.clone(), "equip", "Quarry Hard Hat").await.unwrap().0;
        assert_eq!(got["shop"]["owned"][0]["on"], json!(true));
        assert_eq!(got["gold"].as_i64(), Some(100 - price - 12), "wearing it is free");

        // Their AI can do it all too.
        let done = |r: JsonRpcResponse| r.result.unwrap()["structuredContent"]["done"].to_string();
        let said = done(call(json!({ "action_type": "BUY_GEAR", "params": { "item": "Pocket Derringer", "equip": true }, "reply": "Done.", "then_wait": false })).await);
        assert!(said.contains("Pocket Derringer"), "{said}");
        let sheet = player_sheets(&state, &town, Uuid::parse_str(&id).ok()).await.unwrap()[0].clone();
        assert_eq!(sheet["gold"].as_i64(), Some(100 - price - 24));
        let on = |s: &Value| s["shop"]["owned"].as_array().unwrap().iter().filter(|o| o["on"] == json!(true)).count();
        assert_eq!(on(&sheet), 2, "{}", sheet["shop"]);
        let gear_of = |s: &Value, slot: &str| s["inventory"]["gear"].as_array().unwrap().iter().find(|g| g["slot"] == slot).unwrap()["name"].clone();
        assert_eq!((gear_of(&sheet, "weapon"), gear_of(&sheet, "head")), (json!("Common Pocket Derringer"), json!("Quarry Hard Hat")));
        done(call(json!({ "action_type": "UNEQUIP", "params": { "item": "Quarry Hard Hat" }, "reply": "Off it comes.", "then_wait": false })).await);
        assert_eq!(on(&player_sheets(&state, &town, Uuid::parse_str(&id).ok()).await.unwrap()[0]), 1);

        // Selling puts the coins on the sheet, once, whoever does it.
        assert_eq!(gear(HeaderMap::new(), "sell", "Quarry Hard Hat").await.unwrap_err().0, StatusCode::UNAUTHORIZED);
        let got = gear(headers.clone(), "sell", "Quarry Hard Hat").await.unwrap().0;
        assert_eq!((got["cost"].as_i64(), got["gold"].as_i64()), (Some(-6), Some(100 - price - 18)));
        assert_eq!(gear(headers.clone(), "sell", "Quarry Hard Hat").await.unwrap_err().0, StatusCode::BAD_REQUEST);
        let said = done(call(json!({ "action_type": "SELL_GEAR", "params": { "item": "gun" }, "reply": "Sold.", "then_wait": false })).await);
        assert!(said.contains("\"coins_earned\":6"), "{said}");
        let sheet = player_sheets(&state, &town, Uuid::parse_str(&id).ok()).await.unwrap()[0].clone();
        let left = 100 - price - 12;
        assert_eq!((sheet["gold"].as_i64(), &sheet["shop"]["owned"]), (Some(left), &json!([])));

        // The bank: its board goes up the same way, and coins go in and out by their player only.
        assert_eq!(sheet["bank"]["open"], json!(false));
        call(json!({ "action_type": "SHOW_BANK", "reply": "Here.", "then_wait": false })).await;
        assert!(poll(None).await.unwrap().0["bank_asked"].as_i64().is_some());
        let bank = |headers: HeaderMap, what: &str, amount: Value| {
            bank_handler(
                State(state.clone()),
                headers,
                AxumPath((town.clone(), id.clone())),
                Json(BankReq { what: what.to_string(), amount }),
            )
        };
        assert_eq!(bank(HeaderMap::new(), "deposit", json!(5)).await.unwrap_err().0, StatusCode::UNAUTHORIZED);
        for (what, amount) in [("deposit", json!(-5)), ("deposit", json!(100_000)), ("withdraw", json!(5)), ("borrow", json!(51)), ("repay", Value::Null)] {
            assert_eq!(bank(headers.clone(), what, amount.clone()).await.unwrap_err().0, StatusCode::BAD_REQUEST, "{what} {amount}");
        }
        let _ = bank(headers.clone(), "deposit", json!(30)).await.unwrap();
        worlds.hurry(uid).await;
        let got = as_is().await;
        assert_eq!((got["gold"].as_i64(), &got["bank"]["savings"], &got["bank"]["in_bank"]), (Some(left - 30), &json!(30.0), &json!(true)));
        let got = bank(headers.clone(), "withdraw", json!(10)).await.unwrap().0;
        assert_eq!((got["gold"].as_i64(), &got["bank"]["savings"]), (Some(left - 20), &json!(20.0)));

        // Their AI banks too, and is told what's in the pocket and what's owed.
        let said = done(call(json!({ "action_type": "TAKE_LOAN", "params": { "amount": 40 }, "reply": "Borrowed.", "then_wait": false })).await);
        assert!(said.contains(&format!("\"coins_in_pocket\":{}", left + 20)) && said.contains("\"owed\":42.0"), "{said}");
        let said = done(call(json!({ "action_type": "TAKE_LOAN", "params": { "amount": 5 }, "reply": "Again.", "then_wait": false })).await);
        assert!(said.contains("failed") && said.contains("still owes the bank"), "one at a time: {said}");
        done(call(json!({ "action_type": "REPAY_LOAN", "reply": "Paid.", "then_wait": false })).await);
        let sheet = player_sheets(&state, &town, Uuid::parse_str(&id).ok()).await.unwrap()[0].clone();
        assert_eq!((sheet["gold"].as_i64(), &sheet["bank"]["owed"], &sheet["bank"]["limit"]), (Some(left - 22), &json!(0.0), &json!(100)));
        assert_eq!(sheet["bank"]["savings"], json!(20.0), "kept with the character");
    }

    /// Clicking a building walks a character into it, and clicking the ground or the floor walks them there.
    #[tokio::test]
    async fn they_walk_to_whatever_is_clicked() {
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
        let req = NewPlayerCharacterReq { name: "Clicker".into(), race: None, bio: None, personality: None };
        let made = create_player_character_handler(State(state.clone()), AxumPath(town.clone()), Json(req)).await.unwrap().0;
        let (id, token) = (made["character"]["id"].as_str().unwrap().to_string(), made["token"].as_str().unwrap().to_string());
        let uid = Uuid::parse_str(&id).unwrap();
        let mut headers = HeaderMap::new();
        headers.insert(header::AUTHORIZATION, HeaderValue::from_str(&format!("Bearer {token}")).unwrap());
        let click = |headers: HeaderMap, world: &str, what: &str, (x, y): (f64, f64)| {
            let body = StepReq { world: world.into(), what: what.into(), x, y };
            step_handler(State(state.clone()), headers, AxumPath((town.clone(), id.clone())), Json(body))
        };
        let me = || async {
            let rt = worlds.running(&town).await.unwrap();
            let u = rt.world.read().await.units.iter().find(|u| u.name == "Clicker").cloned().unwrap();
            u
        };
        let bank = {
            let rt = worlds.running(&town).await.unwrap();
            let w = rt.world.read().await;
            w.custom_structures.iter().find(|c| c.name == "Pioneer Bank").map(|c| (c.x, c.y)).unwrap()
        };
        let door = (bank.0 as f64, bank.1 as f64);

        // Only their own player can, only where they are, and only somewhere there is.
        assert_eq!(click(HeaderMap::new(), &town, "in", door).await.unwrap_err().0, StatusCode::UNAUTHORIZED);
        assert_eq!(click(headers.clone(), "norcal-town__river-bend", "in", door).await.unwrap_err().1, "");
        for (what, at) in [("to", (-1.0, 5.0)), ("to", (5000.0, 5.0)), ("across", (3.0, 0.5)), ("to", (f64::NAN, 1.0)), ("fly", (1.0, 1.0))] {
            assert_eq!(click(headers.clone(), &town, what, at).await.unwrap_err().0, StatusCode::BAD_REQUEST, "{what} {at:?}");
        }

        // Into the bank, on foot.
        let was = me().await;
        let got = click(headers.clone(), &town, "in", door).await.unwrap().0;
        assert!(got["text"].as_str().unwrap().starts_with("Clicker is walking to the Pioneer Bank"), "{got}");
        let now = me().await;
        assert!(now.inside_home != Some(bank) && (now.x - was.x).abs() < 6.0, "nobody's put there");
        worlds.hurry(uid).await;
        assert_eq!(me().await.inside_home, Some(bank));
        assert!(click(headers.clone(), &town, "in", door).await.unwrap_err().1.contains("already"));

        // Over the floor, without a word, and still indoors.
        let got = click(headers.clone(), &town, "across", (0.2, 0.8)).await.unwrap().0;
        assert_eq!(got["text"], json!(""));
        let u = me().await;
        assert!(u.inside_home == Some(bank) && (u.home_target_x - 0.2).abs() < 0.1 && (u.home_target_y - 0.8).abs() < 0.1);

        // Out and over the ground; then changing their mind on the way to somewhere.
        let spot = (door.0 + 6.0, door.1 + 8.0);
        click(headers.clone(), &town, "to", spot).await.unwrap();
        worlds.hurry(uid).await;
        let u = me().await;
        assert!(u.inside_home.is_none() && (u.x as f64 - spot.0).abs() < 8.0 && (u.y as f64 - spot.1).abs() < 8.0, "{} {}", u.x, u.y);
        click(headers.clone(), &town, "in", door).await.unwrap();
        assert!(worlds.on_the_way(uid).await.is_some());
        click(headers.clone(), &town, "to", spot).await.unwrap();
        assert!(worlds.on_the_way(uid).await.is_none());
        worlds.hurry(uid).await;
        assert!(me().await.inside_home.is_none());
        assert!(click(headers.clone(), &town, "out", (0.0, 0.0)).await.unwrap_err().1.contains("outside already"));
    }

    /// Betting takes a character to Lucky Bend and the bank brings them back, all there and only once.
    #[tokio::test]
    async fn they_go_to_the_casinos_and_come_back() {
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
        let (town, bend) = ("norcal-town".to_string(), "norcal-town__river-bend");
        let new = |name: &str| Json(NewPlayerCharacterReq { name: name.to_string(), race: None, bio: None, personality: None });
        let made = create_player_character_handler(State(state.clone()), AxumPath(town.clone()), new("Wanda")).await.unwrap().0;
        let (id, token) = (made["character"]["id"].as_str().unwrap().to_string(), made["token"].as_str().unwrap().to_string());
        let uid = Uuid::parse_str(&id).unwrap();
        let mut headers = HeaderMap::new();
        headers.insert(header::AUTHORIZATION, HeaderValue::from_str(&format!("Bearer {token}")).unwrap());
        let here = || AxumPath((town.clone(), id.clone()));
        let casino = |headers: HeaderMap, what: &str, game: &str, on: &str, amount: i64, gems: bool| {
            let body = CasinoReq { what: what.into(), game: game.into(), on: on.into(), amount: json!(amount), gems };
            casino_handler(State(state.clone()), headers, here(), Json(body))
        };
        let sheet = || async { player_sheets(&state, &town, Some(uid)).await.unwrap() };
        let count = |world: &'static str| {
            let worlds = worlds.clone();
            async move {
                let Some(rt) = worlds.running(world).await else { return 0 };
                rt.sync_from_db().await;
                tokio::time::sleep(Duration::from_millis(300)).await;
                rt.sync_from_db().await;
                let n = rt.world.read().await.units.iter().filter(|u| u.name == "Wanda").count();
                n
            }
        };
        // They've a hat on.
        for what in ["buy", "equip"] {
            let _ = gear_handler(State(state.clone()), headers.clone(), here(), Json(GearReq { what: what.into(), item: "Quarry Hard Hat".into() })).await.unwrap();
            worlds.hurry(uid).await;
        }
        let home = { let r = store.get_character(uid).await.unwrap().unwrap(); (r.home_x, r.home_y) };

        // Nobody goes anywhere for a bet that can't be made, or that isn't theirs to make.
        assert_eq!(casino(HeaderMap::new(), "bet", "slots", "", 1, false).await.unwrap_err().0, StatusCode::UNAUTHORIZED);
        for (what, game, on, amount, gems) in [("bet", "slots", "", 10_000, false), ("bet", "slots", "", 1, true), ("bet", "roulette", "purple", 1, false), ("hit", "", "", 0, false), ("bet", "slots", "", -5, false), ("home", "", "", 0, false)] {
            assert_eq!(casino(headers.clone(), what, game, on, amount, gems).await.unwrap_err().0, StatusCode::BAD_REQUEST, "{what} {game} {on} {amount}");
        }
        assert_eq!(sheet().await[0]["at"], json!({ "world": town, "away": false, "place": null, "slug": null, "outdoors": false }));

        // A bet is made there, and the coins add up.
        let got = casino(headers.clone(), "bet", "roulette", "red", 10, false).await.unwrap().0;
        assert!(got["text"].as_str().unwrap().contains("Wanda is walking to the Golden Bear Casino in River Bend, by way of"), "{got}");
        assert_eq!((got["gold"].as_i64(), &got["at"]["world"]), (Some(88), &json!(town)), "still in town, with every coin");
        worlds.hurry(uid).await;
        let got = sheet().await[0].clone();
        assert_eq!(got["at"], json!({ "world": bend, "away": true, "place": "River Bend", "slug": "river-bend", "outdoors": false }));
        assert_eq!(got["casino"]["in_casino"], json!("Golden Bear Casino"));
        let gold = got["gold"].as_i64().unwrap();
        assert!(gold == 78 || gold == 98, "{got}");
        assert_eq!((count("norcal-town").await, count(bend).await), (0, 1));
        let s = sheet().await;
        assert_eq!((s.len(), s[0]["gold"].as_i64(), &s[0]["at"]["world"], &s[0]["shop"]["owned"][0]["on"]), (1, Some(gold), &json!(bend), &json!(true)), "hat and all");
        assert!(create_player_character_handler(State(state.clone()), AxumPath(town.clone()), new("wanda")).await.is_err(), "still the town's Wanda");

        // Gems aren't to be had for coins, but the cage takes them, and so do the games.
        let (status, why) = casino(headers.clone(), "buy_gems", "", "", 3, false).await.unwrap_err();
        assert!(status == StatusCode::BAD_REQUEST && why.contains("can't be bought"), "{why}");
        let mut r = store.get_character(uid).await.unwrap().unwrap();
        r.appearance["sheet"]["gems"] = json!(4);
        store.upsert_character(r).await.unwrap();
        let got = casino(headers.clone(), "sell_gems", "", "", 1, false).await.unwrap().0;
        assert_eq!((got["gold"].as_i64(), got["gems"].as_i64()), (Some(gold + 9), Some(3)));
        let gold = gold + 39;
        let got = casino(headers.clone(), "bet", "wheel", "1", 1, true).await.unwrap().0;
        let gems = got["gems"].as_i64().unwrap();
        assert!((gems == 2 || gems == 4) && got["gold"].as_i64() == Some(gold - 30));

        // Their AI plays too.
        let user = store.resolve_token(&token).await.unwrap();
        let call = |name: &'static str, args: Value| {
            handle_mcp_request(
                JsonRpcRequest { jsonrpc: Some("2.0".into()), id: Some(json!(1)), method: "tools/call".into(), params: json!({ "name": name, "arguments": args }) },
                user.clone(),
                &store,
                &worlds,
            )
        };
        let act = |what: &'static str, params: Value| async move {
            let r = call("respond", json!({ "action_type": what, "params": params, "then_wait": false })).await;
            r.result.unwrap()["structuredContent"]["done"]["action"].to_string()
        };
        let said = act("BET", json!({ "game": "poker", "amount": 5 })).await;
        assert!(said.contains("walking to the High Roller Poker Club"), "{said}");
        worlds.hurry(uid).await;
        let brief = call("casino", json!({})).await.result.unwrap()["structuredContent"]["you"].clone();
        assert_eq!((&brief["hand"]["waiting_on"], &brief["gems"]), (&json!("PLAY_HAND or FOLD"), &json!(gems)), "{brief}");
        let said = act("FOLD", json!({})).await;
        assert!(said.contains(&format!("\"coins_in_pocket\":{}", gold - 35)), "{said}");
        let status = call("get_character_status", json!({ "character_id": id })).await.result.unwrap()["structuredContent"].clone();
        assert!(status["character"]["appearance"]["sheet"]["casino"].is_null() && status["casino"]["note"].is_string());
        act("SHOW_CASINO", json!({})).await;
        assert!(sheet().await[0]["casino_asked"].as_i64().is_some());

        // The bank's in town, so off they go home, where they were, with all they had.
        let _ = bank_handler(State(state.clone()), headers.clone(), here(), Json(BankReq { what: "deposit".into(), amount: json!(5) })).await.unwrap();
        assert_eq!((count("norcal-town").await, count(bend).await), (0, 1), "not till they've walked there");
        worlds.hurry(uid).await;
        assert_eq!((count("norcal-town").await, count(bend).await), (1, 0));
        let s = sheet().await[0].clone();
        assert_eq!((s["gold"].as_i64(), s["gems"].as_i64(), &s["at"]["away"], &s["shop"]["owned"][0]["on"]), (Some(gold - 40), Some(gems), &json!(false), &json!(true)));
        let r = store.get_character(uid).await.unwrap().unwrap();
        assert_eq!(((r.home_x, r.home_y), r.appearance.pointer("/sheet/trip")), (home, None));

        // Told to walk somewhere on the other map, they make the trip.
        let said = act("MOVE_TO", json!({ "target_poi": "Golden Bear Casino" })).await;
        assert!(said.contains("River Bend"), "{said}");
        worlds.hurry(uid).await;
        assert_eq!(store.get_character(uid).await.unwrap().unwrap().world_id, bend);
        act("MOVE_TO", json!({ "target_poi": "Loggers Bar" })).await;
        worlds.hurry(uid).await;
        assert_eq!(store.get_character(uid).await.unwrap().unwrap().world_id, town);

        // And typed to them, with no AI about.
        let talk = |t: &'static str| post_talk_handler(State(state.clone()), headers.clone(), here(), Json(TalkReq { text: t.into() }));
        assert_eq!(talk("what can I play at the casino?").await.unwrap().0["show_casino"], json!(""));
        assert_eq!(store.get_character(uid).await.unwrap().unwrap().world_id, town);
    }

    #[tokio::test]
    async fn they_travel_all_over_the_map() {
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
        let new = |name: &str| Json(NewPlayerCharacterReq { name: name.to_string(), race: None, bio: None, personality: None });
        let made = create_player_character_handler(State(state.clone()), AxumPath(town.clone()), new("Juniper")).await.unwrap().0;
        let token = made["token"].as_str().unwrap().to_string();
        let id = made["character"]["id"].as_str().unwrap().to_string();
        let uid = Uuid::parse_str(&id).unwrap();
        let mut headers = HeaderMap::new();
        headers.insert(header::AUTHORIZATION, HeaderValue::from_str(&format!("Bearer {token}")).unwrap());
        let here = || AxumPath((town.clone(), id.clone()));
        let travel = |to: &str| travel_handler(State(state.clone()), headers.clone(), here(), Json(TravelReq { to: to.into(), teleport: false }));
        let jump = |to: &str| travel_handler(State(state.clone()), headers.clone(), here(), Json(TravelReq { to: to.into(), teleport: true }));
        let rec = || async { store.get_character(uid).await.unwrap().unwrap() };
        let home = { let r = rec().await; (r.home_x, r.home_y) };
        // How many of them there are, in every world that's open.
        let copies = || async {
            let mut n = 0;
            for w in std::iter::once(town.clone()).chain(sheet::worlds_round("norcal-town")) {
                if let Some(rt) = worlds.running(&w).await {
                    rt.sync_from_db().await;
                    n += rt.world.read().await.units.iter().filter(|u| u.name == "Juniper").count();
                }
            }
            n
        };
        let _ = gear_handler(State(state.clone()), headers.clone(), here(), Json(GearReq { what: "buy".into(), item: "Quarry Hard Hat".into() })).await.unwrap();
        worlds.hurry(uid).await;
        let gold = sheet::gold_of(&rec().await);

        assert_eq!(travel_handler(State(state.clone()), HeaderMap::new(), here(), Json(TravelReq { to: "Frost Hollow".into(), teleport: true })).await.unwrap_err().0, StatusCode::UNAUTHORIZED);
        assert!(travel("atlantis").await.unwrap_err().1.contains("atlantis"));

        // Off next door: out of the building, across town on foot, and in by the way there is.
        let got = travel("South Woods").await.unwrap().0;
        assert!(got["text"].as_str().unwrap().contains("Juniper is walking to South Woods"), "{got}");
        assert_eq!(got["at"]["world"], json!(town));
        let was = { let rt = worlds.get_or_start(&town, None).await.unwrap(); let r = rec().await; rt.unit_of(&r).await.unwrap() };
        assert!(was.inside_home.is_none());
        let mut last = (was.x, was.y);
        while rec().await.world_id == town {
            let rt = worlds.get_or_start(&town, None).await.unwrap();
            for _ in 0..20 {
                rt.step_once().await;
                let Some(u) = rt.world.read().await.units.iter().find(|u| u.name == "Juniper").map(|u| (u.x, u.y)) else { break };
                assert!((u.0 - last.0).hypot(u.1 - last.1) < 3.0, "from {last:?} to {u:?} in one go");
                last = u;
            }
            worlds.advance(uid).await;
        }
        assert!(last.1 > 140.0, "right to the edge: {last:?}");
        assert_eq!(copies().await, 1);
        // Told to stop, they do, and there they stay.
        assert!(travel("stop").await.unwrap().0["text"].as_str().unwrap().contains("stopped"));
        assert!(worlds.on_the_way(uid).await.is_none() && travel("stop").await.is_err());

        // Teleported, because their own player asked: there at once.
        let got = jump("frost-hollow").await.unwrap().0;
        assert_eq!((got["text"].as_str(), &got["teleported"]), (Some("Juniper fast travelled to Frost Hollow."), &json!(true)));
        assert_eq!(got["at"], json!({ "world": "norcal-town__frost-hollow", "away": true, "place": "Frost Hollow", "slug": "frost-hollow", "outdoors": true }));
        assert_eq!(got["gold"].as_i64(), Some(gold));
        let there = worlds.get_or_start("norcal-town__frost-hollow", None).await.unwrap();
        let mine = &store;
        let unit = |rt: Arc<sim::WorldRuntime>| async move { let r = mine.get_character(uid).await.unwrap().unwrap(); rt.unit_of(&r).await.unwrap() };
        let start = unit(there.clone()).await;
        assert!(start.inside_home.is_none() && start.agent_controlled);
        let start = (start.x, start.y);
        let _ = travel("Fern Canyon").await.unwrap();
        // (However busy the computer is.)
        let gets_past = |rt: Arc<sim::WorldRuntime>, far: f32| async move {
            for _ in 0..80 {
                let u = unit(rt.clone()).await;
                if (u.x - start.0).hypot(u.y - start.1) > far {
                    return true;
                }
                tokio::time::sleep(Duration::from_millis(100)).await;
            }
            false
        };
        assert!(gets_past(there.clone(), 4.0).await);
        assert_eq!(copies().await, 1);
        // The page opens the place afresh to look at it; they walk on from where they'd got to.
        worlds.restart_world("norcal-town__frost-hollow", None).await.unwrap();
        let there = worlds.get_or_start("norcal-town__frost-hollow", None).await.unwrap();
        assert!(gets_past(there.clone(), 9.0).await);

        // On to a place with one way in, still on the same trip.
        let _ = jump("Dry Gulch").await.unwrap();
        assert!(worlds.on_the_way(uid).await.is_none(), "that's the end of the walk they were on");
        let r = rec().await;
        assert_eq!((r.world_id.as_str(), r.appearance.pointer("/sheet/trip/home_x").and_then(Value::as_i64)), ("norcal-town__dry-gulch", Some(home.0 as i64)));
        assert!(travel("north").await.unwrap_err().1.contains("west to Cattle Ranch"));
        assert!(travel("west").await.unwrap().0["text"].as_str().unwrap().contains("walking to Cattle Ranch"));
        assert_eq!(worlds.on_the_way(uid).await.as_deref(), Some("Cattle Ranch"));
        assert!(worlds.hurry(uid).await.starts_with("Juniper got to Cattle Ranch."));
        assert_eq!(copies().await, 1);

        // The page still has them down as the town's, one of them, wherever they are.
        let s = list_player_characters_handler(State(state.clone()), AxumPath(town.clone())).await.unwrap().0;
        let s = s.as_array().cloned().unwrap_or_else(|| s["characters"].as_array().unwrap().clone());
        let s: Vec<&Value> = s.iter().filter(|c| c["name"] == json!("Juniper")).collect();
        assert_eq!((s.len(), &s[0]["at"]["place"], s[0]["gold"].as_i64()), (1, &json!("Cattle Ranch"), Some(gold)));
        assert!(create_player_character_handler(State(state.clone()), AxumPath(town.clone()), new("juniper")).await.is_err());

        // Typed to them, with no AI about.
        let talk = |t: &str| post_talk_handler(State(state.clone()), headers.clone(), here(), Json(TalkReq { text: t.into() }));
        let got = talk("can you go to the lighthouse please").await.unwrap().0;
        assert!(got["reply"]["text"].as_str().unwrap().contains("walking to the lighthouse in North Ridge") && got["at"]["place"] == json!("Cattle Ranch"), "{got}");
        // (Fast travel's only on the map. Asked for in words, it's the map they get.)
        let got = talk("teleport to the lighthouse").await.unwrap().0;
        assert_eq!((&got["reply"]["text"], &got["show_map"], &rec().await.world_id), (&json!(travel_view::FAST_LINE), &json!(true), &"norcal-town__cattle-ranch".to_string()), "{got}");
        let got = jump("the lighthouse").await.unwrap().0;
        assert!(got["text"].as_str().unwrap().contains("fast travelled to the lighthouse") && got["at"]["place"] == json!("North Ridge"), "{got}");
        assert_eq!(talk("show me the map").await.unwrap().0["show_map"], json!(true));
        // The casino from out there, and back out again.
        let _ = casino_handler(State(state.clone()), headers.clone(), here(), Json(CasinoReq { what: "bet".into(), game: "slots".into(), on: String::new(), amount: json!(1), gems: false })).await.unwrap();
        worlds.hurry(uid).await;
        let got = player_sheets(&state, &town, Some(uid)).await.unwrap()[0].clone();
        assert_eq!((&got["at"]["place"], &got["casino"]["in_casino"]), (&json!("River Bend"), &json!("Golden Bear Casino")), "{got}");
        assert_eq!(travel("Gold Nugget").await.err().map(|e| e.0), Some(StatusCode::BAD_REQUEST));
        let _ = jump("Walnut Grove").await.unwrap();

        // Their AI goes places too, by either name for it.
        let user = store.resolve_token(&token).await.unwrap();
        let call = |name: &'static str, args: Value| {
            handle_mcp_request(
                JsonRpcRequest { jsonrpc: Some("2.0".into()), id: Some(json!(1)), method: "tools/call".into(), params: json!({ "name": name, "arguments": args }) },
                user.clone(),
                &store,
                &worlds,
            )
        };
        let act = |what: &'static str, to: &'static str| async move {
            let r = call("respond", json!({ "action_type": what, "params": { "target_poi": to }, "then_wait": false })).await;
            r.result.unwrap()["structuredContent"]["done"]["action"].clone()
        };
        for (what, to) in [("TRAVEL_TO", "Oak Savanna"), ("MOVE_TO", "Deer Creek")] {
            let said = act(what, to).await;
            assert!(said["now_in"] != json!(to) && said["text"].as_str().unwrap().contains(&format!("walking to {to}")), "{said}");
            let told = worlds.hurry(uid).await;
            assert_eq!(rec().await.world_id, format!("norcal-town__{}", to.to_lowercase().replace(' ', "-")), "{told}");
        }
        // But only its player can have it teleported: there's no such thing for an AI, whatever it says.
        let was = rec().await.world_id;
        for (what, to) in [("TELEPORT", "home"), ("TELEPORT_TO", "Frost Hollow"), ("MOVE_TO", "teleport to Frost Hollow"), ("TRAVEL_TO", "Frost Hollow")] {
            let said = act(what, to).await.to_string();
            assert!(!said.contains("fast travelled"), "{what}: {said}");
            assert_eq!(rec().await.world_id, was, "{what}");
        }
        assert_eq!(act("STOP", "").await["now_in"], json!("Deer Creek"));
        // (With the AI about, its player still can.)
        store.touch_agent(&user, true).await;
        assert_eq!(talk("teleport to Oak Savanna").await.unwrap().0["show_map"], json!(true));
        assert_eq!(jump("Oak Savanna").await.unwrap().0["at"]["place"], json!("Oak Savanna"));
        let line = talk("go to Frost Hollow").await.unwrap().0;
        assert!(line["reply"].is_null() && rec().await.world_id.ends_with("oak-savanna"), "that's for the AI to do: {line}");
        assert!(act("TRAVEL_TO", "atlantis").await.as_str().unwrap().contains("failed"));
        act("SHOW_MAP", "").await;
        let polled = get_talk_handler(State(state.clone()), headers.clone(), here(), Query(TalkPoll { wait: None, known: None })).await.unwrap().0;
        assert!(polled["map_asked"].as_i64().is_some());
        let list = call("travel", json!({})).await.result.unwrap()["structuredContent"].clone();
        assert_eq!((list["places"].as_array().unwrap().len(), list["you_are_in"]["roads_and_trails"].is_object()), (49, true));

        // The bank's in town: home they come, to where they live, with what they had.
        let gold = sheet::gold_of(&rec().await);
        let _ = bank_handler(State(state.clone()), headers.clone(), here(), Json(BankReq { what: "deposit".into(), amount: json!(5) })).await.unwrap();
        worlds.hurry(uid).await;
        let r = rec().await;
        assert_eq!((r.world_id.as_str(), (r.home_x, r.home_y), r.appearance.pointer("/sheet/trip"), sheet::gold_of(&r)), (town.as_str(), home, None, gold - 5));
        assert_eq!(copies().await, 1);
        let rt = worlds.get_or_start(&town, None).await.unwrap();
        let u = unit(rt.clone()).await;
        assert!(u.inside_home.is_some());
        // Out for some air, and in again somewhere else.
        let _ = travel("outside").await.unwrap();
        tokio::time::sleep(Duration::from_millis(600)).await;
        assert!(unit(rt.clone()).await.inside_home.is_none(), "stays out");
        worlds.restart_world(&town, None).await.unwrap();
        let rt = worlds.get_or_start(&town, None).await.unwrap();
        tokio::time::sleep(Duration::from_millis(300)).await;
        assert!(unit(rt.clone()).await.inside_home.is_none(), "still out");
        assert!(rt.world.read().await.units.iter().filter(|u| u.inside_home.is_none() && u.name != "Juniper" && u.race == worldbox_core::Race::Human).count() == 0, "nobody else does");
        let _ = travel("home").await.unwrap();
        assert!(worlds.hurry(uid).await.contains("got home"));
        assert!(unit(rt).await.inside_home.is_some());
    }

    #[tokio::test]
    async fn they_buy_cars_and_drive_them_and_sit_down() {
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
        let new = Json(NewPlayerCharacterReq { name: "Marlow".into(), race: None, bio: None, personality: None });
        let made = create_player_character_handler(State(state.clone()), AxumPath(town.clone()), new).await.unwrap().0;
        let (id, token) = (made["character"]["id"].as_str().unwrap().to_string(), made["token"].as_str().unwrap().to_string());
        let uid = Uuid::parse_str(&id).unwrap();
        let mut headers = HeaderMap::new();
        headers.insert(header::AUTHORIZATION, HeaderValue::from_str(&format!("Bearer {token}")).unwrap());
        let here = || AxumPath((town.clone(), id.clone()));
        let car = |headers: HeaderMap, what: &str, item: &str, to: &str| car_handler(State(state.clone()), headers, here(), Json(CarReq { what: what.into(), item: item.into(), to: to.into() }));
        let sit = |seat: &str, to: &str| sit_handler(State(state.clone()), headers.clone(), here(), Json(SitReq { seat: seat.into(), to: to.into() }));
        let talk = |t: &'static str| post_talk_handler(State(state.clone()), headers.clone(), here(), Json(TalkReq { text: t.into() }));
        let sheet = || async { player_sheets(&state, &town, Some(uid)).await.unwrap()[0].clone() };
        let mine = &store;
        let unit = |w: &'static str| { let worlds = worlds.clone(); async move { let r = mine.get_character(uid).await.unwrap().unwrap(); worlds.get_or_start(w, None).await.unwrap().unit_of(&r).await.unwrap() } };

        // Not without the coins, nor by anybody else.
        assert_eq!(car(HeaderMap::new(), "buy", "Golf Cart", "").await.unwrap_err().0, StatusCode::UNAUTHORIZED);
        assert!(car(headers.clone(), "buy", "Golden Bear Roadster", "").await.is_err());
        assert!(car(headers.clone(), "drive", "", "Frost Hollow").await.is_err(), "no car yet");
        let mut r = store.get_character(uid).await.unwrap().unwrap();
        r.appearance["sheet"]["gold"] = json!(5000);
        store.upsert_character(r).await.unwrap();

        // Bought, and kept at the dealership.
        let _ = car(headers.clone(), "buy", "Timber Pickup", "").await.unwrap();
        worlds.hurry(uid).await;
        let got = sheet().await;
        assert_eq!((got["gold"].as_i64(), &got["cars"]["owned"][0]["name"], &got["cars"]["owned"][0]["out"], &got["cars"]["in_shop"]), (Some(4100), &json!("Timber Pickup"), &json!(false), &json!(true)), "{got}");
        assert!(car(headers.clone(), "buy", "Timber Pickup", "").await.is_err(), "one of each");
        assert_eq!(sheet().await["cars"]["owned"][0]["sells_for"].as_i64(), Some(worldbox_core::village::car_lot::gives(&worldbox_core::village::car_lot::STOCK[4])));

        // Driven off the map and on again, and still theirs after the world's been shut and opened.
        let got = talk("drive the pickup to Frost Hollow").await.unwrap().0;
        assert!(got["reply"]["text"].as_str().unwrap().contains("driving the Timber Pickup to Frost Hollow") && got["at"]["world"] == json!(town), "{got}");
        let told = worlds.hurry(uid).await;
        assert!(told.starts_with("Marlow drove the Timber Pickup to Frost Hollow."), "{told}");
        let got = sheet().await;
        assert_eq!((&got["cars"]["driving"], &got["at"]["place"]), (&json!("Timber Pickup"), &json!("Frost Hollow")), "{got}");
        let u = unit("norcal-town__frost-hollow").await;
        assert!(worldbox_core::village::car_lot::driving(&u) == Some(4) && u.inside_home.is_none());
        worlds.restart_world("norcal-town__frost-hollow", None).await.unwrap();
        assert_eq!(worldbox_core::village::car_lot::driving(&unit("norcal-town__frost-hollow").await), Some(4));
        // (On to somewhere else, a piece of the way.)
        let _ = talk("teleport to Willow Marsh").await.unwrap();
        let _ = talk("go to Deer Creek").await.unwrap();
        worlds.hurry(uid).await;
        let got = sheet().await;
        assert_eq!((&got["cars"]["driving"], &got["at"]["place"]), (&json!("Timber Pickup"), &json!("Deer Creek")), "{got}");
        let _ = talk("walk to Oak Savanna").await.unwrap();
        assert_eq!(sheet().await["at"]["place"], json!("Deer Creek"));
        worlds.hurry(uid).await;
        let got = sheet().await;
        assert_eq!((&got["cars"]["driving"], &got["at"]["place"]), (&Value::Null, &json!("Oak Savanna")), "{got}");
        assert_eq!(sheet().await["cars"]["owned"][0]["out"], json!(false));

        // Out on foot, they're back for it first.
        let got = car(headers.clone(), "drive", "", "Cattle Ranch").await.unwrap().0;
        assert!(got["text"].as_str().unwrap().contains("walking to the Car Dealership in town") && got["at"]["place"] == json!("Oak Savanna"), "{got}");
        worlds.hurry(uid).await;
        let got = sheet().await;
        assert_eq!((&got["at"]["place"], &got["cars"]["driving"]), (&json!("Cattle Ranch"), &json!("Timber Pickup")), "{got}");
        let got = talk("park the car").await.unwrap().0;
        assert_eq!(got["cars"]["driving"], Value::Null, "{got}");
        assert_eq!(talk("show me the cars").await.unwrap().0["show_cars"], json!(true));

        // Sat down in a named building, on what's asked for, and up again.
        let _ = sit("sofa", "Loggers Bar").await.unwrap();
        worlds.hurry(uid).await;
        let got = sheet().await;
        assert!(got["sitting"].as_str().is_some_and(|s| s.contains("sofa")), "{got}");
        let got = talk("sit on a pew in the church").await.unwrap().0;
        assert!(got["reply"]["text"].as_str().unwrap().contains("on the way into"), "{got}");
        let rt = worlds.get_or_start(&town, None).await.unwrap();
        while rt.is_walking(uid).await {
            rt.step_once().await;
        }
        assert!(sheet().await["sitting"].as_str().is_some_and(|s| s.contains("pew")));
        let got = talk("stand up").await.unwrap().0;
        assert!(got["sitting"].is_null(), "{got}");
        assert!(sit("swing", "").await.is_err());

        // Their AI does all of it too.
        let user = store.resolve_token(&token).await.unwrap();
        let call = |name: &'static str, args: Value| {
            handle_mcp_request(
                JsonRpcRequest { jsonrpc: Some("2.0".into()), id: Some(json!(1)), method: "tools/call".into(), params: json!({ "name": name, "arguments": args }) },
                user.clone(),
                &store,
                &worlds,
            )
        };
        let act = |what: &'static str, params: Value| async move {
            let r = call("respond", json!({ "action_type": what, "params": params, "then_wait": false })).await;
            r.result.unwrap()["structuredContent"]["done"]["action"].clone()
        };
        let list = call("car_dealership", json!({})).await.result.unwrap()["structuredContent"].clone();
        assert!(list.to_string().contains("Golden Bear Roadster"), "{list}");
        let said = act("BUY_CAR", json!({ "car": "Golf Cart" })).await.to_string();
        assert!(!said.contains("failed"), "{said}");
        // (On a busy computer it may be done by the time they're answered.)
        let done = said + &worlds.hurry(uid).await;
        assert!(done.contains("bought a Golf Cart"), "{done}");
        let said = act("DRIVE", json!({ "car": "Golf Cart", "target_poi": "the lighthouse" })).await.to_string();
        assert!(said.contains("Golf Cart") && !said.contains("failed"), "{said}");
        let _ = talk("teleport to the lighthouse").await.unwrap();
        assert_eq!(sheet().await["cars"]["driving"], json!("Golf Cart"));
        let said = act("PARK_CAR", json!({})).await.to_string();
        assert!(!said.contains("failed"), "{said}");
        let said = act("SELL_CAR", json!({ "car": "Golf Cart" })).await.to_string();
        assert!(!said.contains("failed"), "{said}");
        assert!(worlds.hurry(uid).await.contains("sold the Golf Cart"));
        let s = sheet().await;
        assert_eq!((s["cars"]["owned"].as_array().unwrap().len(), &s["at"]["away"]), (1, &json!(false)));
        let said = act("SIT", json!({ "seat": "bench", "target_poi": "Town Hall" })).await.to_string();
        assert!(!said.contains("failed"), "{said}");
        assert!(act("BUY_GEMS", json!({ "amount": 3 })).await.to_string().contains("n't"));
        act("SHOW_CARS", json!({})).await;
        assert!(sheet().await["cars_asked"].as_i64().is_some());
    }

    #[tokio::test]
    async fn they_buy_land_build_on_it_live_there_and_sell_it() {
        use worldbox_core::village::auction;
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
        let mut people = Vec::new();
        for (name, gems) in [("Marlow", 15), ("Sable", 0)] {
            let new = Json(NewPlayerCharacterReq { name: name.into(), race: None, bio: None, personality: None });
            let made = create_player_character_handler(State(state.clone()), AxumPath(town.clone()), new).await.unwrap().0;
            let (id, token) = (made["character"]["id"].as_str().unwrap().to_string(), made["token"].as_str().unwrap().to_string());
            let uid = Uuid::parse_str(&id).unwrap();
            let mut r = store.get_character(uid).await.unwrap().unwrap();
            r.appearance["sheet"]["gold"] = json!(1000);
            crate::sheet::set_gems(&mut r, gems);
            store.upsert_character(r).await.unwrap();
            let mut headers = HeaderMap::new();
            headers.insert(header::AUTHORIZATION, HeaderValue::from_str(&format!("Bearer {token}")).unwrap());
            people.push((id, uid, headers, token));
        }
        let who = |i: usize| (people[i].2.clone(), AxumPath((town.clone(), people[i].0.clone())));
        let land = |i: usize, body: Value| land_handler(State(state.clone()), who(i).0, who(i).1, Json(body));
        let house = |i: usize, body: Value| auction_handler(State(state.clone()), who(i).0, who(i).1, Json(body));
        let talk = |i: usize, t: &'static str| post_talk_handler(State(state.clone()), who(i).0, who(i).1, Json(TalkReq { text: t.into() }));
        let now = |i: usize| { let (state, uid) = (state.clone(), people[i].1); async move {
            let at = state.store.get_character(uid).await.unwrap().unwrap().world_id;
            player_sheets(&state, &at, Some(uid)).await.unwrap()[0].clone()
        } };
        let board = |i: usize| land_board_handler(State(state.clone()), AxumPath("norcal-town__oak-savanna".to_string()), Query(AuctionView { who: Some(people[i].1) }));
        let lot = |b: &Value, at: &str| b["lots"].as_array().unwrap().iter().find(|l| l["address"] == json!(at)).unwrap().clone();

        // The board, and a lot bought off it for gems.
        assert!(land_handler(State(state.clone()), HeaderMap::new(), who(0).1, Json(json!({ "do": "buy", "lot": "oak savanna" }))).await.is_err());
        let shown = talk(0, "what land is for sale?").await.unwrap().0;
        assert_eq!((&shown["show_land"], &shown["show_auction"], &shown["show_shop"]), (&json!({ "build": false }), &Value::Null, &json!(false)), "{shown}");
        let b = board(0).await.unwrap().0;
        assert_eq!((b["open"].clone(), b["plans"].as_array().unwrap().len()), (json!(true), 5));
        let l = lot(&b, "Lot 1, Oak Savanna");
        assert_eq!((&l["state"], &l["gems"], &l["large"]), (&json!("sale"), &json!(6), &json!(true)));
        let code = format!("#{}", l["code"]);
        assert!(land(1, json!({ "do": "buy", "lot": code })).await.unwrap_err().1.contains("6 gems, and Sable has 0"));
        let _ = land(0, json!({ "do": "buy", "lot": code })).await.unwrap();
        let told = worlds.hurry(people[0].1).await;
        assert!(told.contains("bought Lot 1, Oak Savanna for 6 gems"), "{told}");
        let got = now(0).await;
        assert_eq!((&got["gems"], &got["gold"], &got["land"]["owned"][0]["address"], &got["land"]["in_shop"]), (&json!(9), &json!(1000), &json!("Lot 1, Oak Savanna"), &json!(true)), "{got}");
        assert_eq!(lot(&board(0).await.unwrap().0, "Lot 1, Oak Savanna")["state"], json!("yours"));
        assert_eq!(lot(&board(1).await.unwrap().0, "Lot 1, Oak Savanna")["state"], json!("sold"));

        // A house on it, in their own colours.
        let got = talk(0, "build a cottage with red walls and a navy roof called The Den").await.unwrap().0;
        assert!(got["reply"]["text"].as_str().unwrap().contains("The Den") && got["gems"] == json!(4) && got["gold"] == json!(1000), "{got}");
        assert_eq!((&got["land"]["owned"][0]["house"]["wall"], &got["land"]["owned"][0]["house"]["roof"], &got["land"]["owned"][0]["house"]["building"]), (&json!(2), &json!(4), &json!(true)), "{got}");
        let rt = worlds.get_or_start(&town, None).await.unwrap();
        {
            let mut world = rt.world.write().await;
            world.land.held[0].home.as_mut().unwrap().ready = 0;
            world.land.changed();
        }
        rt.flush_snapshot(false).await;
        // It's there to walk to, and to go into: theirs, and anybody's.
        let got = talk(0, "go to my house").await.unwrap().0;
        assert!(got["reply"]["text"].as_str().unwrap().contains("The Den in Oak Savanna"), "{got}");
        let told = worlds.hurry(people[0].1).await;
        assert!(told.contains("got to the Den") || told.contains("got to The Den"), "{told}");
        let area = worlds.get_or_start("norcal-town__oak-savanna", None).await.unwrap();
        {
            let world = area.world.read().await;
            let u = world.units.iter().find(|u| u.name == "Marlow").unwrap();
            let cs = world.custom_structures.iter().find(|c| c.name == "The Den").unwrap();
            assert_eq!((u.inside_home, cs.rooms()), (Some((cs.x, cs.y)), "Garden Cottage"));
            assert!(world.interior_plane(cs.x, cs.y).is_some());
        }
        let got = talk(0, "sit down").await.unwrap().0;
        assert!(got["sitting"].is_string(), "{got}");
        let _ = talk(1, "go to the den").await.unwrap();
        let told = worlds.hurry(people[1].1).await;
        assert!(told.contains("Den"), "{told}");
        // (Only so many places are open at a time, and nobody's watching any of them here.)
        let area = worlds.restart_world("norcal-town__oak-savanna", None).await.unwrap().0;
        assert!(area.world.read().await.units.iter().filter(|u| u.inside_home.is_some()).count() >= 2);

        // Things to do in it, and a safe and a chest that nobody else can open.
        let at_home = |i: usize, body: Value| home_handler(State(state.clone()), who(i).0, who(i).1, Json(body));
        let got = at_home(0, json!({ "do": "put", "amount": 200 })).await.unwrap().0;
        assert_eq!((&got["gold"], &got["home"]["houses"][0]["coins"]), (&json!(800), &json!(200)), "{got}");
        let got = talk(0, "put 3 gems in the safe").await.unwrap().0;
        assert_eq!((&got["gems"], &got["home"]["houses"][0]["gems"]), (&json!(1), &json!(3)), "{got}");
        assert!(at_home(0, json!({ "do": "put", "amount": 900 })).await.unwrap_err().1.contains("only has 800 coins"));
        assert!(at_home(1, json!({ "do": "take", "amount": "all" })).await.unwrap_err().1.contains("Sable doesn't have a house"));
        assert!(at_home(1, json!({ "do": "take", "amount": "all", "house": code })).await.is_err());
        assert!(home_handler(State(state.clone()), HeaderMap::new(), who(0).1, Json(json!({ "do": "take", "amount": "all" }))).await.is_err());
        assert_eq!((now(1).await["home"]["here"]["name"].clone(), now(1).await["home"]["houses"].clone()), (json!("The Den"), json!([])));
        let got = talk(1, "go to bed").await.unwrap().0;
        assert!(got["reply"]["text"].as_str().unwrap().contains("Sable got into bed"), "{got}");
        {
            let area = worlds.get_or_start("norcal-town__oak-savanna", None).await.unwrap();
            let mut world = area.world.write().await;
            let ui = world.units.iter().position(|u| u.name == "Marlow").unwrap();
            worldbox_core::village::grocer::pack(&mut world, ui, 14, 3).unwrap();
        }
        let got = talk(0, "store 2 hams in the chest").await.unwrap().0;
        let k = &got["home"]["houses"][0];
        assert_eq!((&k["things"][0]["qty"], &k["used"], &k["slots"], &got["home"]["carrying"][0]["qty"]), (&json!(2), &json!(1), &json!(32), &json!(1)), "{got}");
        assert_eq!(talk(0, "what's in my safe?").await.unwrap().0["show_home"], json!("safe"));
        // It can't be sold with things in it, and it's all still there from anywhere else.
        for ask in [json!({ "do": "list", "item": format!("land:{code}"), "start": 300, "secs": 3600 })] {
            let why = house(0, ask).await.unwrap().0["text"].as_str().unwrap().to_string();
            assert!(why.contains("200 coins, 3 gems, 1 thing in the chest"), "{why}");
        }
        let got = talk(0, "auction my house for 2 hours starting at 5 gems").await.unwrap().0;
        assert!(got["reply"]["text"].as_str().unwrap().contains("still something in"), "{got}");
        let _ = talk(0, "go to the park").await.unwrap();
        let _ = worlds.hurry(people[0].1).await;
        let got = at_home(0, json!({ "do": "take", "amount": "all", "currency": "gems" })).await.unwrap().0;
        assert!(got["trip"] == json!(true) && got["text"].as_str().unwrap().contains("The Den"), "{got}");
        let told = worlds.hurry(people[0].1).await;
        assert!(told.contains("took 3 gems out of the safe"), "{told}");
        let _ = at_home(0, json!({ "do": "fetch", "item": "everything" })).await.unwrap();
        let got = at_home(0, json!({ "do": "take", "amount": "all" })).await.unwrap().0;
        assert_eq!((&got["gold"], &got["gems"], &got["home"]["houses"][0]["used"]), (&json!(1000), &json!(4), &json!(0)), "{got}");

        // Things go up on its walls, where anybody in there can see them, and only theirs take them down.
        let got = talk(0, "hang the ham on the wall").await.unwrap().0;
        assert!(got["reply"]["text"].as_str().unwrap().contains("hung"), "{got}");
        let h = got["home"]["houses"][0].clone();
        assert_eq!((h["walls"].as_array().unwrap().len(), &got["home"]["carrying"][0]["qty"]), (1, &json!(2)), "{got}");
        assert!(h["pegs"].as_u64().unwrap() > 5 && h["rooms"].as_array().unwrap().contains(&h["walls"][0]["room"]), "{h}");
        assert_eq!(rt.world.read().await.land.held[0].hung.len(), 1, "the town keeps it");
        let peg = format!("#{}", h["walls"][0]["peg"]);
        assert!(at_home(1, json!({ "do": "unhang", "item": peg, "house": code })).await.is_err());
        assert!(at_home(0, json!({ "do": "hang", "item": "Moon Rifle" })).await.unwrap_err().1.contains("doesn't have"));
        assert_eq!(talk(0, "what's on my walls?").await.unwrap().0["show_home"], json!("walls"));
        let why = house(0, json!({ "do": "list", "item": format!("land:{code}"), "start": 300, "secs": 3600 })).await.unwrap().0["text"].as_str().unwrap().to_string();
        assert!(why.contains("1 thing on the walls"), "{why}");
        let got = at_home(0, json!({ "do": "unhang", "item": peg })).await.unwrap().0;
        assert_eq!((got["home"]["houses"][0]["walls"].as_array().unwrap().len(), &got["home"]["carrying"][0]["qty"]), (0, &json!(3)), "{got}");

        // Locked, it's only theirs to go into, whichever part of the map they lock it from.
        let _ = talk(1, "go to the park").await.unwrap();
        let _ = worlds.hurry(people[1].1).await;
        let got = talk(0, "lock the door").await.unwrap().0;
        assert!(got["reply"]["text"].as_str().unwrap().contains("Marlow locked The Den") && got["home"]["houses"][0]["locked"] == json!(true), "{got}");
        assert!(at_home(1, json!({ "do": "unlock", "house": code })).await.is_err());
        let got = talk(1, "go to the den").await.unwrap().0;
        assert!(got["reply"]["text"].as_str().unwrap().contains("The Den is locked"), "{got}");
        let why = land(1, json!({ "do": "visit", "lot": "The Den" })).await.unwrap_err().1;
        assert!(why.contains("locked"), "{why}");
        // Cars go in its garage, and come out of it.
        let _ = talk(0, "buy a golf cart").await.unwrap();
        let told = worlds.hurry(people[0].1).await;
        assert!(told.contains("bought") && rt.world.read().await.land.held[0].locked, "{told}");
        assert_eq!(now(0).await["cars"]["owned"][0]["at"], json!("Car Dealership"));
        let _ = talk(0, "put the golf cart in my garage").await.unwrap();
        let told = worlds.hurry(people[0].1).await;
        assert!(told.contains("garage"), "{told}");
        let got = now(0).await;
        assert_eq!((&got["cars"]["owned"][0]["at"], &got["cars"]["driving"], got["home"]["houses"][0]["cars"].as_array().unwrap().len()), (&json!("The Den"), &Value::Null, 1), "{got}");
        let _ = talk(0, "drive the golf cart to cattle ranch").await.unwrap();
        let _ = worlds.hurry(people[0].1).await;
        let got = now(0).await;
        assert!(got["cars"]["driving"].is_string() && got["home"]["houses"][0]["cars"] == json!([]), "{got}");
        let _ = talk(0, "drive home").await.unwrap();
        let told = worlds.hurry(people[0].1).await;
        assert!(told.contains("The car's in the garage"), "{told}");
        for _ in 0..40 {
            if rt.world.read().await.land.held[0].cars().len() == 1 { break }
            tokio::time::sleep(std::time::Duration::from_millis(100)).await;
        }
        assert_eq!(rt.world.read().await.land.held[0].cars().len(), 1);

        // Up for auction with the land it's on, and 15% of it to the house.
        assert!(house(0, json!({ "do": "list", "item": format!("land:{code}"), "start": 100, "secs": 3600, "currency": "coins" })).await.unwrap_err().1.contains("only be auctioned for gems"));
        let got = talk(0, "auction my house").await.unwrap().0;
        assert_eq!(got["show_auction"]["sell"], json!("house"), "{got}");
        assert!(house(0, json!({ "do": "list", "item": format!("land:{code}"), "start": 100 })).await.unwrap().0["text"].as_str().unwrap().contains("how long"));
        assert_eq!(now(0).await["auction"]["to_sell"].as_array().unwrap().iter().filter(|t| t["land"].is_u64()).count(), 1);
        let _ = house(0, json!({ "do": "list", "item": format!("land:{code}"), "start": 300, "secs": 3600 })).await.unwrap();
        let told = worlds.hurry(people[0].1).await;
        assert!(told.contains("The Den (Lot 1, Oak Savanna) up for auction for 1 hour") && told.contains("15%"), "{told}");
        worlds.restart_world("norcal-town__oak-savanna", None).await.unwrap();
        let mut r = store.get_character(people[1].1).await.unwrap().unwrap();
        crate::sheet::set_gems(&mut r, 1000);
        store.upsert_character(r).await.unwrap();
        let _ = house(1, json!({ "do": "bid", "item": "The Den", "amount": 600 })).await.unwrap();
        let _ = worlds.hurry(people[1].1).await;
        let area = worlds.restart_world("norcal-town__oak-savanna", None).await.unwrap().0;
        {
            let mut world = rt.world.write().await;
            let l = world.auction.lots.iter_mut().find(|l| l.plot.is_some()).unwrap();
            assert_eq!((l.top, l.bidder_name.as_str()), (600, "Sable"));
            (l.ends, l.plan) = (0, Vec::new());
            auction::step(&mut world, chrono::Utc::now().timestamp());
        }
        let (a, b) = (now(0).await, now(1).await);
        assert_eq!((&a["gems"], &b["gems"], &a["gold"], &b["gold"]), (&json!(4 + 510), &json!(400), &json!(880), &json!(1000)), "600 less 15%");
        assert_eq!((a["land"]["owned"].as_array().unwrap().len(), &b["land"]["owned"][0]["house"]["name"]), (0, &json!("The Den")));
        assert_eq!((&a["cars"]["owned"][0]["at"], &b["home"]["houses"][0]["locked"], &b["home"]["houses"][0]["cars"]), (&json!("Car Dealership"), &json!(false), &json!([])));
        // The area hears of it too, and so does one that's opened afresh.
        for _ in 0..40 {
            if area.world.read().await.land.held[0].owner_name == "Sable" { break }
            tokio::time::sleep(std::time::Duration::from_millis(100)).await;
        }
        assert_eq!(area.world.read().await.land.held[0].owner_name, "Sable");
        rt.flush_snapshot(false).await;
        let again = worlds.restart_world("norcal-town__oak-savanna", None).await.unwrap().0;
        assert_eq!(again.world.read().await.land.held, rt.world.read().await.land.held);

        let mut r = store.get_character(people[0].1).await.unwrap().unwrap();
        crate::sheet::set_gems(&mut r, 6);
        store.upsert_character(r).await.unwrap();

        // By an AI, the same.
        let user = store.resolve_token(&people[0].3).await.unwrap();
        let call = |name: &'static str, args: Value| {
            let (user, store, worlds) = (user.clone(), store.clone(), worlds.clone());
            async move {
                let r = handle_mcp_request(JsonRpcRequest { jsonrpc: Some("2.0".into()), id: Some(json!(1)), method: "tools/call".into(), params: json!({ "name": name, "arguments": args }) }, user, &store, &worlds).await;
                r.result.map(|r| r["structuredContent"].clone()).unwrap_or_else(|| json!(format!("{:?}", r.error)))
            }
        };
        let act = |what: &'static str, params: Value| call("respond", json!({ "action_type": what, "params": params, "then_wait": false }));
        let told = call("construction_company", json!({})).await;
        assert!(told["land_for_sale"].as_array().unwrap().len() > 80 && told["gems"] == json!(6) && told["how"].is_string(), "{told}");
        let _ = act("BUY_LAND", json!({ "lot": "Lot 2, Cattle Ranch" })).await;
        let told = worlds.hurry(people[0].1).await;
        assert!(told.contains("bought Lot 2, Cattle Ranch for 3 gems"), "{told}");
        let got = act("BUILD_HOUSE", json!({ "plan": "Log Cabin", "walls": "Cream", "roof": "Plum" })).await;
        assert!(got.to_string().contains("Marlow's Cabin"), "{got}");
        assert!(act("BUILD_HOUSE", json!({ "plan": "Stone Manor" })).await.to_string().contains("large lot"));
        let got = act("AUCTION_ITEM", json!({ "land": "my cabin", "duration": "2 days" })).await;
        assert!(!got.to_string().contains("failed"), "{got}");
        let told = worlds.hurry(people[0].1).await;
        assert!(told.contains("Marlow's Cabin (Lot 2, Cattle Ranch) up for auction for 2 days, starting at 2 gems"), "{told}");
        {
            let rt = worlds.get_or_start(&town, None).await.unwrap();
            let mut world = rt.world.write().await;
            world.land.held.iter_mut().filter_map(|h| h.home.as_mut()).for_each(|o| o.ready = 0);
            world.land.changed();
        }
        let got = act("LOCK_HOUSE", json!({ "house": "Marlow's Cabin" })).await.to_string();
        assert!(got.contains("Marlow locked Marlow's Cabin"), "{got}");
        let got = act("UNLOCK_HOUSE", json!({})).await.to_string();
        assert!(got.contains("Marlow unlocked Marlow's Cabin"), "{got}");
        let _ = act("SHOW_LAND", json!({})).await;
        assert!(now(0).await["land_asked"].is_i64());
        let _ = act("SHOW_HOME", json!({})).await;
        assert!(now(0).await["home_asked"].is_i64());
        let got = call("get_character_status", json!({ "character_id": people[0].0 })).await;
        assert!(got["home"]["note"].is_string() && got.pointer("/character/appearance/sheet/home").is_none(), "{got}");
        // Bare land goes for gems, and the house gets its 15% of those too.
        let mut r = store.get_character(people[1].1).await.unwrap().unwrap();
        crate::sheet::set_gems(&mut r, 50);
        store.upsert_character(r).await.unwrap();
        let mut r = store.get_character(people[0].1).await.unwrap().unwrap();
        crate::sheet::set_gems(&mut r, 9);
        store.upsert_character(r).await.unwrap();
        let _ = act("BUY_LAND", json!({ "lot": "Lot 1, Edge of Town" })).await;
        let _ = worlds.hurry(people[0].1).await;
        let had = now(0).await["gems"].as_i64().unwrap();
        assert!(act("AUCTION_ITEM", json!({ "land": "Lot 1, Edge of Town", "start": 10, "currency": "coins", "duration": "1 hour" })).await.to_string().contains("only be auctioned for gems"));
        let _ = act("AUCTION_ITEM", json!({ "land": "Lot 1, Edge of Town", "start": 10, "duration": "1 hour" })).await;
        let told = worlds.hurry(people[0].1).await;
        assert!(told.contains("starting at 10 gems"), "{told}");
        assert!(house(1, json!({ "do": "bid", "item": "Edge of Town", "amount": 20, "currency": "coins" })).await.unwrap_err().1.contains("in gems"));
        let _ = house(1, json!({ "do": "bid", "item": "Edge of Town", "amount": 20 })).await.unwrap();
        let _ = worlds.hurry(people[1].1).await;
        let coins = now(1).await["gold"].clone();
        assert_eq!(now(1).await["gems"], json!(30));
        {
            let rt = worlds.get_or_start(&town, None).await.unwrap();
            let mut world = rt.world.write().await;
            let l = world.auction.lots.iter_mut().find(|l| l.plot.is_some_and(|p| worldbox_core::village::land::plot(p).is_some_and(|p| p.address() == "Lot 1, Edge of Town"))).unwrap();
            assert_eq!((l.top, l.bidder_name.as_str()), (20, "Sable"));
            (l.ends, l.plan) = (0, Vec::new());
            auction::step(&mut world, chrono::Utc::now().timestamp());
        }
        let (a, b) = (now(0).await, now(1).await);
        assert_eq!((a["gems"].as_i64().unwrap() - had, &b["gold"]), (17, &coins), "20 less 15%");
        assert!(b["land"]["owned"].as_array().unwrap().iter().any(|o| o["address"] == json!("Lot 1, Edge of Town")), "{b}");
        // Nothing's sold from under somebody who's built there already.
        let at = worldbox_core::village::land::plots().iter().find(|p| p.address() == "Lot 2, Oak Savanna").unwrap();
        {
            let mut world = again.world.write().await;
            let mut cs = world.custom_structures[0].clone();
            (cs.id, cs.creator, cs.name, cs.x, cs.y) = (9999, "Bob".into(), "Bob's Shed".into(), at.x, at.y);
            world.custom_structures.push(cs);
        }
        let mut r = store.get_character(people[0].1).await.unwrap().unwrap();
        crate::sheet::set_gems(&mut r, 10);
        store.upsert_character(r).await.unwrap();
        let why = land(0, json!({ "do": "buy", "lot": format!("#{}", at.code) })).await.unwrap_err().1;
        assert!(why.contains("already"), "{why}");
        assert!(!board(0).await.unwrap().0["lots"].as_array().unwrap().iter().any(|l| l["code"] == json!(at.code)));
    }

    #[tokio::test]
    async fn pets_are_bought_with_gems_and_go_where_their_owner_goes() {
        use worldbox_core::village::pets;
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
        let new = Json(NewPlayerCharacterReq { name: "Marlow".into(), race: None, bio: None, personality: None });
        let made = create_player_character_handler(State(state.clone()), AxumPath(town.clone()), new).await.unwrap().0;
        let (id, token) = (made["character"]["id"].as_str().unwrap().to_string(), made["token"].as_str().unwrap().to_string());
        let uid = Uuid::parse_str(&id).unwrap();
        let mut r = store.get_character(uid).await.unwrap().unwrap();
        r.appearance["sheet"]["gold"] = json!(100);
        r.appearance["sheet"]["gems"] = json!(20);
        store.upsert_character(r).await.unwrap();
        let mut headers = HeaderMap::new();
        headers.insert(header::AUTHORIZATION, HeaderValue::from_str(&format!("Bearer {token}")).unwrap());
        let who = || AxumPath((town.clone(), id.clone()));
        let pet = |body: Value| pet_handler(State(state.clone()), headers.clone(), who(), Json(body));
        let talk = |t: &'static str| post_talk_handler(State(state.clone()), headers.clone(), who(), Json(TalkReq { text: t.into() }));
        let now = || { let (state, town) = (state.clone(), town.clone()); async move { player_sheets(&state, &town, Some(uid)).await.unwrap()[0].clone() } };

        assert!(pet_handler(State(state.clone()), HeaderMap::new(), who(), Json(json!({ "do": "buy", "item": "Red Fox" }))).await.is_err(), "not just anybody");
        assert_eq!(pets_handler().await.0["stock"].as_array().unwrap().len(), pets::STOCK.len());
        assert_eq!(talk("show me the pets").await.unwrap().0["show_pets"], json!(true));
        assert!(talk("how much is the dragon?").await.unwrap().0["reply"]["text"].as_str().unwrap().contains("50 gems"));

        // They walk there for it, and it's gems it costs.
        let off = talk("buy a fox called Maple").await.unwrap().0;
        assert!(off["reply"]["text"].as_str().unwrap().contains("The Muddy Paw") && now().await["gems"] == json!(20), "{off}");
        let told = worlds.hurry(uid).await;
        assert!(told.contains("took Maple the Red Fox home for 6 gems"), "{told}");
        let got = now().await;
        assert_eq!((&got["gems"], &got["gold"], &got["pets"]["with"], &got["pets"]["in_shop"]), (&json!(14), &json!(100), &json!("Maple"), &json!(true)), "{got}");
        assert!(pet(json!({ "do": "buy", "item": "Redwood Dragonling" })).await.unwrap_err().1.contains("costs 50 gems"));
        let got = pet(json!({ "do": "buy", "item": "Barn Owl", "called": "Hoot" })).await.unwrap().0;
        assert_eq!((&got["gems"], &got["pets"]["with"], &got["pets"]["owned"][0]["at"]), (&json!(6), &json!("Hoot"), &json!(pets::SHOP)), "{got}");

        // Everybody watching sees which is out with whom.
        let rt = worlds.get_or_start(&town, None).await.unwrap();
        let unit = rt.unit_of(&store.get_character(uid).await.unwrap().unwrap()).await.unwrap();
        assert_eq!(pets::with(&unit).unwrap().full(), "Hoot the Barn Owl");

        // The rest can be said from anywhere.
        assert!(talk("rename Hoot to Professor").await.unwrap().0["reply"]["text"].as_str().unwrap().contains("Professor"));
        assert!(talk("pet the owl").await.unwrap().0["reply"]["text"].as_str().unwrap().contains("makes a fuss of Professor"));
        assert_eq!(talk("bring Maple").await.unwrap().0["pets"]["with"], json!("Maple"));

        // It comes along to the rest of the map.
        let _ = talk("go to Oak Savanna").await.unwrap();
        worlds.hurry(uid).await;
        let got = now().await;
        assert_eq!((&got["at"]["place"], &got["pets"]["with"], got["pets"]["owned"].as_array().unwrap().len()), (&json!("Oak Savanna"), &json!("Maple"), 2), "{got}");

        // An AI can do the lot.
        let user = store.resolve_token(&token).await.unwrap();
        let call = |name: &'static str, args: Value| {
            let (user, store, worlds) = (user.clone(), store.clone(), worlds.clone());
            async move {
                let r = handle_mcp_request(JsonRpcRequest { jsonrpc: Some("2.0".into()), id: Some(json!(1)), method: "tools/call".into(), params: json!({ "name": name, "arguments": args }) }, user, &store, &worlds).await;
                r.result.map(|r| r["structuredContent"].to_string()).unwrap_or_else(|| format!("{:?}", r.error))
            }
        };
        let act = |what: &'static str, params: Value| call("respond", json!({ "action_type": what, "params": params, "then_wait": false }));
        let shop = call("pet_shop", json!({})).await;
        assert!(shop.contains("BUY_PET") && shop.contains("Jackalope") && !shop.contains("base64"), "{shop}");
        assert!(act("SHOW_PETS", json!({})).await.contains("on your player's screen") && now().await["pets_asked"].is_i64());
        assert!(act("PET_THE_PET", json!({})).await.contains("makes a fuss of Maple"));
        assert!(act("NAME_PET", json!({ "pet": "Maple", "name": "Syrup" })).await.contains("answers to Syrup"));
        assert!(act("SEND_PET_HOME", json!({ "pet": "Syrup" })).await.contains(pets::SHOP));
        assert!(act("BRING_PET", json!({ "pet": "the owl" })).await.contains("comes running"));
        act("GIVE_BACK_PET", json!({ "pet": "Syrup" })).await;
        worlds.hurry(uid).await;
        let got = now().await;
        assert_eq!((&got["gems"], got["pets"]["owned"].as_array().unwrap().len(), &got["pets"]["with"]), (&json!(9), 1, &json!("Professor")), "{got}");
        act("BUY_PET", json!({ "pet": "hen", "name": "Nugget" })).await;
        assert_eq!((&now().await["gems"], &now().await["pets"]["with"]), (&json!(8), &json!("Nugget")));
    }

    #[tokio::test]
    async fn people_are_strangers_until_theyre_met() {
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
        let new = Json(NewPlayerCharacterReq { name: "Rowan".into(), race: None, bio: None, personality: None });
        let made = create_player_character_handler(State(state.clone()), AxumPath(town.clone()), new).await.unwrap().0;
        let (id, token) = (made["character"]["id"].as_str().unwrap().to_string(), made["token"].as_str().unwrap().to_string());
        let uid = Uuid::parse_str(&id).unwrap();
        let mut headers = HeaderMap::new();
        headers.insert(header::AUTHORIZATION, HeaderValue::from_str(&format!("Bearer {token}")).unwrap());
        let talk = |t: &'static str| post_talk_handler(State(state.clone()), headers.clone(), AxumPath((town.clone(), id.clone())), Json(TalkReq { text: t.into() }));
        let unit = || {
            let (store, worlds) = (store.clone(), worlds.clone());
            async move {
                let rec = store.get_character(uid).await.unwrap().unwrap();
                worlds.get_or_start(&rec.world_id, None).await.unwrap().unit_of(&rec).await.unwrap()
            }
        };
        let of = |v: &Value| -> Vec<String> { v["met"].as_array().unwrap().iter().map(|m| m["name"].as_str().unwrap().to_string()).collect() };

        // Nobody's known to begin with, and asking about somebody gives nothing away.
        let out = talk("who have you met?").await.unwrap().0;
        assert!(out["show_journal"] == json!(true) && of(&out["journal"]).is_empty() && out["reply"]["text"].as_str().unwrap().contains("hasn't met anybody"), "{out}");
        assert!(talk("what do you know about Linda?").await.unwrap().0["reply"]["text"].as_str().unwrap().contains("hasn't met them"));

        // Told to talk to somebody they walk there, and it's only then that they know who it is.
        let off = talk("go talk to the barista").await.unwrap().0;
        assert!(off["trip"] == json!(true) && of(&off["journal"]).is_empty(), "{off}");
        worlds.hurry(uid).await;
        assert!(worldbox_core::village::journal::knows(&unit().await, "Lovely Linda"));
        let out = talk("what do you know about Linda?").await.unwrap().0;
        assert!(out["reply"]["text"].as_str().unwrap().starts_with("Lovely Linda, at Redwood Coffee. ") && out["show_journal"] == json!(false), "{out}");
        let known = |v: &Value| v["met"][0]["notes"].as_array().unwrap().len();
        let had = known(&out["journal"]);
        let out = talk("talk to them again").await.unwrap().0;
        assert_eq!(known(&out["journal"]), had + 1, "{out}");
        assert!(out["journal"]["met"][0]["face"].as_str().unwrap().starts_with("data:image/png"));

        // Going to see Larry about the quest is meeting him, too.
        let _ = talk("talk to Larry").await.unwrap();
        worlds.hurry(uid).await;
        assert!(worldbox_core::village::journal::knows(&unit().await, "Larry"));

        // Told to greet everybody, they go to whoever's next, one at a time, and there's a quest in it.
        let quest = || async {
            let v = player_sheets(&state, "norcal-town", Some(uid)).await.unwrap().remove(0);
            v["quests"].as_array().unwrap().iter().find(|q| q["id"] == sheet::GREET).unwrap().clone()
        };
        let had = quest().await["have"].as_i64().unwrap();
        assert!(had == 2, "whoever they know already counts");
        assert!(talk("who haven't you met?").await.unwrap().0["reply"]["text"].as_str().unwrap().contains("still has"));
        let _ = talk("greet everybody in town").await.unwrap();
        worlds.hurry(uid).await;
        assert_eq!(quest().await["have"], json!(had + 1));

        // What they're told to say is said out loud, word for word, and answered.
        let _ = talk("say \"see you later\" to them").await.unwrap();
        let _ = talk("say it smells of soap in here").await.unwrap();
        {
            let rt = worlds.get_or_start("norcal-town", None).await.unwrap();
            let world = rt.world.read().await;
            let mine: Vec<&str> = world.chat_messages.iter().filter(|m| m.speaker_name == "Rowan").map(|m| m.text.as_str()).collect();
            assert!(mine.ends_with(&["See you later", "It smells of soap in here"]), "{mine:?}");
        }

        // Their AI only knows who they do, and can go and meet the rest.
        let user = store.resolve_token(&token).await.unwrap();
        let act = |action: &str, params: Value| {
            let (user, store, worlds) = (user.clone(), store.clone(), worlds.clone());
            let args = json!({ "action_type": action, "params": params, "then_wait": false });
            async move {
                let r = handle_mcp_request(JsonRpcRequest { jsonrpc: Some("2.0".into()), id: Some(json!(1)), method: "tools/call".into(), params: json!({ "name": "respond", "arguments": args }) }, user, &store, &worlds).await;
                r.result.map(|r| r["structuredContent"]["done"].clone()).unwrap_or_else(|| panic!("{:?}", r.error))
            }
        };
        let rec = store.get_character(uid).await.unwrap().unwrap();
        let rt = worlds.get_or_start("norcal-town", None).await.unwrap();
        let brief = rt.people_brief(&rec, true).await;
        assert_eq!((brief["people"].as_array().unwrap().len(), &brief["still_to_meet"]), (3, &json!(18)), "{brief}");
        let out = act("TALK_TO", json!({ "target_poi": "a nurse in pink scrubs" })).await;
        assert!(out["action"]["text"].as_str().is_some_and(|t| t.contains("Mercy Hospital")), "{out}");
        worlds.hurry(uid).await;
        let u = unit().await;
        assert_eq!(rt.room_brief(&rec).await["people_in_this_room"], json!(["Nurse Jojo"]));
        assert_eq!((journal_view::called(&u, "Nurse Jojo"), journal_view::called(&u, "Hillbilly Harry")), ("Nurse Jojo", "a bearded man in camouflage and a red cap"));
        assert!(act("SHOW_JOURNAL", json!({})).await.to_string().contains("journal is open"));
        assert!(crate::db::board_asked(uid, crate::db::Board::Journal).is_some());

        // What they say is said out loud in the world, and so's the answer, however it's asked for.
        for (action, params, said) in [
            ("TALK_TO", json!({ "target_poi": "Nurse Jojo", "message": "Busy day?" }), Some("Busy day?")),
            ("SAY", json!({ "target_poi": "Jojo", "message": "Nice scrubs." }), Some("Nice scrubs.")),
            ("TALK_TO", json!({ "target_poi": "Nurse Jojo" }), None),
            ("SPEAK", json!({}), None),
        ] {
            let before = rt.world.read().await.chat_messages.last().map_or(0, |m| m.id);
            let out = act(action, params).await;
            let world = rt.world.read().await;
            let heard: Vec<_> = world.chat_messages.iter().filter(|m| m.id > before && (m.speaker_name == rec.name || m.target_name == rec.name)).collect();
            assert_eq!(heard.iter().map(|m| m.speaker_name.as_str()).collect::<Vec<_>>(), [rec.name.as_str(), "Nurse Jojo"], "{action}: {out}");
            assert!(said.is_none_or(|s| heard[0].text == s) && !heard[0].text.is_empty(), "{out}");
            assert!(out["action"]["text"].as_str().unwrap().contains(&heard[1].text), "{out}");
        }
        let had = quest().await["have"].as_i64().unwrap();
        let out = act("TALK_TO", json!({ "target_poi": "everyone" })).await;
        worlds.hurry(uid).await;
        assert_eq!(quest().await["have"], json!(had + 1), "{out}");
    }

    #[tokio::test]
    async fn characters_can_be_friends() {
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
        let mut who = Vec::new();
        for name in ["Rowan", "Sam", "Bea"] {
            let new = Json(NewPlayerCharacterReq { name: name.into(), race: None, bio: None, personality: None });
            let made = create_player_character_handler(State(state.clone()), AxumPath(town.clone()), new).await.unwrap().0;
            let token = made["token"].as_str().unwrap().to_string();
            let mut headers = HeaderMap::new();
            headers.insert(header::AUTHORIZATION, HeaderValue::from_str(&format!("Bearer {token}")).unwrap());
            who.push((made["character"]["id"].as_str().unwrap().to_string(), headers, token));
        }
        let talk = |i: usize, t: &'static str| post_talk_handler(State(state.clone()), who[i].1.clone(), AxumPath((town.clone(), who[i].0.clone())), Json(TalkReq { text: t.into() }));
        let click = |i: usize, what: &str, them: usize| friends_handler(State(state.clone()), who[i].1.clone(), AxumPath((town.clone(), who[i].0.clone())), Json(json!({ "do": what, "who": who[them].0 })));
        let names = |v: &Value, k: &str| -> Vec<String> { v[k].as_array().unwrap().iter().map(|f| f["name"].as_str().unwrap().to_string()).collect() };
        let sheet = |i: usize| {
            let (state, id) = (state.clone(), Uuid::parse_str(&who[i].0).unwrap());
            async move { player_sheets(&state, "norcal-town", Some(id)).await.unwrap().remove(0)["friends"].clone() }
        };

        // Nobody's a friend to begin with, and the people who live in town aren't on the list.
        let v = sheet(0).await;
        assert_eq!((names(&v, "friends").len(), names(&v, "others")), (0, vec!["Bea".to_string(), "Sam".to_string()]));
        assert!(talk(0, "add Larry as a friend").await.unwrap().0["reply"]["text"].as_str().unwrap().contains("journal"));
        assert!(talk(0, "add yourself").await.is_ok());

        // One asks, and the other says yes.
        let out = talk(0, "add Sam as a friend").await.unwrap().0;
        assert!(out["reply"]["text"].as_str().unwrap().contains("asked Sam") && names(&out["friends"], "sent") == ["Sam"], "{out}");
        let v = sheet(1).await;
        assert_eq!((names(&v, "asks"), names(&v, "friends").len()), (vec!["Rowan".to_string()], 0));
        assert!(v["asks"][0]["where"].is_null(), "where somebody is, is for their friends");
        let out = talk(1, "accept the friend request").await.unwrap().0;
        assert!(out["reply"]["text"].as_str().unwrap().contains("Sam and Rowan are friends now"), "{out}");
        let v = sheet(0).await;
        assert_eq!((names(&v, "friends"), v["friends"][0]["where"].is_string()), (vec!["Sam".to_string()], true));
        let out = talk(0, "who are your friends?").await.unwrap().0;
        assert!(out["show_friends"] == json!(true) && out["reply"]["text"].as_str().unwrap().contains("friends with Sam"), "{out}");

        // By clicking, no thanks, and taken off again; and only by whoever plays them.
        let _ = click(2, "add", 0).await.unwrap();
        let _ = click(0, "decline", 2).await.unwrap();
        assert!(names(&sheet(0).await, "asks").is_empty() && names(&sheet(2).await, "sent") == ["Rowan"]);
        assert!(names(&click(1, "remove", 0).await.unwrap().0["friends"], "friends").is_empty());
        assert!(names(&sheet(0).await, "friends").is_empty());
        let theirs = friends_handler(State(state.clone()), who[2].1.clone(), AxumPath((town.clone(), who[0].0.clone())), Json(json!({ "do": "add", "who": who[1].0 }))).await;
        assert_eq!(theirs.unwrap_err().0, StatusCode::UNAUTHORIZED);

        // And their AI can, when it's told to.
        let user = store.resolve_token(&who[1].2).await.unwrap();
        let args = json!({ "action_type": "ADD_FRIEND", "params": { "name": "Bea" }, "then_wait": false });
        let r = handle_mcp_request(JsonRpcRequest { jsonrpc: Some("2.0".into()), id: Some(json!(1)), method: "tools/call".into(), params: json!({ "name": "respond", "arguments": args }) }, user, &store, &worlds).await;
        assert!(r.result.unwrap().to_string().contains("asked Bea"));
        assert_eq!(names(&sheet(2).await, "asks"), ["Sam"]);
    }

    #[tokio::test]
    async fn jojo_sees_to_whoever_asks() {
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
        let new = Json(NewPlayerCharacterReq { name: "Rowan".into(), race: None, bio: None, personality: None });
        let made = create_player_character_handler(State(state.clone()), AxumPath(town.clone()), new).await.unwrap().0;
        let (id, token) = (made["character"]["id"].as_str().unwrap().to_string(), made["token"].as_str().unwrap().to_string());
        let uid = Uuid::parse_str(&id).unwrap();
        let mut headers = HeaderMap::new();
        headers.insert(header::AUTHORIZATION, HeaderValue::from_str(&format!("Bearer {token}")).unwrap());
        let talk = |t: &'static str| post_talk_handler(State(state.clone()), headers.clone(), AxumPath((town.clone(), id.clone())), Json(TalkReq { text: t.into() }));
        let unit = || {
            let (store, worlds) = (store.clone(), worlds.clone());
            async move {
                let rec = store.get_character(uid).await.unwrap().unwrap();
                worlds.get_or_start(&rec.world_id, None).await.unwrap().unit_of(&rec).await.unwrap()
            }
        };
        let worse = |hp: f32, drinks: u8| {
            let worlds = worlds.clone();
            async move {
                let u = unit().await;
                let rt = worlds.get_or_start("norcal-town", None).await.unwrap();
                let mut w = rt.world.write().await;
                let u = w.units.iter_mut().find(|x| x.id == u.id).unwrap();
                u.hp = u.max_hp * hp;
                (u.drinks, u.drink_at) = (drinks, chrono::Utc::now().timestamp());
            }
        };

        // Asked from across town, they walk there first, and pay nothing until it's done.
        let mut rec = store.get_character(uid).await.unwrap().unwrap();
        rec.appearance["sheet"]["gold"] = json!(100);
        store.upsert_character(rec).await.unwrap();
        worse(1.0, 4).await;
        let off = talk("go to the hospital and sober up").await.unwrap().0;
        assert_eq!((&off["gold"], &off["trip"]), (&json!(100), &json!(true)), "{off}");
        worlds.hurry(uid).await;
        let u = unit().await;
        assert!(u.inside_home.is_some() && u.drinks == 0, "{} drinks", u.drinks);
        assert_eq!(store.get_character(uid).await.unwrap().unwrap().appearance["sheet"]["gold"], json!(90));

        // Once there it's all there and then, and Jojo's always something to say.
        for said in ["talk to Jojo", "get a check-up"] {
            let out = talk(said).await.unwrap().0;
            assert!(out["reply"]["text"].as_str().unwrap().contains("Nurse Jojo: \"") && out["trip"] != json!(true) && out["gold"] == json!(90), "{said}: {out}");
        }

        // Their AI can ask for it too.
        worse(0.4, 0).await;
        let user = store.resolve_token(&token).await.unwrap();
        let act = |action: &str, params: Value| {
            let (user, store, worlds) = (user.clone(), store.clone(), worlds.clone());
            let args = json!({ "action_type": action, "params": params, "then_wait": false });
            async move {
                let r = handle_mcp_request(JsonRpcRequest { jsonrpc: Some("2.0".into()), id: Some(json!(1)), method: "tools/call".into(), params: json!({ "name": "respond", "arguments": args }) }, user, &store, &worlds).await;
                r.result.map(|r| r["structuredContent"]["done"].clone()).unwrap_or_else(|| panic!("{:?}", r.error))
            }
        };
        let out = act("SEE_NURSE", json!({ "what": "treat" })).await;
        assert!(out["action"]["text"].as_str().is_some_and(|t| t.contains("patched up for 10 coins")) && out["action"]["coins_left"] == json!(80), "{out}");
        let u = unit().await;
        assert!(u.hp >= u.max_hp - 0.5, "{} of {}", u.hp, u.max_hp);
        assert!(act("TALK_TO", json!({ "target_poi": "Nurse Jojo" })).await["action"]["text"].as_str().unwrap().contains("Nurse Jojo"));
        assert!(act("SEE_NURSE", json!({ "what": "rest" })).await["action"]["text"].as_str().unwrap().contains("lying down"));

        // Out of health altogether, they're in a bed there before long, wherever they were: across town
        // on the way somewhere, or out on the map.
        for off in ["Pioneer Bank", "River Bend"] {
            let said = act("TRAVEL_TO", json!({ "target_poi": off })).await;
            if off.contains("River") {
                worlds.hurry(uid).await;
                let rec = store.get_character(uid).await.unwrap().unwrap();
                assert!(rec.world_id.contains("__"), "{} {said}", rec.world_id);
            }
            let rec = store.get_character(uid).await.unwrap().unwrap();
            let rt = worlds.get_or_start(&rec.world_id, None).await.unwrap();
            let u = unit().await;
            rt.world.write().await.units.iter_mut().find(|x| x.id == u.id).unwrap().hp = 0.0;
            let told = worlds.until_they_come_round(uid).await;
            let (rec, u) = (store.get_character(uid).await.unwrap().unwrap(), unit().await);
            assert!(!told.is_empty(), "nothing said, going to {off}: in {} at {} {}, inside {:?}, {} health, {}", rec.world_id, u.x, u.y, u.inside_home, u.hp, crate::sim::journey_word(uid));
            assert!(told.contains("woke up in a bed at Mercy Hospital") && told.contains("Nurse Jojo: \""), "{told}");
            let rec = store.get_character(uid).await.unwrap().unwrap();
            assert_eq!(rec.world_id, town);
            let u = unit().await;
            assert!(u.inside_home.is_some() && u.hp > u.max_hp * 0.4 && u.hp < u.max_hp * 0.7, "{} of {}", u.hp, u.max_hp);
            assert!(crate::sim::journey_word(uid)["look"] == json!(true));
            assert!(store.list_talk(uid, 50).await.unwrap().iter().any(|m| m.text.contains("woke up in a bed")));
            // Nothing's paid for it, and they stay there.
            assert_eq!(rec.appearance["sheet"]["gold"], json!(80));
            tokio::time::sleep(std::time::Duration::from_millis(500)).await;
            assert!(unit().await.inside_home.is_some());
        }
    }

    #[tokio::test]
    async fn a_look_only_changes_when_the_player_says_so() {
        use worldbox_core::village::looks;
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
        let new = Json(NewPlayerCharacterReq { name: "Rowan".into(), race: None, bio: None, personality: None });
        let made = create_player_character_handler(State(state.clone()), AxumPath(town.clone()), new).await.unwrap().0;
        let (id, token) = (made["character"]["id"].as_str().unwrap().to_string(), made["token"].as_str().unwrap().to_string());
        let uid = Uuid::parse_str(&id).unwrap();
        let mut headers = HeaderMap::new();
        headers.insert(header::AUTHORIZATION, HeaderValue::from_str(&format!("Bearer {token}")).unwrap());
        let talk = |t: &'static str| post_talk_handler(State(state.clone()), headers.clone(), AxumPath((town.clone(), id.clone())), Json(TalkReq { text: t.into() }));
        // What's drawn on them where they are now, and how they're drawn without it (hair and clothes:
        // their face goes with their mood).
        let now = || {
            let (store, worlds) = (store.clone(), worlds.clone());
            async move {
                let rec = store.get_character(uid).await.unwrap().unwrap();
                let rt = worlds.get_or_start(&rec.world_id, None).await.unwrap();
                let u = rt.unit_of(&rec).await.unwrap();
                let mut body = selfie::build_unit_24x32(&*rt.world.read().await, &u);
                body.drain(24 * 6..24 * 14);
                (rec.world_id.clone(), u.avatar_art.clone(), body)
            }
        };

        // Nobody's asked for anything: the same person wherever they go.
        let (at, art, plain) = now().await;
        assert_eq!((at.as_str(), art), ("norcal-town", None));
        let _ = talk("go to Oak Savanna").await.unwrap();
        worlds.hurry(uid).await;
        let (at, art, there) = now().await;
        assert!(at != "norcal-town" && art.is_none(), "{at}");
        assert!(there == plain, "they looked like somebody else in the next place");

        // Told to change, they do, there and then, and there's a new picture for the bar.
        let done = talk("change your skin to a pirate with pink hair").await.unwrap().0;
        assert!(done["reply"]["text"].as_str().unwrap().contains("a pirate") && done["portrait_at"].is_string(), "{done}");
        let pirate = now().await.1;
        assert!(pirate.is_some());

        // It stays changed back in town.
        let _ = talk("go to the bank").await.unwrap();
        worlds.hurry(uid).await;
        let (at, art, _) = now().await;
        assert_eq!(at, "norcal-town");
        assert!(art == pirate, "the change was lost on the way");
        assert!(talk("what can you look like?").await.unwrap().0["portrait_at"].is_null());
        assert!(now().await.1 == pirate);

        // And that was their one change, however it's asked for.
        for again in ["change your skin to a wizard", "dye your hair green", "change back to normal", "give yourself a random skin"] {
            let done = talk(again).await.unwrap().0;
            assert!(done["reply"]["text"].as_str().unwrap().contains("once already") && done["portrait_at"].is_null(), "{again}: {done}");
        }
        assert!(now().await.1 == pirate);

        // Their AI can do it in words, or draw it.
        let user = store.resolve_token(&token).await.unwrap();
        let act = |params: Value| {
            let (user, store, worlds) = (user.clone(), store.clone(), worlds.clone());
            async move {
                let args = json!({ "action_type": "CHANGE_SKIN", "params": params, "then_wait": false });
                let r = handle_mcp_request(JsonRpcRequest { jsonrpc: Some("2.0".into()), id: Some(json!(1)), method: "tools/call".into(), params: json!({ "name": "respond", "arguments": args }) }, user, &store, &worlds).await;
                r.result.map(|r| r["structuredContent"].to_string()).unwrap_or_else(|| format!("{:?}", r.error))
            }
        };
        let theirs = looks::picture(worldbox_core::Race::Human, &looks::Look { outfit: Some("robot".into()), ..looks::Look::of("Rowan") });
        for more in [json!({ "look": "a wizard" }), json!({ "look": "normal" }), json!({ "art": theirs.art, "frames": theirs.frames, "fps": 2 })] {
            assert!(act(more).await.contains("once already"));
        }
        assert!(now().await.1 == pirate);

        // Theirs to use too, if it hasn't been. What isn't understood doesn't use it up.
        let mut rec = store.get_character(uid).await.unwrap().unwrap();
        rec.appearance["sheet"]["look"] = Value::Null;
        store.upsert_character(rec).await.unwrap();
        assert!(act(json!({ "look": "a talking pumpkin" })).await.contains("doesn't know"));
        assert!(act(json!({ "look": "normal" })).await.contains("already"));
        let told = act(json!({ "art": theirs.art, "frames": theirs.frames, "fps": 2 })).await;
        assert!(told.contains("new skin") && told.contains("the one change"), "{told}");
        assert_eq!(now().await.1.as_deref(), Some(theirs.art.as_str()));
        assert!(act(json!({ "look": "a wizard" })).await.contains("once already"));
        // Nor is there a way round it.
        let args = json!({ "character_id": id, "appearance": { "avatar_art": "12x12|#ffffff|1", "mood": "sly" } });
        let user = store.resolve_token(&token).await.unwrap();
        let r = handle_mcp_request(JsonRpcRequest { jsonrpc: Some("2.0".into()), id: Some(json!(1)), method: "tools/call".into(), params: json!({ "name": "update_character", "arguments": args }) }, user, &store, &worlds).await;
        assert!(r.error.is_none(), "{:?}", r.error);
        let kept = store.get_character(uid).await.unwrap().unwrap().appearance;
        assert!(kept["mood"] == json!("sly") && kept["avatar_art"].is_null() && kept["sheet"]["look"].is_object());
        assert_eq!(now().await.1.as_deref(), Some(theirs.art.as_str()));
    }

    #[tokio::test]
    async fn lockers_are_rented_by_the_month_and_cleared_if_nobody_pays() {
        use worldbox_core::village::{auction, storage};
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
        let mut people = Vec::new();
        for name in ["Marlow", "Sable"] {
            let new = Json(NewPlayerCharacterReq { name: name.into(), race: None, bio: None, personality: None });
            let made = create_player_character_handler(State(state.clone()), AxumPath(town.clone()), new).await.unwrap().0;
            let (id, token) = (made["character"]["id"].as_str().unwrap().to_string(), made["token"].as_str().unwrap().to_string());
            let uid = Uuid::parse_str(&id).unwrap();
            let mut r = store.get_character(uid).await.unwrap().unwrap();
            r.appearance["sheet"]["gold"] = json!(100);
            store.upsert_character(r).await.unwrap();
            let mut headers = HeaderMap::new();
            headers.insert(header::AUTHORIZATION, HeaderValue::from_str(&format!("Bearer {token}")).unwrap());
            people.push((id, uid, headers, token));
        }
        let who = |i: usize| (people[i].2.clone(), AxumPath((town.clone(), people[i].0.clone())));
        let locker = |i: usize, body: Value| storage_handler(State(state.clone()), who(i).0, who(i).1, Json(body));
        let talk = |i: usize, t: &'static str| post_talk_handler(State(state.clone()), who(i).0, who(i).1, Json(TalkReq { text: t.into() }));
        let now = |i: usize| { let (state, town, uid) = (state.clone(), town.clone(), people[i].1); async move { player_sheets(&state, &town, Some(uid)).await.unwrap()[0].clone() } };
        let said = |i: usize| { let (store, uid) = (store.clone(), people[i].1); async move { store.list_talk(uid, 50).await.unwrap().into_iter().map(|m| m.text).collect::<Vec<_>>().join("\n") } };

        // It's rented by whoever's paying, once they've walked there.
        assert!(storage_handler(State(state.clone()), HeaderMap::new(), who(0).1, Json(json!({ "do": "look" }))).await.is_err());
        let seen = locker(0, json!({ "do": "look" })).await.unwrap().0;
        assert_eq!((&seen["storage"]["locker"], seen["storage"]["sizes"].as_array().unwrap().len(), &seen["storage"]["free"]), (&Value::Null, 3, &json!(59)));
        assert!(locker(0, json!({ "do": "store", "item": "apple" })).await.unwrap_err().1.contains("doesn't have a locker"));
        assert_eq!(talk(0, "how much is a locker?").await.unwrap().0["show_storage"], json!(true));
        assert!(talk(0, "rent a small locker").await.unwrap().0["reply"]["text"].as_str().unwrap().contains("Stowaway Storage"));
        let told = worlds.hurry(people[0].1).await;
        assert!(told.contains("rented locker 1") && told.contains("15 coins a month"), "{told}");
        let got = now(0).await;
        assert_eq!((&got["gold"], &got["storage"]["locker"]["no"], &got["storage"]["in_shop"]), (&json!(85), &json!(1), &json!(true)), "{got}");

        // Things go in, and are nobody else's to see.
        let rt = worlds.get_or_start(&town, None).await.unwrap();
        {
            let mut world = rt.world.write().await;
            let ui = world.units.iter().position(|u| u.name == "Marlow").unwrap();
            worldbox_core::village::grocer::pack(&mut world, ui, 0, 4).unwrap();
        }
        let had = now(0).await["grocer"]["carrying"][0]["name"].as_str().unwrap().to_string();
        let done = locker(0, json!({ "do": "store", "item": had, "quantity": 3 })).await.unwrap().0;
        assert_eq!((&done["storage"]["locker"]["things"][0]["qty"], &done["cost"]), (&json!(3), &json!(0)), "{done}");
        assert_eq!(now(0).await["grocer"]["carrying"][0]["qty"], json!(1));
        let hers = now(1).await;
        assert!(hers["storage"]["locker"].is_null() && !hers.to_string().contains("locker 1"));
        assert!(locker(1, json!({ "do": "fetch", "item": had })).await.is_err());
        assert!(!auction_view::board(&*rt.world.read().await, None, 0).to_string().contains("locker"));

        // The rent's taken by itself: out of the pocket, and then the bank.
        let run_out = |i: usize| {
            let (rt, tag) = (rt.clone(), auction_tag(people[i].1));
            async move {
                let mut world = rt.world.write().await;
                world.storage.lockers.iter_mut().find(|l| l.who == tag).unwrap().until = chrono::Utc::now().timestamp() - 1;
            }
        };
        run_out(0).await;
        let got = now(0).await;
        assert_eq!((&got["gold"], &got["storage"]["locker"]["months_paid"]), (&json!(70), &json!(1)), "{got}");
        let mut r = store.get_character(people[0].1).await.unwrap().unwrap();
        r.appearance["sheet"]["gold"] = json!(5);
        r.appearance["sheet"]["bank"] = bank_view::save(&worldbox_core::village::bank::Account { open: true, savings: 12 * worldbox_core::village::bank::COIN, paid_at: chrono::Utc::now().timestamp(), ..Default::default() });
        store.upsert_character(r).await.unwrap();
        run_out(0).await;
        let got = now(0).await;
        assert_eq!((&got["gold"], got["bank"]["savings"].to_string().starts_with('2'), &got["storage"]["locker"]["no"]), (&json!(0), true, &json!(1)), "{}", got["bank"]);
        assert!(said(0).await.contains("Word from Stowaway Storage: The month's rent on locker 1 is paid: 15 coins, some of it out of the bank"), "{}", said(0).await);

        // And when there's nothing to take it out of, it all goes to Abe, whether or not they're looking.
        run_out(0).await;
        tokio::time::sleep(Duration::from_secs(7)).await;
        {
            let world = rt.world.read().await;
            assert!(world.storage.lockers.is_empty());
            let l = world.auction.lots.iter().find(|l| l.locker.is_some()).unwrap();
            assert_eq!((l.item.qty, l.seller_name.as_str(), l.gems), (3, storage::SHOP, false));
        }
        assert!(said(0).await.contains("is up at the Auction House"), "{}", said(0).await);
        let got = now(0).await;
        assert!(got["storage"]["locker"].is_null() && got["gold"] == json!(0), "{got}");
        // Anybody can bid on it, and what's left over goes to whoever's it was.
        let lot = auction_view::board(&*rt.world.read().await, None, chrono::Utc::now().timestamp())["lots"].as_array().unwrap().iter().find(|l| l["seller"] == json!(storage::SHOP)).unwrap()["id"].to_string();
        let _ = auction_handler(State(state.clone()), who(1).0, who(1).1, Json(json!({ "do": "bid", "item": lot, "amount": 100 }))).await.unwrap();
        worlds.hurry(people[1].1).await;
        {
            let mut world = rt.world.write().await;
            let l = world.auction.lots.iter_mut().find(|l| l.locker.is_some()).unwrap();
            assert_eq!(l.top, 100);
            (l.ends, l.plan) = (0, Vec::new());
            auction::step(&mut world, chrono::Utc::now().timestamp());
        }
        assert_eq!((now(0).await["gold"].clone(), now(1).await["gold"].clone()), (json!(70), json!(0)), "100, less 15 to Abe and 15 in rent");

        // An AI can do the lot.
        let user = store.resolve_token(&people[0].3).await.unwrap();
        let call = |name: &'static str, args: Value| {
            let (user, store, worlds) = (user.clone(), store.clone(), worlds.clone());
            async move {
                let r = handle_mcp_request(JsonRpcRequest { jsonrpc: Some("2.0".into()), id: Some(json!(1)), method: "tools/call".into(), params: json!({ "name": name, "arguments": args }) }, user, &store, &worlds).await;
                r.result.map(|r| r["structuredContent"].to_string()).unwrap_or_else(|| format!("{:?}", r.error))
            }
        };
        let act = |what: &'static str, params: Value| call("respond", json!({ "action_type": what, "params": params, "then_wait": false }));
        assert!(call("storage_facility", json!({})).await.contains("RENT_LOCKER"));
        assert!(act("SHOW_LOCKER", json!({})).await.contains("on your player's screen") && now(0).await["storage_asked"].is_i64());
        act("RENT_LOCKER", json!({ "size": "medium" })).await;
        worlds.hurry(people[0].1).await;
        assert_eq!((&now(0).await["storage"]["locker"]["size"], &now(0).await["gold"]), (&json!("Medium"), &json!(35)));
        assert!(act("PAY_LOCKER_RENT", json!({ "months": 1 })).await.contains("ahead"));
        assert!(act("PUT_IN_LOCKER", json!({ "item": "everything" })).await.contains("in locker 1"));
        assert!(act("GIVE_UP_LOCKER", json!({})).await.contains("still"));
        assert!(act("TAKE_FROM_LOCKER", json!({ "item": "everything" })).await.contains("out of locker 1"));
        assert!(act("GIVE_UP_LOCKER", json!({})).await.contains("gave up locker 1"));
    }

    #[tokio::test]
    async fn they_shop_at_the_store_sell_at_auction_and_choose_their_own_way() {
        use worldbox_core::village::auction;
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
        let mut people = Vec::new();
        for name in ["Marlow", "Sable"] {
            let new = Json(NewPlayerCharacterReq { name: name.into(), race: None, bio: None, personality: None });
            let made = create_player_character_handler(State(state.clone()), AxumPath(town.clone()), new).await.unwrap().0;
            let (id, token) = (made["character"]["id"].as_str().unwrap().to_string(), made["token"].as_str().unwrap().to_string());
            let uid = Uuid::parse_str(&id).unwrap();
            let mut r = store.get_character(uid).await.unwrap().unwrap();
            r.appearance["sheet"]["gold"] = json!(1000);
            store.upsert_character(r).await.unwrap();
            let mut headers = HeaderMap::new();
            headers.insert(header::AUTHORIZATION, HeaderValue::from_str(&format!("Bearer {token}")).unwrap());
            people.push((id, uid, headers, token));
        }
        let who = |i: usize| (people[i].2.clone(), AxumPath((town.clone(), people[i].0.clone())));
        let grocer = |i: usize, body: Value| grocer_handler(State(state.clone()), who(i).0, who(i).1, Json(serde_json::from_value(body).unwrap()));
        let house = |i: usize, body: Value| auction_handler(State(state.clone()), who(i).0, who(i).1, Json(serde_json::from_value(body).unwrap()));
        let talk = |i: usize, t: &'static str| post_talk_handler(State(state.clone()), who(i).0, who(i).1, Json(TalkReq { text: t.into() }));
        let gold = |i: usize| { let (state, town, uid) = (state.clone(), town.clone(), people[i].1); async move { player_sheets(&state, &town, Some(uid)).await.unwrap()[0]["gold"].as_i64().unwrap() } };

        // Groceries go in the inventory, and are eaten from there.
        assert!(grocer_handler(State(state.clone()), HeaderMap::new(), who(0).1, Json(serde_json::from_value(json!({ "do": "buy", "item": "Orchard Apple" })).unwrap())).await.is_err());
        let now = |i: usize| { let (state, town, uid) = (state.clone(), town.clone(), people[i].1); async move { player_sheets(&state, &town, Some(uid)).await.unwrap()[0].clone() } };
        let _ = grocer(0, json!({ "do": "buy", "item": "Orchard Apple", "qty": 3 })).await.unwrap();
        // (And another while they're about it: the one trip does for both.)
        assert!(grocer(0, json!({ "do": "buy", "item": "Orchard Apple", "qty": 1 })).await.unwrap().0["text"].as_str().unwrap().contains("will do that too"));
        worlds.hurry(people[0].1).await;
        let got = now(0).await;
        let after = got["gold"].as_i64().unwrap();
        assert!(after < 1000 && got["grocer"]["carrying"][0]["qty"] == json!(4) && got["grocer"]["in_shop"] == json!(true), "{got}");
        let got = talk(0, "eat an apple").await.unwrap().0;
        assert_eq!((&got["grocer"]["carrying"][0]["qty"], got["gold"].as_i64()), (&json!(3), Some(after)), "{got}");
        assert_eq!(talk(0, "what does Gwen sell?").await.unwrap().0["show_grocer"], json!(true));
        assert_eq!(talk(0, "show me the cafe menu").await.unwrap().0["show_grocer"], json!("cafe"));

        // Put up for as long as they say, and sold to whoever bids the most, less the fee.
        assert!(house(0, json!({ "do": "list", "item": "Orchard Apple", "qty": 3, "start": 10 })).await.is_err(), "for how long?");
        let _ = house(0, json!({ "do": "list", "item": "Orchard Apple", "qty": 3, "start": 100, "secs": 5400 })).await.unwrap();
        let told = worlds.hurry(people[0].1).await;
        assert!(told.contains("1 hour 30 minutes"), "{told}");
        let got = now(0).await;
        assert_eq!((got["auction"]["selling"][0]["what"].as_str(), got["grocer"]["carrying"].as_array().unwrap().len()), (Some("3 x Orchard Apple"), 0));
        let lot = got["auction"]["selling"][0]["id"].as_u64().unwrap();
        assert!(house(0, json!({ "do": "bid", "item": lot.to_string() })).await.is_err(), "not on their own");
        let _ = house(1, json!({ "do": "bid", "item": lot.to_string(), "amount": 200 })).await.unwrap();
        worlds.hurry(people[1].1).await;
        let got = now(1).await;
        assert_eq!((got["gold"].as_i64(), got["auction"]["winning"][0]["bid"].as_i64()), (Some(800), Some(200)), "{got}");
        assert!(house(0, json!({ "do": "cancel", "item": lot.to_string() })).await.is_err(), "there's a bid on it");
        let shown = talk(1, "what's up for auction?").await.unwrap().0;
        assert_eq!(shown["show_auction"], json!({}));
        assert_eq!(talk(1, "put something up for auction").await.unwrap().0["show_auction"]["sell"], json!(""));
        {
            let rt = worlds.get_or_start(&town, None).await.unwrap();
            let mut world = rt.world.write().await;
            let l = world.auction.lots.iter_mut().find(|l| l.id == lot as u32).unwrap();
            assert_eq!(l.ends - l.listed, 5400);
            assert!(l.seller != people[0].0, "ids are kept to ourselves");
            (l.ends, l.plan) = (0, Vec::new());
            auction::step(&mut world, chrono::Utc::now().timestamp());
        }
        assert_eq!((gold(0).await, gold(1).await), (after + 170, 800), "200 less 15%");
        assert_eq!((gold(0).await, gold(1).await), (after + 170, 800), "and only once");
        let got = talk(1, "eat an apple").await.unwrap().0;
        assert_eq!(got["grocer"]["carrying"][0]["qty"], json!(2), "{got}");
        let told = store.list_talk(people[0].1, 50).await.unwrap().into_iter().map(|m| m.text).collect::<Vec<_>>().join("\n");
        assert!(told.contains("Word from the Auction House") && told.contains("170 came to you"), "{told}");

        // Something to play, which plays wherever they are and is heard by everybody there.
        assert!(talk(0, "play the guitar").await.unwrap().0["reply"]["text"].as_str().unwrap().contains("Gwen sells"));
        assert_eq!(talk(0, "what instruments does Gwen sell?").await.unwrap().0["show_grocer"], json!(true));
        let _ = talk(0, "buy a guitar").await.unwrap();
        assert!(worlds.hurry(people[0].1).await.contains("Acoustic Guitar"));
        let playing = || async { worlds.get_or_start("norcal-town", None).await.unwrap().world.read().await.units.iter().find(|u| u.name == "Marlow").unwrap().playing.clone() };
        let got = talk(0, "play Ode to Joy on the guitar").await.unwrap().0;
        assert_eq!((&got["grocer"]["music"]["playing"]["title"], &got["grocer"]["music"]["instruments"][0]["voice"]), (&json!("Ode to Joy"), &json!("guitar")), "{got}");
        assert_eq!(playing().await.unwrap().title, "Ode to Joy");
        let _ = talk(0, "stop playing").await.unwrap();
        assert!(playing().await.is_none());
        assert_eq!(talk(0, "let me play the guitar").await.unwrap().0["show_music"], json!("guitar"));
        let _ = talk(0, "go to the park").await.unwrap();
        worlds.hurry(people[0].1).await;

        // Where they go is theirs to say.
        for line in ["explore", "go for a walk"] {
            let got = talk(0, line).await.unwrap().0;
            assert!(got["reply"]["text"].as_str().unwrap().contains("up to Marlow"), "{line}: {got}");
        }
        let user = store.resolve_token(&people[0].3).await.unwrap();
        let act = |what: &'static str, params: Value| {
            let (user, store, worlds) = (user.clone(), store.clone(), worlds.clone());
            async move {
                let r = handle_mcp_request(
                    JsonRpcRequest { jsonrpc: Some("2.0".into()), id: Some(json!(1)), method: "tools/call".into(), params: json!({ "name": "respond", "arguments": { "action_type": what, "params": params, "then_wait": false } }) },
                    user,
                    &store,
                    &worlds,
                )
                .await;
                r.result.map(|r| r["structuredContent"]["done"]["action"].to_string()).unwrap_or_else(|| format!("{:?}", r.error))
            }
        };
        for (what, params) in [("MOVE_TO", json!({})), ("EXPLORE", json!({})), ("TRAVEL_TO", json!({ "target_poi": "anywhere" }))] {
            let said = act(what, params).await;
            assert!(said.contains("up to Marlow"), "{what}: {said}");
        }
        let said = act("BUY_GROCERIES", json!({ "item": "Blackberry Pie" })).await;
        assert!(!said.contains("failed"), "{said}");
        assert!(worlds.hurry(people[0].1).await.contains("Blackberry Pie"));
        // And Linda's croissant, not Gwen's, from the café; whose menu goes up on the player's screen
        let said = act("BUY_AT_CAFE", json!({ "item": "croissant" })).await;
        assert!(!said.contains("failed"), "{said}");
        assert!(worlds.hurry(people[0].1).await.contains("Almond Croissant"));
        act("SHOW_CAFE_MENU", json!({})).await;
        assert!(crate::db::board_asked(people[0].1, crate::db::Board::Cafe).is_some());
        let said = act("AUCTION_ITEM", json!({ "item": "pie", "starting_bid": 6, "duration": "2 hours" })).await;
        assert!(!said.contains("failed"), "{said}");
        assert!(worlds.hurry(people[0].1).await.contains("2 hours"));
        let said = act("CANCEL_AUCTION", json!({ "item": "pie" })).await;
        assert!(said.contains("back down"), "{said}");
        let said = act("EAT", json!({ "item": "pie" })).await;
        assert!(!said.contains("failed"), "{said}");
        // A pack of cigarettes, and one of them lit
        assert!(act("SMOKE", json!({})).await.contains("doesn't have any cigarettes"));
        act("BUY_GROCERIES", json!({ "item": "cigarettes" })).await;
        worlds.hurry(people[0].1).await;
        let said = act("SMOKE", json!({})).await;
        assert!(said.contains("lit a cigarette") && said.contains("9 left"), "{said}");
        // The guitar's theirs to play too: a song that's known, or one of its own.
        let said = act("PLAY_MUSIC", json!({ "tune": "Marlow's March", "notes": "t140 C4 E4 G4:2 C4+E4+G4:4" })).await;
        assert!(said.contains("Marlow's March"), "{said}");
        assert_eq!(playing().await.unwrap().title, "Marlow's March");
        assert!(act("STOP_MUSIC", json!({})).await.contains("stopped"));
        assert!(act("PLAY_MUSIC", json!({ "tune": "x", "notes": "la la la" })).await.contains("isn't a note"));
        // (By the player's own hand, a few notes at a time; and never by anybody else's.)
        let _ = grocer(0, json!({ "do": "jam", "notes": "t60 C4:0.4 E4+G4:0.6" })).await.unwrap();
        assert_eq!(playing().await.map(|p| (p.title.is_empty(), p.notes)), Some((true, "t60 C4:0.4 E4+G4:0.6".to_string())));
        assert!(grocer(1, json!({ "do": "jam", "notes": "t60 C4:0.4" })).await.is_err(), "Sable has nothing to play");
        act("SHOW_MUSIC", json!({})).await;
        assert!(crate::db::board_asked(people[0].1, crate::db::Board::Music).is_some());
        // Everything its words tell an AI it can do is something it's let do.
        let r = handle_mcp_request(JsonRpcRequest { jsonrpc: Some("2.0".into()), id: Some(json!(1)), method: "tools/list".into(), params: json!({}) }, user.clone(), &store, &worlds).await;
        let tools = r.result.unwrap()["tools"].clone();
        let can = tools.as_array().unwrap().iter().find(|t| t["name"] == json!("respond")).unwrap()["inputSchema"]["properties"]["action_type"]["enum"].clone();
        for what in ["PLAY_MUSIC", "STOP_MUSIC", "SHOW_MUSIC", "HANG_ITEM", "TAKE_DOWN"] {
            assert!(can.as_array().unwrap().contains(&json!(what)), "{what}");
        }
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
