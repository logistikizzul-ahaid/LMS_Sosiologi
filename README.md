# LMS Sosiologi — SMA Al Irsyad (Rust + WebAssembly)

Aplikasi **Lecture / Learning Management System (LMS)** khusus **SMA Al Irsyad** mata pelajaran **Sosiologi**, dibangun menggunakan bahasa **Rust (Leptos CSR → WebAssembly)** sehingga sangat ringan, cepat, dan **100% gratis di-host di Netlify**.

## Fitur Utama
- **Login Multi-Role (Admin, Guru, Siswa):**
  - **Admin** (`admin` / `admin123`): Kelola semua akun pengguna, reset password, sinkronkan akun siswa, kelola kelas, data, nilai, peringkat, Excel, dan pengaturan sekolah.
  - **Guru** (`guru` / `guru123`): Kelola kelas custom, siswa, materi Sosiologi, buka/tutup sesi absensi (dengan kode opsional), buat ujian/latihan soal online, input nilai, lihat peringkat, dan import/export Excel.
  - **Siswa** (Username = `NIS`, Password default = `siswa123`, contoh `20261001` / `siswa123`): Absen mandiri saat sesi dibuka guru, akses langsung materi Sosiologi, kerjakan ujian/latihan soal online (nilai otomatis masuk ke Gradebook & Peringkat), kirim tugas, lihat peringkat kelas, dan ganti password sendiri.
- **Kelas Custom Bebas:** Tambah/edit/hapus kelas sesuai kebutuhan (misal `X-A`, `XI IPS 1`, `XII Sosiologi`), atur jadwal, ruang, KKM, serta bobot penilaian (`Kehadiran`, `Tugas`, `UH`, `UTS`, `UAS`).
- **Ujian & Latihan Soal Online:** Guru membuat paket soal pilihan ganda (A/B/C/D) + kunci + pembahasan; siswa mengerjakan langsung di web dan nilai otomatis dihitung serta masuk ke peringkat.
- **Import & Export Excel (`.xlsx` & `.csv`):**
  - Download **Template Excel (.xlsx)** siap isi.
  - Import data siswa & nilai sekaligus (jika kolom `Kelas` di Excel berisi nama kelas baru, kelas custom dibuat otomatis).
  - Export **Laporan Excel (.xlsx)** multi-sheet (`Peringkat_Nilai`, `Rekap_Absensi`, `Data_Siswa`, `Daftar_Kelas`).
  - Backup & Restore data lengkap dalam format `.json`.
- **Peringkat & Analitik Otomatis:** Podium Juara 1-2-3, peringkat per kelas maupun lintas kelas, predikat (`A/B/C/D`), status KKM (`Tuntas`/`Remedial`), dan cetak laporan.
- **Materi Sosiologi & Pengumuman:** Kelola bab, Capaian Pembelajaran, ringkasan, tautan materi, dan pengumuman kelas.
- **Pertemuan, BAP, & Presensi:** Catat Berita Acara Pembelajaran dan absensi (`Hadir`, `Izin`, `Sakit`, `Alpha`).
- **Tugas, Ulangan, & Gradebook:** Input nilai langsung per siswa dan pantau pengumpulan tugas dari siswa.
- **Mode Siswa:** Tampilan khusus siswa untuk membaca materi, mengumpulkan tugas, melihat kehadiran, dan peringkat.

---

## Cara Upload ke GitHub & Deploy Gratis ke Netlify

1. **Buat Repository di GitHub:**
   - Buka https://github.com/new dan buat repository baru (misal `lms-sosiologi-al-irsyad`).
   - Upload seluruh isi folder proyek ini ke repository tersebut (bisa lewat tombol **Add file → Upload files** di web GitHub, pastikan folder `src/`, `.cargo/`, dan file `Cargo.toml`, `index.html`, `styles.css`, `netlify.toml`, `netlify-build.sh`, `Trunk.toml`, `rust-toolchain.toml` ikut terunggah).
2. **Hubungkan ke Akun Netlify:**
   - Login ke https://app.netlify.com.
   - Klik **Add new site → Import an existing project → GitHub**.
   - Pilih repository `lms-sosiologi-al-irsyad`.
   - Netlify akan otomatis membaca `netlify.toml`:
     - **Build command:** `bash netlify-build.sh`
     - **Publish directory:** `dist`
   - Klik **Deploy site** dan tunggu proses build Rust → WebAssembly selesai.

## Menjalankan Secara Lokal (Opsional)
```powershell
rustup target add wasm32-unknown-unknown
cargo install trunk
trunk serve --open
```
