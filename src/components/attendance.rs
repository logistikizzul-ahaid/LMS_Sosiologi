use crate::models::{AttendanceStatus, LmsState, SessionRecord};
use leptos::prelude::*;
use std::collections::BTreeMap;

#[component]
pub fn AttendanceView(state: RwSignal<LmsState>, notify: Callback<String>) -> impl IntoView {
    let selected_class = RwSignal::new(
        state
            .get_untracked()
            .classes
            .first()
            .map(|c| c.id.clone())
            .unwrap_or_default(),
    );
    let selected_session = RwSignal::new(
        state
            .get_untracked()
            .sessions
            .first()
            .map(|s| s.id.clone())
            .unwrap_or_default(),
    );

    let new_pertemuan = RwSignal::new("1".to_string());
    let new_tanggal = RwSignal::new("2026-12-05".to_string());
    let new_topik = RwSignal::new(String::new());
    let new_bap = RwSignal::new(String::new());
    let new_kode_absen = RwSignal::new(String::new());
    let new_absen_dibuka = RwSignal::new(true);

    let on_create_session = move |ev: leptos::ev::SubmitEvent| {
        ev.prevent_default();
        let cid = selected_class.get();
        if cid.is_empty() {
            notify.run("Pilih atau buat kelas terlebih dahulu.".to_string());
            return;
        }
        let topik_val = new_topik.get().trim().to_string();
        if topik_val.is_empty() {
            notify.run("Topik pertemuan wajib diisi.".to_string());
            return;
        }

        let pert = new_pertemuan.get().trim().parse::<u32>().unwrap_or(1);
        let open_self = new_absen_dibuka.get();
        let mut new_id_out = String::new();

        state.update(|st| {
            let mut abs = BTreeMap::new();
            if !open_self {
                for stu in st.students.iter().filter(|s| s.class_id == cid) {
                    abs.insert(stu.id.clone(), AttendanceStatus::Hadir);
                }
            }
            let id = st.gen_id("ses");
            new_id_out = id.clone();
            st.sessions.push(SessionRecord {
                id,
                class_id: cid,
                pertemuan_ke: pert,
                tanggal: new_tanggal.get(),
                topik: topik_val.clone(),
                catatan_bap: new_bap.get().trim().to_string(),
                absensi: abs,
                absen_dibuka: open_self,
                kode_absen: new_kode_absen.get().trim().to_string(),
            });
        });

        selected_session.set(new_id_out);
        new_topik.set(String::new());
        new_bap.set(String::new());
        new_kode_absen.set(String::new());
        notify.run(format!("Pertemuan '{}' berhasil dibuat.", topik_val));
    };

    view! {
        <div class="page-section">
            <div class="section-header">
                <div>
                    <h2>"🗓️ Pertemuan, BAP, & Presensi (Guru + Mandiri Siswa)"</h2>
                    <p class="muted">"Buka sesi absensi agar siswa bisa absen mandiri dari Portal Siswa, atau isi presensi langsung oleh guru."</p>
                </div>
                <select
                    class="select-lg"
                    prop:value=selected_class
                    on:change=move |ev| {
                        let cid = event_target_value(&ev);
                        selected_class.set(cid.clone());
                        let first_ses = state.get_untracked().sessions.into_iter().find(|s| s.class_id == cid).map(|s| s.id).unwrap_or_default();
                        selected_session.set(first_ses);
                    }
                >
                    {move || state.get().classes.into_iter().map(|c| {
                        view! { <option value=c.id.clone()>{c.nama}</option> }
                    }).collect_view()}
                </select>
            </div>

            <div class="two-col-grid">
                <div class="stack-md">
                    <form class="card form-card" on:submit=on_create_session>
                        <h3>"➕ Buat Pertemuan & Sesi Absensi"</h3>
                        <div class="form-grid-2">
                            <div class="form-row">
                                <label>"Pertemuan Ke-"</label>
                                <input type="number" min="1" prop:value=new_pertemuan on:input=move |ev| new_pertemuan.set(event_target_value(&ev)) />
                            </div>
                            <div class="form-row">
                                <label>"Tanggal"</label>
                                <input type="date" prop:value=new_tanggal on:input=move |ev| new_tanggal.set(event_target_value(&ev)) />
                            </div>
                        </div>
                        <div class="form-row">
                            <label>"Topik Bahasan Sosiologi *"</label>
                            <input type="text" placeholder="Contoh: Struktur & Stratifikasi Sosial" prop:value=new_topik on:input=move |ev| new_topik.set(event_target_value(&ev)) required />
                        </div>
                        <div class="form-row">
                            <label>"Kode Absen (Opsional)"</label>
                            <input type="text" placeholder="Kosongkan jika siswa boleh absen tanpa kode" prop:value=new_kode_absen on:input=move |ev| new_kode_absen.set(event_target_value(&ev)) />
                        </div>
                        <label class="checkbox-row">
                            <input
                                type="checkbox"
                                prop:checked=new_absen_dibuka
                                on:change=move |ev| new_absen_dibuka.set(event_target_checked(&ev))
                            />
                            <span>"Buka Absen Mandiri untuk Siswa di Portal Siswa"</span>
                        </label>
                        <div class="form-row">
                            <label>"Catatan Berita Acara Pembelajaran (BAP)"</label>
                            <textarea rows="2" placeholder="Ringkasan jalannya diskusi/kegiatan kelas..." prop:value=new_bap on:input=move |ev| new_bap.set(event_target_value(&ev))></textarea>
                        </div>
                        <button type="submit" class="btn btn-primary">"Simpan Pertemuan"</button>
                    </form>

                    <div class="card">
                        <h3>"Daftar Pertemuan Kelas"</h3>
                        <div class="stack-xs">
                            {move || {
                                let cid = selected_class.get();
                                let cur = selected_session.get();
                                let list: Vec<_> = state.get().sessions.into_iter().filter(|s| s.class_id == cid).collect();
                                if list.is_empty() {
                                    view! { <p class="muted">"Belum ada pertemuan di kelas ini."</p> }.into_any()
                                } else {
                                    list.into_iter().map(|ses| {
                                        let is_active = ses.id == cur;
                                        let sid = ses.id.clone();
                                        let sid_tog = ses.id.clone();
                                        let sid_del = ses.id.clone();
                                        let cls_item = if is_active { "session-pill active" } else { "session-pill" };
                                        let badge_cls = if ses.absen_dibuka { "badge badge-success" } else { "badge badge-muted" };
                                        let badge_txt = if ses.absen_dibuka { "Absen Dibuka" } else { "Tutup" };
                                        view! {
                                            <div class=cls_item>
                                                <div class="session-pill-main" on:click=move |_| selected_session.set(sid.clone())>
                                                    <strong>{format!("P{}: {}", ses.pertemuan_ke, ses.topik)}</strong>
                                                    <span class="tiny-meta">{ses.tanggal}</span>
                                                </div>
                                                <div class="btn-group">
                                                    <span class=badge_cls>{badge_txt}</span>
                                                    <button class="btn btn-xs btn-outline" on:click=move |_| {
                                                        state.update(|st| {
                                                            if let Some(rec) = st.sessions.iter_mut().find(|x| x.id == sid_tog) {
                                                                rec.absen_dibuka = !rec.absen_dibuka;
                                                            }
                                                        });
                                                    }>"Buka/Tutup"</button>
                                                    <button class="btn btn-xs btn-danger" on:click=move |_| {
                                                        state.update(|st| st.sessions.retain(|x| x.id != sid_del));
                                                        notify.run("Pertemuan dihapus.".to_string());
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

                <div class="card">
                    {move || {
                        let st = state.get();
                        let cid = selected_class.get();
                        let sid = selected_session.get();
                        let ses_opt = st.sessions.iter().find(|s| s.id == sid && s.class_id == cid).cloned()
                            .or_else(|| st.sessions.iter().find(|s| s.class_id == cid).cloned());

                        match ses_opt {
                            None => view! { <p class="muted">"Pilih atau buat pertemuan terlebih dahulu untuk mengisi presensi siswa."</p> }.into_any(),
                            Some(ses) => {
                                let students_in_class: Vec<_> = st.students.iter().filter(|s| s.class_id == cid).cloned().collect();
                                let ses_id_all = ses.id.clone();
                                let ses_id_rows = ses.id.clone();
                                let kode_info = if ses.kode_absen.is_empty() {
                                    "Tanpa kode".to_string()
                                } else {
                                    format!("Kode: {}", ses.kode_absen)
                                };
                                view! {
                                    <div>
                                        <div class="card-header">
                                            <div>
                                                <h3>{format!("Presensi Pertemuan {}: {}", ses.pertemuan_ke, ses.topik)}</h3>
                                                <p class="tiny-meta">{format!("Tanggal: {} • {} • BAP: {}", ses.tanggal, kode_info, if ses.catatan_bap.is_empty() { "-" } else { &ses.catatan_bap })}</p>
                                            </div>
                                            <button class="btn btn-sm btn-secondary" on:click=move |_| {
                                                let cid_inner = selected_class.get();
                                                state.update(|s| {
                                                    let stu_ids: Vec<_> = s.students.iter().filter(|x| x.class_id == cid_inner).map(|x| x.id.clone()).collect();
                                                    if let Some(rec) = s.sessions.iter_mut().find(|r| r.id == ses_id_all) {
                                                        for id in stu_ids {
                                                            rec.absensi.insert(id, AttendanceStatus::Hadir);
                                                        }
                                                    }
                                                });
                                                notify.run("Semua siswa ditandai Hadir.".to_string());
                                            }>"✓ Hadir Semua"</button>
                                        </div>

                                        <div class="table-wrap">
                                            <table class="data-table">
                                                <thead>
                                                    <tr>
                                                        <th>"NIS"</th>
                                                        <th>"Nama Siswa"</th>
                                                        <th>"Status Kehadiran"</th>
                                                    </tr>
                                                </thead>
                                                <tbody>
                                                    {students_in_class.into_iter().map(|stu| {
                                                        let current_opt = ses.absensi.get(&stu.id).copied();
                                                        let sid_row = ses_id_rows.clone();
                                                        let stu_id = stu.id.clone();
                                                        view! {
                                                            <tr>
                                                                <td><code>{stu.nis}</code></td>
                                                                <td>
                                                                    <strong>{stu.nama}</strong>
                                                                    {current_opt.is_none().then(|| view! {
                                                                        <span class="tiny-meta">" (Belum absen)"</span>
                                                                    })}
                                                                </td>
                                                                <td>
                                                                    <div class="att-btn-group">
                                                                        {[
                                                                            AttendanceStatus::Hadir,
                                                                            AttendanceStatus::Izin,
                                                                            AttendanceStatus::Sakit,
                                                                            AttendanceStatus::Alpha,
                                                                        ].into_iter().map(|st_opt| {
                                                                            let active = current_opt == Some(st_opt);
                                                                            let btn_cls = if active {
                                                                                match st_opt {
                                                                                    AttendanceStatus::Hadir => "att-btn active-hadir",
                                                                                    AttendanceStatus::Izin => "att-btn active-izin",
                                                                                    AttendanceStatus::Sakit => "att-btn active-sakit",
                                                                                    AttendanceStatus::Alpha => "att-btn active-alpha",
                                                                                }
                                                                            } else {
                                                                                "att-btn"
                                                                            };
                                                                            let s_target = sid_row.clone();
                                                                            let u_target = stu_id.clone();
                                                                            view! {
                                                                                <button
                                                                                    type="button"
                                                                                    class=btn_cls
                                                                                    on:click=move |_| {
                                                                                        state.update(|s| {
                                                                                            if let Some(rec) = s.sessions.iter_mut().find(|r| r.id == s_target) {
                                                                                                rec.absensi.insert(u_target.clone(), st_opt);
                                                                                            }
                                                                                        });
                                                                                    }
                                                                                >{st_opt.label()}</button>
                                                                            }
                                                                        }).collect_view()}
                                                                    </div>
                                                                </td>
                                                            </tr>
                                                        }
                                                    }).collect_view()}
                                                </tbody>
                                            </table>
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
