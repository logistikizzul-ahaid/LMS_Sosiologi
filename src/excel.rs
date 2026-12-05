use crate::models::{
    AssessmentCategory, AssessmentItem, CustomClass, GradeWeights, LmsState, Student,
};
use crate::ranking::{hitung_analitik, hitung_peringkat};
use calamine::{open_workbook_auto_from_rs, Data, Reader};
use rust_xlsxwriter::{Color, Format, Workbook};
use std::io::Cursor;

#[derive(Debug, Clone, Default)]
pub struct ImportReport {
    pub siswa_ditambah: usize,
    pub siswa_diperbarui: usize,
    pub kelas_baru: Vec<String>,
    pub nilai_diisi: usize,
    pub baris_dilewati: usize,
}

fn cell_to_string(cell: &Data) -> String {
    match cell {
        Data::Empty => String::new(),
        Data::String(s) => s.trim().to_string(),
        Data::Float(f) => {
            if (f.fract()).abs() < 1e-9 {
                format!("{}", *f as i64)
            } else {
                format!("{:.2}", f)
            }
        }
        Data::Int(i) => i.to_string(),
        Data::Bool(b) => if *b { "true" } else { "false" }.to_string(),
        Data::DateTime(dt) => dt.to_string(),
        Data::DateTimeIso(s) => s.clone(),
        Data::DurationIso(s) => s.clone(),
        Data::Error(_) => String::new(),
    }
}

fn cell_to_f64(cell: &Data) -> Option<f64> {
    match cell {
        Data::Float(f) => Some(*f),
        Data::Int(i) => Some(*i as f64),
        Data::String(s) => {
            let clean = s.trim().replace(',', ".");
            if clean.is_empty() {
                None
            } else {
                clean.parse::<f64>().ok()
            }
        }
        _ => None,
    }
}

pub fn generate_template_xlsx() -> Result<Vec<u8>, String> {
    let mut wb = Workbook::new();

    let header_fmt = Format::new()
        .set_bold()
        .set_font_color(Color::White)
        .set_background_color(Color::RGB(0x0F766E));

    let sheet = wb.add_worksheet();
    sheet
        .set_name("Template_Siswa_Nilai")
        .map_err(|e| e.to_string())?;

    let headers = [
        "NIS",
        "Nama Lengkap",
        "Kelas",
        "L/P",
        "Tugas",
        "UH",
        "UTS",
        "UAS",
        "Catatan",
    ];

    for (col, h) in headers.iter().enumerate() {
        sheet
            .write_string_with_format(0, col as u16, *h, &header_fmt)
            .map_err(|e| e.to_string())?;
    }

    let sample_rows = [
        ("20261011", "Ahmad Maulana", "X-A", "L", 88.0, 85.0, 86.0, 90.0, "Aktif diskusi"),
        ("20261012", "Fatimah Az-Zahra", "X-B", "P", 92.0, 90.0, 89.0, 94.0, "Kelas custom baru otomatis dibuat"),
    ];

    for (idx, row) in sample_rows.iter().enumerate() {
        let r = (idx + 1) as u32;
        sheet.write_string(r, 0, row.0).map_err(|e| e.to_string())?;
        sheet.write_string(r, 1, row.1).map_err(|e| e.to_string())?;
        sheet.write_string(r, 2, row.2).map_err(|e| e.to_string())?;
        sheet.write_string(r, 3, row.3).map_err(|e| e.to_string())?;
        sheet.write_number(r, 4, row.4).map_err(|e| e.to_string())?;
        sheet.write_number(r, 5, row.5).map_err(|e| e.to_string())?;
        sheet.write_number(r, 6, row.6).map_err(|e| e.to_string())?;
        sheet.write_number(r, 7, row.7).map_err(|e| e.to_string())?;
        sheet.write_string(r, 8, row.8).map_err(|e| e.to_string())?;
    }

    sheet.set_column_width(0, 14).ok();
    sheet.set_column_width(1, 26).ok();
    sheet.set_column_width(2, 16).ok();
    sheet.set_column_width(3, 8).ok();
    sheet.set_column_width(4, 10).ok();
    sheet.set_column_width(5, 10).ok();
    sheet.set_column_width(6, 10).ok();
    sheet.set_column_width(7, 10).ok();
    sheet.set_column_width(8, 32).ok();

    let guide = wb.add_worksheet();
    guide.set_name("Petunjuk").map_err(|e| e.to_string())?;
    let guide_rows = [
        ("Kolom", "Keterangan"),
        ("NIS", "Nomor Induk Siswa (jika sama dengan data lama, data siswa akan diperbarui)."),
        ("Nama Lengkap", "Wajib diisi."),
        ("Kelas", "Nama kelas custom (mis. X-A, XI IPS 1). Jika belum ada, sistem otomatis membuatnya!"),
        ("L/P", "Isi L untuk Laki-laki atau P untuk Perempuan."),
        ("Tugas / UH / UTS / UAS", "Opsional (angka 0-100). Kosongkan jika hanya ingin import daftar siswa."),
        ("Catatan", "Opsional catatan guru untuk siswa tersebut."),
    ];
    for (r, (k, v)) in guide_rows.iter().enumerate() {
        if r == 0 {
            guide.write_string_with_format(0, 0, *k, &header_fmt).ok();
            guide.write_string_with_format(0, 1, *v, &header_fmt).ok();
        } else {
            guide.write_string(r as u32, 0, *k).ok();
            guide.write_string(r as u32, 1, *v).ok();
        }
    }
    guide.set_column_width(0, 24).ok();
    guide.set_column_width(1, 68).ok();

    wb.save_to_buffer().map_err(|e| e.to_string())
}

