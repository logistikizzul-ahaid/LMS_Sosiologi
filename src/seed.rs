use crate::models::{
    Announcement, AssessmentCategory, AssessmentItem, AttendanceStatus, CustomClass, GradeWeights,
    LmsState, Material, QuizExam, QuizQuestion, SchoolSettings, ScoreEntry, SessionRecord, Student,
    UserAccount, UserRole,
};
use std::collections::BTreeMap;

pub fn ensure_default_accounts(state: &mut LmsState) {
    if !state.accounts.iter().any(|a| a.role == UserRole::Admin) {
        let id = state.gen_id("acc");
        state.accounts.push(UserAccount {
            id,
            username: "admin".into(),
            password: "admin123".into(),
            nama: "Administrator SMA Al Irsyad".into(),
            role: UserRole::Admin,
            student_id: None,
            aktif: true,
        });
    }
    if !state.accounts.iter().any(|a| a.role == UserRole::Guru) {
        let id = state.gen_id("acc");
        state.accounts.push(UserAccount {
            id,
            username: "guru".into(),
            password: "guru123".into(),
            nama: state.settings.nama_guru.clone(),
            role: UserRole::Guru,
            student_id: None,
            aktif: true,
        });
    }
    let students_snapshot = state.students.clone();
    for stu in &students_snapshot {
        state.ensure_student_account(stu);
    }
}

