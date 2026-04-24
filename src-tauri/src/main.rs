use std::{collections::HashMap, fs, path::Path};

use parking_lot::Mutex;
use rhwp::DocumentCore;
use serde::Serialize;
use tauri::State;
use uuid::Uuid;

struct AppState {
    docs: Mutex<HashMap<String, DocumentCore>>,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct OpenDocumentResponse {
    doc_id: String,
    page_count: u32,
    document_info: String,
}

#[derive(thiserror::Error, Debug)]
enum AppError {
    #[error("io error: {0}")]
    Io(#[from] std::io::Error),
    #[error("parse error: {0}")]
    Parse(String),
    #[error("render error: {0}")]
    Render(String),
    #[error("document not found: {0}")]
    NotFound(String),
}

impl serde::Serialize for AppError {
    fn serialize<S>(&self, serializer: S) -> Result<S::Ok, S::Error>
    where
        S: serde::ser::Serializer,
    {
        serializer.serialize_str(self.to_string().as_ref())
    }
}

#[tauri::command]
fn open_document(path: String, state: State<AppState>) -> Result<OpenDocumentResponse, AppError> {
    let bytes = fs::read(&path)?;
    let core = DocumentCore::from_bytes(&bytes).map_err(|e| AppError::Parse(e.to_string()))?;
    let page_count = core.page_count();
    let document_info = core.get_document_info();

    let doc_id = Uuid::new_v4().to_string();
    state.docs.lock().insert(doc_id.clone(), core);

    Ok(OpenDocumentResponse {
        doc_id,
        page_count,
        document_info,
    })
}

#[tauri::command]
fn render_page_svg(
    doc_id: String,
    page_num: u32,
    state: State<AppState>,
) -> Result<String, AppError> {
    let docs = state.docs.lock();
    let doc = docs
        .get(&doc_id)
        .ok_or_else(|| AppError::NotFound(doc_id.clone()))?;
    doc.render_page_svg_native(page_num)
        .map_err(|e| AppError::Render(e.to_string()))
}

#[tauri::command]
fn insert_text(
    doc_id: String,
    section_idx: usize,
    paragraph_idx: usize,
    char_offset: usize,
    text: String,
    state: State<AppState>,
) -> Result<(), AppError> {
    let mut docs = state.docs.lock();
    let doc = docs
        .get_mut(&doc_id)
        .ok_or_else(|| AppError::NotFound(doc_id.clone()))?;
    doc.insert_text_native(section_idx, paragraph_idx, char_offset, &text)
        .map_err(|e| AppError::Render(e.to_string()))?;
    Ok(())
}

#[tauri::command]
fn save_document_hwp(doc_id: String, path: String, state: State<AppState>) -> Result<(), AppError> {
    let mut docs = state.docs.lock();
    let doc = docs
        .get_mut(&doc_id)
        .ok_or_else(|| AppError::NotFound(doc_id.clone()))?;
    let bytes = doc
        .export_hwp_with_adapter()
        .map_err(|e| AppError::Render(e.to_string()))?;
    fs::write(path, bytes)?;
    Ok(())
}

#[tauri::command]
fn save_document_hwpx(
    doc_id: String,
    path: String,
    state: State<AppState>,
) -> Result<(), AppError> {
    let docs = state.docs.lock();
    let doc = docs
        .get(&doc_id)
        .ok_or_else(|| AppError::NotFound(doc_id.clone()))?;
    let bytes = doc
        .export_hwpx_native()
        .map_err(|e| AppError::Render(e.to_string()))?;
    fs::write(path, bytes)?;
    Ok(())
}

#[tauri::command]
fn export_all_pages_svg(
    doc_id: String,
    out_dir: String,
    state: State<AppState>,
) -> Result<Vec<String>, AppError> {
    let docs = state.docs.lock();
    let doc = docs
        .get(&doc_id)
        .ok_or_else(|| AppError::NotFound(doc_id.clone()))?;
    fs::create_dir_all(&out_dir)?;

    let mut output_files = Vec::new();
    for page_idx in 0..doc.page_count() {
        let svg = doc
            .render_page_svg_native(page_idx)
            .map_err(|e| AppError::Render(e.to_string()))?;
        let out_path = Path::new(&out_dir).join(format!("page-{:04}.svg", page_idx + 1));
        fs::write(&out_path, svg)?;
        output_files.push(out_path.display().to_string());
    }

    Ok(output_files)
}

fn main() {
    tauri::Builder::default()
        .plugin(tauri_plugin_dialog::init())
        .manage(AppState {
            docs: Mutex::new(HashMap::new()),
        })
        .invoke_handler(tauri::generate_handler![
            open_document,
            render_page_svg,
            insert_text,
            save_document_hwp,
            save_document_hwpx,
            export_all_pages_svg
        ])
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}
