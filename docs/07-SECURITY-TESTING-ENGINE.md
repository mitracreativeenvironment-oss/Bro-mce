# 07 — SECURITY TESTING ENGINE

## Rust Portable Browser

| Informasi | Nilai |
|---|---|
| Document ID | RPB-DOC-07 |
| Versi | 1.0.0 |
| Tanggal | 28 Desember 2026 |
| Status | FINAL |
| Platform | Windows 10/11 x64 |
| Modul terkait | RB-07, RB-08, RB-09 |
| Dokumen | 07 |

---

# 1. TUJUAN DOKUMEN

Dokumen ini menetapkan rancangan Security Testing Engine pada Rust Portable Browser.

Security Testing Engine merupakan sistem untuk melakukan pemeriksaan keamanan website, domain, layanan jaringan, dan aplikasi web dengan hasil yang dapat ditelusuri, dievaluasi, dan dilaporkan.

Tujuan utama:

1. Menyediakan pemeriksaan keamanan pasif untuk website publik.
2. Menyediakan pengujian aktif dan mendalam pada target yang memiliki otorisasi eksplisit atau lingkungan laboratorium yang dikendalikan pengguna.
3. Mengidentifikasi konfigurasi yang berisiko dan indikator kerentanan.
4. Menghasilkan bukti teknis, tingkat risiko, tingkat keyakinan, dan rekomendasi perbaikan.
5. Mencegah pemindaian yang tidak sah atau berpotensi mengganggu sistem pihak lain.
6. Mengintegrasikan hasil dengan Security Center, Network Intelligence, dan Research Workspace.

Dokumen ini merupakan spesifikasi desain. Kemampuan teknis harus dibuktikan melalui implementasi, pengujian, dan validasi keamanan.

---

# 2. POSISI MODUL DALAM SISTEM

Security Testing Engine berhubungan langsung dengan:

| Modul | Peran |
|---|---|
| RB-07 Website Security Scanner | Pemeriksaan keamanan website dan indikator ancaman |
| RB-08 Vulnerability Assessment & Testing | Pengujian kerentanan terotorisasi |
| RB-09 Network Intelligence | Informasi DNS, TLS, layanan, dan jaringan |
| RB-05 Privacy & Identity Management | Pengelolaan privasi dan identitas sesi |
| RB-06 Browser-only VPN & Network Protection | Status jalur koneksi dan perlindungan jaringan |
| RB-10 Developer & API Workbench | Pengujian aplikasi dan API dalam cakupan yang diizinkan |
| RB-11 Research & Information Intelligence | Referensi, dokumentasi, dan intelijen teknis |

Security Testing Engine tidak menggantikan antivirus, endpoint detection and response, penetration tester profesional, atau audit keamanan independen.

---

# 3. KEPUTUSAN CAKUPAN PENGUJIAN

Keputusan proyek:

- Cakupan target: **PUBLIC**
- Kedalaman kemampuan: **ALL**

Makna keputusan tersebut harus diterapkan secara tegas:

1. Website publik mana pun dapat menjadi target pemeriksaan pasif dan non-invasif.
2. Kemampuan pengujian aktif tersedia untuk target yang telah mendapat otorisasi eksplisit atau laboratorium yang dikendalikan pengguna.
3. Kedalaman pengujian dapat mencakup pemeriksaan dasar hingga mendalam, tetapi kedalaman tidak menghapus persyaratan otorisasi.
4. Tidak ada mode yang membolehkan eksploitasi atau pengujian aktif tanpa batas terhadap website pihak ketiga hanya karena website tersebut dapat diakses publik.

## 3.1 Matriks Cakupan dan Otorisasi

