use crate::models::{AssessmentCategory, AssessmentItem, LmsState};
use leptos::prelude::*;

#[component]
pub fn GradesView(state: RwSignal<LmsState>, notify: Callback<String>) -> impl IntoView {
    let selected_class = RwSignal::new(
        state
            .get_untracked()
            .classes
            .first()
            .map(|c| c.id.clone())
            .unwrap_or_default(),
    );

    let judul = RwSignal::new(String::new());
    let kategori = RwSignal::new("Tugas".to_string());
    let deadline = RwSignal::new("2026-12-12".to_string());
    let deskripsi = RwSignal::new(String::new());

    let on_add_item = move |ev: leptos::ev::SubmitEvent| {
        ev.prevent_default();
        let cid = selected_class.get();
        if cid.is_empty() {
            notify.run("Pilih kelas terlebih dahulu.".to_string());
            return;
        }
        let j = judul.get().trim().to_string();
        if j.is_empty() {
            notify.run("Judul tugas/ulangan wajib diisi.".to_string());
            return;
        }
        let cat = match kategori.get().as_str() {
            "UH" => AssessmentCategory::UH,
            "UTS" => AssessmentCategory::UTS,
            "UAS" => AssessmentCategory::UAS,
            _ => AssessmentCategory::Tugas,
        };

        state.update(|st| {
            let id = st.gen_id("asm");
            st.assessments.push(AssessmentItem {
                id,
                class_id: cid,
                judul: j.clone(),
                kategori: cat,
                tanggal_deadline: deadline.get(),
                deskripsi: deskripsi.get().trim().to_string(),
            });
        });

        judul.set(String::new());
        deskripsi.set(String::new());
        notify.run(format!("Penilaian '{}' ditambahkan.", j));
    };

    view! {
        <div class="page-section">
            <div class="section-header">
                <div>
                    <h2>"📝 Tugas, Ulangan, & Buku Nilai (Gradebook)"</h2>
                    <p class="muted">"Buat item penilaian Sosiologi dan input nilai langsung per siswa. Nilai otomatis terhitung dalam Peringkat."</p>
                </div>
                <select
                    class="select-lg"
                    prop:value=selected_class
                    on:change=move |ev| selected_class.set(event_target_value(&ev))
                >
                    {move || state.get().classes.into_iter().map(|c| {
                        view! { <option value=c.id.clone()>{c.nama}</option> }
                    }).collect_view()}
                </select>
            </div>

            <div class="card form-card mb-md">
                <form class="inline-form-grid" on:submit=on_add_item>
                    <div class="form-row">
                        <label>"Kategori"</label>
                        <select prop:value=kategori on:change=move |ev| kategori.set(event_target_value(&ev))>
                            <option value="Tugas">"Tugas"</option>
                            <option value="UH">"UH (Ulangan Harian)"</option>
                            <option value="UTS">"UTS"</option>
                            <option value="UAS">"UAS"</option>
                        </select>
                    </div>
                    <div class="form-row">
                        <label>"Judul Penilaian *"</label>
                        <input type="text" placeholder="Contoh: Tugas 2: Analisis Konflik" prop:value=judul on:input=move |ev| judul.set(event_target_value(&ev)) required />
                    </div>
                    <div class="form-row">
                        <label>"Batas Waktu"</label>
                        <input type="date" prop:value=deadline on:input=move |ev| deadline.set(event_target_value(&ev)) />
                    </div>
                    <div class="form-row">
                        <label>"Instruksi Singkat"</label>
                        <input type="text" placeholder="Opsional..." prop:value=deskripsi on:input=move |ev| deskripsi.set(event_target_value(&ev)) />
                    </div>
                    <div class="form-row align-end">
                        <button type="submit" class="btn btn-primary">"+ Tambah Item"</button>
                    </div>
                </form>
            </div>

            <div class="card mb-md">
                <h3>"Input Nilai Langsung (Gradebook)"</h3>
                {move || {
                    let st = state.get();
                    let cid = selected_class.get();
                    let items: Vec<_> = st.assessments.iter().filter(|a| a.class_id == cid).cloned().collect();
                    let students: Vec<_> = st.students.iter().filter(|s| s.class_id == cid).cloned().collect();

                    if items.is_empty() || students.is_empty() {
                        view! { <p class="muted">"Pastikan kelas ini sudah memiliki siswa dan minimal satu item penilaian."</p> }.into_any()
                    } else {
                        view! {
                            <div class="table-wrap">
                                <table class="data-table">
                                    <thead>
                                        <tr>
                                            <th>"NIS"</th>
                                            <th>"Nama Siswa"</th>
                                            {items.iter().map(|it| {
                                                let it_id_del = it.id.clone();
                                                view! {
                                                    <th>
                                                        <div class="th-assess">
                                                            <span class="tag">{it.kategori.short()}</span>
                                                            <span>{it.judul.clone()}</span>
                                                            <button
                                                                type="button"
                                                                class="btn-link-danger"
                                                                title="Hapus item penilaian"
                                                                on:click=move |_| {
                                                                    state.update(|s| {
                                                                        s.assessments.retain(|a| a.id != it_id_del);
                                                                        s.scores.retain(|sc| sc.assessment_id != it_id_del);
                                                                    });
                                                                    notify.run("Item penilaian dihapus.".to_string());
                                                                }
                                                            >"×"</button>
                                                        </div>
                                                    </th>
                                                }
                                            }).collect_view()}
                                        </tr>
                                    </thead>
                                    <tbody>
                                        {students.into_iter().map(|stu| {
                                            view! {
                                                <tr>
                                                    <td><code>{stu.nis.clone()}</code></td>
                                                    <td><strong>{stu.nama.clone()}</strong></td>
                                                    {items.iter().map(|it| {
                                                        let current_val = st.get_score(&stu.id, &it.id).map(|v| format!("{}", v)).unwrap_or_default();
                                                        let stu_id = stu.id.clone();
                                                        let asm_id = it.id.clone();
                                                        view! {
                                                            <td>
                                                                <input
                                                                    type="number"
                                                                    class="score-input"
                                                                    min="0"
                                                                    max="100"
                                                                    step="0.5"
                                                                    prop:value=current_val
                                                                    on:change=move |ev| {
                                                                        let raw = event_target_value(&ev);
                                                                        if let Ok(num) = raw.trim().parse::<f64>() {
                                                                            state.update(|s| s.set_score(&stu_id, &asm_id, num));
                                                                        }
                                                                    }
                                                                />
                                                            </td>
                                                        }
                                                    }).collect_view()}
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

            <div class="card">
                <h3>"📥 Pengumpulan Tugas dari Mode Siswa"</h3>
                {move || {
                    let st = state.get();
                    let cid = selected_class.get();
                    let class_asm_ids: Vec<_> = st.assessments.iter().filter(|a| a.class_id == cid).map(|a| a.id.clone()).collect();
                    let subs: Vec<_> = st.submissions.iter().filter(|sub| class_asm_ids.contains(&sub.assessment_id)).cloned().collect();
                    if subs.is_empty() {
                        view! { <p class="muted">"Belum ada pengumpulan tugas dari Mode Siswa untuk kelas ini."</p> }.into_any()
                    } else {
                        view! {
                            <div class="stack-sm">
                                {subs.into_iter().map(|sub| {
                                    let stu_name = st.students.iter().find(|s| s.id == sub.student_id).map(|s| s.nama.clone()).unwrap_or_else(|| "Siswa".into());
                                    let asm_name = st.assessments.iter().find(|a| a.id == sub.assessment_id).map(|a| a.judul.clone()).unwrap_or_else(|| "Tugas".into());
                                    view! {
                                        <div class="announce-item">
                                            <div class="announce-top">
                                                <strong>{format!("{} — {}", stu_name, asm_name)}</strong>
                                                <span class="tiny-meta">{sub.tanggal_kumpul}</span>
                                            </div>
                                            <p class="muted-sm">{sub.jawaban}</p>
                                            {(!sub.tautan_lampiran.is_empty()).then(|| view! {
                                                <a class="link-ext" href=sub.tautan_lampiran.clone() target="_blank" rel="noopener noreferrer">"🔗 Buka Lampiran Siswa"</a>
                                            })}
                                        </div>
                                    }
                                }).collect_view()}
                            </div>
                        }.into_any()
                    }
                }}
            </div>
        </div>
    }
}