pub fn export_report_xlsx(
    state: &LmsState,
    class_filter: Option<&str>,
) -> Result<Vec<u8>, String> {
    let ranked = hitung_peringkat(state, class_filter);
    let analytics = hitung_analitik(&ranked);

    let mut wb = Workbook::new();

    let title_fmt = Format::new().set_bold().set_font_size(13);
    let header_fmt = Format::new()
        .set_bold()
        .set_font_color(Color::White)
        .set_background_color(Color::RGB(0x0F766E));
    let tuntas_fmt = Format::new()
        .set_bold()
        .set_font_color(Color::RGB(0x065F46));
    let remedial_fmt = Format::new()
        .set_bold()
        .set_font_color(Color::RGB(0xB91C1C));
    let bold_fmt = Format::new().set_bold();

    // Sheet 1: Peringkat & Nilai
    let s1 = wb.add_worksheet();
    s1.set_name("Peringkat_Nilai").map_err(|e| e.to_string())?;

    let scope_label = match class_filter {
        Some(cid) if !cid.is_empty() && cid != "ALL" => state.class_name(cid),
        _ => "Semua Kelas".to_string(),
    };

    s1.write_string_with_format(
        0,
        0,
        &format!(
            "Laporan Nilai & Peringkat {} - {} ({})",
            state.settings.mata_pelajaran, state.settings.nama_sekolah, scope_label
        ),
        &title_fmt,
    )
    .map_err(|e| e.to_string())?;

    s1.write_string(
        1,
        0,
        &format!(
            "Tahun Ajaran: {} | Semester: {} | Pengampu: {}",
            state.settings.tahun_ajaran, state.settings.semester, state.settings.nama_guru
        ),
    )
    .ok();

    let headers_rank = [
        "Peringkat",
        "NIS",
        "Nama Siswa",
        "Kelas",
        "L/P",
        "Kehadiran (%)",
        "Tugas",
        "UH",
        "UTS",
        "UAS",
        "Nilai Akhir",
        "Predikat",
        "Status",
    ];
    for (c, h) in headers_rank.iter().enumerate() {
        s1.write_string_with_format(3, c as u16, *h, &header_fmt)
            .map_err(|e| e.to_string())?;
    }

    for (idx, item) in ranked.iter().enumerate() {
        let r = (idx + 4) as u32;
        s1.write_number(r, 0, item.peringkat as f64).ok();
        s1.write_string(r, 1, &item.student.nis).ok();
        s1.write_string(r, 2, &item.student.nama).ok();
        s1.write_string(r, 3, &item.nama_kelas).ok();
        s1.write_string(r, 4, &item.student.jenis_kelamin).ok();
        s1.write_number(r, 5, item.kehadiran_pct).ok();
        s1.write_number(r, 6, item.nilai_tugas).ok();
        s1.write_number(r, 7, item.nilai_uh).ok();
        s1.write_number(r, 8, item.nilai_uts).ok();
        s1.write_number(r, 9, item.nilai_uas).ok();
        s1.write_number_with_format(r, 10, item.nilai_akhir, &bold_fmt).ok();
        s1.write_string(r, 11, item.predikat).ok();
        if item.tuntas {
            s1.write_string_with_format(r, 12, "Tuntas", &tuntas_fmt).ok();
        } else {
            s1.write_string_with_format(r, 12, "Remedial", &remedial_fmt).ok();
        }
    }

    let summary_row = (ranked.len() + 5) as u32;
    s1.write_string_with_format(summary_row, 0, "Ringkasan", &bold_fmt).ok();
    s1.write_string(summary_row, 2, &format!("Total Siswa: {}", analytics.total_siswa)).ok();
    s1.write_string(summary_row, 5, &format!("Rata Hadir: {}%", analytics.rata_kehadiran)).ok();
    s1.write_string(summary_row, 10, &format!("Rata-rata: {}", analytics.rata_rata)).ok();
    s1.write_string(summary_row, 12, &format!("Tuntas: {}%", analytics.persentase_tuntas)).ok();

    s1.set_column_width(0, 11).ok();
    s1.set_column_width(1, 14).ok();
    s1.set_column_width(2, 26).ok();
    s1.set_column_width(3, 14).ok();
    s1.set_column_width(4, 6).ok();
    s1.set_column_width(5, 14).ok();
    s1.set_column_width(6, 10).ok();
    s1.set_column_width(7, 10).ok();
    s1.set_column_width(8, 10).ok();
    s1.set_column_width(9, 10).ok();
    s1.set_column_width(10, 13).ok();
    s1.set_column_width(11, 10).ok();
    s1.set_column_width(12, 14).ok();

    // Sheet 2: Rekap Absensi
    let s2 = wb.add_worksheet();
    s2.set_name("Rekap_Absensi").map_err(|e| e.to_string())?;
    let headers_abs = [
        "NIS",
        "Nama Siswa",
        "Kelas",
        "Total Pertemuan",
        "Hadir",
        "Izin",
        "Sakit",
        "Alpha",
        "Persentase (%)",
    ];
    for (c, h) in headers_abs.iter().enumerate() {
        s2.write_string_with_format(0, c as u16, *h, &header_fmt).ok();
    }
    for (idx, item) in ranked.iter().enumerate() {
        let r = (idx + 1) as u32;
        s2.write_string(r, 0, &item.student.nis).ok();
        s2.write_string(r, 1, &item.student.nama).ok();
        s2.write_string(r, 2, &item.nama_kelas).ok();
        s2.write_number(r, 3, item.absensi.total_pertemuan as f64).ok();
        s2.write_number(r, 4, item.absensi.hadir as f64).ok();
        s2.write_number(r, 5, item.absensi.izin as f64).ok();
        s2.write_number(r, 6, item.absensi.sakit as f64).ok();
        s2.write_number(r, 7, item.absensi.alpha as f64).ok();
        s2.write_number(r, 8, item.absensi.persentase_hadir).ok();
    }
    s2.set_column_width(0, 14).ok();
    s2.set_column_width(1, 26).ok();
    s2.set_column_width(2, 14).ok();
    s2.set_column_width(3, 16).ok();
    s2.set_column_width(8, 15).ok();

    // Sheet 3: Data Siswa (siap import ulang)
    let s3 = wb.add_worksheet();
    s3.set_name("Data_Siswa").map_err(|e| e.to_string())?;
    let headers_stu = ["NIS", "Nama Lengkap", "Kelas", "L/P", "Tugas", "UH", "UTS", "UAS", "Catatan"];
    for (c, h) in headers_stu.iter().enumerate() {
        s3.write_string_with_format(0, c as u16, *h, &header_fmt).ok();
    }
    for (idx, item) in ranked.iter().enumerate() {
        let r = (idx + 1) as u32;
        s3.write_string(r, 0, &item.student.nis).ok();
        s3.write_string(r, 1, &item.student.nama).ok();
        s3.write_string(r, 2, &item.nama_kelas).ok();
        s3.write_string(r, 3, &item.student.jenis_kelamin).ok();
        s3.write_number(r, 4, item.nilai_tugas).ok();
        s3.write_number(r, 5, item.nilai_uh).ok();
        s3.write_number(r, 6, item.nilai_uts).ok();
        s3.write_number(r, 7, item.nilai_uas).ok();
        s3.write_string(r, 8, &item.student.catatan).ok();
    }
    s3.set_column_width(0, 14).ok();
    s3.set_column_width(1, 26).ok();
    s3.set_column_width(2, 14).ok();
    s3.set_column_width(8, 28).ok();

    // Sheet 4: Daftar Kelas Custom
    let s4 = wb.add_worksheet();
    s4.set_name("Daftar_Kelas").map_err(|e| e.to_string())?;
    let headers_cls = [
        "Nama Kelas",
        "Tingkat",
        "Jadwal",
        "Ruang",
        "Wali Kelas",
        "KKM",
        "Bobot Hadir",
        "Bobot Tugas",
        "Bobot UH",
        "Bobot UTS",
        "Bobot UAS",
    ];
    for (c, h) in headers_cls.iter().enumerate() {
        s4.write_string_with_format(0, c as u16, *h, &header_fmt).ok();
    }
    for (idx, c) in state.classes.iter().enumerate() {
        let r = (idx + 1) as u32;
        s4.write_string(r, 0, &c.nama).ok();
        s4.write_string(r, 1, &c.tingkat).ok();
        s4.write_string(r, 2, &c.jadwal).ok();
        s4.write_string(r, 3, &c.ruang).ok();
        s4.write_string(r, 4, &c.wali_kelas).ok();
        s4.write_number(r, 5, c.kkm).ok();
        s4.write_number(r, 6, c.bobot.kehadiran).ok();
        s4.write_number(r, 7, c.bobot.tugas).ok();
        s4.write_number(r, 8, c.bobot.uh).ok();
        s4.write_number(r, 9, c.bobot.uts).ok();
        s4.write_number(r, 10, c.bobot.uas).ok();
    }
    s4.set_column_width(0, 16).ok();
    s4.set_column_width(2, 22).ok();
    s4.set_column_width(4, 24).ok();

    wb.save_to_buffer().map_err(|e| e.to_string())
}