| Mode | Target publik sembarang | Target milik pengguna/diotorisasi | Lab lokal |
|---|---|---|---|
| Passive Scan | Diizinkan | Diizinkan | Diizinkan |
| Deep Passive Assessment | Diizinkan jika non-invasif | Diizinkan | Diizinkan |
| Active Assessment | Tidak diizinkan tanpa otorisasi | Diizinkan dalam scope | Diizinkan |
| Deep Authorized Assessment | Tidak diizinkan tanpa otorisasi | Diizinkan dalam scope | Diizinkan |
| Exploit validation | Tidak diizinkan | Hanya bila secara eksplisit disetujui dan aman | Diizinkan dengan kontrol lab |

Otorisasi harus spesifik terhadap target, aset, metode, waktu, dan batas pengujian. Klaim kepemilikan atau izin yang tidak dapat diverifikasi secara teknis harus ditampilkan sebagai deklarasi pengguna, bukan bukti otomatis bahwa izin telah sah.

---

# 4. MODE PENGUJIAN

## 4.1 Mode 1 — Passive Scan

Passive Scan merupakan mode default untuk website publik.

Karakteristik:

- Tidak mengirim payload eksploitasi.
- Tidak mencoba melewati autentikasi.
- Tidak melakukan brute force.
- Tidak melakukan fuzzing input.
- Tidak melakukan enumerasi agresif.
- Menggunakan informasi yang tersedia melalui interaksi normal atau sumber data publik yang sah.

Pemeriksaan yang dapat dilakukan:

- HTTPS dan status sertifikat.
- Informasi TLS yang dapat diamati secara aman.
- Security headers.
- Redirect behavior.
- DNS records yang tersedia secara publik.
- Domain reputation.
- Indikator phishing dan malware dari sumber intelijen.
- Teknologi web yang dapat diidentifikasi secara pasif.
- Tracker dan third-party resource yang teramati pada sesi browser.
- Informasi kebijakan keamanan yang dipublikasikan.
- Korelasi versi teknologi dengan advisori publik, jika bukti versinya memadai.

## 4.2 Mode 2 — Deep Passive Assessment

Deep Passive Assessment memperluas pemeriksaan pasif tanpa melakukan tindakan yang berpotensi mengganggu target.

Contoh:

- Analisis konfigurasi header yang lebih lengkap.
- Evaluasi kebijakan cookie.
- Analisis rantai redirect.
- Evaluasi mixed content.
- Analisis resource pihak ketiga yang dimuat.
- Korelasi teknologi dengan CVE yang relevan.
- Pemeriksaan konfigurasi DNS publik.
- Pemeriksaan informasi sertifikat dan masa berlaku.
- Analisis kebijakan CSP dan konfigurasi browser security.
- Analisis informasi API yang memang dipublikasikan dan terlihat melalui penggunaan normal.

Hasil harus membedakan temuan terkonfirmasi, indikasi, dan informasi yang belum dapat diverifikasi.

## 4.3 Mode 3 — Active Assessment

Active Assessment hanya tersedia untuk target yang memiliki otorisasi eksplisit atau lingkungan lab.

Kemampuan dapat meliputi:

- Pemeriksaan endpoint yang telah masuk scope.
- Pemeriksaan konfigurasi layanan yang diizinkan.
- Validasi konfigurasi autentikasi secara non-destruktif.
- Pemeriksaan kontrol akses pada akun dan role pengujian yang disediakan.
- Pemeriksaan API sesuai daftar endpoint yang disetujui.
- Pengujian input secara terbatas dan non-destruktif.
- Pemeriksaan konfigurasi deployment.

Pengujian harus menggunakan batas laju, timeout, daftar target, dan kebijakan penghentian.

## 4.4 Mode 4 — Deep Authorized Assessment

Deep Authorized Assessment merupakan mode paling mendalam dan hanya untuk target yang jelas diotorisasi atau lab.

Area penilaian:

- Authentication.
- Authorization dan access control.
- Session management.
- Input validation.
- Business logic yang telah disepakati.
- API security.
- File upload handling.
- Security configuration.
- Client-side security.
- Dependency dan komponen yang diketahui.
- Validasi perbaikan.

