use crate::models::{Announcement, LmsState, Material};
use leptos::prelude::*;

#[component]
pub fn MaterialsView(state: RwSignal<LmsState>, notify: Callback<String>) -> impl IntoView {
    let filter_class = RwSignal::new("ALL".to_string());

    let m_class = RwSignal::new("ALL".to_string());
    let m_pertemuan = RwSignal::new("1".to_string());
    let m_bab = RwSignal::new(String::new());
    let m_judul = RwSignal::new(String::new());
    let m_cp = RwSignal::new(String::new());
    let m_ringkasan = RwSignal::new(String::new());
    let m_tautan = RwSignal::new(String::new());

    let a_class = RwSignal::new("ALL".to_string());
    let a_judul = RwSignal::new(String::new());
    let a_isi = RwSignal::new(String::new());
    let a_tanggal = RwSignal::new("2026-12-05".to_string());

    let on_add_material = move |ev: leptos::ev::SubmitEvent| {
        ev.prevent_default();
        let judul_val = m_judul.get().trim().to_string();
        if judul_val.is_empty() {
            notify.run("Judul materi Sosiologi wajib diisi.".to_string());
            return;
        }
        let pert = m_pertemuan.get().trim().parse::<u32>().unwrap_or(1);
        state.update(|st| {
            let id = st.gen_id("mat");
            st.materials.push(Material {
                id,
                class_id: m_class.get(),
                pertemuan_ke: pert,
                bab: m_bab.get().trim().to_string(),
                judul: judul_val.clone(),
                capaian_pembelajaran: m_cp.get().trim().to_string(),
                ringkasan: m_ringkasan.get().trim().to_string(),
                tautan_sumber: m_tautan.get().trim().to_string(),
                dipublikasikan: true,
            });
        });
        m_bab.set(String::new());
        m_judul.set(String::new());
        m_cp.set(String::new());
        m_ringkasan.set(String::new());
        m_tautan.set(String::new());
        notify.run(format!("Materi '{}' ditambahkan.", judul_val));
    };

    let on_add_announcement = move |ev: leptos::ev::SubmitEvent| {
        ev.prevent_default();
        let j = a_judul.get().trim().to_string();
        if j.is_empty() {
            return;
        }
        state.update(|st| {
            let id = st.gen_id("ann");
            st.announcements.insert(
                0,
                Announcement {
                    id,
                    class_id: a_class.get(),
                    judul: j,
                    isi: a_isi.get().trim().to_string(),
                    tanggal: a_tanggal.get(),
                    penting: true,
                },
            );
        });
        a_judul.set(String::new());
        a_isi.set(String::new());
        notify.run("Pengumuman diterbitkan.".to_string());
    };

    view! {
        <div class="page-section">
            <div class="section-header">
                <div>
                    <h2>"📚 Materi Sosiologi & Pengumuman"</h2>
                    <p class="muted">"Susun modul ajar Sosiologi, Capaian Pembelajaran, tautan bahan bacaan/video, dan pengumuman kelas."</p>
                </div>
            </div>

            <div class="two-col-grid">
                <div class="stack-md">
                    <form class="card form-card" on:submit=on_add_material>
                        <h3>"➕ Tambah Materi Sosiologi"</h3>
                        <div class="form-grid-2">
                            <div class="form-row">
                                <label>"Untuk Kelas"</label>
                                <select prop:value=m_class on:change=move |ev| m_class.set(event_target_value(&ev))>
                                    <option value="ALL">"Semua Kelas"</option>
                                    {move || state.get().classes.into_iter().map(|c| {
                                        view! { <option value=c.id.clone()>{c.nama}</option> }
                                    }).collect_view()}
                                </select>
                            </div>
                            <div class="form-row">
                                <label>"Pertemuan Ke-"</label>
                                <input type="number" min="1" prop:value=m_pertemuan on:input=move |ev| m_pertemuan.set(event_target_value(&ev)) />
                            </div>
                        </div>

                        <div class="form-row">
                            <label>"Bab / Tema"</label>
                            <input type="text" placeholder="Contoh: Bab 3: Penelitian Sosial" prop:value=m_bab on:input=move |ev| m_bab.set(event_target_value(&ev)) />
                        </div>

                        <div class="form-row">
                            <label>"Judul Materi *"</label>
                            <input type="text" placeholder="Judul topik pembelajaran" prop:value=m_judul on:input=move |ev| m_judul.set(event_target_value(&ev)) required />
                        </div>

                        <div class="form-row">
                            <label>"Capaian / Tujuan Pembelajaran"</label>
                            <input type="text" placeholder="Peserta didik mampu..." prop:value=m_cp on:input=move |ev| m_cp.set(event_target_value(&ev)) />
                        </div>

                        <div class="form-row">
                            <label>"Ringkasan Materi"</label>
                            <textarea rows="3" placeholder="Poin penting materi sosiologi..." prop:value=m_ringkasan on:input=move |ev| m_ringkasan.set(event_target_value(&ev))></textarea>
                        </div>

                        <div class="form-row">
                            <label>"Tautan Slide / PDF / Video (Opsional)"</label>
                            <input type="url" placeholder="https://..." prop:value=m_tautan on:input=move |ev| m_tautan.set(event_target_value(&ev)) />
                        </div>

                        <button type="submit" class="btn btn-primary">"Simpan Materi"</button>
                    </form>

                    <form class="card form-card" on:submit=on_add_announcement>
                        <h3>"📢 Buat Pengumuman"</h3>
                        <div class="form-grid-2">
                            <div class="form-row">
                                <label>"Target Kelas"</label>
                                <select prop:value=a_class on:change=move |ev| a_class.set(event_target_value(&ev))>
                                    <option value="ALL">"Semua Kelas"</option>
                                    {move || state.get().classes.into_iter().map(|c| {
                                        view! { <option value=c.id.clone()>{c.nama}</option> }
                                    }).collect_view()}
                                </select>
                            </div>
                            <div class="form-row">
                                <label>"Tanggal"</label>
                                <input type="date" prop:value=a_tanggal on:input=move |ev| a_tanggal.set(event_target_value(&ev)) />
                            </div>
                        </div>
                        <div class="form-row">
                            <label>"Judul Pengumuman *"</label>
                            <input type="text" prop:value=a_judul on:input=move |ev| a_judul.set(event_target_value(&ev)) required />
                        </div>
                        <div class="form-row">
                            <label>"Isi Pengumuman"</label>
                            <textarea rows="2" prop:value=a_isi on:input=move |ev| a_isi.set(event_target_value(&ev))></textarea>
                        </div>
                        <button type="submit" class="btn btn-secondary">"Terbitkan Pengumuman"</button>
                    </form>
                </div>

                <div class="card">
                    <div class="card-header">
                        <h3>"Daftar Modul & Materi Sosiologi"</h3>
                        <select prop:value=filter_class on:change=move |ev| filter_class.set(event_target_value(&ev))>
                            <option value="ALL">"Semua Kelas"</option>
                            {move || state.get().classes.into_iter().map(|c| {
                                view! { <option value=c.id.clone()>{c.nama}</option> }
                            }).collect_view()}
                        </select>
                    </div>

                    <div class="stack-sm">
                        {move || {
                            let st = state.get();
                            let fc = filter_class.get();
                            st.materials.iter().filter(|m| fc == "ALL" || m.class_id == "ALL" || m.class_id == fc).cloned().map(|m| {
                                let cname = st.class_name(&m.class_id);
                                let mid_toggle = m.id.clone();
                                let mid_del = m.id.clone();
                                let pub_label = if m.dipublikasikan { "Terbit" } else { "Draft" };
                                let pub_cls = if m.dipublikasikan { "badge badge-success" } else { "badge badge-muted" };
                                view! {
                                    <div class="material-item">
                                        <div class="class-card-top">
                                            <div>
                                                <span class="tag">{cname}</span>
                                                <span class="tag">{format!("Pertemuan {}", m.pertemuan_ke)}</span>
                                                <span class=pub_cls>{pub_label}</span>
                                            </div>
                                            <div class="btn-group">
                                                <button class="btn btn-xs btn-outline" on:click=move |_| {
                                                    state.update(|s| {
                                                        if let Some(item) = s.materials.iter_mut().find(|x| x.id == mid_toggle) {
                                                            item.dipublikasikan = !item.dipublikasikan;
                                                        }
                                                    });
                                                }>"Toggle Status"</button>
                                                <button class="btn btn-xs btn-danger" on:click=move |_| {
                                                    state.update(|s| s.materials.retain(|x| x.id != mid_del));
                                                    notify.run("Materi dihapus.".to_string());
                                                }>"Hapus"</button>
                                            </div>
                                        </div>
                                        {(!m.bab.is_empty()).then(|| view! { <div class="tiny-meta">{m.bab.clone()}</div> })}
                                        <h4>{m.judul.clone()}</h4>
                                        {(!m.capaian_pembelajaran.is_empty()).then(|| view! {
                                            <p class="cp-box"><strong>"CP: "</strong>{m.capaian_pembelajaran.clone()}</p>
                                        })}
                                        <p class="muted-sm">{m.ringkasan.clone()}</p>
                                        {(!m.tautan_sumber.is_empty()).then(|| view! {
                                            <a class="link-ext" href=m.tautan_sumber.clone() target="_blank" rel="noopener noreferrer">"🔗 Buka Tautan Sumber Belajar"</a>
                                        })}
                                    </div>
                                }
                            }).collect_view()
                        }}
                    </div>
                </div>
            </div>
        </div>
    }
}
