use crate::excel::export_report_xlsx;
use crate::models::LmsState;
use crate::ranking::{hitung_analitik, hitung_peringkat};
use crate::storage::download_bytes;
use leptos::prelude::*;

#[component]
pub fn RankingView(state: RwSignal<LmsState>, notify: Callback<String>) -> impl IntoView {
    let filter_class = RwSignal::new("ALL".to_string());

    let ranked = Memo::new(move |_| {
        let fc = filter_class.get();
        let arg = if fc == "ALL" { None } else { Some(fc) };
        hitung_peringkat(&state.get(), arg.as_deref())
    });

    let analytics = Memo::new(move |_| hitung_analitik(&ranked.get()));

    let on_export_excel = move |_| {
        let fc = filter_class.get();
        let arg = if fc == "ALL" { None } else { Some(fc) };
        match export_report_xlsx(&state.get(), arg.as_deref()) {
            Ok(bytes) => {
                let filename = "Peringkat_Sosiologi_SMA_Al_Irsyad.xlsx";
                match download_bytes(
                    &bytes,
                    filename,
                    "application/vnd.openxmlformats-officedocument.spreadsheetml.sheet",
                ) {
                    Ok(_) => notify.run(format!("Berhasil mengunduh '{}'.", filename)),
                    Err(e) => notify.run(e),
                }
            }
            Err(e) => notify.run(format!("Gagal export Excel: {}", e)),
        }
    };

    let on_print = move |_| {
        if let Some(win) = web_sys::window() {
            let _ = win.print();
        }
    };

    view! {
        <div class="page-section">
            <div class="section-header">
                <div>
                    <h2>"🏆 Peringkat & Analitik Sosiologi"</h2>
                    <p class="muted">"Peringkat dihitung otomatis dari bobot Kehadiran, Tugas, UH, UTS, dan UAS tiap kelas custom."</p>
                </div>
                <div class="toolbar">
                    <select
                        class="select-lg"
                        prop:value=filter_class
                        on:change=move |ev| filter_class.set(event_target_value(&ev))
                    >
                        <option value="ALL">"Semua Kelas (Lintas Kelas)"</option>
                        {move || state.get().classes.into_iter().map(|c| {
                            view! { <option value=c.id.clone()>{c.nama}</option> }
                        }).collect_view()}
                    </select>
                    <button class="btn btn-primary" on:click=on_export_excel>"📥 Export Excel (.xlsx)"</button>
                    <button class="btn btn-outline" on:click=on_print>"🖨️ Cetak / PDF"</button>
                </div>
            </div>

            // Podium Top 3
            {move || {
                let list = ranked.get();
                if list.is_empty() {
                    view! { <div class="card"><p class="muted">"Belum ada data peringkat."</p></div> }.into_any()
                } else {
                    let top3: Vec<_> = list.iter().take(3).cloned().collect();
                    view! {
                        <div class="podium-grid">
                            {top3.into_iter().map(|r| {
                                let medal = match r.peringkat {
                                    1 => "🥇 Juara 1",
                                    2 => "🥈 Juara 2",
                                    3 => "🥉 Juara 3",
                                    _ => "🏅 Top 3",
                                };
                                let card_cls = if r.peringkat == 1 { "podium-card gold" } else { "podium-card" };
                                view! {
                                    <div class=card_cls>
                                        <div class="podium-medal">{medal}</div>
                                        <h4>{r.student.nama.clone()}</h4>
                                        <div class="podium-meta">{format!("NIS {} • {}", r.student.nis, r.nama_kelas)}</div>
                                        <div class="podium-score">{format!("{:.2}", r.nilai_akhir)}</div>
                                        <div class="tiny-meta">{format!("Predikat {} • Hadir {:.0}%", r.predikat, r.kehadiran_pct)}</div>
                                    </div>
                                }
                            }).collect_view()}
                        </div>
                    }.into_any()
                }
            }}

            // Analitik Distribusi
            <div class="stats-grid">
                <div class="stat-card">
                    <div class="stat-label">"Rata-rata Kelas"</div>
                    <div class="stat-value">{move || format!("{:.2}", analytics.get().rata_rata)}</div>
                </div>
                <div class="stat-card">
                    <div class="stat-label">"Nilai Tertinggi / Terendah"</div>
                    <div class="stat-value">{move || format!("{:.1} / {:.1}", analytics.get().tertinggi, analytics.get().terendah)}</div>
                </div>
                <div class="stat-card">
                    <div class="stat-label">"Ketuntasan KKM"</div>
                    <div class="stat-value">{move || format!("{}/{} ({:.0}%)", analytics.get().jumlah_tuntas, analytics.get().total_siswa, analytics.get().persentase_tuntas)}</div>
                </div>
                <div class="stat-card">
                    <div class="stat-label">"Distribusi Predikat"</div>
                    <div class="predikat-row">
                        <span class="badge badge-success">{move || format!("A: {}", analytics.get().count_a)}</span>
                        <span class="badge badge-info">{move || format!("B: {}", analytics.get().count_b)}</span>
                        <span class="badge badge-warn">{move || format!("C: {}", analytics.get().count_c)}</span>
                        <span class="badge badge-danger">{move || format!("D: {}", analytics.get().count_d)}</span>
                    </div>
                </div>
            </div>

            // Tabel Peringkat Lengkap
            <div class="card">
                <div class="table-wrap">
                    <table class="data-table">
                        <thead>
                            <tr>
                                <th>"Peringkat"</th>
                                <th>"NIS"</th>
                                <th>"Nama Siswa"</th>
                                <th>"Kelas"</th>
                                <th>"Hadir"</th>
                                <th>"Tugas"</th>
                                <th>"UH"</th>
                                <th>"UTS"</th>
                                <th>"UAS"</th>
                                <th>"Nilai Akhir"</th>
                                <th>"Predikat"</th>
                                <th>"Status KKM"</th>
                            </tr>
                        </thead>
                        <tbody>
                            {move || ranked.get().into_iter().map(|r| {
                                let status_cls = if r.tuntas { "badge badge-success" } else { "badge badge-danger" };
                                let status_lbl = if r.tuntas { "Tuntas" } else { "Remedial" };
                                view! {
                                    <tr>
                                        <td><strong>{format!("#{}", r.peringkat)}</strong></td>
                                        <td><code>{r.student.nis}</code></td>
                                        <td><strong>{r.student.nama}</strong></td>
                                        <td><span class="tag">{r.nama_kelas}</span></td>
                                        <td>{format!("{:.0}%", r.kehadiran_pct)}</td>
                                        <td>{format!("{:.1}", r.nilai_tugas)}</td>
                                        <td>{format!("{:.1}", r.nilai_uh)}</td>
                                        <td>{format!("{:.1}", r.nilai_uts)}</td>
                                        <td>{format!("{:.1}", r.nilai_uas)}</td>
                                        <td><strong>{format!("{:.2}", r.nilai_akhir)}</strong></td>
                                        <td><strong>{r.predikat}</strong></td>
                                        <td><span class=status_cls>{status_lbl}</span></td>
                                    </tr>
                                }
                            }).collect_view()}
                        </tbody>
                    </table>
                </div>
            </div>
        </div>
    }
}