Pengujian yang dapat mengubah data, mengganggu layanan, mengakses data nyata, atau menimbulkan dampak destruktif harus dikecualikan secara default dan memerlukan persetujuan serta prosedur khusus. Eksploitasi destruktif tidak menjadi fungsi standar browser.

---

# 5. TARGET SCOPE MANAGEMENT

## 5.1 Target Definition

Setiap pekerjaan pengujian memiliki definisi target.

Informasi minimum:

- Nama proyek pengujian.
- Target utama.
- Daftar domain/subdomain yang diizinkan.
- Daftar alamat atau layanan yang masuk scope jika relevan.
- Pemilik atau pihak pemberi otorisasi.
- Jenis otorisasi.
- Waktu mulai dan berakhir.
- Mode pengujian yang diizinkan.
- Batas request dan concurrency.
- Endpoint atau area yang dikecualikan.
- Kontak penghentian pengujian.
- Catatan risiko.

## 5.2 Scope Allowlist

Active Assessment harus menggunakan allowlist.

Ketentuan:

- Target di luar allowlist ditolak.
- Redirect ke domain di luar scope tidak boleh otomatis memperluas scope.
- Subdomain tidak otomatis dianggap termasuk jika tidak dicantumkan atau tidak ditetapkan secara eksplisit dalam kebijakan scope.
- Perubahan target memerlukan pembaruan scope dan konfirmasi.
- IP bersama atau infrastruktur pihak ketiga harus ditangani hati-hati.
- Wildcard scope harus dijelaskan dan dibatasi.

## 5.3 Authorization Record

Sistem menyimpan catatan:

- Pernyataan otorisasi pengguna.
- Identitas proyek.
- Scope yang disetujui.
- Waktu persetujuan.
- Batasan metode.
- Versi kebijakan.
- Konfirmasi pengguna.

Sistem tidak boleh menyatakan telah memverifikasi kontrak atau hubungan kepemilikan jika tidak memiliki mekanisme verifikasi independen.

## 5.4 Preflight Validation

Sebelum Active Assessment dimulai, engine memeriksa:

1. Apakah mode memerlukan otorisasi?
2. Apakah target berada dalam allowlist?
3. Apakah otorisasi masih berlaku?
4. Apakah metode masuk dalam izin?
5. Apakah target atau endpoint masuk daftar pengecualian?
6. Apakah batas laju dan waktu sudah ditetapkan?
7. Apakah pengguna telah mengonfirmasi ringkasan pengujian?

Jika salah satu persyaratan wajib tidak terpenuhi, pengujian aktif tidak dijalankan.

---

# 6. SECURITY TESTING ENGINE ARCHITECTURE

## 6.1 Komponen Utama

| Komponen | Fungsi |
|---|---|
| Scan Orchestrator | Mengatur siklus pemindaian |
| Scope & Authorization Guard | Menegakkan scope dan izin |
| Passive Analysis Engine | Pemeriksaan pasif |
| Active Assessment Engine | Pengujian aktif terotorisasi |
| Test Module Registry | Registrasi modul pengujian |
| Evidence Collector | Mengumpulkan bukti |
| Finding Normalizer | Menstandarkan temuan |
| Risk Evaluator | Menilai severity dan confidence |
| Remediation Knowledge Base | Rekomendasi perbaikan |
| Report Generator | Membuat laporan |
| Audit Logger | Mencatat aktivitas pengujian |
| Job Controller | Pause, resume, cancel, timeout |

## 6.2 Alur Sistem

```text
User Request
    |
    v
Target & Mode Selection
    |
    v
Scope / Authorization Guard
    |
    +---- Passive Mode ----------------------+
    |                                        |
    +---- Active Mode --> Authorization Check|
                             |                |
                        Scope Validation     |
                             |                |
                       Preflight Approval    |
                             |                |
                             +----------------+
                                      |
                                      v
                              Scan Orchestrator
                                      |
                         +------------+------------+
                         |                         |
                    Test Modules              Evidence Capture
                         |                         |
                         +------------+------------+
                                      |
                                      v
                              Finding Normalizer
                                      |
                                      v
                                Risk Evaluator
                                      |
                                      v
                               Report Generator
                                      |
                                      v
                              Security Center
```