pub fn create_default_quizzes() -> Vec<QuizExam> {
    vec![
        QuizExam {
            id: "quiz-1".into(),
            class_id: "cls-1".into(),
            judul: "Latihan Soal: Pengantar & Interaksi Sosial".into(),
            kategori: AssessmentCategory::Tugas,
            deskripsi: "Latihan soal pilihan ganda materi dasar sosiologi dan syarat interaksi sosial.".into(),
            tanggal: "2026-12-10".into(),
            durasi_menit: 20,
            aktif: true,
            tampilkan_nilai_langsung: true,
            assessment_id: Some("asm-1".into()),
            soal: vec![
                QuizQuestion {
                    id: "q-1".into(),
                    pertanyaan: "Sosiologi didasarkan pada hasil observasi terhadap kenyataan sosial, bukan spekulasi semata. Sifat sosiologi ini disebut...".into(),
                    pilihan_a: "Teoritis".into(),
                    pilihan_b: "Empiris".into(),
                    pilihan_c: "Kumulatif".into(),
                    pilihan_d: "Non-etis".into(),
                    kunci: "B".into(),
                    pembahasan: "Empiris berarti ilmu pengetahuan didasarkan pada observasi kenyataan dan akal sehat, bukan spekulatif.".into(),
                },
                QuizQuestion {
                    id: "q-2".into(),
                    pertanyaan: "Dua syarat utama terjadinya interaksi sosial menurut Soerjono Soekanto adalah...".into(),
                    pilihan_a: "Imitasi dan sugesti".into(),
                    pilihan_b: "Kontak sosial dan komunikasi".into(),
                    pilihan_c: "Kerja sama dan akomodasi".into(),
                    pilihan_d: "Nilai dan norma sosial".into(),
                    kunci: "B".into(),
                    pembahasan: "Syarat terjadinya interaksi sosial adalah adanya kontak sosial (primer/sekunder) dan komunikasi.".into(),
                },
                QuizQuestion {
                    id: "q-3".into(),
                    pertanyaan: "Upaya penyelesaian konflik di SMA Al Irsyad dengan menghadirkan guru BK sebagai pihak ketiga yang memberi nasihat tanpa keputusan mengikat disebut...".into(),
                    pilihan_a: "Arbitrase".into(),
                    pilihan_b: "Mediasi".into(),
                    pilihan_c: "Koersi".into(),
                    pilihan_d: "Ajudikasi".into(),
                    kunci: "B".into(),
                    pembahasan: "Mediasi menggunakan pihak ketiga yang netral sebagai penasihat tanpa wewenang memutus.".into(),
                },
                QuizQuestion {
                    id: "q-4".into(),
                    pertanyaan: "Tokoh yang pertama kali mencetuskan istilah 'Sosiologi' adalah...".into(),
                    pilihan_a: "Max Weber".into(),
                    pilihan_b: "Emile Durkheim".into(),
                    pilihan_c: "Auguste Comte".into(),
                    pilihan_d: "Karl Marx".into(),
                    kunci: "C".into(),
                    pembahasan: "Auguste Comte memperkenalkan istilah sosiologi dalam bukunya Cours de Philosophie Positive.".into(),
                },
            ],
        },
        QuizExam {
            id: "quiz-2".into(),
            class_id: "cls-2".into(),
            judul: "Ulangan Harian: Kelompok & Konflik Sosial".into(),
            kategori: AssessmentCategory::UH,
            deskripsi: "Ulangan Harian Sosiologi Kelas XI IPS 1 mengenai dinamika kelompok sosial.".into(),
            tanggal: "2026-12-12".into(),
            durasi_menit: 30,
            aktif: true,
            tampilkan_nilai_langsung: true,
            assessment_id: Some("asm-6".into()),
            soal: vec![
                QuizQuestion {
                    id: "q-5".into(),
                    pertanyaan: "Kelompok sosial yang ditandai dengan hubungan batin murni, alami, dan kekal (seperti keluarga) oleh Ferdinand Tonnies disebut...".into(),
                    pilihan_a: "Gesellschaft".into(),
                    pilihan_b: "Gemeinschaft".into(),
                    pilihan_c: "Out-group".into(),
                    pilihan_d: "Kelompok sekunder".into(),
                    kunci: "B".into(),
                    pembahasan: "Gemeinschaft (paguyuban) memiliki ikatan batin yang murni dan alamiah.".into(),
                },
                QuizQuestion {
                    id: "q-6".into(),
                    pertanyaan: "Salah satu dampak positif dari konflik sosial yang terkelola dengan baik adalah...".into(),
                    pilihan_a: "Retaknya hubungan antaranggota".into(),
                    pilihan_b: "Munculnya dominasi kelompok".into(),
                    pilihan_c: "Meningkatnya solidaritas internal kelompok".into(),
                    pilihan_d: "Rusaknya harta benda".into(),
                    kunci: "C".into(),
                    pembahasan: "Menurut Lewis Coser, konflik dengan pihak luar dapat memperkuat solidaritas in-group.".into(),
                },
            ],
        },
    ]
}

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
            absen_dibuka: false,
            kode_absen: "".into(),
        },
        SessionRecord {
            id: "ses-2".into(),
            class_id: "cls-1".into(),
            pertemuan_ke: 2,
            tanggal: "2026-08-10".into(),
            topik: "Interaksi Sosial Asosiatif & Disosiatif".into(),
            catatan_bap: "Simulasi studi kasus kerja sama dan mediasi konflik antar teman sebaya.".into(),
            absensi: abs2,
            absen_dibuka: false,
            kode_absen: "".into(),
        },
        SessionRecord {
            id: "ses-5".into(),
            class_id: "cls-1".into(),
            pertemuan_ke: 3,
            tanggal: "2026-12-05".into(),
            topik: "Nilai, Norma & Pengendalian Sosial (Sesi Absen Aktif)".into(),
            catatan_bap: "Presensi mandiri siswa dibuka pada pertemuan ini.".into(),
            absensi: BTreeMap::new(),
            absen_dibuka: true,
            kode_absen: "".into(),
        },
        SessionRecord {
            id: "ses-3".into(),
            class_id: "cls-2".into(),
            pertemuan_ke: 1,
            tanggal: "2026-08-05".into(),
            topik: "Kelompok Sosial & Dinamika Masyarakat".into(),
            catatan_bap: "Presentasi peta konsep kelompok primer dan sekunder.".into(),
            absensi: abs3,
            absen_dibuka: true,
            kode_absen: "".into(),
        },
        SessionRecord {
            id: "ses-4".into(),
            class_id: "cls-3".into(),
            pertemuan_ke: 1,
            tanggal: "2026-08-06".into(),
            topik: "Teori Perubahan Sosial & Globalisasi".into(),
            catatan_bap: "Analisis artikel dampak media sosial terhadap perilaku remaja.".into(),
            absensi: abs4,
            absen_dibuka: true,
            kode_absen: "".into(),
        },
    ];

    let assessments = vec![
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
        ScoreEntry { student_id: "stu-1".into(), assessment_id: "asm-1".into(), nilai: 94.0 },
        ScoreEntry { student_id: "stu-1".into(), assessment_id: "asm-2".into(), nilai: 90.0 },
        ScoreEntry { student_id: "stu-1".into(), assessment_id: "asm-3".into(), nilai: 92.0 },
        ScoreEntry { student_id: "stu-1".into(), assessment_id: "asm-4".into(), nilai: 95.0 },
        ScoreEntry { student_id: "stu-2".into(), assessment_id: "asm-1".into(), nilai: 88.0 },
        ScoreEntry { student_id: "stu-2".into(), assessment_id: "asm-2".into(), nilai: 86.0 },
        ScoreEntry { student_id: "stu-2".into(), assessment_id: "asm-3".into(), nilai: 84.0 },
        ScoreEntry { student_id: "stu-2".into(), assessment_id: "asm-4".into(), nilai: 89.0 },
        ScoreEntry { student_id: "stu-3".into(), assessment_id: "asm-1".into(), nilai: 90.0 },
        ScoreEntry { student_id: "stu-3".into(), assessment_id: "asm-2".into(), nilai: 85.0 },
        ScoreEntry { student_id: "stu-3".into(), assessment_id: "asm-3".into(), nilai: 88.0 },
        ScoreEntry { student_id: "stu-3".into(), assessment_id: "asm-4".into(), nilai: 86.0 },
        ScoreEntry { student_id: "stu-4".into(), assessment_id: "asm-1".into(), nilai: 70.0 },
        ScoreEntry { student_id: "stu-4".into(), assessment_id: "asm-2".into(), nilai: 68.0 },
        ScoreEntry { student_id: "stu-4".into(), assessment_id: "asm-3".into(), nilai: 72.0 },
        ScoreEntry { student_id: "stu-4".into(), assessment_id: "asm-4".into(), nilai: 74.0 },
        ScoreEntry { student_id: "stu-5".into(), assessment_id: "asm-5".into(), nilai: 95.0 },
        ScoreEntry { student_id: "stu-5".into(), assessment_id: "asm-6".into(), nilai: 92.0 },
        ScoreEntry { student_id: "stu-5".into(), assessment_id: "asm-7".into(), nilai: 91.0 },
        ScoreEntry { student_id: "stu-5".into(), assessment_id: "asm-8".into(), nilai: 94.0 },
        ScoreEntry { student_id: "stu-6".into(), assessment_id: "asm-5".into(), nilai: 82.0 },
        ScoreEntry { student_id: "stu-6".into(), assessment_id: "asm-6".into(), nilai: 80.0 },
        ScoreEntry { student_id: "stu-6".into(), assessment_id: "asm-7".into(), nilai: 79.0 },
        ScoreEntry { student_id: "stu-6".into(), assessment_id: "asm-8".into(), nilai: 83.0 },
        ScoreEntry { student_id: "stu-7".into(), assessment_id: "asm-5".into(), nilai: 88.0 },
        ScoreEntry { student_id: "stu-7".into(), assessment_id: "asm-6".into(), nilai: 87.0 },
        ScoreEntry { student_id: "stu-7".into(), assessment_id: "asm-7".into(), nilai: 85.0 },
        ScoreEntry { student_id: "stu-7".into(), assessment_id: "asm-8".into(), nilai: 89.0 },
        ScoreEntry { student_id: "stu-8".into(), assessment_id: "asm-9".into(), nilai: 91.0 },
        ScoreEntry { student_id: "stu-8".into(), assessment_id: "asm-10".into(), nilai: 89.0 },
        ScoreEntry { student_id: "stu-8".into(), assessment_id: "asm-11".into(), nilai: 90.0 },
        ScoreEntry { student_id: "stu-8".into(), assessment_id: "asm-12".into(), nilai: 92.0 },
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
            isi: "Siswa dapat mengisi absen mandiri, membaca materi sosiologi, mengerjakan latihan/ujian online, dan melihat peringkat kelas.".into(),
            tanggal: "2026-12-05".into(),
            penting: true,
        },
        Announcement {
            id: "ann-2".into(),
            class_id: "cls-1".into(),
            judul: "Latihan Soal Interaksi Sosial Sudah Dibuka".into(),
            isi: "Silakan siswa kelas X-A login dan kerjakan Latihan Soal pada menu Ujian & Latihan Soal.".into(),
            tanggal: "2026-12-05".into(),
            penting: false,
        },
    ];

    let mut state = LmsState {
        settings: SchoolSettings::default(),
        classes,
        students,
        materials,
        sessions,
        assessments,
        scores,
        submissions: Vec::new(),
        announcements,
        accounts: Vec::new(),
        quizzes: create_default_quizzes(),
        quiz_attempts: Vec::new(),
        next_id: 200,
    };

    ensure_default_accounts(&mut state);
    state
}

pub fn create_empty_state() -> LmsState {
    let mut state = LmsState {
        settings: SchoolSettings::default(),
        classes: Vec::new(),
        students: Vec::new(),
        materials: Vec::new(),
        sessions: Vec::new(),
        assessments: Vec::new(),
        scores: Vec::new(),
        submissions: Vec::new(),
        announcements: Vec::new(),
        accounts: Vec::new(),
        quizzes: Vec::new(),
        quiz_attempts: Vec::new(),
        next_id: 1,
    };
    ensure_default_accounts(&mut state);
    state
}
