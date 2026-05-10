// src-tauri/src/main.rs
use serde::{Serialize, Deserialize};
use reqwest::header::{USER_AGENT, REFERER, HeaderMap};
use std::collections::HashMap;
use std::path::PathBuf;
use tauri::Manager;

// ── Structs de la build ──────────────────────────────────────────────

#[derive(Serialize, Deserialize, Debug)]
struct DiabloBuild {
    name: String,
    class: String,
    items: Vec<ResolvedItem>,
    skills: Vec<String>,
}

#[derive(Serialize, Deserialize, Debug)]
struct ResolvedItem {
    slot: String,
    is_unique: bool,
    display_name: String,
    power_id: Option<String>,
}

// ── Structs del caché ────────────────────────────────────────────────

#[derive(Serialize, Deserialize, Debug, Default)]
struct GameDataCache {
    affixes: HashMap<u64, CachedAffix>,
    unique_items: HashMap<String, String>,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
struct CachedAffix {
    suffix: String,
    power: String,
}

// ── Structs para parsear data.min.json ──────────────────────────────

#[derive(Deserialize, Debug)]
struct RawGameData {
    affixes: HashMap<String, RawAffix>,
    items: HashMap<String, RawItem>,
}

#[derive(Deserialize, Debug)]
struct RawAffix {
    id: u64,
    suffix: Option<String>,
    power: Option<String>,
}

#[derive(Deserialize, Debug)]
struct RawItem {
    name: Option<String>,
}

// ── Structs para parsear el planner ─────────────────────────────────

#[derive(Deserialize, Debug)]
struct MaxrollResponse {
    name: String,
    class: String,
    data: String,
    search_metadata: SearchMetadata,
}

#[derive(Deserialize, Debug)]
struct SearchMetadata {
    skills: Vec<String>,
}

#[derive(Deserialize, Debug)]
struct PlannerData {
    items: HashMap<String, PlannerItem>,
}

#[derive(Deserialize, Debug)]
struct PlannerItem {
    id: String,
    aspects: Option<Vec<PlannerAspect>>,
}

#[derive(Deserialize, Debug)]
struct PlannerAspect {
    nid: u64,
}

// ── Helpers ──────────────────────────────────────────────────────────

fn cache_path(app: &tauri::AppHandle) -> PathBuf {
    app.path().app_data_dir()
        .unwrap_or_else(|_| PathBuf::from("."))
        .join("game_data_cache.json")
}

fn slot_from_item_id(id: &str) -> String {
    id.split('_').next().unwrap_or("Unknown").to_string()
}

fn is_unique(item_id: &str) -> bool {
    item_id.contains("_Unique_")
}

// ── Comando: actualizar caché desde data.min.json ────────────────────

#[tauri::command]
async fn update_game_cache(app: tauri::AppHandle, force: bool) -> Result<String, String> {
    let path = cache_path(&app);

    if path.exists() && !force {
        return Ok("Caché ya disponible.".to_string());
    }

    // Crear el directorio si no existe
    if let Some(parent) = path.parent() {
        std::fs::create_dir_all(parent)
            .map_err(|e| format!("Error creando directorio de caché: {}", e))?;
    }

    let mut headers = HeaderMap::new();
    headers.insert(
        USER_AGENT,
        "Mozilla/5.0 (Windows NT 10.0; Win64; x64) AppleWebKit/537.36 (KHTML, like Gecko) Chrome/148.0.0.0 Safari/537.36"
            .parse().unwrap(),
    );
    headers.insert(REFERER, "https://maxroll.gg/".parse().unwrap());

    let client = reqwest::Client::new();
    let res = client
        .get("https://assets-ng.maxroll.gg/d4-tools/game/data.min.json")
        .headers(headers)
        .send()
        .await
        .map_err(|e| format!("Error descargando game data: {}", e))?;

    let raw: RawGameData = res.json().await
        .map_err(|e| format!("Error parseando game data: {}", e))?;

    let mut cache = GameDataCache::default();

    for (_key, affix) in &raw.affixes {
        if let (Some(suffix), Some(power)) = (&affix.suffix, &affix.power) {
            if !suffix.is_empty() {
                cache.affixes.insert(affix.id, CachedAffix {
                    suffix: suffix.clone(),
                    power: power.clone(),
                });
            }
        }
    }

    for (key, item) in &raw.items {
        if key.contains("_Unique_") {
            if let Some(name) = &item.name {
                if !name.is_empty() {
                    cache.unique_items.insert(key.clone(), name.clone());
                }
            }
        }
    }

    let affix_count = cache.affixes.len();
    let unique_count = cache.unique_items.len();

    let cache_json = serde_json::to_string(&cache)
        .map_err(|e| format!("Error serializando caché: {}", e))?;

    std::fs::write(&path, cache_json)
        .map_err(|e| format!("Error guardando caché: {}", e))?;

    Ok(format!("Caché actualizado: {} aspectos, {} únicos", affix_count, unique_count))
}

// ── Comando: sincronizar build ────────────────────────────────────────

#[tauri::command]
async fn sync_diablo_build(url: String, app: tauri::AppHandle) -> Result<DiabloBuild, String> {
    let cache_json = std::fs::read_to_string(cache_path(&app))
        .map_err(|_| "Caché no encontrado. Esperá a que termine de inicializar.".to_string())?;
    let cache: GameDataCache = serde_json::from_str(&cache_json)
        .map_err(|e| format!("Error leyendo caché: {}", e))?;

    let id = extract_planner_id(&url)?;
    let api_url = format!("https://planners.maxroll.gg/profiles/load/d4/{}", id);

    let mut headers = HeaderMap::new();
    headers.insert(
        USER_AGENT,
        "Mozilla/5.0 (Windows NT 10.0; Win64; x64) AppleWebKit/537.36 (KHTML, like Gecko) Chrome/148.0.0.0 Safari/537.36"
            .parse().unwrap(),
    );
    headers.insert(REFERER, "https://maxroll.gg/".parse().unwrap());
    headers.insert(
        "origin".parse::<reqwest::header::HeaderName>().unwrap(),
        "https://maxroll.gg".parse().unwrap(),
    );

    let client = reqwest::Client::new();
    let res = client.get(&api_url).headers(headers).send().await
        .map_err(|e| format!("Error de red: {}", e))?;

    if !res.status().is_success() {
        return Err(format!("API devolvió status {}", res.status()));
    }

    let response: MaxrollResponse = res.json().await
        .map_err(|e| format!("Error parseando respuesta: {}", e))?;

    let planner_data: PlannerData = serde_json::from_str(&response.data)
        .map_err(|e| format!("Error parseando planner data: {}", e))?;

    let mut resolved_items: Vec<ResolvedItem> = Vec::new();

    for (_slot_num, item) in &planner_data.items {
        let slot = slot_from_item_id(&item.id);
        let unique = is_unique(&item.id);

        let display_name = if unique {
            cache.unique_items
                .get(&item.id)
                .cloned()
                .unwrap_or_else(|| item.id.clone())
        } else {
            item.aspects
                .as_ref()
                .and_then(|aspects| aspects.first())
                .and_then(|a| cache.affixes.get(&a.nid))
                .map(|a| a.suffix.clone())
                .unwrap_or_else(|| "Aspecto desconocido".to_string())
        };

        let power_id = if !unique {
            item.aspects
                .as_ref()
                .and_then(|aspects| aspects.first())
                .and_then(|a| cache.affixes.get(&a.nid))
                .map(|a| a.power.clone())
        } else {
            None
        };

        resolved_items.push(ResolvedItem {
            slot,
            is_unique: unique,
            display_name,
            power_id,
        });
    }

    resolved_items.sort_by(|a, b| a.slot.cmp(&b.slot));

    Ok(DiabloBuild {
        name: response.name,
        class: response.class,
        items: resolved_items,
        skills: response.search_metadata.skills,
    })
}

fn extract_planner_id(url: &str) -> Result<String, String> {
    let url = url.trim_end_matches('/');
    if url.contains("/planner/") {
        url.split("/planner/")
            .nth(1)
            .and_then(|s| s.split('/').next())
            .filter(|s| !s.is_empty())
            .map(|s| s.to_string())
            .ok_or_else(|| "No se encontró el ID en la URL".into())
    } else {
        url.split('/').last()
            .filter(|s| !s.is_empty())
            .map(|s| s.to_string())
            .ok_or_else(|| "URL inválida".into())
    }
}

fn main() {
    tauri::Builder::default()
        .invoke_handler(tauri::generate_handler![
            sync_diablo_build,
            update_game_cache
        ])
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}