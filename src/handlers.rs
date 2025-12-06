use actix_web::{get, post, put, delete, web, HttpResponse, Responder};
use crate::models::Note;
use crate::storage::AppState;

#[post("/notes")]
async fn create_note(state: web::Data<AppState>, note: web::Json<Note>) -> impl Responder {
    let mut data = state.notes.lock().unwrap();
    data.insert(note.id, note.into_inner());
    HttpResponse::Created().finish()
}

#[get("/notes")]
async fn get_notes(state: web::Data<AppState>) -> impl Responder {
    let data = state.notes.lock().unwrap();
    let list: Vec<Note> = data.values().cloned().collect();
    HttpResponse::Ok().json(list)
}

#[get("/notes/{id}")]
async fn get_note(state: web::Data<AppState>, id: web::Path<u64>) -> impl Responder {
    let data = state.notes.lock().unwrap();
    if let Some(note) = data.get(&id) {
        HttpResponse::Ok().json(note)
    } else {
        HttpResponse::NotFound().finish()
    }
}

#[put("/notes/{id}")]
async fn update_note(state: web::Data<AppState>, id: web::Path<u64>, note: web::Json<Note>) -> impl Responder {
    let mut data = state.notes.lock().unwrap();
    let key = id.into_inner();
    if data.contains_key(&key) {
        data.insert(key, note.into_inner());
        HttpResponse::Ok().finish()
    } else {
        HttpResponse::NotFound().finish()
    }
}

#[delete("/notes/{id}")]
async fn delete_note(state: web::Data<AppState>, id: web::Path<u64>) -> impl Responder {
    let mut data = state.notes.lock().unwrap();
    data.remove(&id.into_inner());
    HttpResponse::NoContent().finish()
}

pub fn config(cfg: &mut web::ServiceConfig) {
    cfg.service(create_note)
        .service(get_notes)
        .service(get_note)
        .service(update_note)
        .service(delete_note);
}
