use std::path::Path;

use serde::{Deserialize, Serialize};
use tauri::AppHandle;

use crate::library;

const NOTES_FILE: &str = "glossary_notes.json";

#[derive(Serialize, Deserialize, Clone, PartialEq, Debug)]
#[serde(rename_all = "camelCase")]
pub struct BookNote {
    pub id: String,
    pub term: String,
    #[serde(default)]
    pub reading: String,
    pub comment: String,
    pub created_at: i64,
    pub updated_at: i64,
}

pub fn load(root: &Path) -> Vec<BookNote> {
    let mut notes: Vec<BookNote> = library::read_json(&root.join(NOTES_FILE)).unwrap_or_default();
    notes.sort_by(|a, b| b.updated_at.cmp(&a.updated_at));
    notes
}

pub fn save(notes: &[BookNote], root: &Path) -> Result<(), String> {
    library::write_book_json(&root.join(NOTES_FILE), &notes)
}

#[tauri::command]
pub fn load_book_notes(app: AppHandle, id: String) -> Vec<BookNote> {
    library::book_dir(&app, &id)
        .map(|root| load(&root))
        .unwrap_or_default()
}

#[tauri::command]
pub fn save_book_notes(app: AppHandle, id: String, notes: Vec<BookNote>) -> Result<(), String> {
    let root = library::book_dir(&app, &id).ok_or_else(|| format!("Book {id} was not found"))?;
    save(&notes, &root)
}
