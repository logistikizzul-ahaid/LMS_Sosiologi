mod components;
mod excel;
mod models;
mod ranking;
mod seed;
mod storage;

use components::{
    attendance::AttendanceView, classes::ClassesView, dashboard::DashboardView,
    excel_io::ExcelIoView, grades::GradesView, materials::MaterialsView,
    ranking_view::RankingView, settings::SettingsView, student_portal::StudentPortalView,
    students::StudentsView, PageTab,
};
use leptos::mount::mount_to_body;
use leptos::prelude::*;
use storage::{load_state, save_state};

#[component]
fn App() -> impl IntoView {
    let state = RwSignal::new(load_state());
    let active_tab = RwSignal::new(PageTab::Dashboard);
    let toast = RwSignal::new(Option::<String>::None);
    let menu_open = RwSignal::new(false);

    Effect::new(move |_| {
        let current = state.get();
        save_state(&current);
    });

    let notify = Callback::new(move |msg: String| {
        toast.set(Some(msg));
    });

    let nav_items = [
        PageTab::Dashboard,
        PageTab::Classes,
        PageTab::Students,
        PageTab::Materials,
        PageTab::Attendance,
        PageTab::Grades,
        PageTab::Ranking,
        PageTab::ExcelIo,
        PageTab::StudentPortal,
        PageTab::Settings,
    ];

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
                    <div class="tiny-meta">"Rust + WebAssembly"</div>
                    <div class="tiny-meta">"Siap Deploy Gratis di Netlify"</div>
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
                    <button class="btn btn-sm btn-outline" on:click=move |_| active_tab.set(PageTab::StudentPortal)>
                        "🎓 Mode Siswa"
                    </button>
                </header>

                {move || toast.get().map(|msg| view! {
                    <div class="toast-bar">
                        <span>{msg}</span>
                        <button class="toast-close" on:click=move |_| toast.set(None)>"×"</button>
                    </div>
                })}

                <main class="main-content">
                    {move || match active_tab.get() {
                        PageTab::Dashboard => view! { <DashboardView state=state active_tab=active_tab notify=notify /> }.into_any(),
                        PageTab::Classes => view! { <ClassesView state=state notify=notify /> }.into_any(),
                        PageTab::Students => view! { <StudentsView state=state notify=notify /> }.into_any(),
                        PageTab::Materials => view! { <MaterialsView state=state notify=notify /> }.into_any(),
                        PageTab::Attendance => view! { <AttendanceView state=state notify=notify /> }.into_any(),
                        PageTab::Grades => view! { <GradesView state=state notify=notify /> }.into_any(),
                        PageTab::Ranking => view! { <RankingView state=state notify=notify /> }.into_any(),
                        PageTab::ExcelIo => view! { <ExcelIoView state=state notify=notify /> }.into_any(),
                        PageTab::StudentPortal => view! { <StudentPortalView state=state notify=notify /> }.into_any(),
                        PageTab::Settings => view! { <SettingsView state=state notify=notify /> }.into_any(),
                    }}
                </main>
            </div>
        </div>
    }
}

fn main() {
    console_error_panic_hook::set_once();
    mount_to_body(|| view! { <App /> });
}
