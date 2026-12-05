use crate::models::{
    AssessmentCategory, AttendanceStatus, CustomClass, LmsState, Student,
};

#[derive(Debug, Clone, PartialEq)]
pub struct AttendanceSummary {
    pub hadir: usize,
    pub izin: usize,
    pub sakit: usize,
    pub alpha: usize,
    pub total_pertemuan: usize,
    pub persentase_hadir: f64,
}

#[derive(Debug, Clone, PartialEq)]
pub struct RankedStudent {
    pub peringkat: usize,
    pub student: Student,
    pub nama_kelas: String,
    pub kkm: f64,
    pub kehadiran_pct: f64,
    pub nilai_tugas: f64,
    pub nilai_uh: f64,
    pub nilai_uts: f64,
    pub nilai_uas: f64,
    pub nilai_akhir: f64,
    pub predikat: &'static str,
    pub tuntas: bool,
    pub absensi: AttendanceSummary,
}

#[derive(Debug, Clone, PartialEq)]
pub struct ClassAnalytics {
    pub total_siswa: usize,
    pub rata_rata: f64,
    pub tertinggi: f64,
    pub terendah: f64,
    pub jumlah_tuntas: usize,
    pub persentase_tuntas: f64,
    pub rata_kehadiran: f64,
    pub count_a: usize,
    pub count_b: usize,
    pub count_c: usize,
    pub count_d: usize,
}

pub fn hitung_absensi_siswa(state: &LmsState, student_id: &str, class_id: &str) -> AttendanceSummary {
    let sessions: Vec<_> = state
        .sessions
        .iter()
        .filter(|s| s.class_id == class_id)
        .collect();

    let total = sessions.len();
    if total == 0 {
        return AttendanceSummary {
            hadir: 0,
            izin: 0,
            sakit: 0,
            alpha: 0,
            total_pertemuan: 0,
            persentase_hadir: 100.0,
        };
    }

    let mut hadir = 0;
    let mut izin = 0;
    let mut sakit = 0;
    let mut alpha = 0;

    for s in sessions {
        match s.absensi.get(student_id) {
            Some(AttendanceStatus::Hadir) => hadir += 1,
            Some(AttendanceStatus::Izin) => izin += 1,
            Some(AttendanceStatus::Sakit) => sakit += 1,
            Some(AttendanceStatus::Alpha) => alpha += 1,
            None => {}
        }
    }

    let recorded = hadir + izin + sakit + alpha;
    let pct = if recorded == 0 {
        100.0
    } else {
        (hadir as f64 / recorded as f64) * 100.0
    };

    AttendanceSummary {
        hadir,
        izin,
        sakit,
        alpha,
        total_pertemuan: total,
        persentase_hadir: round2(pct),
    }
}

pub fn rata_kategori(
    state: &LmsState,
    student_id: &str,
    class_id: &str,
    kategori: AssessmentCategory,
) -> f64 {
    let items: Vec<_> = state
        .assessments
        .iter()
        .filter(|a| a.class_id == class_id && a.kategori == kategori)
        .collect();

    if items.is_empty() {
        return 0.0;
    }

    let mut sum = 0.0;
    let mut count = 0usize;
    for item in items {
        if let Some(val) = state.get_score(student_id, &item.id) {
            sum += val;
            count += 1;
        }
    }

    if count == 0 {
        0.0
    } else {
        round2(sum / count as f64)
    }
}

pub fn hitung_nilai_akhir(
    kelas: &CustomClass,
    kehadiran_pct: f64,
    tugas: f64,
    uh: f64,
    uts: f64,
    uas: f64,
) -> f64 {
    let w = &kelas.bobot;
    let total_w = w.total();
    if total_w <= 0.0 {
        return 0.0;
    }
    let weighted = kehadiran_pct * w.kehadiran
        + tugas * w.tugas
        + uh * w.uh
        + uts * w.uts
        + uas * w.uas;
    round2(weighted / total_w)
}

pub fn tentukan_predikat(nilai_akhir: f64, kkm: f64) -> &'static str {
    if nilai_akhir >= 90.0 {
        "A"
    } else if nilai_akhir >= 80.0 {
        "B"
    } else if nilai_akhir >= kkm {
        "C"
    } else {
        "D"
    }
}

