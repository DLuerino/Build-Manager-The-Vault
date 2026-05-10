// src-tauri/src/main.rs
use serde::{Serialize, Deserialize};
use scraper::{Html, Selector};
use reqwest::header::{USER_AGENT, ACCEPT_LANGUAGE};

#[derive(Serialize, Deserialize)]
struct DiabloBuild {
    name: String,
    tier: String,
    items: Vec<String>,
}

#[tauri::command]
async fn sync_diablo_build(url: String) -> Result<DiabloBuild, String> {
    let client = reqwest::Client::new();
    let res = client
        .get(&url)
        .header(USER_AGENT, "Mozilla/5.0 (Windows NT 10.0; Win64; x64) AppleWebKit/537.36 (KHTML, like Gecko) Chrome/122.0.0.0 Safari/537.36")
        .header(ACCEPT_LANGUAGE, "en-US,en;q=0.9")
        .send()
        .await
        .map_err(|e| format!("Error de red: {}", e))?;

    let html_content = res.text().await.map_err(|e| format!("Error al leer body: {}", e))?;
    let document = Html::parse_document(&html_content);

    // Selector 1: Basado en la estructura de cartas de items (más genérico)
    let card_selector = Selector::parse("div[class*='m-'] h4, span[class*='m-']").unwrap();
    
    let mut extracted_items = Vec::new();

    for element in document.select(&card_selector) {
        let text = element.text().collect::<Vec<_>>().join(" ").trim().to_string();
        
        // Filtro simple: Si parece un item de D4 (no está vacío y no es muy largo)
        if !text.is_empty() && text.len() > 3 && text.len() < 50 {
            // Evitamos duplicados y textos basura como "Tier" o "Build"
            if !extracted_items.contains(&text) && !text.contains("Build") {
                extracted_items.push(text);
            }
        }
    }

    if extracted_items.is_empty() {
        return Err("SCRAPING_FAILED_NO_ITEMS_FOUND".into());
    }

    extracted_items.truncate(8);

    Ok(DiabloBuild {
        name: "Build de Santuario Extraída".into(),
        tier: "S-Tier".into(),
        items: extracted_items,
    })
}

fn main() {
    tauri::Builder::default()
        .invoke_handler(tauri::generate_handler![sync_diablo_build])
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}