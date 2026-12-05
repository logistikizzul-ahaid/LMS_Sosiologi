use crate::components::PageTab;
use crate::models::LmsState;
use crate::ranking::{hitung_analitik, hitung_peringkat};
use leptos::prelude::*;

#[component]
pub fn DashboardView(
    state: RwSignal<LmsState>,
    active_tab: RwSignal<PageTab>,
    notify: Callback<String>,
) -> impl IntoView {
    let ranked = Memo::new(move |_| hitung_peringkat(&state.get(), None));
    let analytics = Memo::new(move |_| hitung_analitik(&ranked.get()));

    view! {
        <div class="page-section">
            <div class="hero-banner">
                <div>
                    <span class="badge-pill">"SMA Al Irsyad • Mata Pelajaran Sosiologi"</span>
                    <h2>{move || format!("Selamat Datang, {}", state.get().settings.nama_guru)}</h2>
                    <p class="hero-sub">
                        {move || {
                            let s = state.get().settings;
                            format!(
                                "Tahun Ajaran {} — Semester {} • Kelola kelas custom, materi sosiologi, presensi, penilaian, impor/ekspor Excel, dan peringkat siswa.",
                                s.tahun_ajaran, s.semester
                            )
                        }}
                    </p>
                </div>
                <div class="hero-actions">
                    <button class="btn btn-primary" on:click=move |_| active_tab.set(PageTab::ExcelIo)>
                        "📊 Import / Export Excel"
                    </button>
                    <button class="btn btn-secondary" on:click=move |_| active_tab.set(PageTab::Ranking)>
                        "🏆 Lihat Peringkat"
                    </button>
                </div>
            </div>

            <div class="stats-grid">
                <div class="stat-card">
                    <div class="stat-label">"Total Kelas Custom"</div>
                    <div class="stat-value">{move || state.get().classes.len()}</div>
                    <div class="stat-hint">"Kelas aktif Sosiologi"</div>
                </div>
                <div class="stat-card">
                    <div class="stat-label">"Total Siswa"</div>
                    <div class="stat-value">{move || state.get().students.len()}</div>
                    <div class="stat-hint">"Terdaftar di semua kelas"</div>
                </div>
                <div class="stat-card">
                    <div class="stat-label">"Rata-rata Nilai"</div>
                    <div class="stat-value">{move || format!("{:.1}", analytics.get().rata_rata)}</div>
                    <div class="stat-hint">{move || format!("Ketuntasan KKM: {:.0}%", analytics.get().persentase_tuntas)}</div>
                </div>
                <div class="stat-card">
                    <div class="stat-label">"Rata-rata Kehadiran"</div>
                    <div class="stat-value">{move || format!("{:.1}%", analytics.get().rata_kehadiran)}</div>
                    <div class="stat-hint">{move || format!("{} pertemuan tercatat", state.get().sessions.len())}</div>
                </div>
            </div>

            <div class="two-col-grid">
                <div class="card">
                    <div class="card-header">
                        <h3>"🏆 Top 5 Peringkat Sementara (Semua Kelas)"</h3>
                        <button class="btn btn-sm btn-outline" on:click=move |_| active_tab.set(PageTab::Ranking)>
                            "Detail Peringkat →"
                        </button>
                    </div>
                    {move || {
                        let list = ranked.get();
                        if list.is_empty() {
                            view! { <p class="muted">"Belum ada siswa. Tambahkan siswa atau import dari Excel."</p> }.into_any()
                        } else {
                            view! {
                                <div class="table-wrap">
                                    <table class="data-table">
                                        <thead>
                                            <tr>
                                                <th>"#"</th>
                                                <th>"Nama Siswa"</th>
                                                <th>"Kelas"</th>
                                                <th>"Nilai Akhir"</th>
                                                <th>"Predikat"</th>
                                            </tr>
                                        </thead>
                                        <tbody>
                                            {list.into_iter().take(5).map(|r| {
                                                let badge_cls = if r.tuntas { "badge badge-success" } else { "badge badge-danger" };
                                                view! {
                                                    <tr>
                                                        <td><strong>{format!("#{}", r.peringkat)}</strong></td>
                                                        <td>{r.student.nama}</td>
                                                        <td><span class="tag">{r.nama_kelas}</span></td>
                                                        <td><strong>{format!("{:.2}", r.nilai_akhir)}</strong></td>
                                                        <td><span class=badge_cls>{r.predikat}</span></td>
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
                    <div class="card-header">
                        <h3>"📢 Pengumuman & Jadwal Kelas"</h3>
                        <button class="btn btn-sm btn-outline" on:click=move |_| active_tab.set(PageTab::Materials)>
                            "Kelola Materi & Info →"
                        </button>
                    </div>
                    <div class="stack-sm">
                        {move || {
                            let st = state.get();
                            st.announcements.iter().take(3).cloned().map(|a| {
                                let cls_name = st.class_name(&a.class_id);
                                view! {
                                    <div class="announce-item">
                                        <div class="announce-top">
                                            <strong>{a.judul}</strong>
                                            <span class="tag">{cls_name}</span>
                                        </div>
                                        <p class="muted-sm">{a.isi}</p>
                                        <span class="tiny-meta">{a.tanggal}</span>
                                    </div>
                                }
                            }).collect_view()
                        }}
                    </div>

                    <div class="divider"></div>
                    <h4 class="sub-heading">"Akses Cepat"</h4>
                    <div class="quick-actions">
                        <button class="btn btn-sm btn-outline" on:click=move |_| active_tab.set(PageTab::Classes)>"+ Kelas Custom"</button>
                        <button class="btn btn-sm btn-outline" on:click=move |_| active_tab.set(PageTab::Students)>"+ Tambah Siswa"</button>
                        <button class="btn btn-sm btn-outline" on:click=move |_| active_tab.set(PageTab::Attendance)>"+ Buka Absensi"</button>
                        <button class="btn btn-sm btn-outline" on:click=move |_| active_tab.set(PageTab::Quizzes)>"+ Buat Ujian / Soal"</button>
                        <button class="btn btn-sm btn-outline" on:click=move |_| active_tab.set(PageTab::Grades)>"+ Input Nilai"</button>
                        <button class="btn btn-sm btn-outline" on:click=move |_| {
                            notify.run("Menampilkan pratinjau Portal Siswa.".to_string());
                            active_tab.set(PageTab::StudentPortal);
                        }>"🎓 Pratinjau Portal Siswa"</button>
                    </div>
                </div>
            </div>
        </div>
    }
}