fn ensure_category_assessment(
    state: &mut LmsState,
    class_id: &str,
    kategori: AssessmentCategory,
) -> String {
    if let Some(existing) = state
        .assessments
        .iter()
        .find(|a| a.class_id == class_id && a.kategori == kategori)
    {
        return existing.id.clone();
    }

    let id = state.gen_id("asm");
    let judul = match kategori {
        AssessmentCategory::Tugas => "Tugas (Import Excel)".to_string(),
        AssessmentCategory::UH => "UH (Import Excel)".to_string(),
        AssessmentCategory::UTS => "UTS".to_string(),
        AssessmentCategory::UAS => "UAS".to_string(),
    };
    state.assessments.push(AssessmentItem {
        id: id.clone(),
        class_id: class_id.to_string(),
        judul,
        kategori,
        tanggal_deadline: "2026-12-05".to_string(),
        deskripsi: "Dibuat otomatis saat import data Excel".to_string(),
    });
    id
}

fn find_or_create_class(
    state: &mut LmsState,
    raw_name: &str,
    report: &mut ImportReport,
) -> String {
    let trimmed = raw_name.trim();
    if let Some(found) = state
        .classes
        .iter()
        .find(|c| c.nama.eq_ignore_ascii_case(trimmed))
    {
        return found.id.clone();
    }

    let id = state.gen_id("cls");
    let tingkat = if trimmed.to_uppercase().starts_with("XII") {
        "XII"
    } else if trimmed.to_uppercase().starts_with("XI") {
        "XI"
    } else if trimmed.to_uppercase().starts_with("X") {
        "X"
    } else {
        "Custom"
    };

    state.classes.push(CustomClass {
        id: id.clone(),
        nama: trimmed.to_string(),
        tingkat: tingkat.to_string(),
        jadwal: "Belum diatur".to_string(),
        ruang: "-".to_string(),
        wali_kelas: "-".to_string(),
        kkm: 75.0,
        bobot: GradeWeights::default(),
    });
    report.kelas_baru.push(trimmed.to_string());
    id
}

