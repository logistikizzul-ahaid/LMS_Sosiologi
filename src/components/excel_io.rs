use crate::excel::{
    export_report_xlsx, generate_template_xlsx, import_excel_or_csv, ImportReport,
};
use crate::models::LmsState;
use crate::storage::download_bytes;
use js_sys::Uint8Array;
use leptos::prelude::*;
use wasm_bindgen::JsCast;
use wasm_bindgen_futures::JsFuture;
use web_sys::HtmlInputElement;

#[component]
pub fn ExcelIoView(state: RwSignal<LmsState>, notify: Callback<String>) -> impl IntoView {
    let fallback_class = RwSignal::new(
        state
            .get_untracked()
            .classes
            .first()
            .map(|c| c.id.clone())
            .unwrap_or_default(),
    );
    let export_class = RwSignal::new("ALL".to_string());
    let last_report = RwSignal::new(Option::<ImportReport>::None);
    let error_msg = RwSignal::new(Option::<String>::None);

    let on_download_template = move |_| {
        match generate_template_xlsx() {
            Ok(bytes) => {
                match download_bytes(
                    &bytes,
                    "Template_Import_LMS_Sosiologi_Al_Irsyad.xlsx",
                    "application/vnd.openxmlformats-officedocument.spreadsheetml.sheet",
                ) {
                    Ok(_) => notify.run("Template Excel (.xlsx) berhasil diunduh.".to_string()),
                    Err(e) => notify.run(e),
                }
            }
            Err(e) => notify.run(format!("Gagal membuat template: {}", e)),
        }
    };

    let on_export_report = move |_| {
        let fc = export_class.get();
        let arg = if fc == "ALL" { None } else { Some(fc) };
        match export_report_xlsx(&state.get(), arg.as_deref()) {
            Ok(bytes) => {
                match download_bytes(
                    &bytes,
                    "Laporan_LMS_Sosiologi_SMA_Al_Irsyad.xlsx",
                    "application/vnd.openxmlformats-officedocument.spreadsheetml.sheet",
                ) {
                    Ok(_) => notify.run("Laporan Excel (.xlsx) 4 sheet berhasil diunduh.".to_string()),
                    Err(e) => notify.run(e),
                }
            }
            Err(e) => notify.run(format!("Gagal export Excel: {}", e)),
        }
    };

    let on_upload_excel = move |ev: web_sys::Event| {
        let Some(target) = ev.target() else { return };
        let Ok(input) = target.dyn_into::<HtmlInputElement>() else {
            return;
        };
        let Some(files) = input.files() else { return };
        let Some(file) = files.get(0) else { return };

        let fname = file.name();
        let fb_class = fallback_class.get();
        error_msg.set(None);

        wasm_bindgen_futures::spawn_local(async move {
            let promise = file.array_buffer();
            match JsFuture::from(promise).await {
                Ok(buf) => {
                    let bytes = Uint8Array::new(&buf).to_vec();
                    let mut result_report = None;
                    let mut result_err = None;
                    state.update(|st| {
                        match import_excel_or_csv(st, &fname, &bytes, &fb_class) {
                            Ok(rep) => result_report = Some(rep),
                            Err(e) => result_err = Some(e),
                        }
                    });
                    if let Some(rep) = result_report {
                        notify.run(format!(
                            "Import '{}' selesai: +{} siswa baru, {} diperbarui.",
                            fname, rep.siswa_ditambah, rep.siswa_diperbarui
                        ));
                        last_report.set(Some(rep));
                    } else if let Some(err) = result_err {
                        error_msg.set(Some(err.clone()));
                        notify.run(err);
                    }
                }
                Err(e) => {
                    let msg = format!("Gagal membaca file: {:?}", e);
                    error_msg.set(Some(msg.clone()));
                    notify.run(msg);
                }
            }
        });
    };

    let on_export_json = move |_| {
        match serde_json::to_string_pretty(&state.get()) {
            Ok(json) => {
                match download_bytes(
                    json.as_bytes(),
                    "Backup_LMS_Sosiologi_Al_Irsyad.json",
                    "application/json",
                ) {
                    Ok(_) => notify.run("Backup JSON berhasil diunduh.".to_string()),
                    Err(e) => notify.run(e),
                }
            }
            Err(e) => notify.run(format!("Gagal membuat backup JSON: {}", e)),
        }
    };

    let on_import_json = move |ev: web_sys::Event| {
        let Some(target) = ev.target() else { return };
        let Ok(input) = target.dyn_into::<HtmlInputElement>() else {
            return;
        };
        let Some(files) = input.files() else { return };
        let Some(file) = files.get(0) else { return };

        wasm_bindgen_futures::spawn_local(async move {
            if let Ok(buf) = JsFuture::from(file.array_buffer()).await {
                let bytes = Uint8Array::new(&buf).to_vec();
                match serde_json::from_slice::<LmsState>(&bytes) {
                    Ok(parsed) => {
                        state.set(parsed);
                        notify.run("Backup JSON berhasil dipulihkan!".to_string());
                    }
                    Err(e) => notify.run(format!("File JSON tidak valid: {}", e)),
                }
            }
        });
    };

    view! {
        <div class="page-section">
            <div class="section-header">
                <div>
                    <h2>"📊 Import & Export Data via Excel (.xlsx)"</h2>
                    <p class="muted">"Diproses langsung menggunakan mesin Rust WebAssembly (calamine & rust_xlsxwriter) di browser Anda secara instan dan gratis."</p>
                </div>
            </div>

            <div class="two-col-grid">
                <div class="card">
                    <h3>"📥 Import Siswa & Nilai dari Excel / CSV"</h3>
                    <p class="muted-sm">
                        "Unggah file "
                        <code>".xlsx"</code>
                        ", "
                        <code>".xls"</code>
                        ", "
                        <code>".ods"</code>
                        ", atau "
                        <code>".csv"</code>
                        ". Jika kolom "
                        <strong>"Kelas"</strong>
                        " di Excel berisi nama kelas baru, sistem otomatis membuatkan kelas custom-nya."
                    </p>

                    <div class="form-row mt-sm">
                        <label>"Kelas Default (jika kolom 'Kelas' di Excel kosong)"</label>
                        <select prop:value=fallback_class on:change=move |ev| fallback_class.set(event_target_value(&ev))>
                            {move || state.get().classes.into_iter().map(|c| {
                                view! { <option value=c.id.clone()>{c.nama}</option> }
                            }).collect_view()}
                        </select>
                    </div>

                    <div class="upload-box mt-sm">
                        <label class="upload-label">
                            <span>"📂 Pilih File Excel (.xlsx / .xls / .csv) untuk Diimpor"</span>
                            <input
                                type="file"
                                accept=".xlsx,.xls,.ods,.xlsm,.csv"
                                on:change=on_upload_excel
                            />
                        </label>
                    </div>

                    <div class="mt-sm">
                        <button class="btn btn-outline" on:click=on_download_template>
                            "📄 Download Template Excel (.xlsx)"
                        </button>
                    </div>

                    {move || error_msg.get().map(|err| view! {
                        <div class="alert alert-danger mt-sm">{err}</div>
                    })}

                    {move || last_report.get().map(|rep| view! {
                        <div class="alert alert-success mt-sm">
                            <strong>"Ringkasan Import Berhasil:"</strong>
                            <ul>
                                <li>{format!("Siswa baru ditambahkan: {}", rep.siswa_ditambah)}</li>
                                <li>{format!("Siswa diperbarui (berdasarkan NIS): {}", rep.siswa_diperbarui)}</li>
                                <li>{format!("Entri nilai diisi: {}", rep.nilai_diisi)}</li>
                                <li>{format!("Kelas custom baru dibuat: {}", if rep.kelas_baru.is_empty() { "-".to_string() } else { rep.kelas_baru.join(", ") })}</li>
                            </ul>
                        </div>
                    })}
                </div>

                <div class="stack-md">
                    <div class="card">
                        <h3>"📤 Export Laporan Lengkap ke Excel (.xlsx)"</h3>
                        <p class="muted-sm">
                            "Menghasilkan workbook Excel rapi berisi 4 sheet: "
                            <strong>"Peringkat_Nilai"</strong>
                            ", "
                            <strong>"Rekap_Absensi"</strong>
                            ", "
                            <strong>"Data_Siswa"</strong>
                            " (siap diimpor ulang), dan "
                            <strong>"Daftar_Kelas"</strong>
                            "."
                        </p>
                        <div class="form-row mt-sm">
                            <label>"Cakupan Kelas Export"</label>
                            <select prop:value=export_class on:change=move |ev| export_class.set(event_target_value(&ev))>
                                <option value="ALL">"Semua Kelas"</option>
                                {move || state.get().classes.into_iter().map(|c| {
                                    view! { <option value=c.id.clone()>{c.nama}</option> }
                                }).collect_view()}
                            </select>
                        </div>
                        <button class="btn btn-primary mt-sm" on:click=on_export_report>
                            "📊 Download Laporan Excel (.xlsx)"
                        </button>
                    </div>

                    <div class="card">
                        <h3>"💾 Backup & Restore Database Lokal (JSON)"</h3>
                        <p class="muted-sm">"Data LMS tersimpan otomatis di browser Anda. Gunakan backup JSON jika ingin memindahkan seluruh data (materi, absensi, nilai, kelas) ke perangkat lain."</p>
                        <div class="btn-group mt-sm">
                            <button class="btn btn-secondary" on:click=on_export_json>"⬇️ Export Backup JSON"</button>
                            <label class="btn btn-outline file-btn">
                                "⬆️ Restore Backup JSON"
                                <input type="file" accept=".json" style="display:none" on:change=on_import_json />
                            </label>
                        </div>
                    </div>
                </div>
            </div>
        </div>
    }
}
