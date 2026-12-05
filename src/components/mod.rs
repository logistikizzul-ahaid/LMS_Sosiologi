pub mod accounts;
pub mod attendance;
pub mod classes;
pub mod dashboard;
pub mod excel_io;
pub mod grades;
pub mod login;
pub mod materials;
pub mod quizzes;
pub mod ranking_view;
pub mod settings;
pub mod student_portal;
pub mod students;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PageTab {
    Dashboard,
    Accounts,
    Classes,
    Students,
    Materials,
    Attendance,
    Quizzes,
    Grades,
    Ranking,
    ExcelIo,
    StudentPortal,
    Settings,
}

impl PageTab {
    pub fn label(&self) -> &'static str {
        match self {
            PageTab::Dashboard => "Dashboard",
            PageTab::Accounts => "Manajemen Akun",
            PageTab::Classes => "Kelas Custom",
            PageTab::Students => "Data Siswa",
            PageTab::Materials => "Materi & Info",
            PageTab::Attendance => "Pertemuan & Absensi",
            PageTab::Quizzes => "Ujian & Latihan Soal",
            PageTab::Grades => "Tugas & Nilai",
            PageTab::Ranking => "Peringkat",
            PageTab::ExcelIo => "Import / Export Excel",
            PageTab::StudentPortal => "Portal Siswa",
            PageTab::Settings => "Pengaturan",
        }
    }

    pub fn icon(&self) -> &'static str {
        match self {
            PageTab::Dashboard => "🏠",
            PageTab::Accounts => "🔐",
            PageTab::Classes => "🏫",
            PageTab::Students => "👥",
            PageTab::Materials => "📚",
            PageTab::Attendance => "🗓️",
            PageTab::Quizzes => "📋",
            PageTab::Grades => "📝",
            PageTab::Ranking => "🏆",
            PageTab::ExcelIo => "📊",
            PageTab::StudentPortal => "🎓",
            PageTab::Settings => "⚙️",
        }
    }
}