pub fn import_excel_or_csv(
    state: &mut LmsState,
    filename: &str,
    bytes: &[u8],
    fallback_class_id: &str,
) -> Result<ImportReport, String> {
    if filename.to_lowercase().ends_with(".csv") {
        return import_csv_bytes(state, bytes, fallback_class_id);
    }

    let cursor = Cursor::new(bytes);
    let mut wb = open_workbook_auto_from_rs(cursor)
        .map_err(|e| format!("Gagal membaca file Excel: {}. Pastikan format .xlsx/.xls/.csv valid.", e))?;

    let sheet_names = wb.sheet_names().to_vec();
    let first_sheet = sheet_names
        .first()
        .ok_or_else(|| "Workbook Excel tidak memiliki sheet.".to_string())?
        .clone();

    let range = wb
        .worksheet_range(&first_sheet)
        .map_err(|e| format!("Gagal membuka sheet '{}': {}", first_sheet, e))?;

    let mut rows_vec: Vec<Vec<Data>> = Vec::new();
    for r in range.rows() {
        rows_vec.push(r.to_vec());
    }

    process_table_rows(state, &rows_vec, fallback_class_id)
}

fn import_csv_bytes(
    state: &mut LmsState,
    bytes: &[u8],
    fallback_class_id: &str,
) -> Result<ImportReport, String> {
    let text = String::from_utf8_lossy(bytes);
    let mut rows_vec: Vec<Vec<Data>> = Vec::new();
    for line in text.lines() {
        if line.trim().is_empty() {
            continue;
        }
        let sep = if line.contains(';') && !line.contains(',') {
            ';'
        } else {
            ','
        };
        let row: Vec<Data> = line
            .split(sep)
            .map(|part| Data::String(part.trim().trim_matches('"').to_string()))
            .collect();
        rows_vec.push(row);
    }
    process_table_rows(state, &rows_vec, fallback_class_id)
}

