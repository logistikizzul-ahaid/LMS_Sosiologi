use crate::models::{
    AttendanceStatus, LmsState, QuizAttempt, StudentSubmission, UserAccount, UserRole,
};
use crate::ranking::hitung_peringkat;
use leptos::prelude::*;
use std::collections::BTreeMap;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum StudentSubTab {
    Ringkasan,
    Absensi,
    Materi,
    Ujian,
    TugasPeringkat,
    GantiPassword,
}

#[component]
pub fn StudentPortalView(
    state: RwSignal<LmsState>,
    current_user: UserAccount,
    notify: Callback<String>,
) -> impl IntoView {
    let is_student_role = current_user.role == UserRole::Siswa;
    let linked_student_id = current_user.student_id.clone();
    let username_login = current_user.username.clone();

    let st_init = state.get_untracked();
    let initial_stu = if is_student_role {
        st_init
            .students
            .iter()
            .find(|s| {
                linked_student_id.as_deref() == Some(s.id.as_str()) || s.nis == username_login
            })
            .cloned()
    } else {
        st_init.students.first().cloned()
    };

    let selected_class = RwSignal::new(
        initial_stu
            .as_ref()
            .map(|s| s.class_id.clone())
            .unwrap_or_else(|| {
                st_init
                    .classes
                    .first()
                    .map(|c| c.id.clone())
                    .unwrap_or_default()
            }),
    );
    let selected_student = RwSignal::new(
        initial_stu
            .as_ref()
            .map(|s| s.id.clone())
            .unwrap_or_default(),
    );

    let sub_tab = RwSignal::new(StudentSubTab::Ringkasan);

    // State Absen Mandiri
    let kode_input = RwSignal::new(String::new());

    // State Tugas
    let sub_assessment = RwSignal::new(String::new());
    let sub_jawaban = RwSignal::new(String::new());
    let sub_tautan = RwSignal::new(String::new());

    // State Ujian / Latihan Soal aktif yang sedang dikerjakan
    let active_quiz_id = RwSignal::new(Option::<String>::None);
    let answers_map = RwSignal::new(BTreeMap::<String, String>::new());

    // State Ganti Password
    let pass_baru = RwSignal::new(String::new());
    let pass_konfirm = RwSignal::new(String::new());

    let on_submit_task = move |ev: leptos::ev::SubmitEvent| {
        ev.prevent_default();
        let stu_id = selected_student.get();
        let asm_id = sub_assessment.get();
        let jwb = sub_jawaban.get().trim().to_string();
        if stu_id.is_empty() || asm_id.is_empty() || jwb.is_empty() {
            notify.run("Pilih tugas dan isi jawaban terlebih dahulu.".to_string());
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

    let acc_id_for_pw = current_user.id.clone();
    let on_change_pw = move |ev: leptos::ev::SubmitEvent| {
        ev.prevent_default();
        let p1 = pass_baru.get().trim().to_string();
        let p2 = pass_konfirm.get().trim().to_string();
        if p1.len() < 4 {
            notify.run("Password minimal 4 karakter.".to_string());
            return;
        }
        if p1 != p2 {
            notify.run("Konfirmasi password tidak cocok.".to_string());
            return;
        }
        let target_id = acc_id_for_pw.clone();
        state.update(|st| {
            if let Some(acc) = st.accounts.iter_mut().find(|a| a.id == target_id) {
                acc.password = p1;
            }
        });
        pass_baru.set(String::new());
        pass_konfirm.set(String::new());
        notify.run("Password akun Anda berhasil diperbarui.".to_string());
    };

    view! {
        <div class="page-section">
            <div class="section-header">
                <div>
                    <h2>{format!("🎓 Portal Siswa — {}", current_user.nama)}</h2>
                    <p class="muted">"Isi absen kelas, baca materi Sosiologi, kerjakan ujian/latihan soal online, kumpulkan tugas, dan pantau peringkat."</p>
                </div>

                {(!is_student_role).then(|| view! {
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
                })}
            </div>

            <div class="subtab-bar">
                {[
                    (StudentSubTab::Ringkasan, "🏠 Beranda"),
                    (StudentSubTab::Absensi, "✋ Absensi Mandiri"),
                    (StudentSubTab::Materi, "📚 Materi Sosiologi"),
                    (StudentSubTab::Ujian, "📋 Ujian & Latihan Soal"),
                    (StudentSubTab::TugasPeringkat, "🏆 Tugas & Peringkat"),
                    (StudentSubTab::GantiPassword, "🔑 Ganti Password"),
                ].into_iter().map(|(tab, lbl)| {
                    let cls_btn = move || if sub_tab.get() == tab { "subtab-btn active" } else { "subtab-btn" };
                    view! {
                        <button class=cls_btn on:click=move |_| sub_tab.set(tab)>{lbl}</button>
                    }
                }).collect_view()}
            </div>

            {move || {
                let st = state.get();
                let cid = selected_class.get();
                let sid = selected_student.get();

                if sid.is_empty() {
                    return view! {
                        <div class="card">
                            <p class="muted">"Akun siswa belum terhubung ke data siswa kelas mana pun. Hubungi Admin/Guru untuk menghubungkan NIS Anda."</p>
                        </div>
                    }.into_any();
                }

                let ranked = hitung_peringkat(&st, Some(&cid));
                let my_rank = ranked.iter().find(|r| r.student.id == sid).cloned();
                let cls_info = st.classes.iter().find(|c| c.id == cid).cloned();
                let class_materials: Vec<_> = st.materials.iter().filter(|m| m.dipublikasikan && (m.class_id == "ALL" || m.class_id == cid)).cloned().collect();
                let class_sessions: Vec<_> = st.sessions.iter().filter(|s| s.class_id == cid).cloned().collect();
                let class_quizzes: Vec<_> = st.quizzes.iter().filter(|q| q.class_id == cid && q.aktif).cloned().collect();
                let class_tasks: Vec<_> = st.assessments.iter().filter(|a| a.class_id == cid).cloned().collect();
                let class_announcements: Vec<_> = st.announcements.iter().filter(|a| a.class_id == "ALL" || a.class_id == cid).cloned().collect();
                let mask_names = st.settings.samarkan_nama_di_mode_siswa;

                match sub_tab.get() {
                    StudentSubTab::Ringkasan => view! {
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
                                            <div class="stat-hint">{format!("H: {} | I: {} | S: {} | A: {}", r.absensi.hadir, r.absensi.izin, r.absensi.sakit, r.absensi.alpha)}</div>
                                        </div>
                                        <div class="stat-card">
                                            <div class="stat-label">"Jadwal Sosiologi"</div>
                                            <div class="stat-value" style="font-size:1.05rem">{cls_info.as_ref().map(|c| c.jadwal.clone()).unwrap_or_else(|| "-".into())}</div>
                                            <div class="stat-hint">{cls_info.as_ref().map(|c| format!("Ruang: {}", c.ruang)).unwrap_or_default()}</div>
                                        </div>
                                    </div>
                                }
                            })}

                            <div class="two-col-grid">
                                <div class="card">
                                    <h3>"📢 Pengumuman Kelas"</h3>
                                    <div class="stack-sm">
                                        {if class_announcements.is_empty() {
                                            view! { <p class="muted">"Belum ada pengumuman."</p> }.into_any()
                                        } else {
                                            class_announcements.into_iter().map(|a| view! {
                                                <div class="announce-item">
                                                    <div class="announce-top">
                                                        <strong>{a.judul}</strong>
                                                        <span class="tiny-meta">{a.tanggal}</span>
                                                    </div>
                                                    <p class="muted-sm">{a.isi}</p>
                                                </div>
                                            }).collect_view().into_any()
                                        }}
                                    </div>
                                </div>

                                <div class="card">
                                    <h3>"⚡ Aksi Cepat Siswa"</h3>
                                    <div class="stack-sm">
                                        <button class="btn btn-primary" on:click=move |_| sub_tab.set(StudentSubTab::Absensi)>"✋ Isi Absensi Pertemuan Sekarang"</button>
                                        <button class="btn btn-secondary" on:click=move |_| sub_tab.set(StudentSubTab::Ujian)>"📋 Kerjakan Ujian / Latihan Soal"</button>
                                        <button class="btn btn-outline" on:click=move |_| sub_tab.set(StudentSubTab::Materi)>"📚 Baca Materi Sosiologi"</button>
                                    </div>
                                </div>
                            </div>
                        </div>
                    }.into_any(),

                    StudentSubTab::Absensi => {
                        let open_sessions: Vec<_> = class_sessions.iter().filter(|s| s.absen_dibuka).cloned().collect();
                        view! {
                            <div class="two-col-grid">
                                <div class="card">
                                    <h3>"✋ Sesi Absensi Dibuka"</h3>
                                    <p class="muted-sm mb-md">"Pilih status kehadiran Anda pada pertemuan yang sedang dibuka oleh guru."</p>
                                    {if open_sessions.is_empty() {
                                        view! { <p class="muted">"Saat ini belum ada sesi absensi yang dibuka oleh guru."</p> }.into_any()
                                    } else {
                                        view! {
                                            <div class="stack-sm">
                                                {open_sessions.into_iter().map(|ses| {
                                                    let my_status = ses.absensi.get(&sid).copied();
                                                    let needs_code = !ses.kode_absen.trim().is_empty();
                                                    let ses_id = ses.id.clone();
                                                    let expected_code = ses.kode_absen.clone();
                                                    let stu_id_abs = sid.clone();
                                                    view! {
                                                        <div class="material-item">
                                                            <div class="class-card-top">
                                                                <strong>{format!("Pertemuan {}: {}", ses.pertemuan_ke, ses.topik)}</strong>
                                                                <span class="tag">{ses.tanggal}</span>
                                                            </div>
                                                            {my_status.map(|st_now| view! {
                                                                <div class="alert alert-success mt-sm">
                                                                    {format!("Status Anda tercatat: {}", st_now.label())}
                                                                </div>
                                                            })}
                                                            {needs_code.then(|| view! {
                                                                <div class="form-row mt-sm">
                                                                    <label>"Masukkan Kode Absen dari Guru *"</label>
                                                                    <input
                                                                        type="text"
                                                                        placeholder="Ketik kode absen..."
                                                                        prop:value=kode_input
                                                                        on:input=move |ev| kode_input.set(event_target_value(&ev))
                                                                    />
                                                                </div>
                                                            })}
                                                            <div class="btn-group mt-sm">
                                                                {[
                                                                    AttendanceStatus::Hadir,
                                                                    AttendanceStatus::Izin,
                                                                    AttendanceStatus::Sakit,
                                                                ].into_iter().map(|status_choice| {
                                                                    let s_id = ses_id.clone();
                                                                    let u_id = stu_id_abs.clone();
                                                                    let req_code = expected_code.clone();
                                                                    let btn_cls = match status_choice {
                                                                        AttendanceStatus::Hadir => "btn btn-sm btn-primary",
                                                                        AttendanceStatus::Izin => "btn btn-sm btn-outline",
                                                                        AttendanceStatus::Sakit => "btn btn-sm btn-secondary",
                                                                        _ => "btn btn-sm btn-outline",
                                                                    };
                                                                    view! {
                                                                        <button
                                                                            type="button"
                                                                            class=btn_cls
                                                                            on:click=move |_| {
                                                                                if !req_code.trim().is_empty() && kode_input.get().trim() != req_code.trim() {
                                                                                    notify.run("Kode absen tidak sesuai. Cek kode dari guru Anda.".to_string());
                                                                                    return;
                                                                                }
                                                                                state.update(|st_mut| {
                                                                                    if let Some(rec) = st_mut.sessions.iter_mut().find(|r| r.id == s_id) {
                                                                                        rec.absensi.insert(u_id.clone(), status_choice);
                                                                                    }
                                                                                });
                                                                                notify.run(format!("Absensi '{}' berhasil dicatat!", status_choice.label()));
                                                                            }
                                                                        >{format!("Catat {}", status_choice.label())}</button>
                                                                    }
                                                                }).collect_view()}
                                                            </div>
                                                        </div>
                                                    }
                                                }).collect_view()}
                                            </div>
                                        }.into_any()
                                    }}
                                </div>

                                <div class="card">
                                    <h3>"📜 Riwayat Kehadiran Saya"</h3>
                                    <div class="table-wrap">
                                        <table class="data-table">
                                            <thead>
                                                <tr>
                                                    <th>"Pertemuan"</th>
                                                    <th>"Tanggal"</th>
                                                    <th>"Topik"</th>
                                                    <th>"Status"</th>
                                                </tr>
                                            </thead>
                                            <tbody>
                                                {class_sessions.into_iter().map(|ses| {
                                                    let st_label = ses.absensi.get(&sid).map(|s| s.label()).unwrap_or("Belum Absen");
                                                    let badge_cls = match ses.absensi.get(&sid) {
                                                        Some(AttendanceStatus::Hadir) => "badge badge-success",
                                                        Some(AttendanceStatus::Izin) => "badge badge-info",
                                                        Some(AttendanceStatus::Sakit) => "badge badge-warn",
                                                        Some(AttendanceStatus::Alpha) => "badge badge-danger",
                                                        None => "badge badge-muted",
                                                    };
                                                    view! {
                                                        <tr>
                                                            <td>{format!("P{}", ses.pertemuan_ke)}</td>
                                                            <td>{ses.tanggal}</td>
                                                            <td>{ses.topik}</td>
                                                            <td><span class=badge_cls>{st_label}</span></td>
                                                        </tr>
                                                    }
                                                }).collect_view()}
                                            </tbody>
                                        </table>
                                    </div>
                                </div>
                            </div>
                        }.into_any()
                    }

                    StudentSubTab::Materi => view! {
                        <div class="card">
                            <h3>"📚 Materi Pembelajaran Sosiologi"</h3>
                            {if class_materials.is_empty() {
                                view! { <p class="muted">"Belum ada materi yang diterbitkan untuk kelas ini."</p> }.into_any()
                            } else {
                                view! {
                                    <div class="stack-sm">
                                        {class_materials.into_iter().map(|m| view! {
                                            <div class="material-item">
                                                <div>
                                                    <span class="tag">{format!("Pertemuan {}", m.pertemuan_ke)}</span>
                                                    {(!m.bab.is_empty()).then(|| view! { <span class="tag">{m.bab.clone()}</span> })}
                                                </div>
                                                <h4>{m.judul}</h4>
                                                {(!m.capaian_pembelajaran.is_empty()).then(|| view! {
                                                    <p class="cp-box"><strong>"Capaian Pembelajaran: "</strong>{m.capaian_pembelajaran}</p>
                                                })}
                                                <p class="muted-sm">{m.ringkasan}</p>
                                                {(!m.tautan_sumber.is_empty()).then(|| view! {
                                                    <a class="link-ext" href=m.tautan_sumber target="_blank" rel="noopener noreferrer">"🔗 Buka Bahan Ajar / Video / PDF"</a>
                                                })}
                                            </div>
                                        }).collect_view()}
                                    </div>
                                }.into_any()
                            }}
                        </div>
                    }.into_any(),

                    StudentSubTab::Ujian => {
                        let running_quiz = active_quiz_id.get().and_then(|qid| {
                            class_quizzes.iter().find(|q| q.id == qid).cloned()
                        });

                        if let Some(qz) = running_quiz {
                            let qz_id = qz.id.clone();
                            let asm_link = qz.assessment_id.clone();
                            let stu_id_quiz = sid.clone();
                            let qz_soal = qz.soal.clone();

                            view! {
                                <div class="card">
                                    <div class="card-header">
                                        <div>
                                            <h3>{format!("📝 {}", qz.judul)}</h3>
                                            <p class="muted-sm">{format!("{} • {} soal • Durasi {} menit", qz.kategori.label(), qz_soal.len(), qz.durasi_menit)}</p>
                                        </div>
                                        <button class="btn btn-sm btn-outline" on:click=move |_| active_quiz_id.set(None)>"← Kembali ke Daftar"</button>
                                    </div>

                                    {if qz_soal.is_empty() {
                                        view! { <p class="muted">"Guru belum menambahkan butir soal pada paket ini."</p> }.into_any()
                                    } else {
                                        view! {
                                            <div class="stack-md">
                                                {qz_soal.iter().enumerate().map(|(idx, soal)| {
                                                    let q_key = soal.id.clone();
                                                    view! {
                                                        <div class="material-item">
                                                            <strong>{format!("{}. {}", idx + 1, soal.pertanyaan)}</strong>
                                                            <div class="quiz-choice-list mt-sm">
                                                                {[
                                                                    ("A", soal.pilihan_a.clone()),
                                                                    ("B", soal.pilihan_b.clone()),
                                                                    ("C", soal.pilihan_c.clone()),
                                                                    ("D", soal.pilihan_d.clone()),
                                                                ].into_iter().map(|(opt_code, opt_text)| {
                                                                    let qk = q_key.clone();
                                                                    let qk_check = q_key.clone();
                                                                    let is_selected = move || {
                                                                        answers_map.get().get(&qk_check).map(|v| v == opt_code).unwrap_or(false)
                                                                    };
                                                                    let btn_cls = move || if is_selected() { "quiz-opt selected" } else { "quiz-opt" };
                                                                    view! {
                                                                        <button
                                                                            type="button"
                                                                            class=btn_cls
                                                                            on:click=move |_| {
                                                                                answers_map.update(|m| {
                                                                                    m.insert(qk.clone(), opt_code.to_string());
                                                                                });
                                                                            }
                                                                        >
                                                                            <span class="opt-letter">{opt_code}</span>
                                                                            <span>{opt_text}</span>
                                                                        </button>
                                                                    }
                                                                }).collect_view()}
                                                            </div>
                                                        </div>
                                                    }
                                                }).collect_view()}

                                                <button
                                                    class="btn btn-primary"
                                                    on:click=move |_| {
                                                        let ans = answers_map.get();
                                                        let total = qz_soal.len();
                                                        let mut benar = 0usize;
                                                        for s in &qz_soal {
                                                            if ans.get(&s.id).map(|v| v.eq_ignore_ascii_case(&s.kunci)).unwrap_or(false) {
                                                                benar += 1;
                                                            }
                                                        }
                                                        let skor = if total == 0 {
                                                            0.0
                                                        } else {
                                                            ((benar as f64 / total as f64) * 100.0 * 100.0).round() / 100.0
                                                        };

                                                        let qid_save = qz_id.clone();
                                                        let sid_save = stu_id_quiz.clone();
                                                        let asm_opt = asm_link.clone();
                                                        state.update(|st_mut| {
                                                            st_mut.quiz_attempts.retain(|a| !(a.quiz_id == qid_save && a.student_id == sid_save));
                                                            let att_id = st_mut.gen_id("att");
                                                            st_mut.quiz_attempts.push(QuizAttempt {
                                                                id: att_id,
                                                                quiz_id: qid_save,
                                                                student_id: sid_save.clone(),
                                                                jawaban: ans.clone(),
                                                                skor,
                                                                benar,
                                                                total_soal: total,
                                                                waktu_selesai: "2026-12-05".to_string(),
                                                            });
                                                            if let Some(asm_id) = asm_opt {
                                                                st_mut.set_score(&sid_save, &asm_id, skor);
                                                            }
                                                        });

                                                        active_quiz_id.set(None);
                                                        notify.run(format!("Ujian selesai! Benar {}/{} — Skor Anda: {:.1} (otomatis masuk ke nilai & peringkat).", benar, total, skor));
                                                    }
                                                >"✅ Selesai & Kumpulkan Jawaban"</button>
                                            </div>
                                        }.into_any()
                                    }}
                                </div>
                            }.into_any()
                        } else {
                            view! {
                                <div class="card">
                                    <h3>"📋 Daftar Ujian & Latihan Soal Online"</h3>
                                    {if class_quizzes.is_empty() {
                                        view! { <p class="muted">"Belum ada ujian atau latihan soal yang dibuka guru untuk kelas ini."</p> }.into_any()
                                    } else {
                                        view! {
                                            <div class="stack-md">
                                                {class_quizzes.into_iter().map(|qz| {
                                                    let attempt = st.quiz_attempts.iter().find(|a| a.quiz_id == qz.id && a.student_id == sid).cloned();
                                                    let qid_start = qz.id.clone();
                                                    let soal_preview = qz.soal.clone();
                                                    view! {
                                                        <div class="material-item">
                                                            <div class="class-card-top">
                                                                <div>
                                                                    <span class="tag">{qz.kategori.label()}</span>
                                                                    <span class="tag">{format!("{} Soal • {} Menit", qz.soal.len(), qz.durasi_menit)}</span>
                                                                </div>
                                                                <button
                                                                    class="btn btn-sm btn-primary"
                                                                    on:click=move |_| {
                                                                        answers_map.set(BTreeMap::new());
                                                                        active_quiz_id.set(Some(qid_start.clone()));
                                                                    }
                                                                >{if attempt.is_some() { "🔄 Kerjakan Ulang" } else { "▶ Kerjakan Sekarang" }}</button>
                                                            </div>
                                                            <h4>{qz.judul}</h4>
                                                            <p class="muted-sm">{qz.deskripsi}</p>

                                                            {attempt.map(|att| view! {
                                                                <div class="alert alert-success mt-sm">
                                                                    <strong>{format!("Sudah Dikerjakan — Skor: {:.1} ({}/{} benar)", att.skor, att.benar, att.total_soal)}</strong>
                                                                    <div class="stack-xs mt-sm">
                                                                        {soal_preview.into_iter().enumerate().map(|(i, s)| {
                                                                            let user_ans = att.jawaban.get(&s.id).cloned().unwrap_or_else(|| "-".into());
                                                                            let ok = user_ans.eq_ignore_ascii_case(&s.kunci);
                                                                            view! {
                                                                                <div class="tiny-meta">
                                                                                    {format!("No {}: Jawaban Anda {} | Kunci {} ({}) {}", i + 1, user_ans, s.kunci, if ok { "Benar" } else { "Salah" }, if s.pembahasan.is_empty() { String::new() } else { format!("— {}", s.pembahasan) })}
                                                                                </div>
                                                                            }
                                                                        }).collect_view()}
                                                                    </div>
                                                                </div>
                                                            })}
                                                        </div>
                                                    }
                                                }).collect_view()}
                                            </div>
                                        }.into_any()
                                    }}
                                </div>
                            }.into_any()
                        }
                    }

                    StudentSubTab::TugasPeringkat => view! {
                        <div class="two-col-grid">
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
                                    <textarea rows="4" placeholder="Tuliskan jawaban atau refleksi sosiologi Anda..." prop:value=sub_jawaban on:input=move |ev| sub_jawaban.set(event_target_value(&ev)) required></textarea>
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
                    }.into_any(),

                    StudentSubTab::GantiPassword => {
                        let uname = username_login.clone();
                        view! {
                            <form class="card form-card" style="max-width:480px" on:submit=on_change_pw>
                                <h3>"🔑 Ganti Password Akun Siswa"</h3>
                                <p class="muted-sm">{format!("Username / NIS Anda: {}", uname)}</p>
                            <div class="form-row">
                                <label>"Password Baru *"</label>
                                <input type="password" placeholder="Minimal 4 karakter" prop:value=pass_baru on:input=move |ev| pass_baru.set(event_target_value(&ev)) required />
                            </div>
                            <div class="form-row">
                                <label>"Ulangi Password Baru *"</label>
                                <input type="password" placeholder="Ketik ulang password baru" prop:value=pass_konfirm on:input=move |ev| pass_konfirm.set(event_target_value(&ev)) required />
                            </div>
                            <button type="submit" class="btn btn-primary">"Simpan Password Baru"</button>
                        </form>
                        }.into_any()
                    }
                }
            }}
        </div>
    }
}
