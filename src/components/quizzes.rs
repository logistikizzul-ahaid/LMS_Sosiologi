use crate::models::{AssessmentCategory, AssessmentItem, LmsState, QuizExam, QuizQuestion};
use leptos::prelude::*;

#[component]
pub fn QuizzesView(state: RwSignal<LmsState>, notify: Callback<String>) -> impl IntoView {
    let selected_class = RwSignal::new(
        state
            .get_untracked()
            .classes
            .first()
            .map(|c| c.id.clone())
            .unwrap_or_default(),
    );
    let selected_quiz = RwSignal::new(
        state
            .get_untracked()
            .quizzes
            .first()
            .map(|q| q.id.clone())
            .unwrap_or_default(),
    );

    // Form buat Ujian/Latihan baru
    let q_judul = RwSignal::new(String::new());
    let q_kategori = RwSignal::new("UH".to_string());
    let q_tanggal = RwSignal::new("2026-12-12".to_string());
    let q_durasi = RwSignal::new("30".to_string());
    let q_deskripsi = RwSignal::new(String::new());

    // Form tambah butir soal ke ujian terpilih
    let s_tanya = RwSignal::new(String::new());
    let s_a = RwSignal::new(String::new());
    let s_b = RwSignal::new(String::new());
    let s_c = RwSignal::new(String::new());
    let s_d = RwSignal::new(String::new());
    let s_kunci = RwSignal::new("A".to_string());
    let s_bahas = RwSignal::new(String::new());

    let on_create_quiz = move |ev: leptos::ev::SubmitEvent| {
        ev.prevent_default();
        let cid = selected_class.get();
        if cid.is_empty() {
            notify.run("Pilih kelas terlebih dahulu.".to_string());
            return;
        }
        let judul_val = q_judul.get().trim().to_string();
        if judul_val.is_empty() {
            notify.run("Judul ujian/latihan soal wajib diisi.".to_string());
            return;
        }
        let cat = match q_kategori.get().as_str() {
            "Tugas" => AssessmentCategory::Tugas,
            "UTS" => AssessmentCategory::UTS,
            "UAS" => AssessmentCategory::UAS,
            _ => AssessmentCategory::UH,
        };
        let dur = q_durasi.get().trim().parse::<u32>().unwrap_or(30).max(5);
        let tanggal_val = q_tanggal.get();
        let desk_val = q_deskripsi.get().trim().to_string();

        let mut new_qid = String::new();
        state.update(|st| {
            let asm_id = st.gen_id("asm");
            st.assessments.push(AssessmentItem {
                id: asm_id.clone(),
                class_id: cid.clone(),
                judul: judul_val.clone(),
                kategori: cat,
                tanggal_deadline: tanggal_val.clone(),
                deskripsi: desk_val.clone(),
            });

            let qid = st.gen_id("quiz");
            new_qid = qid.clone();
            st.quizzes.push(QuizExam {
                id: qid,
                class_id: cid,
                judul: judul_val.clone(),
                kategori: cat,
                deskripsi: desk_val,
                tanggal: tanggal_val,
                durasi_menit: dur,
                aktif: true,
                tampilkan_nilai_langsung: true,
                soal: Vec::new(),
                assessment_id: Some(asm_id),
            });
        });

        selected_quiz.set(new_qid);
        q_judul.set(String::new());
        q_deskripsi.set(String::new());
        notify.run(format!(
            "Ujian '{}' dibuat & terhubung ke Gradebook/Peringkat. Silakan tambahkan butir soal!",
            judul_val
        ));
    };

    let on_add_question = move |ev: leptos::ev::SubmitEvent| {
        ev.prevent_default();
        let qid = selected_quiz.get();
        if qid.is_empty() {
            notify.run("Pilih ujian/latihan soal terlebih dahulu.".to_string());
            return;
        }
        let tanya = s_tanya.get().trim().to_string();
        if tanya.is_empty() {
            return;
        }

        state.update(|st| {
            let question_id = st.gen_id("q");
            if let Some(quiz) = st.quizzes.iter_mut().find(|q| q.id == qid) {
                quiz.soal.push(QuizQuestion {
                    id: question_id,
                    pertanyaan: tanya,
                    pilihan_a: s_a.get().trim().to_string(),
                    pilihan_b: s_b.get().trim().to_string(),
                    pilihan_c: s_c.get().trim().to_string(),
                    pilihan_d: s_d.get().trim().to_string(),
                    kunci: s_kunci.get(),
                    pembahasan: s_bahas.get().trim().to_string(),
                });
            }
        });

        s_tanya.set(String::new());
        s_a.set(String::new());
        s_b.set(String::new());
        s_c.set(String::new());
        s_d.set(String::new());
        s_bahas.set(String::new());
        notify.run("Butir soal berhasil ditambahkan.".to_string());
    };

    view! {
        <div class="page-section">
            <div class="section-header">
                <div>
                    <h2>"📋 Pembuat Ujian & Latihan Soal Sosiologi"</h2>
                    <p class="muted">"Buat latihan soal, UH, UTS, atau UAS online. Skor siswa otomatis masuk ke Gradebook dan Peringkat kelas."</p>
                </div>
                <select
                    class="select-lg"
                    prop:value=selected_class
                    on:change=move |ev| {
                        let cid = event_target_value(&ev);
                        selected_class.set(cid.clone());
                        let first_q = state.get_untracked().quizzes.into_iter().find(|q| q.class_id == cid).map(|q| q.id).unwrap_or_default();
                        selected_quiz.set(first_q);
                    }
                >
                    {move || state.get().classes.into_iter().map(|c| {
                        view! { <option value=c.id.clone()>{c.nama}</option> }
                    }).collect_view()}
                </select>
            </div>

            <div class="two-col-grid">
                <div class="stack-md">
                    <form class="card form-card" on:submit=on_create_quiz>
                        <h3>"➕ Buat Paket Ujian / Latihan Baru"</h3>
                        <div class="form-row">
                            <label>"Judul Ujian / Latihan Soal *"</label>
                            <input type="text" placeholder="Contoh: Latihan Bab 3: Stratifikasi Sosial" prop:value=q_judul on:input=move |ev| q_judul.set(event_target_value(&ev)) required />
                        </div>
                        <div class="form-grid-2">
                            <div class="form-row">
                                <label>"Kategori Nilai"</label>
                                <select prop:value=q_kategori on:change=move |ev| q_kategori.set(event_target_value(&ev))>
                                    <option value="Tugas">"Latihan / Tugas"</option>
                                    <option value="UH">"Ulangan Harian (UH)"</option>
                                    <option value="UTS">"UTS"</option>
                                    <option value="UAS">"UAS"</option>
                                </select>
                            </div>
                            <div class="form-row">
                                <label>"Durasi (Menit)"</label>
                                <input type="number" min="5" prop:value=q_durasi on:input=move |ev| q_durasi.set(event_target_value(&ev)) />
                            </div>
                        </div>
                        <div class="form-row">
                            <label>"Tanggal"</label>
                            <input type="date" prop:value=q_tanggal on:input=move |ev| q_tanggal.set(event_target_value(&ev)) />
                        </div>
                        <div class="form-row">
                            <label>"Instruksi / Deskripsi"</label>
                            <input type="text" placeholder="Petunjuk pengerjaan untuk siswa..." prop:value=q_deskripsi on:input=move |ev| q_deskripsi.set(event_target_value(&ev)) />
                        </div>
                        <button type="submit" class="btn btn-primary">"Buat Paket Ujian"</button>
                    </form>

                    <div class="card">
                        <h3>"Daftar Paket Soal Kelas Ini"</h3>
                        <div class="stack-xs">
                            {move || {
                                let cid = selected_class.get();
                                let cur = selected_quiz.get();
                                let list: Vec<_> = state.get().quizzes.into_iter().filter(|q| q.class_id == cid).collect();
                                if list.is_empty() {
                                    view! { <p class="muted">"Belum ada ujian/latihan soal untuk kelas ini."</p> }.into_any()
                                } else {
                                    list.into_iter().map(|qz| {
                                        let active_pill = if qz.id == cur { "session-pill active" } else { "session-pill" };
                                        let qid_sel = qz.id.clone();
                                        let qid_tog = qz.id.clone();
                                        let qid_del = qz.id.clone();
                                        let status_badge = if qz.aktif { "badge badge-success" } else { "badge badge-muted" };
                                        let status_txt = if qz.aktif { "Dibuka" } else { "Ditutup" };
                                        view! {
                                            <div class=active_pill>
                                                <div class="session-pill-main" on:click=move |_| selected_quiz.set(qid_sel.clone())>
                                                    <strong>{qz.judul}</strong>
                                                    <span class="tiny-meta">{format!("{} • {} soal • {} menit", qz.kategori.short(), qz.soal.len(), qz.durasi_menit)}</span>
                                                </div>
                                                <div class="btn-group">
                                                    <span class=status_badge>{status_txt}</span>
                                                    <button class="btn btn-xs btn-outline" on:click=move |_| {
                                                        state.update(|st| {
                                                            if let Some(item) = st.quizzes.iter_mut().find(|x| x.id == qid_tog) {
                                                                item.aktif = !item.aktif;
                                                            }
                                                        });
                                                    }>"Buka/Tutup"</button>
                                                    <button class="btn btn-xs btn-danger" on:click=move |_| {
                                                        state.update(|st| st.quizzes.retain(|x| x.id != qid_del));
                                                        notify.run("Paket ujian dihapus.".to_string());
                                                    }>"×"</button>
                                                </div>
                                            </div>
                                        }
                                    }).collect_view().into_any()
                                }
                            }}
                        </div>
                    </div>
                </div>

                <div class="stack-md">
                    {move || {
                        let st = state.get();
                        let qid = selected_quiz.get();
                        let qz_opt = st.quizzes.iter().find(|q| q.id == qid).cloned();

                        match qz_opt {
                            None => view! { <div class="card"><p class="muted">"Pilih atau buat paket ujian di sebelah kiri untuk menambah soal & melihat hasil siswa."</p></div> }.into_any(),
                            Some(qz) => {
                                let attempts: Vec<_> = st.quiz_attempts.iter().filter(|a| a.quiz_id == qz.id).cloned().collect();
                                let quiz_id_for_del = qz.id.clone();
                                view! {
                                    <div class="stack-md">
                                        <form class="card form-card" on:submit=on_add_question>
                                            <h3>{format!("➕ Tambah Soal ke: {}", qz.judul)}</h3>
                                            <div class="form-row">
                                                <label>"Pertanyaan *"</label>
                                                <textarea rows="2" placeholder="Tuliskan pertanyaan Sosiologi..." prop:value=s_tanya on:input=move |ev| s_tanya.set(event_target_value(&ev)) required></textarea>
                                            </div>
                                            <div class="form-grid-2">
                                                <div class="form-row">
                                                    <label>"Pilihan A *"</label>
                                                    <input type="text" prop:value=s_a on:input=move |ev| s_a.set(event_target_value(&ev)) required />
                                                </div>
                                                <div class="form-row">
                                                    <label>"Pilihan B *"</label>
                                                    <input type="text" prop:value=s_b on:input=move |ev| s_b.set(event_target_value(&ev)) required />
                                                </div>
                                                <div class="form-row">
                                                    <label>"Pilihan C *"</label>
                                                    <input type="text" prop:value=s_c on:input=move |ev| s_c.set(event_target_value(&ev)) required />
                                                </div>
                                                <div class="form-row">
                                                    <label>"Pilihan D *"</label>
                                                    <input type="text" prop:value=s_d on:input=move |ev| s_d.set(event_target_value(&ev)) required />
                                                </div>
                                            </div>
                                            <div class="form-grid-2">
                                                <div class="form-row">
                                                    <label>"Kunci Jawaban"</label>
                                                    <select prop:value=s_kunci on:change=move |ev| s_kunci.set(event_target_value(&ev))>
                                                        <option value="A">"A"</option>
                                                        <option value="B">"B"</option>
                                                        <option value="C">"C"</option>
                                                        <option value="D">"D"</option>
                                                    </select>
                                                </div>
                                                <div class="form-row">
                                                    <label>"Pembahasan Singkat"</label>
                                                    <input type="text" placeholder="Opsional..." prop:value=s_bahas on:input=move |ev| s_bahas.set(event_target_value(&ev)) />
                                                </div>
                                            </div>
                                            <button type="submit" class="btn btn-primary">"Simpan Butir Soal"</button>
                                        </form>

                                        <div class="card">
                                            <h3>{format!("Daftar Soal ({} Butir)", qz.soal.len())}</h3>
                                            {if qz.soal.is_empty() {
                                                view! { <p class="muted">"Belum ada butir soal. Tambahkan menggunakan form di atas."</p> }.into_any()
                                            } else {
                                                view! {
                                                    <div class="stack-sm">
                                                        {qz.soal.into_iter().enumerate().map(|(idx, soal)| {
                                                            let qz_id_d = quiz_id_for_del.clone();
                                                            let soal_id_d = soal.id.clone();
                                                            view! {
                                                                <div class="material-item">
                                                                    <div class="class-card-top">
                                                                        <strong>{format!("Soal #{}", idx + 1)}</strong>
                                                                        <div class="btn-group">
                                                                            <span class="badge badge-success">{format!("Kunci: {}", soal.kunci)}</span>
                                                                            <button class="btn btn-xs btn-danger" on:click=move |_| {
                                                                                state.update(|s| {
                                                                                    if let Some(q) = s.quizzes.iter_mut().find(|x| x.id == qz_id_d) {
                                                                                        q.soal.retain(|item| item.id != soal_id_d);
                                                                                    }
                                                                                });
                                                                            }>"Hapus"</button>
                                                                        </div>
                                                                    </div>
                                                                    <p>{soal.pertanyaan}</p>
                                                                    <div class="quiz-options-preview">
                                                                        <span>{format!("A. {}", soal.pilihan_a)}</span>
                                                                        <span>{format!("B. {}", soal.pilihan_b)}</span>
                                                                        <span>{format!("C. {}", soal.pilihan_c)}</span>
                                                                        <span>{format!("D. {}", soal.pilihan_d)}</span>
                                                                    </div>
                                                                    {(!soal.pembahasan.is_empty()).then(|| view! {
                                                                        <div class="tiny-meta mt-sm">{format!("Pembahasan: {}", soal.pembahasan)}</div>
                                                                    })}
                                                                </div>
                                                            }
                                                        }).collect_view()}
                                                    </div>
                                                }.into_any()
                                            }}
                                        </div>

                                        <div class="card">
                                            <h3>{format!("Hasil Pengerjaan Siswa ({})", attempts.len())}</h3>
                                            {if attempts.is_empty() {
                                                view! { <p class="muted">"Belum ada siswa yang mengerjakan paket soal ini."</p> }.into_any()
                                            } else {
                                                view! {
                                                    <div class="table-wrap">
                                                        <table class="data-table">
                                                            <thead>
                                                                <tr>
                                                                    <th>"Siswa"</th>
                                                                    <th>"Benar"</th>
                                                                    <th>"Skor"</th>
                                                                    <th>"Status"</th>
                                                                </tr>
                                                            </thead>
                                                            <tbody>
                                                                {attempts.into_iter().map(|att| {
                                                                    let stu_name = st.students.iter().find(|s| s.id == att.student_id).map(|s| s.nama.clone()).unwrap_or_else(|| "Siswa".into());
                                                                    view! {
                                                                        <tr>
                                                                            <td><strong>{stu_name}</strong></td>
                                                                            <td>{format!("{}/{}", att.benar, att.total_soal)}</td>
                                                                            <td><strong>{format!("{:.1}", att.skor)}</strong></td>
                                                                            <td><span class="badge badge-success">"Tersimpan ke Nilai"</span></td>
                                                                        </tr>
                                                                    }
                                                                }).collect_view()}
                                                            </tbody>
                                                        </table>
                                                    </div>
                                                }.into_any()
                                            }}
                                        </div>
                                    </div>
                                }.into_any()
                            }
                        }
                    }}
                </div>
            </div>
        </div>
    }
}
