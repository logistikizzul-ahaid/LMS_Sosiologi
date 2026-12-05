use crate::models::LmsState;
use crate::seed::{create_default_state, create_empty_state};
use leptos::prelude::*;

#[component]
pub fn SettingsView(state: RwSignal<LmsState>, notify: Callback<String>) -> impl IntoView {
    let initial = state.get_untracked().settings;
    let nama_sekolah = RwSignal::new(initial.nama_sekolah);
    let mapel = RwSignal::new(initial.mata_pelajaran);
    let tahun_ajaran = RwSignal::new(initial.tahun_ajaran);
    let semester = RwSignal::new(initial.semester);
    let nama_guru = RwSignal::new(initial.nama_guru);
    let samarkan = RwSignal::new(initial.samarkan_nama_di_mode_siswa);
    let tampilkan_demo = RwSignal::new(initial.tampilkan_akun_demo);

    let on_save = move |ev: leptos::ev::SubmitEvent| {
        ev.prevent_default();
        state.update(|st| {
            st.settings.nama_sekolah = nama_sekolah.get().trim().to_string();
            st.settings.mata_pelajaran = mapel.get().trim().to_string();
            st.settings.tahun_ajaran = tahun_ajaran.get().trim().to_string();
            st.settings.semester = semester.get().trim().to_string();
            st.settings.nama_guru = nama_guru.get().trim().to_string();
            st.settings.samarkan_nama_di_mode_siswa = samarkan.get();
            st.settings.tampilkan_akun_demo = tampilkan_demo.get();
        });
        notify.run("Pengaturan sekolah dan mata pelajaran disimpan.".to_string());
    };

    view! {
        <div class="page-section">
            <div class="section-header">
                <div>
                    <h2>"⚙️ Pengaturan LMS"</h2>
                    <p class="muted">"Sesuaikan identitas sekolah, semester aktif, privasi peringkat siswa, dan pengelolaan data awal."</p>
                </div>
            </div>

            <div class="two-col-grid">
                <form class="card form-card" on:submit=on_save>
                    <h3>"Identitas Sekolah & Mata Pelajaran"</h3>
                    <div class="form-row">
                        <label>"Nama Sekolah"</label>
                        <input type="text" prop:value=nama_sekolah on:input=move |ev| nama_sekolah.set(event_target_value(&ev)) />
                    </div>
                    <div class="form-row">
                        <label>"Mata Pelajaran"</label>
                        <input type="text" prop:value=mapel on:input=move |ev| mapel.set(event_target_value(&ev)) />
                    </div>
                    <div class="form-grid-2">
                        <div class="form-row">
                            <label>"Tahun Ajaran"</label>
                            <input type="text" prop:value=tahun_ajaran on:input=move |ev| tahun_ajaran.set(event_target_value(&ev)) />
                        </div>
                        <div class="form-row">
                            <label>"Semester"</label>
                            <select prop:value=semester on:change=move |ev| semester.set(event_target_value(&ev))>
                                <option value="Ganjil">"Ganjil"</option>
                                <option value="Genap">"Genap"</option>
                            </select>
                        </div>
                    </div>
                    <div class="form-row">
                        <label>"Nama Guru Pengampu"</label>
                        <input type="text" prop:value=nama_guru on:input=move |ev| nama_guru.set(event_target_value(&ev)) />
                    </div>
                    <label class="checkbox-row">
                        <input
                            type="checkbox"
                            prop:checked=samarkan
                            on:change=move |ev| samarkan.set(event_target_checked(&ev))
                        />
                        <span>"Samarkan nama siswa lain di papan peringkat Portal Siswa (privasi nilai)"</span>
                    </label>
                    <label class="checkbox-row">
                        <input
                            type="checkbox"
                            prop:checked=tampilkan_demo
                            on:change=move |ev| tampilkan_demo.set(event_target_checked(&ev))
                        />
                        <span>"Tampilkan info akun demo di halaman Login"</span>
                    </label>
                    <button type="submit" class="btn btn-primary mt-sm">"Simpan Pengaturan"</button>
                </form>

                <div class="card">
                    <h3>"Pengelolaan Data & Reset"</h3>
                    <p class="muted-sm">
                        "Anda dapat memuat ulang data contoh Sosiologi SMA Al Irsyad atau mengosongkan seluruh data jika ingin mulai dari nol lalu mengimpor data sekolah via Excel."
                    </p>
                    <div class="stack-sm mt-sm">
                        <button
                            class="btn btn-secondary"
                            on:click=move |_| {
                                state.set(create_default_state());
                                notify.run("Data contoh SMA Al Irsyad berhasil dimuat ulang.".to_string());
                            }
                        >"🔄 Muat Ulang Data Contoh"</button>
                        <button
                            class="btn btn-danger"
                            on:click=move |_| {
                                state.set(create_empty_state());
                                notify.run("Seluruh data dikosongkan. Siap untuk import Excel baru.".to_string());
                            }
                        >"🗑️ Kosongkan Semua Data (Mulai Bersih)"</button>
                    </div>
                </div>
            </div>
        </div>
    }
}