#[derive(Default)]
struct ColumnMap {
    nis: Option<usize>,
    nama: Option<usize>,
    kelas: Option<usize>,
    gender: Option<usize>,
    tugas: Option<usize>,
    uh: Option<usize>,
    uts: Option<usize>,
    uas: Option<usize>,
    catatan: Option<usize>,
}

fn detect_columns(header_row: &[Data]) -> Option<ColumnMap> {
    let mut map = ColumnMap::default();
    for (idx, cell) in header_row.iter().enumerate() {
        let h = cell_to_string(cell).to_lowercase();
        if h.contains("nis") {
            map.nis = Some(idx);
        } else if h.contains("nama") {
            map.nama = Some(idx);
        } else if h.contains("kelas") {
            map.kelas = Some(idx);
        } else if h == "l/p" || h.contains("kelamin") || h.contains("gender") || h == "jk" {
            map.gender = Some(idx);
        } else if h.contains("tugas") {
            map.tugas = Some(idx);
        } else if h == "uh" || h.contains("ulangan") || h.contains("kuis") {
            map.uh = Some(idx);
        } else if h == "uts" || h.contains("tengah semester") {
            map.uts = Some(idx);
        } else if h == "uas" || h.contains("akhir semester") {
            map.uas = Some(idx);
        } else if h.contains("catatan") || h.contains("ket") {
            map.catatan = Some(idx);
        }
    }

    if map.nama.is_some() {
        Some(map)
    } else {
        None
    }
}

