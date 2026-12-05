use crate::models::{LmsState, StudentSubmission};
use crate::ranking::hitung_peringkat;
use leptos::prelude::*;

#[component]
pub fn StudentPortalView(state: RwSignal<LmsState>, notify: Callback<String>) -> impl IntoView {
    let selected_class = RwSignal::new(
        state
            .get_untracked()
            .classes
            .first()
            .map(|c| c.id.clone())
            .unwrap_or_default(),
    );
    let selected_student = RwSignal::new(
        state
            .get_untracked()
            .students
            .first()
            .map(|s| s.id.clone())
            .unwrap_or_default(),
    );

    let sub_assessment = RwSignal::new(String::new());
    let sub_jawaban = RwSignal::new(String::new());
    let sub_tautan = RwSignal::new(String::new());

    let on_submit_task = move |ev: leptos::ev::SubmitEvent| {
        ev.prevent_default();
        let stu_id = selected_student.get();
        let asm_id = sub_assessment.get();
        let jwb = sub_jawaban.get().trim().to_string();
        if stu_id.is_empty() || asm_id.is_empty() || jwb.is_empty() {
            notify.run("Pilih siswa, pilih tugas, dan isi jawaban terlebih dahulu.".to_string());
            return;
        }
        state.update(|st| {
            let id = st.gen_id("sub");
            st.submissions.insert(
                0,
                StudentSubmission {
                    id,
                    assessment_id: asm_id,
                    student_id: stu_id,
                    jawaban: jwb,
                    tautan_lampiran: sub_tautan.get().trim().to_string(),
                    tanggal_kumpul: "2026-12-05".to_string(),
                },
            );
        });
        sub_jawaban.set(String::new());
        sub_tautan.set(String::new());
        notify.run("Tugas berhasil dikirim ke Guru Sosiologi!".to_string());
    };

    view! {
        <div class="page-section">
            <div class="section-header">
                <div>
                    <h2>"🎓 Mode Portal Siswa — Sosiologi SMA Al Irsyad"</h2>
                    <p class="muted">"Pilih kelas dan nama Anda untuk membaca materi, mengumpulkan tugas, melihat absensi, dan peringkat."</p>
                </div>
                <div class="toolbar">
                    <select
                        prop:value=selected_class
                        on:change=move |ev| {
                            let cid = event_target_value(&ev);
                            selected_class.set(cid.clone());
                            let first_stu = state.get_untracked().students.into_iter().find(|s| s.class_id == cid).map(|s| s.id).unwrap_or_default();
                            selected_student.set(first_stu);
                        }
                    >
                        {move || state.get().classes.into_iter().map(|c| {
                            view! { <option value=c.id.clone()>{c.nama}</option> }
                        }).collect_view()}
                    </select>
                    <select
                        prop:value=selected_student
                        on:change=move |ev| selected_student.set(event_target_value(&ev))
                    >
                        {move || {
                            let cid = selected_class.get();
                            state.get().students.into_iter().filter(|s| s.class_id == cid).map(|s| {
                                view! { <option value=s.id.clone()>{format!("{} ({})", s.nama, s.nis)}</option> }
                            }).collect_view()
                        }}
                    </select>
                </div>
            </div>

            {move || {
                let st = state.get();
                let cid = selected_class.get();
                let sid = selected_student.get();
                let ranked = hitung_peringkat(&st, Some(&cid));
                let my_rank = ranked.iter().find(|r| r.student.id == sid).cloned();
                let cls_info = st.classes.iter().find(|c| c.id == cid).cloned();
                let class_materials: Vec<_> = st.materials.iter().filter(|m| m.dipublikasikan && (m.class_id == "ALL" || m.class_id == cid)).cloned().collect();
                let class_tasks: Vec<_> = st.assessments.iter().filter(|a| a.class_id == cid).cloned().collect();
                let mask_names = st.settings.samarkan_nama_di_mode_siswa;

                view! {
                    <div class="stack-md">
                        {my_rank.map(|r| {
                            let status_lbl = if r.tuntas { "Tuntas KKM" } else { "Perlu Remedial" };
                            view! {
                                <div class="stats-grid">
                                    <div class="stat-card">
                                        <div class="stat-label">"Peringkat di Kelas"</div>
                                        <div class="stat-value">{format!("#{} / {}", r.peringkat, ranked.len())}</div>
                                        <div class="stat-hint">{r.nama_kelas.clone()}</div>
                                    </div>
                                    <div class="stat-card">
                                        <div class="stat-label">"Nilai Akhir Sosiologi"</div>
                                        <div class="stat-value">{format!("{:.2}", r.nilai_akhir)}</div>
                                        <div class="stat-hint">{format!("Predikat {} • {}", r.predikat, status_lbl)}</div>
                                    </div>
                                    <div class="stat-card">
                                        <div class="stat-label">"Kehadiran Saya"</div>
                                        <div class="stat-value">{format!("{:.0}%", r.kehadiran_pct)}</div>
                                        <div class="stat-hint">{format!("Hadir: {} | Izin: {} | Sakit: {} | Alpha: {}", r.absensi.hadir, r.absensi.izin, r.absensi.sakit, r.absensi.alpha)}</div>
                                    </div>
                                    <div class="stat-card">
                                        <div class="stat-label">"Jadwal Kelas"</div>
                                        <div class="stat-value" style="font-size:1.1rem">{cls_info.as_ref().map(|c| c.jadwal.clone()).unwrap_or_else(|| "-".into())}</div>
                                        <div class="stat-hint">{cls_info.as_ref().map(|c| format!("Ruang: {}", c.ruang)).unwrap_or_default()}</div>
                                    </div>
                                </div>
                            }
                        })}

                        <div class="two-col-grid">
                            <div class="card">
                                <h3>"📚 Materi Sosiologi"</h3>
                                <div class="stack-sm">
                                    {if class_materials.is_empty() {
                                        view! { <p class="muted">"Belum ada materi diterbitkan untuk kelas ini."</p> }.into_any()
                                    } else {
                                        class_materials.into_iter().map(|m| view! {
                                            <div class="material-item">
                                                <span class="tag">{format!("Pertemuan {}", m.pertemuan_ke)}</span>
                                                <h4>{m.judul}</h4>
                                                <p class="muted-sm">{m.ringkasan}</p>
                                                {(!m.tautan_sumber.is_empty()).then(|| view! {
                                                    <a class="link-ext" href=m.tautan_sumber target="_blank" rel="noopener noreferrer">"🔗 Buka Bahan Ajar"</a>
                                                })}
                                            </div>
                                        }).collect_view().into_any()
                                    }}
                                </div>
                            </div>

                            <div class="stack-md">
                                <form class="card form-card" on:submit=on_submit_task>
                                    <h3>"📤 Kumpulkan Tugas Sosiologi"</h3>
                                    <div class="form-row">
                                        <label>"Pilih Tugas / Penilaian"</label>
                                        <select prop:value=sub_assessment on:change=move |ev| sub_assessment.set(event_target_value(&ev))>
                                            <option value="">"-- Pilih Tugas --"</option>
                                            {class_tasks.into_iter().map(|t| {
                                                view! { <option value=t.id.clone()>{format!("{} (Deadline: {})", t.judul, t.tanggal_deadline)}</option> }
                                            }).collect_view()}
                                        </select>
                                    </div>
                                    <div class="form-row">
                                        <label>"Jawaban / Ringkasan Tugas *"</label>
                                        <textarea rows="3" placeholder="Tuliskan jawaban atau refleksi sosiologi Anda..." prop:value=sub_jawaban on:input=move |ev| sub_jawaban.set(event_target_value(&ev)) required></textarea>
                                    </div>
                                    <div class="form-row">
                                        <label>"Tautan Google Drive / Dokumen (Opsional)"</label>
                                        <input type="url" placeholder="https://drive.google.com/..." prop:value=sub_tautan on:input=move |ev| sub_tautan.set(event_target_value(&ev)) />
                                    </div>
                                    <button type="submit" class="btn btn-primary">"Kirim Tugas"</button>
                                </form>

                                <div class="card">
                                    <h3>"🏆 Papan Peringkat Kelas"</h3>
                                    <div class="table-wrap">
                                        <table class="data-table">
                                            <thead>
                                                <tr>
                                                    <th>"#"</th>
                                                    <th>"Siswa"</th>
                                                    <th>"Nilai"</th>
                                                    <th>"Predikat"</th>
                                                </tr>
                                            </thead>
                                            <tbody>
                                                {ranked.into_iter().map(|r| {
                                                    let is_me = r.student.id == sid;
                                                    let display_name = if mask_names && !is_me {
                                                        format!("Siswa #{}", r.peringkat)
                                                    } else {
                                                        r.student.nama.clone()
                                                    };
                                                    let row_cls = if is_me { "highlight-row" } else { "" };
                                                    view! {
                                                        <tr class=row_cls>
                                                            <td><strong>{format!("#{}", r.peringkat)}</strong></td>
                                                            <td>{display_name}</td>
                                                            <td><strong>{format!("{:.2}", r.nilai_akhir)}</strong></td>
                                                            <td>{r.predikat}</td>
                                                        </tr>
                                                    }
                                                }).collect_view()}
                                            </tbody>
                                        </table>
                                    </div>
                                </div>
                            </div>
                        </div>
                    </div>
                }
            }}
        </div>
    }
}
