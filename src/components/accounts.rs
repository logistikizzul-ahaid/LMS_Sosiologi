use crate::models::{LmsState, UserAccount, UserRole};
use crate::seed::ensure_default_accounts;
use leptos::prelude::*;

#[component]
pub fn AccountsView(state: RwSignal<LmsState>, notify: Callback<String>) -> impl IntoView {
    let filter_role = RwSignal::new("ALL".to_string());
    let search_q = RwSignal::new(String::new());

    let edit_id = RwSignal::new(Option::<String>::None);
    let username = RwSignal::new(String::new());
    let password = RwSignal::new(String::new());
    let nama = RwSignal::new(String::new());
    let role = RwSignal::new("Guru".to_string());
    let linked_student = RwSignal::new(String::new());

    let reset_form = move || {
        edit_id.set(None);
        username.set(String::new());
        password.set(String::new());
        nama.set(String::new());
        role.set("Guru".to_string());
        linked_student.set(String::new());
    };

    let on_save = move |ev: leptos::ev::SubmitEvent| {
        ev.prevent_default();
        let u_val = username.get().trim().to_string();
        let p_val = password.get().trim().to_string();
        let n_val = nama.get().trim().to_string();
        if u_val.is_empty() || p_val.is_empty() || n_val.is_empty() {
            notify.run("Username, Password, dan Nama Lengkap wajib diisi.".to_string());
            return;
        }

        let role_enum = match role.get().as_str() {
            "Admin" => UserRole::Admin,
            "Siswa" => UserRole::Siswa,
            _ => UserRole::Guru,
        };
        let stu_opt = if role_enum == UserRole::Siswa && !linked_student.get().is_empty() {
            Some(linked_student.get())
        } else {
            None
        };

        let cur_edit = edit_id.get();
        let mut duplicate = false;
        state.update(|st| {
            let clash = st.accounts.iter().any(|a| {
                a.username.eq_ignore_ascii_case(&u_val)
                    && cur_edit.as_deref() != Some(a.id.as_str())
            });
            if clash {
                duplicate = true;
                return;
            }

            if let Some(id) = cur_edit {
                if let Some(acc) = st.accounts.iter_mut().find(|a| a.id == id) {
                    acc.username = u_val.clone();
                    acc.password = p_val;
                    acc.nama = n_val.clone();
                    acc.role = role_enum;
                    acc.student_id = stu_opt;
                }
            } else {
                let id = st.gen_id("acc");
                st.accounts.push(UserAccount {
                    id,
                    username: u_val.clone(),
                    password: p_val,
                    nama: n_val.clone(),
                    role: role_enum,
                    student_id: stu_opt,
                    aktif: true,
                });
            }
        });

        if duplicate {
            notify.run(format!("Username '{}' sudah digunakan akun lain.", u_val));
            return;
        }

        notify.run(format!("Akun '{}' ({}) disimpan.", u_val, role_enum.label()));
        reset_form();
    };

    let on_sync_students = move |_| {
        state.update(|st| ensure_default_accounts(st));
        notify.run("Seluruh siswa sudah memiliki akun login (Username = NIS, Password default = siswa123).".to_string());
    };

    view! {
        <div class="page-section">
            <div class="section-header">
                <div>
                    <h2>"🔐 Manajemen Akun (Admin, Guru, Siswa)"</h2>
                    <p class="muted">"Kelola akun login pengguna LMS, reset password, atau aktif/nonaktifkan akses."</p>
                </div>
                <button class="btn btn-secondary" on:click=on_sync_students>
                    "🔄 Sinkronkan Akun Semua Siswa"
                </button>
            </div>

            <div class="two-col-grid">
                <form class="card form-card" on:submit=on_save>
                    <h3>{move || if edit_id.get().is_some() { "✏️ Edit Akun" } else { "➕ Tambah Akun Baru" }}</h3>
                    <div class="form-grid-2">
                        <div class="form-row">
                            <label>"Role Pengguna"</label>
                            <select prop:value=role on:change=move |ev| role.set(event_target_value(&ev))>
                                <option value="Admin">"Admin"</option>
                                <option value="Guru">"Guru"</option>
                                <option value="Siswa">"Siswa"</option>
                            </select>
                        </div>
                        <div class="form-row">
                            <label>"Username / NIS *"</label>
                            <input type="text" placeholder="admin / guru / NIS" prop:value=username on:input=move |ev| username.set(event_target_value(&ev)) required />
                        </div>
                    </div>

                    <div class="form-row">
                        <label>"Nama Lengkap *"</label>
                        <input type="text" placeholder="Nama pemilik akun" prop:value=nama on:input=move |ev| nama.set(event_target_value(&ev)) required />
                    </div>

                    <div class="form-row">
                        <label>"Password *"</label>
                        <input type="text" placeholder="Minimal 4 karakter" prop:value=password on:input=move |ev| password.set(event_target_value(&ev)) required />
                    </div>

                    {move || (role.get() == "Siswa").then(|| view! {
                        <div class="form-row">
                            <label>"Hubungkan ke Data Siswa"</label>
                            <select prop:value=linked_student on:change=move |ev| linked_student.set(event_target_value(&ev))>
                                <option value="">"-- Pilih Siswa --"</option>
                                {move || state.get().students.into_iter().map(|s| {
                                    view! { <option value=s.id.clone()>{format!("{} ({})", s.nama, s.nis)}</option> }
                                }).collect_view()}
                            </select>
                        </div>
                    })}

                    <div class="form-actions">
                        <button type="submit" class="btn btn-primary">
                            {move || if edit_id.get().is_some() { "Simpan Perubahan" } else { "Buat Akun" }}
                        </button>
                        {move || edit_id.get().is_some().then(|| view! {
                            <button type="button" class="btn btn-outline" on:click=move |_| reset_form()>"Batal"</button>
                        })}
                    </div>
                </form>

                <div class="card">
                    <div class="toolbar">
                        <input
                            type="search"
                            class="search-input"
                            placeholder="Cari username atau nama..."
                            prop:value=search_q
                            on:input=move |ev| search_q.set(event_target_value(&ev))
                        />
                        <select prop:value=filter_role on:change=move |ev| filter_role.set(event_target_value(&ev))>
                            <option value="ALL">"Semua Role"</option>
                            <option value="Admin">"Admin"</option>
                            <option value="Guru">"Guru"</option>
                            <option value="Siswa">"Siswa"</option>
                        </select>
                    </div>

                    <div class="table-wrap">
                        <table class="data-table">
                            <thead>
                                <tr>
                                    <th>"Username"</th>
                                    <th>"Nama"</th>
                                    <th>"Role"</th>
                                    <th>"Password"</th>
                                    <th>"Status"</th>
                                    <th>"Aksi"</th>
                                </tr>
                            </thead>
                            <tbody>
                                {move || {
                                    let st = state.get();
                                    let fr = filter_role.get();
                                    let q = search_q.get().to_lowercase();
                                    st.accounts.into_iter().filter(|a| {
                                        let m_role = fr == "ALL" || a.role.label() == fr;
                                        let m_q = q.is_empty()
                                            || a.username.to_lowercase().contains(&q)
                                            || a.nama.to_lowercase().contains(&q);
                                        m_role && m_q
                                    }).map(|acc| {
                                        let role_cls = match acc.role {
                                            UserRole::Admin => "badge badge-warn",
                                            UserRole::Guru => "badge badge-info",
                                            UserRole::Siswa => "badge badge-success",
                                        };
                                        let status_cls = if acc.aktif { "badge badge-success" } else { "badge badge-danger" };
                                        let status_lbl = if acc.aktif { "Aktif" } else { "Nonaktif" };
                                        let acc_edit = acc.clone();
                                        let acc_id_toggle = acc.id.clone();
                                        let acc_id_del = acc.id.clone();
                                        let acc_user_del = acc.username.clone();
                                        let is_main_admin = acc.username == "admin";
                                        view! {
                                            <tr>
                                                <td><code>{acc.username}</code></td>
                                                <td><strong>{acc.nama}</strong></td>
                                                <td><span class=role_cls>{acc.role.label()}</span></td>
                                                <td><code>{acc.password}</code></td>
                                                <td><span class=status_cls>{status_lbl}</span></td>
                                                <td>
                                                    <div class="btn-group">
                                                        <button
                                                            class="btn btn-xs btn-outline"
                                                            on:click=move |_| {
                                                                edit_id.set(Some(acc_edit.id.clone()));
                                                                username.set(acc_edit.username.clone());
                                                                password.set(acc_edit.password.clone());
                                                                nama.set(acc_edit.nama.clone());
                                                                role.set(acc_edit.role.label().to_string());
                                                                linked_student.set(acc_edit.student_id.clone().unwrap_or_default());
                                                            }
                                                        >"Edit"</button>
                                                        {(!is_main_admin).then(|| view! {
                                                            <button
                                                                class="btn btn-xs btn-outline"
                                                                on:click=move |_| {
                                                                    state.update(|s| {
                                                                        if let Some(a) = s.accounts.iter_mut().find(|x| x.id == acc_id_toggle) {
                                                                            a.aktif = !a.aktif;
                                                                        }
                                                                    });
                                                                }
                                                            >"On/Off"</button>
                                                            <button
                                                                class="btn btn-xs btn-danger"
                                                                on:click=move |_| {
                                                                    state.update(|s| s.accounts.retain(|x| x.id != acc_id_del));
                                                                    notify.run(format!("Akun '{}' dihapus.", acc_user_del));
                                                                }
                                                            >"Hapus"</button>
                                                        })}
                                                    </div>
                                                </td>
                                            </tr>
                                        }
                                    }).collect_view()
                                }}
                            </tbody>
                        </table>
                    </div>
                </div>
            </div>
        </div>
    }
}