fn process_table_rows(
    state: &mut LmsState,
    rows: &[Vec<Data>],
    fallback_class_id: &str,
) -> Result<ImportReport, String> {
    if rows.is_empty() {
        return Err("File kosong atau tidak berisi data.".to_string());
    }

    let mut header_idx = None;
    let mut col_map = ColumnMap::default();
    for (i, row) in rows.iter().take(10).enumerate() {
        if let Some(detected) = detect_columns(row) {
            header_idx = Some(i);
            col_map = detected;
            break;
        }
    }

    let start_row = header_idx
        .map(|i| i + 1)
        .ok_or_else(|| "Header kolom 'Nama' / 'Nama Lengkap' tidak ditemukan di 10 baris pertama.".to_string())?;

    let mut report = ImportReport::default();

    for row in rows.iter().skip(start_row) {
        let nama = col_map
            .nama
            .and_then(|i| row.get(i))
            .map(cell_to_string)
            .unwrap_or_default();

        if nama.is_empty() {
            report.baris_dilewati += 1;
            continue;
        }

        let nis_raw = col_map
            .nis
            .and_then(|i| row.get(i))
            .map(cell_to_string)
            .unwrap_or_default();

        let kelas_raw = col_map
            .kelas
            .and_then(|i| row.get(i))
            .map(cell_to_string)
            .unwrap_or_default();

        let target_class_id = if !kelas_raw.is_empty() {
            find_or_create_class(state, &kelas_raw, &mut report)
        } else if !fallback_class_id.is_empty() && state.classes.iter().any(|c| c.id == fallback_class_id) {
            fallback_class_id.to_string()
        } else if let Some(first) = state.classes.first() {
            first.id.clone()
        } else {
            find_or_create_class(state, "X-A", &mut report)
        };

        let gender_raw = col_map
            .gender
            .and_then(|i| row.get(i))
            .map(cell_to_string)
            .unwrap_or_else(|| "L".to_string());
        let gender = if gender_raw.to_uppercase().starts_with('P') {
            "P".to_string()
        } else {
            "L".to_string()
        };

        let catatan = col_map
            .catatan
            .and_then(|i| row.get(i))
            .map(cell_to_string)
            .unwrap_or_default();

        let student_id = if !nis_raw.is_empty() {
            if let Some(existing) = state.students.iter_mut().find(|s| s.nis == nis_raw) {
                existing.nama = nama.clone();
                existing.class_id = target_class_id.clone();
                existing.jenis_kelamin = gender;
                if !catatan.is_empty() {
                    existing.catatan = catatan;
                }
                report.siswa_diperbarui += 1;
                existing.id.clone()
            } else {
                let id = state.gen_id("stu");
                let new_stu = Student {
                    id: id.clone(),
                    nis: nis_raw,
                    nama,
                    class_id: target_class_id.clone(),
                    jenis_kelamin: gender,
                    catatan,
                };
                state.ensure_student_account(&new_stu);
                state.students.push(new_stu);
                report.siswa_ditambah += 1;
                id
            }
        } else {
            let id = state.gen_id("stu");
            let auto_nis = format!("2026{:04}", state.next_id);
            let new_stu = Student {
                id: id.clone(),
                nis: auto_nis,
                nama,
                class_id: target_class_id.clone(),
                jenis_kelamin: gender,
                catatan,
            };
            state.ensure_student_account(&new_stu);
            state.students.push(new_stu);
            report.siswa_ditambah += 1;
            id
        };

        let score_fields = [
            (col_map.tugas, AssessmentCategory::Tugas),
            (col_map.uh, AssessmentCategory::UH),
            (col_map.uts, AssessmentCategory::UTS),
            (col_map.uas, AssessmentCategory::UAS),
        ];

        for (col_opt, cat) in score_fields {
            if let Some(col_idx) = col_opt {
                if let Some(val) = row.get(col_idx).and_then(cell_to_f64) {
                    let asm_id = ensure_category_assessment(state, &target_class_id, cat);
                    state.set_score(&student_id, &asm_id, val);
                    report.nilai_diisi += 1;
                }
            }
        }
    }

    Ok(report)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::seed::create_default_state;

    #[test]
    fn test_template_and_import_roundtrip() {
        let template_bytes = generate_template_xlsx().expect("template generated");
        let mut state = create_default_state();
        let initial_count = state.students.len();

        let report = import_excel_or_csv(&mut state, "template.xlsx", &template_bytes, "cls-1")
            .expect("import should succeed");

        assert_eq!(report.siswa_ditambah, 2);
        assert_eq!(state.students.len(), initial_count + 2);
        assert!(report.kelas_baru.contains(&"X-B".to_string()));
        assert!(report.nilai_diisi >= 8);
    }

    #[test]
    fn test_export_report_valid_xlsx() {
        let state = create_default_state();
        let bytes = export_report_xlsx(&state, None).expect("export should succeed");
        assert!(bytes.len() > 500);
        // ZIP/XLSX magic header "PK"
        assert_eq!(&bytes[0..2], b"PK");
    }
}