## 6.3 Module Isolation

Modul pengujian harus:

- Berjalan melalui interface yang ditentukan.
- Tidak memiliki akses langsung ke credential vault.
- Tidak dapat mengubah scope.
- Mematuhi rate limit global.
- Memiliki timeout.
- Menghasilkan output terstruktur.
- Dapat dihentikan oleh Job Controller.
- Tidak dapat menonaktifkan audit logging.

---

# 7. TEST MODULE CATALOGUE

## 7.1 Passive Website Security Modules

| ID | Modul | Pemeriksaan |
|---|---|---|
| ST-P01 | HTTPS/TLS Review | Status HTTPS, sertifikat, konfigurasi yang dapat diamati |
| ST-P02 | Security Headers | Header keamanan HTTP |
| ST-P03 | Cookie Policy Review | Secure, HttpOnly, SameSite, dan atribut terkait |
| ST-P04 | Redirect Analysis | Rantai redirect dan tujuan akhir |
| ST-P05 | DNS Review | Informasi DNS publik |
| ST-P06 | Domain Reputation | Indikator reputasi dan ancaman |
| ST-P07 | Technology Fingerprinting | Identifikasi teknologi secara pasif |
| ST-P08 | Tracker Analysis | Resource dan tracker pihak ketiga |
| ST-P09 | Mixed Content Review | Konten HTTP pada halaman HTTPS |
| ST-P10 | CSP Review | Evaluasi Content Security Policy |
| ST-P11 | Public CVE Correlation | Korelasi teknologi teridentifikasi dengan advisori |
| ST-P12 | Certificate Review | Masa berlaku dan rantai sertifikat |
| ST-P13 | Browser Permission Review | Permission yang diminta website |
| ST-P14 | External Resource Review | Resource eksternal yang dimuat |
| ST-P15 | Phishing Indicators | Indikator halaman phishing |

## 7.2 Authorized Assessment Modules

| ID | Modul | Batas penggunaan |
|---|---|---|
| ST-A01 | Authorized Endpoint Assessment | Endpoint dalam scope |
| ST-A02 | Configuration Assessment | Konfigurasi yang diizinkan |
| ST-A03 | Authentication Review | Akun uji dan izin eksplisit |
| ST-A04 | Access Control Review | Role dan objek uji |
| ST-A05 | Input Validation Assessment | Input uji non-destruktif |
| ST-A06 | API Security Assessment | API dan endpoint dalam scope |
| ST-A07 | Session Security Review | Sesi uji yang disediakan |
| ST-A08 | File Upload Review | File uji dan batas ukuran yang ditentukan |
| ST-A09 | Dependency Exposure Review | Informasi dependency yang tersedia dan diizinkan |
| ST-A10 | Remediation Verification | Validasi ulang perbaikan yang disetujui |

Daftar ini menetapkan kategori kemampuan, bukan instruksi untuk menyerang target. Implementasi setiap modul harus memiliki test specification, batas keselamatan, dan kriteria penerimaan tersendiri.

---

# 8. SAFE EXECUTION POLICY

## 8.1 Default Safety

Default sistem:

- Passive Scan untuk target publik.
- Active Assessment nonaktif sampai scope dan otorisasi disiapkan.
- Tidak ada brute force.
- Tidak ada denial-of-service testing.
- Tidak ada penghapusan atau perubahan data target.
- Tidak ada pengambilan data pribadi yang tidak diperlukan.
- Tidak ada persistence atau akses tersembunyi.
- Tidak ada eksploitasi otomatis pada website publik.

## 8.2 Rate Limiting

Active Assessment harus menerapkan:

- Batas request per detik.
- Batas concurrency.
- Batas total request.
- Timeout per pemeriksaan.
- Cooldown.
- Global stop switch.

