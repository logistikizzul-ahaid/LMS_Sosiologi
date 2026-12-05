mod components;
mod excel;
mod models;
mod ranking;
mod seed;
mod storage;

use components::{
    accounts::AccountsView, attendance::AttendanceView, classes::ClassesView,
    dashboard::DashboardView, excel_io::ExcelIoView, grades::GradesView, login::LoginView,
    materials::MaterialsView, quizzes::QuizzesView, ranking_view::RankingView,
    settings::SettingsView, student_portal::StudentPortalView, students::StudentsView, PageTab,
};
use leptos::mount::mount_to_body;
use leptos::prelude::*;
use models::UserRole;
use storage::{load_active_user_id, load_state, save_active_user_id, save_state};

#[component]
fn App() -> impl IntoView {
    let state = RwSignal::new(load_state());
    let active_user_id = RwSignal::new(load_active_user_id());
    let active_tab = RwSignal::new(PageTab::Dashboard);
    let toast = RwSignal::new(Option::<String>::None);
    let menu_open = RwSignal::new(false);

    Effect::new(move |_| {
        let current = state.get();
        save_state(&current);
    });

    Effect::new(move |_| {
        let uid = active_user_id.get();
        save_active_user_id(uid.as_deref());
    });

    let notify = Callback::new(move |msg: String| {
        toast.set(Some(msg));
    });

    let on_login = Callback::new(move |acc: models::UserAccount| {
        let default_tab = match acc.role {
            UserRole::Siswa => PageTab::StudentPortal,
            _ => PageTab::Dashboard,
        };
        active_tab.set(default_tab);
        active_user_id.set(Some(acc.id.clone()));
        toast.set(Some(format!(
            "Selamat datang, {} ({})!",
            acc.nama,
            acc.role.label()
        )));
    });

    let on_logout = move |_| {
        active_user_id.set(None);
        toast.set(None);
        menu_open.set(false);
    };

    view! {
        {move || {
            let st = state.get();
            let current_user = active_user_id
                .get()
                .and_then(|uid| st.accounts.iter().find(|a| a.id == uid && a.aktif).cloned());

            match current_user {
                None => view! { <LoginView state=state on_login=on_login /> }.into_any(),
                Some(user) => {
                    let nav_items: Vec<PageTab> = match user.role {
                        UserRole::Admin => vec![
                            PageTab::Dashboard,
                            PageTab::Accounts,
                            PageTab::Classes,
                            PageTab::Students,
                            PageTab::Materials,
                            PageTab::Attendance,
                            PageTab::Quizzes,
                            PageTab::Grades,
                            PageTab::Ranking,
                            PageTab::ExcelIo,
                            PageTab::StudentPortal,
                            PageTab::Settings,
                        ],
                        UserRole::Guru => vec![
                            PageTab::Dashboard,
                            PageTab::Classes,
                            PageTab::Students,
                            PageTab::Materials,
                            PageTab::Attendance,
                            PageTab::Quizzes,
                            PageTab::Grades,
                            PageTab::Ranking,
                            PageTab::ExcelIo,
                            PageTab::StudentPortal,
                        ],
                        UserRole::Siswa => vec![PageTab::StudentPortal],
                    };

                    let user_for_main = user.clone();
                    let role_badge = match user.role {
                        UserRole::Admin => "badge badge-warn",
                        UserRole::Guru => "badge badge-info",
                        UserRole::Siswa => "badge badge-success",
                    };

                    view! {
                        <div class="app-shell">
                            <aside class=move || if menu_open.get() { "sidebar open" } else { "sidebar" }>
                                <div class="brand">
                                    <div class="brand-logo">"AI"</div>
                                    <div>
                                        <div class="brand-title">{move || state.get().settings.nama_sekolah}</div>
                                        <div class="brand-sub">{move || format!("LMS {}", state.get().settings.mata_pelajaran)}</div>
                                    </div>
                                </div>

                                <nav class="nav-list">
                                    {nav_items.into_iter().map(|tab| {
                                        let is_active = move || active_tab.get() == tab;
                                        view! {
                                            <button
                                                class=move || if is_active() { "nav-item active" } else { "nav-item" }
                                                on:click=move |_| {
                                                    active_tab.set(tab);
                                                    menu_open.set(false);
                                                }
                                            >
                                                <span class="nav-icon">{tab.icon()}</span>
                                                <span>{tab.label()}</span>
                                            </button>
                                        }
                                    }).collect_view()}
                                </nav>

                                <div class="sidebar-footer">
                                    <div class="tiny-meta">{format!("Login: {}", user.nama)}</div>
                                    <button class="btn btn-sm btn-danger btn-full mt-sm" on:click=on_logout>
                                        "🚪 Keluar (Logout)"
                                    </button>
                                </div>
                            </aside>

                            <div class="main-wrap">
                                <header class="topbar">
                                    <button
                                        class="menu-toggle"
                                        on:click=move |_| menu_open.update(|v| *v = !*v)
                                    >"☰ Menu"</button>
                                    <div class="topbar-title">
                                        <strong>{move || format!("{} — Mapel {}", state.get().settings.nama_sekolah, state.get().settings.mata_pelajaran)}</strong>
                                        <span class="tag">{move || format!("{} ({})", state.get().settings.tahun_ajaran, state.get().settings.semester)}</span>
                                    </div>
                                    <div class="btn-group">
                                        <span class=role_badge>{format!("{}: {}", user.role.label(), user.nama)}</span>
                                        <button class="btn btn-sm btn-outline" on:click=on_logout>"Keluar"</button>
                                    </div>
                                </header>

                                {move || toast.get().map(|msg| view! {
                                    <div class="toast-bar">
                                        <span>{msg}</span>
                                        <button class="toast-close" on:click=move |_| toast.set(None)>"×"</button>
                                    </div>
                                })}

                                <main class="main-content">
                                    {move || {
                                        let effective_tab = if user_for_main.role == UserRole::Siswa {
                                            PageTab::StudentPortal
                                        } else {
                                            active_tab.get()
                                        };

                                        match effective_tab {
                                            PageTab::Dashboard => view! { <DashboardView state=state active_tab=active_tab notify=notify /> }.into_any(),
                                            PageTab::Accounts => view! { <AccountsView state=state notify=notify /> }.into_any(),
                                            PageTab::Classes => view! { <ClassesView state=state notify=notify /> }.into_any(),
                                            PageTab::Students => view! { <StudentsView state=state notify=notify /> }.into_any(),
                                            PageTab::Materials => view! { <MaterialsView state=state notify=notify /> }.into_any(),
                                            PageTab::Attendance => view! { <AttendanceView state=state notify=notify /> }.into_any(),
                                            PageTab::Quizzes => view! { <QuizzesView state=state notify=notify /> }.into_any(),
                                            PageTab::Grades => view! { <GradesView state=state notify=notify /> }.into_any(),
                                            PageTab::Ranking => view! { <RankingView state=state notify=notify /> }.into_any(),
                                            PageTab::ExcelIo => view! { <ExcelIoView state=state notify=notify /> }.into_any(),
                                            PageTab::StudentPortal => view! { <StudentPortalView state=state current_user=user_for_main.clone() notify=notify /> }.into_any(),
                                            PageTab::Settings => view! { <SettingsView state=state notify=notify /> }.into_any(),
                                        }
                                    }}
                                </main>
                            </div>
                        </div>
                    }.into_any()
                }
            }
        }}
    }
}

fn main() {
    console_error_panic_hook::set_once();
    mount_to_body(|| view! { <App /> });
}
