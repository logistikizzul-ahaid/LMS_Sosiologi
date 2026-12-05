use crate::models::{LmsState, UserAccount, UserRole};
use leptos::prelude::*;

#[component]
pub fn LoginView(
    state: RwSignal<LmsState>,
    on_login: Callback<UserAccount>,
) -> impl IntoView {
    let username = RwSignal::new(String::new());
    let password = RwSignal::new(String::new());
    let error_msg = RwSignal::new(Option::<String>::None);

    let try_login = move |u: String, p: String| {
        let u_trim = u.trim();
        let st = state.get_untracked();
        if let Some(acc) = st
            .accounts
            .iter()
            .find(|a| a.username.eq_ignore_ascii_case(u_trim) && a.password == p)
            .cloned()
        {
            if !acc.aktif {
                error_msg.set(Some("Akun Anda sedang dinonaktifkan oleh Admin.".to_string()));
                return;
            }
            error_msg.set(None);
            on_login.run(acc);
        } else {
            error_msg.set(Some("Username / NIS atau Password salah.".to_string()));
        }
    };

    let on_submit = move |ev: leptos::ev::SubmitEvent| {
        ev.prevent_default();
        try_login(username.get(), password.get());
    };

    view! {
        <div class="login-page">
            <div class="login-card">
                <div class="login-header">
                    <div class="brand-logo login-logo">"AI"</div>
                    <div>
                        <h1>{move || state.get().settings.nama_sekolah}</h1>
                        <p class="muted-sm">
                            {move || format!(
                                "LMS Mata Pelajaran {} • Tahun Ajaran {} ({})",
                                state.get().settings.mata_pelajaran,
                                state.get().settings.tahun_ajaran,
                                state.get().settings.semester
                            )}
                        </p>
                    </div>
                </div>

                <form class="form-card mt-sm" on:submit=on_submit>
                    <div class="form-row">
                        <label>"Username / NIS"</label>
                        <input
                            type="text"
                            placeholder="Contoh: admin, guru, atau NIS siswa (20261001)"
                            prop:value=username
                            on:input=move |ev| username.set(event_target_value(&ev))
                            required
                        />
                    </div>
                    <div class="form-row">
                        <label>"Password"</label>
                        <input
                            type="password"
                            placeholder="Masukkan password..."
                            prop:value=password
                            on:input=move |ev| password.set(event_target_value(&ev))
                            required
                        />
                    </div>

                    {move || error_msg.get().map(|err| view! {
                        <div class="alert alert-danger">{err}</div>
                    })}

                    <button type="submit" class="btn btn-primary btn-full">"🔐 Masuk ke LMS"</button>
                </form>

                {move || state.get().settings.tampilkan_akun_demo.then(|| view! {
                    <div class="demo-box">
                        <div class="demo-title">"Akun Bawaan (Klik untuk Isi Cepat):"</div>
                        <div class="demo-grid">
                            <button
                                type="button"
                                class="demo-btn"
                                on:click=move |_| {
                                    username.set("admin".to_string());
                                    password.set("admin123".to_string());
                                }
                            >
                                <strong>"🛡️ Admin"</strong>
                                <span>"admin / admin123"</span>
                            </button>
                            <button
                                type="button"
                                class="demo-btn"
                                on:click=move |_| {
                                    username.set("guru".to_string());
                                    password.set("guru123".to_string());
                                }
                            >
                                <strong>"👨‍🏫 Guru Sosiologi"</strong>
                                <span>"guru / guru123"</span>
                            </button>
                            <button
                                type="button"
                                class="demo-btn"
                                on:click=move |_| {
                                    let first_stu = state.get_untracked().accounts.into_iter().find(|a| a.role == UserRole::Siswa);
                                    if let Some(stu) = first_stu {
                                        username.set(stu.username);
                                        password.set(stu.password);
                                    } else {
                                        username.set("20261001".to_string());
                                        password.set("siswa123".to_string());
                                    }
                                }
                            >
                                <strong>"🎓 Siswa (X-A)"</strong>
                                <span>"20261001 / siswa123"</span>
                            </button>
                        </div>
                        <p class="tiny-meta mt-sm">
                            "Semua siswa baru (dari tambah manual atau Import Excel) otomatis mendapat akun login dengan Username = NIS dan Password default: siswa123. Kotak info ini dapat disembunyikan di menu Pengaturan."
                        </p>
                    </div>
                })}
            </div>
        </div>
    }
}