Nilai batas harus dapat ditentukan per proyek dan tidak boleh melebihi batas yang disetujui.

## 8.3 Stop Conditions

Pengujian otomatis dihentikan apabila:

- Target merespons dengan indikasi gangguan.
- Terjadi lonjakan error yang melewati ambang.
- Target mengembalikan sinyal rate limiting.
- Scope berubah atau tidak lagi valid.
- Waktu otorisasi berakhir.
- Pengguna menekan Stop.
- Engine mendeteksi kondisi yang berpotensi merusak.
- Modul kehilangan kontrol atas batas request.

## 8.4 No Silent Scope Expansion

Engine tidak boleh memperluas target secara otomatis melalui:

- Redirect.
- Link yang ditemukan.
- DNS result.
- Subdomain discovery.
- Third-party resource.
- Shared hosting neighbor.

Temuan target tambahan hanya boleh ditampilkan sebagai rekomendasi untuk dimasukkan ke scope setelah ditinjau pengguna.

---

# 9. FINDING AND EVIDENCE MODEL

## 9.1 Finding Structure

Setiap temuan setidaknya menyimpan:

| Field | Keterangan |
|---|---|
| Finding ID | Identitas unik |
| Scan ID | Identitas pemindaian |
| Target | Target terkait |
| Module ID | Modul penghasil temuan |
| Title | Judul |
| Description | Penjelasan |
| Severity | Tingkat risiko |
| Confidence | Tingkat keyakinan |
| Status | Confirmed, Potential, Informational, atau Not Reproducible |
| Evidence | Bukti yang mendukung |
| Reference | CWE, CVE, OWASP, atau sumber lain |
| Impact | Dampak potensial |
| Remediation | Rekomendasi |
| First Seen | Waktu pertama ditemukan |
| Last Seen | Waktu terakhir ditemukan |
| Verification | Status validasi ulang |

## 9.2 Evidence Handling

Bukti harus:

- Relevan terhadap temuan.
- Dibatasi pada data minimum.
- Disensor jika mengandung token atau informasi pribadi.
- Memiliki timestamp.
- Menyimpan sumber dan metode pengumpulan.
- Tidak menyimpan password atau secret.
- Dapat dihapus berdasarkan kebijakan retensi.

Bukti tidak boleh berupa klaim tanpa data pendukung.

## 9.3 Confidence Level

| Level | Makna |
|---|---|
| High | Bukti kuat dan dapat direproduksi |
| Medium | Indikator relevan tetapi masih ada ketidakpastian |
| Low | Sinyal lemah atau bukti terbatas |

Confidence bukan severity. Temuan dengan severity tinggi tetapi confidence rendah harus ditampilkan sebagai indikasi yang memerlukan validasi, bukan sebagai kerentanan terkonfirmasi.

---

# 10. RISK EVALUATION

## 10.1 Severity

| Level | Makna |
|---|---|
| Critical | Dampak sangat serius dan bukti kuat |
| High | Risiko besar terhadap keamanan |
| Medium | Risiko signifikan dengan dampak terbatas |
| Low | Risiko relatif rendah |
| Informational | Informasi konfigurasi atau observasi |

## 10.2 Risk Factors

Penilaian mempertimbangkan:

- Dampak kerahasiaan.
- Dampak integritas.
- Dampak ketersediaan.
- Keterpaparan.
- Prasyarat serangan.
- Cakupan aset.
- Kemudahan reproduksi.
- Confidence bukti.

Jika CVSS digunakan, versi dan sumber skor harus dicatat. Skor otomatis tidak menggantikan analisis konteks.

## 10.3 No False Certainty

Engine tidak boleh:

- Menyatakan website aman secara absolut.
- Menandai versi rentan tanpa bukti versi yang cukup.
- Menyamakan header yang hilang dengan bukti eksploitabilitas.
- Menyatakan CVE dapat dieksploitasi hanya dari fingerprint.
- Mengubah indikasi menjadi temuan confirmed tanpa validasi.

---

# 11. SCAN WORKFLOW

