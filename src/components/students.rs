use crate::models::{LmsState, Student};
use leptos::prelude::*;

#[component]
pub fn StudentsView(state: RwSignal<LmsState>, notify: Callback<String>) -> impl IntoView {
    let filter_class = RwSignal::new("ALL".to_string());
    let search_q = RwSignal::new(String::new());

    let edit_id = RwSignal::new(Option::<String>::None);
    let nis = RwSignal::new(String::new());
    let nama = RwSignal::new(String::new());
    let class_id = RwSignal::new(
        state
            .get_untracked()
            .classes
            .first()
            .map(|c| c.id.clone())
            .unwrap_or_default(),
    );
    let gender = RwSignal::new("L".to_string());
    let catatan = RwSignal::new(String::new());

    let reset_form = move || {
        edit_id.set(None);
        nis.set(String::new());
        nama.set(String::new());
        gender.set("L".to_string());
        catatan.set(String::new());
    };

    let on_save = move |ev: leptos::ev::SubmitEvent| {
        ev.prevent_default();
        let nama_val = nama.get().trim().to_string();
        if nama_val.is_empty() {
            notify.run("Nama siswa wajib diisi.".to_string());
            return;
        }
        let cid = class_id.get();
        if cid.is_empty() {
            notify.run("Buat minimal satu kelas custom terlebih dahulu.".to_string());
            return;
        }

        let current_edit = edit_id.get();
        state.update(|st| {
            let nis_val = if nis.get().trim().is_empty() {
                format!("2026{:04}", st.next_id + 1)
            } else {
                nis.get().trim().to_string()
            };

            if let Some(id) = current_edit {
                if let Some(stu) = st.students.iter_mut().find(|s| s.id == id) {
                    stu.nis = nis_val;
                    stu.nama = nama_val.clone();
                    stu.class_id = cid;
                    stu.jenis_kelamin = gender.get();
                    stu.catatan = catatan.get().trim().to_string();
                }
            } else {
                let id = st.gen_id("stu");
                let new_stu = Student {
                    id,
                    nis: nis_val,
                    nama: nama_val.clone(),
                    class_id: cid,
                    jenis_kelamin: gender.get(),
                    catatan: catatan.get().trim().to_string(),
                };
                st.ensure_student_account(&new_stu);
                st.students.push(new_stu);
            }
        });

        notify.run(format!("Data siswa '{}' tersimpan.", nama_val));
        reset_form();
    };

    view! {
        <div class="page-section">
            <div class="section-header">
                <div>
                    <h2>"👥 Manajemen Data Siswa"</h2>
                    <p class="muted">"Kelola daftar siswa per kelas custom, atau impor massal dari file Excel di menu Import / Export Excel."</p>
                </div>
            </div>

            <div class="two-col-grid">
                <form class="card form-card" on:submit=on_save>
                    <h3>{move || if edit_id.get().is_some() { "✏️ Edit Siswa" } else { "➕ Tambah Siswa Manual" }}</h3>

                    <div class="form-grid-2">
                        <div class="form-row">
                            <label>"NIS"</label>
                            <input
                                type="text"
                                placeholder="Otomatis jika kosong"
                                prop:value=nis
                                on:input=move |ev| nis.set(event_target_value(&ev))
                            />
                        </div>
                        <div class="form-row">
                            <label>"L / P"</label>
                            <select
                                prop:value=gender
                                on:change=move |ev| gender.set(event_target_value(&ev))
                            >
                                <option value="L">"L (Laki-laki)"</option>
                                <option value="P">"P (Perempuan)"</option>
                            </select>
                        </div>
                    </div>

                    <div class="form-row">
                        <label>"Nama Lengkap *"</label>
                        <input
                            type="text"
                            placeholder="Nama lengkap siswa"
                            prop:value=nama
                            on:input=move |ev| nama.set(event_target_value(&ev))
                            required
                        />
                    </div>

                    <div class="form-row">
                        <label>"Kelas Custom *"</label>
                        <select
                            prop:value=class_id
                            on:change=move |ev| class_id.set(event_target_value(&ev))
                        >
                            {move || state.get().classes.into_iter().map(|c| {
                                view! { <option value=c.id.clone()>{c.nama}</option> }
                            }).collect_view()}
                        </select>
                    </div>

                    <div class="form-row">
                        <label>"Catatan Guru"</label>
                        <input
                            type="text"
                            placeholder="Opsional (mis. minat riset sosial)"
                            prop:value=catatan
                            on:input=move |ev| catatan.set(event_target_value(&ev))
                        />
                    </div>

                    <div class="form-actions">
                        <button type="submit" class="btn btn-primary">
                            {move || if edit_id.get().is_some() { "Simpan Perubahan" } else { "Tambah Siswa" }}
                        </button>
                        {move || edit_id.get().is_some().then(|| view! {
                            <button type="button" class="btn btn-outline" on:click=move |_| reset_form()>"Batal"</button>
                        })}
                    </div>
                </form>

                <div class="card">
                    <div class="toolbar">
                        <input
                            type="search"
                            class="search-input"
                            placeholder="Cari nama atau NIS..."
                            prop:value=search_q
                            on:input=move |ev| search_q.set(event_target_value(&ev))
                        />
                        <select
                            prop:value=filter_class
                            on:change=move |ev| filter_class.set(event_target_value(&ev))
                        >
                            <option value="ALL">"Semua Kelas"</option>
                            {move || state.get().classes.into_iter().map(|c| {
                                view! { <option value=c.id.clone()>{c.nama}</option> }
                            }).collect_view()}
                        </select>
                    </div>

                    {move || {
                        let st = state.get();
                        let fc = filter_class.get();
                        let q = search_q.get().to_lowercase();
                        let filtered: Vec<_> = st.students.iter().filter(|s| {
                            let match_cls = fc == "ALL" || s.class_id == fc;
                            let match_q = q.is_empty()
                                || s.nama.to_lowercase().contains(&q)
                                || s.nis.to_lowercase().contains(&q);
                            match_cls && match_q
                        }).cloned().collect();

                        if filtered.is_empty() {
                            view! { <p class="muted">"Tidak ada data siswa yang cocok."</p> }.into_any()
                        } else {
                            view! {
                                <div class="table-wrap">
                                    <table class="data-table">
                                        <thead>
                                            <tr>
                                                <th>"NIS"</th>
                                                <th>"Nama"</th>
                                                <th>"Kelas"</th>
                                                <th>"L/P"</th>
                                                <th>"Aksi"</th>
                                            </tr>
                                        </thead>
                                        <tbody>
                                            {filtered.into_iter().map(|stu| {
                                                let cname = st.class_name(&stu.class_id);
                                                let s_edit = stu.clone();
                                                let s_id_del = stu.id.clone();
                                                let s_name_del = stu.nama.clone();
                                                view! {
                                                    <tr>
                                                        <td><code>{stu.nis.clone()}</code></td>
                                                        <td>
                                                            <div><strong>{stu.nama.clone()}</strong></div>
                                                            {(!stu.catatan.is_empty()).then(|| view! {
                                                                <div class="tiny-meta">{stu.catatan.clone()}</div>
                                                            })}
                                                        </td>
                                                        <td><span class="tag">{cname}</span></td>
                                                        <td>{stu.jenis_kelamin.clone()}</td>
                                                        <td>
                                                            <div class="btn-group">
                                                                <button
                                                                    class="btn btn-xs btn-outline"
                                                                    on:click=move |_| {
                                                                        edit_id.set(Some(s_edit.id.clone()));
                                                                        nis.set(s_edit.nis.clone());
                                                                        nama.set(s_edit.nama.clone());
                                                                        class_id.set(s_edit.class_id.clone());
                                                                        gender.set(s_edit.jenis_kelamin.clone());
                                                                        catatan.set(s_edit.catatan.clone());
                                                                    }
                                                                >"Edit"</button>
                                                                <button
                                                                    class="btn btn-xs btn-danger"
                                                                    on:click=move |_| {
                                                                        state.update(|s| {
                                                                            s.students.retain(|x| x.id != s_id_del);
                                                                            s.scores.retain(|sc| sc.student_id != s_id_del);
                                                                        });
                                                                        notify.run(format!("Siswa '{}' dihapus.", s_name_del));
                                                                    }
                                                                >"Hapus"</button>
                                                            </div>
                                                        </td>
                                                    </tr>
                                                }
                                            }).collect_view()}
                                        </tbody>
                                    </table>
                                </div>
                            }.into_any()
                        }
                    }}
                </div>
            </div>
        </div>
    }
}
