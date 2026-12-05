use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct SchoolSettings {
    pub nama_sekolah: String,
    pub mata_pelajaran: String,
    pub tahun_ajaran: String,
    pub semester: String,
    pub nama_guru: String,
    pub pin_guru: String,
    pub kunci_mode_guru: bool,
    pub samarkan_nama_di_mode_siswa: bool,
}

impl Default for SchoolSettings {
    fn default() -> Self {
        Self {
            nama_sekolah: "SMA Al Irsyad".to_string(),
            mata_pelajaran: "Sosiologi".to_string(),
            tahun_ajaran: "2026/2027".to_string(),
            semester: "Ganjil".to_string(),
            nama_guru: "Guru Pengampu Sosiologi".to_string(),
            pin_guru: "1234".to_string(),
            kunci_mode_guru: false,
            samarkan_nama_di_mode_siswa: false,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct GradeWeights {
    pub kehadiran: f64,
    pub tugas: f64,
    pub uh: f64,
    pub uts: f64,
    pub uas: f64,
}

impl Default for GradeWeights {
    fn default() -> Self {
        Self {
            kehadiran: 10.0,
            tugas: 25.0,
            uh: 20.0,
            uts: 20.0,
            uas: 25.0,
        }
    }
}

impl GradeWeights {
    pub fn total(&self) -> f64 {
        self.kehadiran + self.tugas + self.uh + self.uts + self.uas
    }
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct CustomClass {
    pub id: String,
    pub nama: String,
    pub tingkat: String,
    pub jadwal: String,
    pub ruang: String,
    pub wali_kelas: String,
    pub kkm: f64,
    pub bobot: GradeWeights,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct Student {
    pub id: String,
    pub nis: String,
    pub nama: String,
    pub class_id: String,
    pub jenis_kelamin: String,
    pub catatan: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct Material {
    pub id: String,
    pub class_id: String,
    pub pertemuan_ke: u32,
    pub bab: String,
    pub judul: String,
    pub capaian_pembelajaran: String,
    pub ringkasan: String,
    pub tautan_sumber: String,
    pub dipublikasikan: bool,
}

#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq, PartialOrd, Ord)]
pub enum AttendanceStatus {
    Hadir,
    Izin,
    Sakit,
    Alpha,
}

impl AttendanceStatus {
    pub fn label(&self) -> &'static str {
        match self {
            AttendanceStatus::Hadir => "Hadir",
            AttendanceStatus::Izin => "Izin",
            AttendanceStatus::Sakit => "Sakit",
            AttendanceStatus::Alpha => "Alpha",
        }
    }

    pub fn code(&self) -> &'static str {
        match self {
            AttendanceStatus::Hadir => "H",
            AttendanceStatus::Izin => "I",
            AttendanceStatus::Sakit => "S",
            AttendanceStatus::Alpha => "A",
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct SessionRecord {
    pub id: String,
    pub class_id: String,
    pub pertemuan_ke: u32,
    pub tanggal: String,
    pub topik: String,
    pub catatan_bap: String,
    pub absensi: BTreeMap<String, AttendanceStatus>,
}

#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq, PartialOrd, Ord)]
pub enum AssessmentCategory {
    Tugas,
    UH,
    UTS,
    UAS,
}

impl AssessmentCategory {
    pub fn label(&self) -> &'static str {
        match self {
            AssessmentCategory::Tugas => "Tugas",
            AssessmentCategory::UH => "Ulangan Harian",
            AssessmentCategory::UTS => "UTS",
            AssessmentCategory::UAS => "UAS",
        }
    }

    pub fn short(&self) -> &'static str {
        match self {
            AssessmentCategory::Tugas => "Tugas",
            AssessmentCategory::UH => "UH",
            AssessmentCategory::UTS => "UTS",
            AssessmentCategory::UAS => "UAS",
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct AssessmentItem {
    pub id: String,
    pub class_id: String,
    pub judul: String,
    pub kategori: AssessmentCategory,
    pub tanggal_deadline: String,
    pub deskripsi: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct ScoreEntry {
    pub student_id: String,
    pub assessment_id: String,
    pub nilai: f64,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct StudentSubmission {
    pub id: String,
    pub assessment_id: String,
    pub student_id: String,
    pub jawaban: String,
    pub tautan_lampiran: String,
    pub tanggal_kumpul: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct Announcement {
    pub id: String,
    pub class_id: String,
    pub judul: String,
    pub isi: String,
    pub tanggal: String,
    pub penting: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct LmsState {
    pub settings: SchoolSettings,
    pub classes: Vec<CustomClass>,
    pub students: Vec<Student>,
    pub materials: Vec<Material>,
    pub sessions: Vec<SessionRecord>,
    pub assessments: Vec<AssessmentItem>,
    pub scores: Vec<ScoreEntry>,
    pub submissions: Vec<StudentSubmission>,
    pub announcements: Vec<Announcement>,
    pub next_id: u64,
}

impl LmsState {
    pub fn gen_id(&mut self, prefix: &str) -> String {
        self.next_id += 1;
        format!("{}-{}", prefix, self.next_id)
    }

    pub fn get_score(&self, student_id: &str, assessment_id: &str) -> Option<f64> {
        self.scores
            .iter()
            .find(|s| s.student_id == student_id && s.assessment_id == assessment_id)
            .map(|s| s.nilai)
    }

    pub fn set_score(&mut self, student_id: &str, assessment_id: &str, nilai: f64) {
        let clamped = nilai.clamp(0.0, 100.0);
        if let Some(entry) = self
            .scores
            .iter_mut()
            .find(|s| s.student_id == student_id && s.assessment_id == assessment_id)
        {
            entry.nilai = clamped;
        } else {
            self.scores.push(ScoreEntry {
                student_id: student_id.to_string(),
                assessment_id: assessment_id.to_string(),
                nilai: clamped,
            });
        }
    }

    pub fn class_name(&self, class_id: &str) -> String {
        if class_id == "ALL" {
            return "Semua Kelas".to_string();
        }
        self.classes
            .iter()
            .find(|c| c.id == class_id)
            .map(|c| c.nama.clone())
            .unwrap_or_else(|| "Tanpa Kelas".to_string())
    }
}