## 11.1 Passive Scan Workflow

1. Pengguna membuka website atau memasukkan domain.
2. Engine menentukan target dan konteks.
3. Mode pasif dipilih secara default.
4. Pemeriksaan yang aman dijalankan.
5. Bukti dikumpulkan secara minimal.
6. Temuan dinormalisasi.
7. Risk dan confidence dievaluasi.
8. Hasil disimpan dan ditampilkan.

## 11.2 Authorized Assessment Workflow

1. Pengguna membuat proyek assessment.
2. Pengguna menetapkan target dan scope.
3. Pengguna menyatakan dasar otorisasi.
4. Pengguna memilih metode yang diizinkan.
5. Engine melakukan preflight validation.
6. Pengguna meninjau ringkasan dan menyetujui.
7. Pengujian berjalan dengan batas yang ditetapkan.
8. Engine memantau stop conditions.
9. Bukti dan temuan dinormalisasi.
10. Laporan dibuat.
11. Pengguna dapat melakukan remediation verification sesuai scope.

## 11.3 Scan Job States

| Status | Makna |
|---|---|
| Draft | Konfigurasi belum dijalankan |
| Preflight | Pemeriksaan kesiapan |
| Awaiting Approval | Menunggu persetujuan pengguna |
| Queued | Menunggu eksekusi |
| Running | Sedang berjalan |
| Paused | Dijeda |
| Completed | Selesai |
| Cancelled | Dibatalkan |
| Blocked | Diblokir kebijakan |
| Failed | Gagal |
| Expired | Otorisasi atau masa berlaku berakhir |

---

# 12. USER INTERFACE REQUIREMENTS

Security Testing UI harus menampilkan:

- Target dan scope.
- Mode pengujian.
- Status otorisasi.
- Daftar modul yang aktif.
- Batas request dan waktu.
- Progress.
- Stop control.
- Temuan berdasarkan severity.
- Confidence.
- Bukti.
- Referensi.
- Rekomendasi.
- Waktu pemindaian.
- Batasan pemeriksaan.

Untuk Passive Scan, UI harus menjelaskan bahwa pemeriksaan bersifat non-invasif.

Untuk Active Assessment, UI harus menampilkan ringkasan otorisasi dan scope sebelum tombol mulai diaktifkan.

---

# 13. REPORTING ENGINE

## 13.1 Report Types

Jenis laporan:

1. Executive Summary.
2. Technical Findings.
3. Passive Website Security Report.
4. Authorized Assessment Report.
5. API Security Report.
6. Remediation Report.
7. Retest Report.
8. Scan History Report.

## 13.2 Report Contents

Laporan memuat:

- Identitas proyek.
- Target dan scope.
- Dasar otorisasi untuk pengujian aktif.
- Waktu pemeriksaan.
- Metode dan modul.
- Batasan pemeriksaan.
- Ringkasan risiko.
- Daftar temuan.
- Bukti yang telah disensor.
- Confidence dan severity.
- Referensi standar.
- Rekomendasi perbaikan.
- Status validasi ulang.

Laporan harus membedakan hasil yang terkonfirmasi dan hasil yang masih berupa indikasi.

## 13.3 Export Formats

Format keluaran yang direncanakan:

- PDF.
- HTML.
- JSON.
- Markdown.
- CSV untuk tabel temuan.

Ekspor harus menghindari penyertaan secret dan data pribadi yang tidak diperlukan.

---

# 14. KNOWLEDGE AND REFERENCE INTEGRATION

Referensi yang dapat digunakan:

- OWASP Top 10.
- OWASP Web Security Testing Guide.
- OWASP API Security Top 10.
- CWE.
- CVE.
- CVSS.
- NIST SSDF.
- Dokumentasi vendor.
- Threat intelligence feeds.

Setiap sumber eksternal harus memiliki:

- Nama sumber.
- Tanggal data.
- Versi jika tersedia.
- Lisensi atau ketentuan penggunaan.
- Status ketersediaan.
- Batasan cakupan.