pub fn hitung_peringkat(state: &LmsState, class_filter: Option<&str>) -> Vec<RankedStudent> {
    let mut rows: Vec<RankedStudent> = state
        .students
        .iter()
        .filter(|stu| match class_filter {
            Some(cid) if !cid.is_empty() && cid != "ALL" => stu.class_id == cid,
            _ => true,
        })
        .map(|stu| {
            let kelas = state
                .classes
                .iter()
                .find(|c| c.id == stu.class_id)
                .cloned()
                .unwrap_or(CustomClass {
                    id: stu.class_id.clone(),
                    nama: "Tanpa Kelas".to_string(),
                    tingkat: "-".to_string(),
                    jadwal: "-".to_string(),
                    ruang: "-".to_string(),
                    wali_kelas: "-".to_string(),
                    kkm: 75.0,
                    bobot: Default::default(),
                });

            let absensi = hitung_absensi_siswa(state, &stu.id, &stu.class_id);
            let nilai_tugas = rata_kategori(state, &stu.id, &stu.class_id, AssessmentCategory::Tugas);
            let nilai_uh = rata_kategori(state, &stu.id, &stu.class_id, AssessmentCategory::UH);
            let nilai_uts = rata_kategori(state, &stu.id, &stu.class_id, AssessmentCategory::UTS);
            let nilai_uas = rata_kategori(state, &stu.id, &stu.class_id, AssessmentCategory::UAS);

            let nilai_akhir = hitung_nilai_akhir(
                &kelas,
                absensi.persentase_hadir,
                nilai_tugas,
                nilai_uh,
                nilai_uts,
                nilai_uas,
            );
            let predikat = tentukan_predikat(nilai_akhir, kelas.kkm);
            let tuntas = nilai_akhir >= kelas.kkm;

            RankedStudent {
                peringkat: 0,
                student: stu.clone(),
                nama_kelas: kelas.nama,
                kkm: kelas.kkm,
                kehadiran_pct: absensi.persentase_hadir,
                nilai_tugas,
                nilai_uh,
                nilai_uts,
                nilai_uas,
                nilai_akhir,
                predikat,
                tuntas,
                absensi,
            }
        })
        .collect();

    rows.sort_by(|a, b| {
        b.nilai_akhir
            .partial_cmp(&a.nilai_akhir)
            .unwrap_or(std::cmp::Ordering::Equal)
            .then_with(|| {
                b.kehadiran_pct
                    .partial_cmp(&a.kehadiran_pct)
                    .unwrap_or(std::cmp::Ordering::Equal)
            })
            .then_with(|| a.student.nama.cmp(&b.student.nama))
    });

    // Competition ranking: nilai sama mendapat peringkat sama (1, 2, 2, 4)
    let mut prev_score: Option<f64> = None;
    let mut current_rank = 0usize;
    for (idx, row) in rows.iter_mut().enumerate() {
        let same_as_prev = prev_score
            .map(|p| (p - row.nilai_akhir).abs() < 0.005)
            .unwrap_or(false);
        if !same_as_prev {
            current_rank = idx + 1;
            prev_score = Some(row.nilai_akhir);
        }
        row.peringkat = current_rank;
    }

    rows
}

pub fn hitung_analitik(ranked: &[RankedStudent]) -> ClassAnalytics {
    if ranked.is_empty() {
        return ClassAnalytics {
            total_siswa: 0,
            rata_rata: 0.0,
            tertinggi: 0.0,
            terendah: 0.0,
            jumlah_tuntas: 0,
            persentase_tuntas: 0.0,
            rata_kehadiran: 0.0,
            count_a: 0,
            count_b: 0,
            count_c: 0,
            count_d: 0,
        };
    }

    let total = ranked.len();
    let mut sum_nilai = 0.0;
    let mut sum_hadir = 0.0;
    let mut max_n = f64::MIN;
    let mut min_n = f64::MAX;
    let mut tuntas = 0;
    let (mut ca, mut cb, mut cc, mut cd) = (0, 0, 0, 0);

    for r in ranked {
        sum_nilai += r.nilai_akhir;
        sum_hadir += r.kehadiran_pct;
        if r.nilai_akhir > max_n {
            max_n = r.nilai_akhir;
        }
        if r.nilai_akhir < min_n {
            min_n = r.nilai_akhir;
        }
        if r.tuntas {
            tuntas += 1;
        }
        match r.predikat {
            "A" => ca += 1,
            "B" => cb += 1,
            "C" => cc += 1,
            _ => cd += 1,
        }
    }

    ClassAnalytics {
        total_siswa: total,
        rata_rata: round2(sum_nilai / total as f64),
        tertinggi: round2(max_n),
        terendah: round2(min_n),
        jumlah_tuntas: tuntas,
        persentase_tuntas: round2((tuntas as f64 / total as f64) * 100.0),
        rata_kehadiran: round2(sum_hadir / total as f64),
        count_a: ca,
        count_b: cb,
        count_c: cc,
        count_d: cd,
    }
}

pub fn round2(v: f64) -> f64 {
    (v * 100.0).round() / 100.0
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::seed::create_default_state;

    #[test]
    fn test_ranking_order_and_ties() {
        let mut state = create_default_state();
        let class_id = state.classes[0].id.clone();

        let s1 = state.students.iter().find(|s| s.class_id == class_id).unwrap().id.clone();
        let ranked = hitung_peringkat(&state, Some(&class_id));
        assert!(!ranked.is_empty());
        assert_eq!(ranked[0].peringkat, 1);
        for w in ranked.windows(2) {
            assert!(w[0].nilai_akhir >= w[1].nilai_akhir);
        }
        assert!(ranked.iter().any(|r| r.student.id == s1));
    }

    #[test]
    fn test_weighted_final_score() {
        let cls = CustomClass {
            id: "c1".into(),
            nama: "XI IPS 1".into(),
            tingkat: "XI".into(),
            jadwal: "Senin".into(),
            ruang: "R.1".into(),
            wali_kelas: "Guru".into(),
            kkm: 75.0,
            bobot: GradeWeights {
                kehadiran: 10.0,
                tugas: 25.0,
                uh: 20.0,
                uts: 20.0,
                uas: 25.0,
            },
        };
        let nilai = hitung_nilai_akhir(&cls, 100.0, 80.0, 90.0, 85.0, 90.0);
        // 10 + 20 + 18 + 17 + 22.5 = 87.5
        assert!((nilai - 87.5).abs() < 0.01);
        assert_eq!(tentukan_predikat(nilai, cls.kkm), "B");
    }
}
