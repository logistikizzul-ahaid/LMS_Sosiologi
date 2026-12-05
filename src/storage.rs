use crate::models::LmsState;
use crate::seed::create_default_state;
use js_sys::Uint8Array;
use wasm_bindgen::JsCast;
use web_sys::{Blob, BlobPropertyBag, HtmlAnchorElement, Url};

const STORAGE_KEY: &str = "sma_al_irsyad_lms_sosiologi_v1";

pub fn load_state() -> LmsState {
    if let Some(win) = web_sys::window() {
        if let Ok(Some(storage)) = win.local_storage() {
            if let Ok(Some(raw)) = storage.get_item(STORAGE_KEY) {
                if let Ok(parsed) = serde_json::from_str::<LmsState>(&raw) {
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