Integrasi layanan reputasi dan intelijen ancaman harus memperhatikan API key, kuota, biaya, lisensi, dan privasi. Tidak boleh mengasumsikan semua layanan tersedia gratis atau tanpa batas.

---

# 15. PRIVACY AND DATA HANDLING

Security Testing Engine dapat memproses URL, domain, header, metadata, dan bukti teknis.

Ketentuan:

- URL dengan query sensitif harus disensor.
- Token dan cookie tidak boleh disimpan sebagai bukti mentah.
- Pengiriman data ke layanan reputasi eksternal harus diminimalkan.
- Pengiriman URL lengkap memerlukan persetujuan jika berpotensi mengungkap informasi privat.
- Hasil scan disimpan lokal secara default.
- Retensi laporan dapat dikonfigurasi.
- Pengguna dapat menghapus proyek dan bukti.
- Private Session tidak boleh otomatis mengirim riwayatnya ke layanan intelijen.

---

# 16. PERFORMANCE AND RESOURCE MANAGEMENT

Engine harus memperhatikan sumber daya perangkat.

Persyaratan:

- Job queue.
- Batas concurrency.
- Batas memori.
- Timeout.
- Cancellation token.
- Progress reporting.
- Background execution yang dapat dikendalikan.
- Tidak mengganggu browsing normal secara berlebihan.

Pengujian aktif tidak boleh berjalan tersembunyi. Pengguna harus dapat melihat dan menghentikan pekerjaan.

---

# 17. AUDIT AND TRACEABILITY

Aktivitas berikut dicatat:

- Pembuatan proyek.
- Perubahan scope.
- Perubahan mode.
- Persetujuan pengujian.
- Waktu mulai dan selesai.
- Modul yang dijalankan.
- Perubahan batas.
- Pause, resume, dan cancel.
- Temuan yang diubah statusnya.
- Ekspor laporan.
- Penghapusan bukti.

Audit log tidak boleh menyimpan credential, token, atau konten sensitif secara langsung.

---

# 18. TESTING AND QUALITY ASSURANCE

Security Testing Engine sendiri harus diuji.

## 18.1 Functional Tests

- Passive scan berjalan pada target publik.
- Active mode menolak target tanpa scope.
- Allowlist ditegakkan.
- Expired authorization memblokir job.
- Stop control menghentikan job.
- Temuan dan bukti tersimpan dengan benar.
- Laporan dapat diekspor.

## 18.2 Safety Tests

- Redirect ke luar scope tidak memperluas target.
- Rate limit dipatuhi.
- Timeout bekerja.
- Stop conditions bekerja.
- Tidak ada brute force atau destructive test pada mode default.
- Job tidak dapat mengubah scope secara mandiri.
- Audit log tetap aktif.

## 18.3 Accuracy Tests

- False positive diukur.
- False negative dievaluasi melalui lab.
- Confidence konsisten dengan bukti.
- CVE correlation tidak menganggap fingerprint sebagai bukti eksploitabilitas.
- Severity mengikuti metodologi yang terdokumentasi.

## 18.4 Test Environments

Validasi aktif dilakukan pada:

- Local lab.
- Aplikasi demo yang memang disediakan untuk pengujian.
- Sistem milik pengguna.
- Target pihak lain yang memiliki otorisasi eksplisit.

---

# 19. ACCEPTANCE CRITERIA

Security Testing Engine dapat diterima apabila:

1. Passive Scan dapat digunakan pada website publik tanpa melakukan pengujian invasif.
2. Active Assessment terkunci secara default sampai persyaratan otorisasi dan scope terpenuhi.
3. Target di luar allowlist ditolak.
4. Redirect tidak memperluas scope secara otomatis.
5. Pengujian memiliki rate limit, timeout, dan stop control.
6. Pengujian destruktif tidak menjadi perilaku default.
7. Setiap temuan memiliki bukti atau penjelasan keterbatasan.
8. Severity dan confidence dipisahkan.
9. Hasil yang belum terkonfirmasi tidak dinyatakan sebagai kerentanan pasti.
10. Laporan memuat target, scope, metode, waktu, bukti, dan rekomendasi.
11. Data sensitif disensor dan retensi dapat dikendalikan.
12. Seluruh aktivitas pengujian aktif dapat diaudit.
13. Engine tidak mengganggu fungsi browser utama ketika modul gagal.

