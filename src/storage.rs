use crate::models::LmsState;
use crate::seed::{create_default_quizzes, create_default_state, ensure_default_accounts};
use js_sys::Uint8Array;
use wasm_bindgen::JsCast;
use web_sys::{Blob, BlobPropertyBag, HtmlAnchorElement, Url};

const STORAGE_KEY: &str = "sma_al_irsyad_lms_sosiologi_v1";
const SESSION_USER_KEY: &str = "sma_al_irsyad_lms_active_user_v1";

pub fn load_state() -> LmsState {
    if let Some(win) = web_sys::window() {
        if let Ok(Some(storage)) = win.local_storage() {
            if let Ok(Some(raw)) = storage.get_item(STORAGE_KEY) {
                if let Ok(mut parsed) = serde_json::from_str::<LmsState>(&raw) {
                    if parsed.accounts.is_empty() {
                        ensure_default_accounts(&mut parsed);
                    }
                    if parsed.quizzes.is_empty() && !parsed.classes.is_empty() {
                        parsed.quizzes = create_default_quizzes();
                    }
                    return parsed;
                }
            }
        }
    }
    create_default_state()
}

pub fn save_state(state: &LmsState) {
    if let Some(win) = web_sys::window() {
        if let Ok(Some(storage)) = win.local_storage() {
            if let Ok(json) = serde_json::to_string(state) {
                let _ = storage.set_item(STORAGE_KEY, &json);
            }
        }
    }
}

pub fn load_active_user_id() -> Option<String> {
    let win = web_sys::window()?;
    let storage = win.local_storage().ok()??;
    storage
        .get_item(SESSION_USER_KEY)
        .ok()?
        .filter(|s| !s.is_empty())
}

pub fn save_active_user_id(user_id: Option<&str>) {
    if let Some(win) = web_sys::window() {
        if let Ok(Some(storage)) = win.local_storage() {
            match user_id {
                Some(id) => {
                    let _ = storage.set_item(SESSION_USER_KEY, id);
                }
                None => {
                    let _ = storage.remove_item(SESSION_USER_KEY);
                }
            }
        }
    }
}

pub fn download_bytes(bytes: &[u8], filename: &str, mime_type: &str) -> Result<(), String> {
    let win = web_sys::window().ok_or("Window tidak tersedia")?;
    let doc = win.document().ok_or("Document tidak tersedia")?;

    let array = Uint8Array::new_with_length(bytes.len() as u32);
    array.copy_from(bytes);

    let parts = js_sys::Array::new();
    parts.push(&array.buffer());

    let props = BlobPropertyBag::new();
    props.set_type(mime_type);

    let blob = Blob::new_with_u8_array_sequence_and_options(&parts, &props)
        .map_err(|e| format!("Gagal membuat Blob: {:?}", e))?;

    let url = Url::create_object_url_with_blob(&blob)
        .map_err(|e| format!("Gagal membuat URL unduhan: {:?}", e))?;

    let elem = doc
        .create_element("a")
        .map_err(|e| format!("Gagal membuat elemen tautan: {:?}", e))?;
    let anchor: HtmlAnchorElement = elem
        .dyn_into()
        .map_err(|_| "Gagal konversi elemen ke anchor".to_string())?;

    anchor.set_href(&url);
    anchor.set_download(filename);
    anchor.set_attribute("style", "display:none").ok();

    if let Some(body) = doc.body() {
        let _ = body.append_child(&anchor);
        anchor.click();
        let _ = body.remove_child(&anchor);
    } else {
        anchor.click();
    }

    let _ = Url::revoke_object_url(&url);
    Ok(())
}
