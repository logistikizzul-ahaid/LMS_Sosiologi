use crate::models::{CustomClass, GradeWeights, LmsState};
use leptos::prelude::*;

#[component]
pub fn ClassesView(state: RwSignal<LmsState>, notify: Callback<String>) -> impl IntoView {
    let edit_id = RwSignal::new(Option::<String>::None);
    let nama = RwSignal::new(String::new());
    let tingkat = RwSignal::new("X".to_string());
    let jadwal = RwSignal::new("Senin, 07.30 - 09.00".to_string());
    let ruang = RwSignal::new("Ruang 101".to_string());
    let wali_kelas = RwSignal::new(String::new());
    let kkm = RwSignal::new("75".to_string());

    let b_hadir = RwSignal::new("10".to_string());
    let b_tugas = RwSignal::new("25".to_string());
    let b_uh = RwSignal::new("20".to_string());
    let b_uts = RwSignal::new("20".to_string());
    let b_uas = RwSignal::new("25".to_string());

    let reset_form = move || {
        edit_id.set(None);
        nama.set(String::new());
        tingkat.set("X".to_string());
        jadwal.set("Senin, 07.30 - 09.00".to_string());
        ruang.set("Ruang 101".to_string());
        wali_kelas.set(String::new());
        kkm.set("75".to_string());
        b_hadir.set("10".to_string());
        b_tugas.set("25".to_string());
        b_uh.set("20".to_string());
        b_uts.set("20".to_string());
        b_uas.set("25".to_string());
    };

    let on_save = move |ev: leptos::ev::SubmitEvent| {
        ev.prevent_default();
        let nama_val = nama.get().trim().to_string();
        if nama_val.is_empty() {
            notify.run("Nama kelas tidak boleh kosong.".to_string());
            return;
        }

        let kkm_val = kkm.get().trim().parse::<f64>().unwrap_or(75.0).clamp(0.0, 100.0);
        let weights = GradeWeights {
            kehadiran: b_hadir.get().trim().parse::<f64>().unwrap_or(10.0).max(0.0),
            tugas: b_tugas.get().trim().parse::<f64>().unwrap_or(25.0).max(0.0),
            uh: b_uh.get().trim().parse::<f64>().unwrap_or(20.0).max(0.0),
            uts: b_uts.get().trim().parse::<f64>().unwrap_or(20.0).max(0.0),
            uas: b_uas.get().trim().parse::<f64>().unwrap_or(25.0).max(0.0),
        };

        if weights.total() <= 0.0 {
            notify.run("Total bobot penilaian harus lebih dari 0.".to_string());
            return;
        }

        let current_edit = edit_id.get();
        state.update(|st| {
            if let Some(id) = current_edit {
                if let Some(cls) = st.classes.iter_mut().find(|c| c.id == id) {
                    cls.nama = nama_val.clone();
                    cls.tingkat = tingkat.get().trim().to_string();
                    cls.jadwal = jadwal.get().trim().to_string();
                    cls.ruang = ruang.get().trim().to_string();
                    cls.wali_kelas = wali_kelas.get().trim().to_string();
                    cls.kkm = kkm_val;
                    cls.bobot = weights;
                }
            } else {
                let id = st.gen_id("cls");
                st.classes.push(CustomClass {
                    id,
                    nama: nama_val.clone(),
                    tingkat: tingkat.get().trim().to_string(),
                    jadwal: jadwal.get().trim().to_string(),
                    ruang: ruang.get().trim().to_string(),
                    wali_kelas: wali_kelas.get().trim().to_string(),
                    kkm: kkm_val,
                    bobot: weights,
                });
            }
        });

        notify.run(format!("Kelas '{}' berhasil disimpan.", nama_val));
        reset_form();
    };

    view! {
        <div class="page-section">
            <div class="section-header">
                <div>
                    <h2>"🏫 Manajemen Kelas Custom Sosiologi"</h2>
                    <p class="muted">"Buat dan sesuaikan nama kelas bebas (misal: X-A, XI IPS 1, XII Sosiologi Peminatan), jadwal, KKM, dan bobot penilaian."</p>
                </div>
            </div>

            <div class="two-col-grid">
                <form class="card form-card" on:submit=on_save>
                    <h3>{move || if edit_id.get().is_some() { "✏️ Edit Kelas Custom" } else { "➕ Tambah Kelas Custom Baru" }}</h3>

                    <div class="form-row">
                        <label>"Nama Kelas Custom *"</label>
                        <input
                            type="text"
                            placeholder="Contoh: XI IPS 2 / X-Tahfidz / XII-Sosiologi"
                            prop:value=nama
                            on:input=move |ev| nama.set(event_target_value(&ev))
                            required
                        />
                    </div>

                    <div class="form-grid-2">
                        <div class="form-row">
                            <label>"Tingkat / Jenjang"</label>
                            <input
                                type="text"
                                placeholder="X / XI / XII / Custom"
                                prop:value=tingkat
                                on:input=move |ev| tingkat.set(event_target_value(&ev))
                            />
                        </div>
                        <div class="form-row">
                            <label>"KKM Sosiologi"</label>
                            <input
                                type="number"
                                step="0.5"
                                min="0"
                                max="100"
                                prop:value=kkm
                                on:input=move |ev| kkm.set(event_target_value(&ev))
                            />
                        </div>
                    </div>

                    <div class="form-grid-2">
                        <div class="form-row">
                            <label>"Jadwal Pelajaran"</label>
                            <input
                                type="text"
                                placeholder="Selasa, 09.30 - 11.00"
                                prop:value=jadwal
                                on:input=move |ev| jadwal.set(event_target_value(&ev))
                            />
                        </div>
                        <div class="form-row">
                            <label>"Ruangan"</label>
                            <input
                                type="text"
                                placeholder="Ruang 201 / Lab IPS"
                                prop:value=ruang
                                on:input=move |ev| ruang.set(event_target_value(&ev))
                            />
                        </div>
                    </div>

                    <div class="form-row">
                        <label>"Wali Kelas / Koordinator"</label>
                        <input
                            type="text"
                            placeholder="Nama Wali Kelas"
                            prop:value=wali_kelas
                            on:input=move |ev| wali_kelas.set(event_target_value(&ev))
                        />
                    </div>

                    <div class="divider"></div>
                    <h4 class="sub-heading">"Bobot Penilaian Akhir (%)"</h4>
                    <div class="weights-grid">
                        <div class="form-row">
                            <label>"Hadir"</label>
                            <input type="number" min="0" max="100" prop:value=b_hadir on:input=move |ev| b_hadir.set(event_target_value(&ev)) />
                        </div>
                        <div class="form-row">
                            <label>"Tugas"</label>
                            <input type="number" min="0" max="100" prop:value=b_tugas on:input=move |ev| b_tugas.set(event_target_value(&ev)) />
                        </div>
                        <div class="form-row">
                            <label>"UH"</label>
                            <input type="number" min="0" max="100" prop:value=b_uh on:input=move |ev| b_uh.set(event_target_value(&ev)) />
                        </div>
                        <div class="form-row">
                            <label>"UTS"</label>
                            <input type="number" min="0" max="100" prop:value=b_uts on:input=move |ev| b_uts.set(event_target_value(&ev)) />
                        </div>
                        <div class="form-row">
                            <label>"UAS"</label>
                            <input type="number" min="0" max="100" prop:value=b_uas on:input=move |ev| b_uas.set(event_target_value(&ev)) />
                        </div>
                    </div>

                    <div class="form-actions">
                        <button type="submit" class="btn btn-primary">
                            {move || if edit_id.get().is_some() { "Simpan Perubahan" } else { "Tambah Kelas" }}
                        </button>
                        {move || edit_id.get().is_some().then(|| view! {
                            <button type="button" class="btn btn-outline" on:click=move |_| reset_form()>"Batal"</button>
                        })}
                    </div>
                </form>

                <div class="card">
                    <h3>"Daftar Kelas Aktif"</h3>
                    {move || {
                        let st = state.get();
                        if st.classes.is_empty() {
                            view! { <p class="muted">"Belum ada kelas custom. Silakan tambah melalui formulir di samping."</p> }.into_any()
                        } else {
                            view! {
                                <div class="stack-sm">
                                    {st.classes.iter().cloned().map(|cls| {
                                        let count_stu = st.students.iter().filter(|s| s.class_id == cls.id).count();
                                        let cls_for_edit = cls.clone();
                                        let cls_id_del = cls.id.clone();
                                        let cls_name_del = cls.nama.clone();
                                        view! {
                                            <div class="class-card-item">
                                                <div class="class-card-top">
                                                    <div>
                                                        <strong>{cls.nama.clone()}</strong>
                                                        <span class="tag">{format!("Tingkat {}", cls.tingkat)}</span>
                                                        <span class="tag">{format!("{} Siswa", count_stu)}</span>
                                                    </div>
                                                    <div class="btn-group">
                                                        <button
                                                            class="btn btn-xs btn-outline"
                                                            on:click=move |_| {
                                                                edit_id.set(Some(cls_for_edit.id.clone()));
                                                                nama.set(cls_for_edit.nama.clone());
                                                                tingkat.set(cls_for_edit.tingkat.clone());
                                                                jadwal.set(cls_for_edit.jadwal.clone());
                                                                ruang.set(cls_for_edit.ruang.clone());
                                                                wali_kelas.set(cls_for_edit.wali_kelas.clone());
                                                                kkm.set(cls_for_edit.kkm.to_string());
                                                                b_hadir.set(cls_for_edit.bobot.kehadiran.to_string());
                                                                b_tugas.set(cls_for_edit.bobot.tugas.to_string());
                                                                b_uh.set(cls_for_edit.bobot.uh.to_string());
                                                                b_uts.set(cls_for_edit.bobot.uts.to_string());
                                                                b_uas.set(cls_for_edit.bobot.uas.to_string());
                                                            }
                                                        >"Edit"</button>
                                                        <button
                                                            class="btn btn-xs btn-danger"
                                                            on:click=move |_| {
                                                                state.update(|s| {
                                                                    s.classes.retain(|c| c.id != cls_id_del);
                                                                });
                                                                notify.run(format!("Kelas '{}' dihapus.", cls_name_del));
                                                            }
                                                        >"Hapus"</button>
                                                    </div>
                                                </div>
                                                <div class="class-meta">
                                                    <span>{format!("🗓️ {} • 📍 {} • 🎯 KKM {}", cls.jadwal, cls.ruang, cls.kkm)}</span>
                                                    <span>{format!("Bobot: H {}% | T {}% | UH {}% | UTS {}% | UAS {}%", cls.bobot.kehadiran, cls.bobot.tugas, cls.bobot.uh, cls.bobot.uts, cls.bobot.uas)}</span>
                                                </div>
                                            </div>
                                        }
                                    }).collect_view()}
                                </div>
                            }.into_any()
                        }
                    }}
                </div>
            </div>
        </div>
    }
}