---

# 20. RISIKO DAN BATASAN TEKNIS

| ID | Risiko | Dampak | Penanganan |
|---|---|---|---|
| ST-R01 | False positive | Temuan keliru | Confidence dan validasi |
| ST-R02 | False negative | Ancaman tidak terdeteksi | Pengujian lab dan pembaruan modul |
| ST-R03 | Fingerprint tidak akurat | Korelasi CVE salah | Bukti versi dan sumber |
| ST-R04 | Scope ambiguity | Pengujian tidak sah | Allowlist dan preflight |
| ST-R05 | Scan overload | Gangguan target | Rate limit dan stop conditions |
| ST-R06 | Evidence leakage | Kebocoran data | Redaction dan minimisasi |
| ST-R07 | Threat feed unavailable | Data tidak mutakhir | Cache dan status freshness |
| ST-R08 | Module compromise | Penyalahgunaan engine | Isolasi dan permission |
| ST-R09 | Incomplete network visibility | Temuan tidak lengkap | Nyatakan batas cakupan |
| ST-R10 | Authorization misrepresentation | Risiko hukum dan operasional | Catat deklarasi, jangan klaim verifikasi palsu |

---

# 21. IMPLEMENTATION PRIORITY

**Priority 1 — Passive Security Scanner**
- HTTPS/TLS review.
- Security headers.
- Cookie policy.
- Redirect analysis.
- DNS review.
- Domain reputation adapter.
- Finding model.
- Basic reporting.

**Priority 2 — Deep Passive Assessment**
- Technology correlation.
- CSP review.
- Tracker analysis.
- Mixed content.
- CVE correlation.
- Evidence and confidence model.

**Priority 3 — Authorization Framework**
- Project and scope management.
- Allowlist.
- Authorization record.
- Preflight validation.
- Rate limits.
- Audit trail.
- Stop conditions.

**Priority 4 — Active Assessment**
- Authorized endpoint assessment.
- Configuration assessment.
- Authentication and access control review.
- API security assessment.
- Remediation verification.

**Priority 5 — Advanced Assessment Platform**
- Test module SDK.
- Expanded OWASP-aligned checks.
- Lab integration.
- Advanced reporting.
- Continuous assessment workflows.

---

# 22. FINAL PROJECT POLICY

Kebijakan final Security Testing Engine:

- Target pemeriksaan pasif: **public websites**.
- Kedalaman kemampuan: **all levels**, sesuai mode dan izin.
- Passive Scan: tersedia untuk website publik.
- Active Assessment: hanya untuk target terotorisasi atau lab.
- Deep Authorized Assessment: hanya untuk target terotorisasi atau lab.
- Tidak ada unrestricted active testing terhadap website pihak ketiga.
- Semua pengujian aktif harus memiliki scope, kontrol keselamatan, audit, dan mekanisme penghentian.
- Semua hasil harus transparan mengenai bukti, confidence, cakupan, dan keterbatasannya.

---

# 23. KESIMPULAN

Security Testing Engine menjadi platform pemeriksaan keamanan yang terintegrasi dengan browser, bukan alat untuk melakukan pengujian tanpa batas.

Desain ini memberikan kemampuan luas untuk memeriksa website publik secara pasif, sekaligus menyediakan pengujian aktif dan mendalam dalam lingkungan yang diotorisasi.

Prinsip utamanya adalah cakupan yang luas, hasil yang dapat dipertanggungjawabkan, perlindungan target, dan kendali penuh pengguna.

**STATUS: FINAL v1.0.0**

