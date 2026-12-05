use crate::models::{
    Announcement, AssessmentCategory, AssessmentItem, AttendanceStatus, CustomClass, GradeWeights,
    LmsState, Material, SchoolSettings, ScoreEntry, SessionRecord, Student,
};
use std::collections::BTreeMap;

pub fn create_default_state() -> LmsState {
    let classes = vec![
        CustomClass {
            id: "cls-1".into(),
            nama: "X-A".into(),
            tingkat: "X".into(),
            jadwal: "Senin, 07.30 - 09.00".into(),
            ruang: "Ruang 101".into(),
            wali_kelas: "Ustadzah Siti Aminah, S.Pd.".into(),
            kkm: 75.0,
            bobot: GradeWeights::default(),
        },
        CustomClass {
            id: "cls-2".into(),
            nama: "XI IPS 1".into(),
            tingkat: "XI".into(),
            jadwal: "Rabu, 09.30 - 11.00".into(),
            ruang: "Lab Sosiologi".into(),
            wali_kelas: "Ust. Ahmad Fauzi, S.Sos.".into(),
            kkm: 76.0,
            bobot: GradeWeights::default(),
        },
        CustomClass {
            id: "cls-3".into(),
            nama: "XII IPS 1".into(),
            tingkat: "XII".into(),
            jadwal: "Kamis, 10.00 - 11.30".into(),
            ruang: "Ruang 204".into(),
            wali_kelas: "Ust. Ridwan Kamil, M.Pd.".into(),
            kkm: 78.0,
            bobot: GradeWeights::default(),
        },
    ];

    let students = vec![
        Student {
            id: "stu-1".into(),
            nis: "20261001".into(),
            nama: "Aisyah Humaira".into(),
            class_id: "cls-1".into(),
            jenis_kelamin: "P".into(),
            catatan: "Aktif berdiskusi kelompok".into(),
        },
        Student {
            id: "stu-2".into(),
            nis: "20261002".into(),
            nama: "Muhammad Zaki Pratama".into(),
            class_id: "cls-1".into(),
            jenis_kelamin: "L".into(),
            catatan: "Ketua kelompok observasi".into(),
        },
        Student {
            id: "stu-3".into(),
            nis: "20261003".into(),
            nama: "Nabila Putri Rahma".into(),
            class_id: "cls-1".into(),
            jenis_kelamin: "P".into(),
            catatan: "".into(),
        },
        Student {
            id: "stu-4".into(),
            nis: "20261004".into(),
            nama: "Fajar Ramadhan".into(),
            class_id: "cls-1".into(),
            jenis_kelamin: "L".into(),
            catatan: "Perlu pendampingan tugas esai".into(),
        },
        Student {
            id: "stu-5".into(),
            nis: "20251101".into(),
            nama: "Hana Salsabila".into(),
            class_id: "cls-2".into(),
            jenis_kelamin: "P".into(),
            catatan: "Sangat baik dalam analisis kasus".into(),
        },
        Student {
            id: "stu-6".into(),
            nis: "20251102".into(),
            nama: "Rafi Akbar Maulana".into(),
            class_id: "cls-2".into(),
            jenis_kelamin: "L".into(),
            catatan: "".into(),
        },
        Student {
            id: "stu-7".into(),
            nis: "20251103".into(),
            nama: "Zahra Khairunnisa".into(),
            class_id: "cls-2".into(),
            jenis_kelamin: "P".into(),
            catatan: "".into(),
        },
        Student {
            id: "stu-8".into(),
            nis: "20241201".into(),
            nama: "Luqman Hakim".into(),
            class_id: "cls-3".into(),
            jenis_kelamin: "L".into(),
            catatan: "Minat riset sosial tinggi".into(),
        },
        Student {
            id: "stu-9".into(),
            nis: "20241202".into(),
            nama: "Salma Azzahra".into(),
            class_id: "cls-3".into(),
            jenis_kelamin: "P".into(),
            catatan: "".into(),
        },
    ];

    let materials = vec![
        Material {
            id: "mat-1".into(),
            class_id: "cls-1".into(),
            pertemuan_ke: 1,
            bab: "Bab 1: Pengantar Sosiologi".into(),
            judul: "Fungsi Sosiologi untuk Mengenali Gejala Sosial di Masyarakat".into(),
            capaian_pembelajaran: "Peserta didik mampu memahami konsep dasar sosiologi, objek kajian, serta peran sosiolog dalam masyarakat.".into(),
            ringkasan: "Membahas sejarah lahirnya sosiologi (Auguste Comte, Emile Durkheim, Max Weber), sifat sosiologi sebagai ilmu empiris, teoritis, kumulatif, dan non-etis, serta contoh gejala sosial di lingkungan sekolah.".into(),
            tautan_sumber: "https://buku.kemdikbud.go.id".into(),
            dipublikasikan: true,
        },
        Material {
            id: "mat-2".into(),
            class_id: "cls-1".into(),
            pertemuan_ke: 2,
            bab: "Bab 2: Individu, Kelompok & Hubungan Sosial".into(),
            judul: "Interaksi Sosial, Nilai, Norma, dan Lembaga Sosial".into(),
            capaian_pembelajaran: "Peserta didik mampu menganalisis syarat terjadinya interaksi sosial serta bentuk interaksi asosiatif dan disosiatif.".into(),
            ringkasan: "Syarat interaksi sosial (kontak sosial dan komunikasi), faktor pendorong (imitasi, sugesti, identifikasi, simpati, empati), serta peran lembaga keluarga dan pendidikan di SMA Al Irsyad.".into(),
            tautan_sumber: "".into(),
            dipublikasikan: true,
        },
        Material {
            id: "mat-3".into(),
            class_id: "cls-2".into(),
            pertemuan_ke: 1,
            bab: "Bab 1: Kelompok Sosial".into(),
            judul: "Pembentukan Kelompok Sosial, In-Group, Out-Group & Dinamika Sosial".into(),
            capaian_pembelajaran: "Peserta didik mampu membedakan kelompok sosial teratur dan tidak teratur serta dinamikanya dalam masyarakat multikultural.".into(),
            ringkasan: "Kajian paguyuban (Gemeinschaft) vs patembayan (Gesellschaft), kelompok primer dan sekunder, serta studi kasus organisasi pelajar dan komunitas sosial.".into(),
            tautan_sumber: "".into(),
            dipublikasikan: true,
        },
        Material {
            id: "mat-4".into(),
            class_id: "cls-2".into(),
            pertemuan_ke: 2,
            bab: "Bab 2: Konflik & Integrasi Sosial".into(),
            judul: "Akar Masalah Konflik Sosial dan Resolusi Damai".into(),
            capaian_pembelajaran: "Peserta didik mampu merancang upaya penyelesaian konflik melalui mediasi, arbitrase, dan rekonsiliasi.".into(),
            ringkasan: "Analisis faktor penyebab konflik (perbedaan individu, budaya, kepentingan, perubahan sosial cepat) serta strategi membangun integrasi sosial yang harmonis.".into(),
            tautan_sumber: "".into(),
            dipublikasikan: true,
        },
        Material {
            id: "mat-5".into(),
            class_id: "cls-3".into(),
            pertemuan_ke: 1,
            bab: "Bab 1: Perubahan Sosial & Globalisasi".into(),
            judul: "Dampak Perubahan Sosial dan Tantangan Era Digital".into(),
            capaian_pembelajaran: "Peserta didik mampu mengevaluasi perubahan sosial budaya akibat globalisasi dan merumuskan sikap kritis berlandaskan nilai lokal & Islami.".into(),
            ringkasan: "Teori siklus, evolusi, dan konflik dalam perubahan sosial; fenomena cultural lag, consumerism, dan ketimpangan digital pada generasi muda.".into(),
            tautan_sumber: "".into(),
            dipublikasikan: true,
        },
    ];

    let mut abs1 = BTreeMap::new();
    abs1.insert("stu-1".into(), AttendanceStatus::Hadir);
    abs1.insert("stu-2".into(), AttendanceStatus::Hadir);
    abs1.insert("stu-3".into(), AttendanceStatus::Hadir);
    abs1.insert("stu-4".into(), AttendanceStatus::Izin);

    let mut abs2 = BTreeMap::new();
    abs2.insert("stu-1".into(), AttendanceStatus::Hadir);
    abs2.insert("stu-2".into(), AttendanceStatus::Hadir);
    abs2.insert("stu-3".into(), AttendanceStatus::Sakit);
    abs2.insert("stu-4".into(), AttendanceStatus::Hadir);

    let mut abs3 = BTreeMap::new();
    abs3.insert("stu-5".into(), AttendanceStatus::Hadir);
    abs3.insert("stu-6".into(), AttendanceStatus::Hadir);
    abs3.insert("stu-7".into(), AttendanceStatus::Hadir);

    let mut abs4 = BTreeMap::new();
    abs4.insert("stu-8".into(), AttendanceStatus::Hadir);
    abs4.insert("stu-9".into(), AttendanceStatus::Hadir);

    let sessions = vec![
        SessionRecord {
            id: "ses-1".into(),
            class_id: "cls-1".into(),
            pertemuan_ke: 1,
            tanggal: "2026-08-03".into(),
            topik: "Pengantar Sosiologi & Objek Kajiannya".into(),
            catatan_bap: "Diskusi berjalan kondusif, siswa aktif memberikan contoh gejala sosial di sekolah.".into(),
            absensi: abs1,
        },
        SessionRecord {
            id: "ses-2".into(),
            class_id: "cls-1".into(),
            pertemuan_ke: 2,
            tanggal: "2026-08-10".into(),
            topik: "Interaksi Sosial Asosiatif & Disosiatif".into(),
            catatan_bap: "Simulasi studi kasus kerja sama dan mediasi konflik antar teman sebaya.".into(),
            absensi: abs2,
        },
        SessionRecord {
            id: "ses-3".into(),
            class_id: "cls-2".into(),
            pertemuan_ke: 1,
            tanggal: "2026-08-05".into(),
            topik: "Kelompok Sosial & Dinamika Masyarakat".into(),
            catatan_bap: "Presentasi peta konsep kelompok primer dan sekunder.".into(),
            absensi: abs3,
        },
        SessionRecord {
            id: "ses-4".into(),
            class_id: "cls-3".into(),
            pertemuan_ke: 1,
            tanggal: "2026-08-06".into(),
            topik: "Teori Perubahan Sosial & Globalisasi".into(),
            catatan_bap: "Analisis artikel dampak media sosial terhadap perilaku remaja.".into(),
            absensi: abs4,
        },
    ];

    let assessments = vec![
        // Kelas X-A
        AssessmentItem {
            id: "asm-1".into(),
            class_id: "cls-1".into(),
            judul: "Tugas 1: Observasi Interaksi Sosial".into(),
            kategori: AssessmentCategory::Tugas,
            tanggal_deadline: "2026-08-20".into(),
            deskripsi: "Amati 3 bentuk interaksi sosial di lingkungan SMA Al Irsyad lalu buat laporan singkat.".into(),
        },
        AssessmentItem {
            id: "asm-2".into(),
            class_id: "cls-1".into(),
            judul: "UH 1: Konsep Dasar Sosiologi".into(),
            kategori: AssessmentCategory::UH,
            tanggal_deadline: "2026-09-02".into(),
            deskripsi: "Ulangan Harian Bab 1 & Bab 2.".into(),
        },
        AssessmentItem {
            id: "asm-3".into(),
            class_id: "cls-1".into(),
            judul: "UTS Semester Ganjil".into(),
            kategori: AssessmentCategory::UTS,
            tanggal_deadline: "2026-10-05".into(),
            deskripsi: "Penilaian Tengah Semester Sosiologi Kelas X-A.".into(),
        },
        AssessmentItem {
            id: "asm-4".into(),
            class_id: "cls-1".into(),
            judul: "UAS Semester Ganjil".into(),
            kategori: AssessmentCategory::UAS,
            tanggal_deadline: "2026-12-01".into(),
            deskripsi: "Penilaian Akhir Semester Sosiologi Kelas X-A.".into(),
        },
        // Kelas XI IPS 1
        AssessmentItem {
            id: "asm-5".into(),
            class_id: "cls-2".into(),
            judul: "Tugas 1: Peta Konsep Kelompok Sosial".into(),
            kategori: AssessmentCategory::Tugas,
            tanggal_deadline: "2026-08-24".into(),
            deskripsi: "Buat infografis perbandingan Gemeinschaft dan Gesellschaft.".into(),
        },
        AssessmentItem {
            id: "asm-6".into(),
            class_id: "cls-2".into(),
            judul: "UH 1: Kelompok & Konflik Sosial".into(),
            kategori: AssessmentCategory::UH,
            tanggal_deadline: "2026-09-08".into(),
            deskripsi: "Evaluasi pemahaman resolusi konflik.".into(),
        },
        AssessmentItem {
            id: "asm-7".into(),
            class_id: "cls-2".into(),
            judul: "UTS Semester Ganjil".into(),
            kategori: AssessmentCategory::UTS,
            tanggal_deadline: "2026-10-06".into(),
            deskripsi: "Ujian Tengah Semester Kelas XI IPS 1.".into(),
        },
        AssessmentItem {
            id: "asm-8".into(),
            class_id: "cls-2".into(),
            judul: "UAS Semester Ganjil".into(),
            kategori: AssessmentCategory::UAS,
            tanggal_deadline: "2026-12-02".into(),
            deskripsi: "Ujian Akhir Semester Kelas XI IPS 1.".into(),
        },
        // Kelas XII IPS 1
        AssessmentItem {
            id: "asm-9".into(),
            class_id: "cls-3".into(),
            judul: "Tugas 1: Esai Ketimpangan Digital".into(),
            kategori: AssessmentCategory::Tugas,
            tanggal_deadline: "2026-08-28".into(),
            deskripsi: "Tuliskan esai 500 kata mengenai dampak globalisasi digital.".into(),
        },
        AssessmentItem {
            id: "asm-10".into(),
            class_id: "cls-3".into(),
            judul: "UH 1: Perubahan Sosial".into(),
            kategori: AssessmentCategory::UH,
            tanggal_deadline: "2026-09-12".into(),
            deskripsi: "Ulangan Harian teori perubahan sosial.".into(),
        },
        AssessmentItem {
            id: "asm-11".into(),
            class_id: "cls-3".into(),
            judul: "UTS Semester Ganjil".into(),
            kategori: AssessmentCategory::UTS,
            tanggal_deadline: "2026-10-07".into(),
            deskripsi: "Ujian Tengah Semester Kelas XII IPS 1.".into(),
        },
        AssessmentItem {
            id: "asm-12".into(),
            class_id: "cls-3".into(),
            judul: "UAS Semester Ganjil".into(),
            kategori: AssessmentCategory::UAS,
            tanggal_deadline: "2026-12-03".into(),
            deskripsi: "Ujian Akhir Semester Kelas XII IPS 1.".into(),
        },
    ];

    let scores = vec![
        // stu-1 Aisyah
        ScoreEntry { student_id: "stu-1".into(), assessment_id: "asm-1".into(), nilai: 94.0 },
        ScoreEntry { student_id: "stu-1".into(), assessment_id: "asm-2".into(), nilai: 90.0 },
        ScoreEntry { student_id: "stu-1".into(), assessment_id: "asm-3".into(), nilai: 92.0 },
        ScoreEntry { student_id: "stu-1".into(), assessment_id: "asm-4".into(), nilai: 95.0 },
        // stu-2 Zaki
        ScoreEntry { student_id: "stu-2".into(), assessment_id: "asm-1".into(), nilai: 88.0 },
        ScoreEntry { student_id: "stu-2".into(), assessment_id: "asm-2".into(), nilai: 86.0 },
        ScoreEntry { student_id: "stu-2".into(), assessment_id: "asm-3".into(), nilai: 84.0 },
        ScoreEntry { student_id: "stu-2".into(), assessment_id: "asm-4".into(), nilai: 89.0 },
        // stu-3 Nabila
        ScoreEntry { student_id: "stu-3".into(), assessment_id: "asm-1".into(), nilai: 90.0 },
        ScoreEntry { student_id: "stu-3".into(), assessment_id: "asm-2".into(), nilai: 85.0 },
        ScoreEntry { student_id: "stu-3".into(), assessment_id: "asm-3".into(), nilai: 88.0 },
        ScoreEntry { student_id: "stu-3".into(), assessment_id: "asm-4".into(), nilai: 86.0 },
        // stu-4 Fajar
        ScoreEntry { student_id: "stu-4".into(), assessment_id: "asm-1".into(), nilai: 70.0 },
        ScoreEntry { student_id: "stu-4".into(), assessment_id: "asm-2".into(), nilai: 68.0 },
        ScoreEntry { student_id: "stu-4".into(), assessment_id: "asm-3".into(), nilai: 72.0 },
        ScoreEntry { student_id: "stu-4".into(), assessment_id: "asm-4".into(), nilai: 74.0 },
        // stu-5 Hana
        ScoreEntry { student_id: "stu-5".into(), assessment_id: "asm-5".into(), nilai: 95.0 },
        ScoreEntry { student_id: "stu-5".into(), assessment_id: "asm-6".into(), nilai: 92.0 },
        ScoreEntry { student_id: "stu-5".into(), assessment_id: "asm-7".into(), nilai: 91.0 },
        ScoreEntry { student_id: "stu-5".into(), assessment_id: "asm-8".into(), nilai: 94.0 },
        // stu-6 Rafi
        ScoreEntry { student_id: "stu-6".into(), assessment_id: "asm-5".into(), nilai: 82.0 },
        ScoreEntry { student_id: "stu-6".into(), assessment_id: "asm-6".into(), nilai: 80.0 },
        ScoreEntry { student_id: "stu-6".into(), assessment_id: "asm-7".into(), nilai: 79.0 },
        ScoreEntry { student_id: "stu-6".into(), assessment_id: "asm-8".into(), nilai: 83.0 },
        // stu-7 Zahra
        ScoreEntry { student_id: "stu-7".into(), assessment_id: "asm-5".into(), nilai: 88.0 },
        ScoreEntry { student_id: "stu-7".into(), assessment_id: "asm-6".into(), nilai: 87.0 },
        ScoreEntry { student_id: "stu-7".into(), assessment_id: "asm-7".into(), nilai: 85.0 },
        ScoreEntry { student_id: "stu-7".into(), assessment_id: "asm-8".into(), nilai: 89.0 },
        // stu-8 Luqman
        ScoreEntry { student_id: "stu-8".into(), assessment_id: "asm-9".into(), nilai: 91.0 },
        ScoreEntry { student_id: "stu-8".into(), assessment_id: "asm-10".into(), nilai: 89.0 },
        ScoreEntry { student_id: "stu-8".into(), assessment_id: "asm-11".into(), nilai: 90.0 },
        ScoreEntry { student_id: "stu-8".into(), assessment_id: "asm-12".into(), nilai: 92.0 },
        // stu-9 Salma
        ScoreEntry { student_id: "stu-9".into(), assessment_id: "asm-9".into(), nilai: 86.0 },
        ScoreEntry { student_id: "stu-9".into(), assessment_id: "asm-10".into(), nilai: 84.0 },
        ScoreEntry { student_id: "stu-9".into(), assessment_id: "asm-11".into(), nilai: 85.0 },
        ScoreEntry { student_id: "stu-9".into(), assessment_id: "asm-12".into(), nilai: 87.0 },
    ];

    let announcements = vec![
        Announcement {
            id: "ann-1".into(),
            class_id: "ALL".into(),
            judul: "Selamat Datang di LMS Sosiologi SMA Al Irsyad".into(),
            isi: "Seluruh materi pembelajaran, jadwal pertemuan, pengumpulan tugas, dan peringkat nilai dapat dipantau melalui portal ini.".into(),
            tanggal: "2026-08-01".into(),
            penting: true,
        },
        Announcement {
            id: "ann-2".into(),
            class_id: "cls-1".into(),
            judul: "Pengumpulan Laporan Observasi Interaksi Sosial".into(),
            isi: "Mohon siswa kelas X-A memastikan laporan observasi dikumpulkan sebelum batas waktu atau langsung melalui Mode Siswa.".into(),
            tanggal: "2026-08-15".into(),
            penting: false,
        },
    ];

    LmsState {
        settings: SchoolSettings::default(),
        classes,
        students,
        materials,
        sessions,
        assessments,
        scores,
        submissions: Vec::new(),
        announcements,
        next_id: 100,
    }
}

pub fn create_empty_state() -> LmsState {
    LmsState {
        settings: SchoolSettings::default(),
        classes: Vec::new(),
        students: Vec::new(),
        materials: Vec::new(),
        sessions: Vec::new(),
        assessments: Vec::new(),
        scores: Vec::new(),
        submissions: Vec::new(),
        announcements: Vec::new(),
        next_id: 1,
    }
}
