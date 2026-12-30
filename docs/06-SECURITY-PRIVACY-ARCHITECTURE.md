# 06 — SECURITY & PRIVACY ARCHITECTURE

## Rust Portable Browser

| Informasi | Nilai |
|---|---|
| Document ID | RPB-DOC-06 |
| Versi | 1.0.0 |
| Tanggal | 28 Desember 2026 |
| Status | FINAL |
| Platform | Windows 10/11 x64 |
| Kategori | Security Architecture & Privacy Engineering |
| Dokumen | 06 |

---

# 1. TUJUAN DOKUMEN

Dokumen ini menetapkan arsitektur keamanan dan privasi Rust Portable Browser.

Tujuannya:

1. Melindungi data dan aktivitas pengguna.
2. Mencegah website mengambil alih fungsi internal browser.
3. Mengisolasi profil, tab, dan private session.
4. Melindungi kredensial dan informasi sensitif.
5. Mengamankan komunikasi jaringan.
6. Mengendalikan akses AI dan plugin terhadap data pengguna.
7. Menyediakan mekanisme keamanan untuk VPN dan Security Testing.
8. Menentukan model ancaman dan batas kepercayaan.
9. Menetapkan standar pengujian keamanan.
10. Menjadikan keamanan sebagai bagian dari arsitektur inti.

Dokumen ini menjadi acuan bagi Browser Platform Core, Security Center, Privacy Center, Network Protection, AI Agent, dan Plugin System.

---

# 2. SECURITY DESIGN PRINCIPLES

| Prinsip | Penjelasan |
|---|---|
| Security by Design | Keamanan dirancang sejak awal |
| Privacy by Default | Pengaturan awal meminimalkan pengumpulan data |
| Least Privilege | Setiap komponen mendapat izin minimum |
| Zero Trust | Tidak ada komponen yang otomatis dipercaya |
| Defense in Depth | Perlindungan berlapis |
| Isolation | Data dan proses dipisahkan sesuai kebutuhan |
| Explicit Consent | Akses data sensitif memerlukan persetujuan |
| Fail Secure | Kegagalan tidak boleh membuka akses tidak aman |
| Local-first | Data sensitif diproses lokal jika memungkinkan |
| Auditable | Perubahan dan aktivitas keamanan dapat diaudit |

Prinsip ini berlaku untuk seluruh modul, termasuk modul eksperimental.

---

# 3. SECURITY SCOPE

Keamanan dibagi menjadi sembilan domain:

1. Application Security.
2. Browser Content Security.
3. Profile and Session Isolation.
4. Network Security.
5. Data Protection.
6. AI and Agent Security.
7. Plugin and Extension Security.
8. Privacy Protection.
9. Operational Security.

Setiap domain harus memiliki kebijakan, antarmuka, pengujian, dan kriteria penerimaan sendiri.

---

# 4. SYSTEM TRUST BOUNDARIES

## 4.1 Komponen Internal

Komponen internal yang memiliki hak istimewa:

- Browser Platform Core.
- Profile Manager.
- Security Policy Engine.
- Permission Manager.
- Credential Manager.
- Network Protection Controller.
- Storage Manager.
- Update and Integrity Manager.

Komponen tersebut tidak boleh menerima perintah langsung dari konten website tanpa validasi dan otorisasi.

## 4.2 Komponen Eksternal

Komponen yang dianggap tidak tepercaya secara default:

- Website.
- JavaScript website.
- Iklan dan tracker.
- File unduhan.
- Dokumen dari sumber eksternal.
- AI provider eksternal.
- Plugin pihak ketiga.
- Extension pihak ketiga.
- Proxy atau VPN gateway eksternal.
- API eksternal.

Seluruh komunikasi dan data dari komponen tersebut harus melalui validasi sesuai tingkat risikonya.

## 4.3 Trust Boundary Diagram

```text
+--------------------------------------------------+
|              RUST PORTABLE BROWSER               |
|                                                  |
|  +--------------------------------------------+  |
|  |          TRUSTED APPLICATION CORE          |  |
|  |                                            |  |
|  |  Security Policy | Permission Manager      |  |
|  |  Profile Manager | Credential Manager      |  |
|  |  Storage Manager | Network Controller      |  |
|  +----------------------+---------------------+  |
|                         |                        |
|              Validated Internal API              |
|                         |                        |
|  +----------------------+---------------------+  |
|  |       RESTRICTED / ISOLATED COMPONENTS     |  |
|  |                                            |  |
|  |  WebView2 | AI Agents | Plugins | Scanner  |  |
|  +----------------------+---------------------+  |
|                         |                        |
+-------------------------|------------------------+
                          |
                 External Interfaces
                          |
       +------------------+------------------+
       |                  |                  |
    Websites          AI Providers       Gateways
       |                  |                  |
   Downloads           External APIs     Network
```

Diagram ini merupakan model konseptual. Isolasi proses dan jaringan yang sebenarnya harus dibuktikan melalui implementasi dan pengujian.

---

# 5. THREAT MODEL

## 5.1 Aset yang Dilindungi

| ID | Aset | Tingkat Perlindungan |
|---|---|---|
| SEC-A01 | Password dan kredensial | Sangat tinggi |
| SEC-A02 | Session cookies | Sangat tinggi |
| SEC-A03 | Passkeys dan autentikasi | Sangat tinggi |
| SEC-A04 | Browsing history | Tinggi |
| SEC-A05 | Bookmarks dan workspace | Sedang |
| SEC-A06 | File unduhan | Tinggi |
| SEC-A07 | Private session data | Sangat tinggi |
| SEC-A08 | AI conversation dan context | Tinggi |
| SEC-A09 | API keys dan provider tokens | Sangat tinggi |
| SEC-A10 | VPN gateway credentials | Sangat tinggi |
| SEC-A11 | Plugin permissions | Tinggi |
| SEC-A12 | Browser configuration | Tinggi |

## 5.2 Threat Actors

Potensi sumber ancaman:

- Website berbahaya.
- Phishing operator.
- Malware dan ransomware.
- Malicious extension.
- Plugin yang disusupi.
- AI prompt injection.
- Man-in-the-middle attacker.
- DNS manipulation.
- Network observer.
- Penyalahgunaan akses lokal.
- Pencurian perangkat penyimpanan portable.
- Supply-chain attacker.

## 5.3 Ancaman Utama

| ID | Ancaman | Dampak | Mitigasi Utama |
|---|---|---|---|
| TH-01 | Phishing | Pencurian kredensial | Reputation checks dan warning |
| TH-02 | Malicious website | Eksekusi kode berbahaya | WebView isolation dan patching |
| TH-03 | Cross-site data leakage | Kebocoran data | Origin isolation dan storage policy |
| TH-04 | Cookie theft | Pengambilalihan akun | Storage protection |
| TH-05 | DNS leakage | Kebocoran identitas jaringan | DNS routing verification |
| TH-06 | WebRTC leakage | Kebocoran IP | WebRTC policy dan testing |
| TH-07 | Tunnel failure | Koneksi tanpa perlindungan | Fail-closed |
| TH-08 | Malicious plugin | Penyalahgunaan akses | Permission model dan sandbox |
| TH-09 | Prompt injection | Penyalahgunaan AI | Untrusted context handling |
| TH-10 | API key leakage | Penyalahgunaan layanan | Secret management |
| TH-11 | Supply-chain attack | Kompromi aplikasi | Integrity verification |
| TH-12 | Local data theft | Kebocoran data | Encryption dan OS protection |
| TH-13 | Unsafe download | Infeksi malware | Download intelligence |
| TH-14 | Privilege escalation | Pengambilalihan aplikasi | Least privilege |
| TH-15 | Unauthorized scanning | Dampak pada sistem pihak lain | Authorization enforcement |

---

# 6. APPLICATION SECURITY ARCHITECTURE

## 6.1 Process Separation

Aplikasi harus memisahkan komponen berdasarkan tingkat kepercayaan dan kebutuhan akses.

**Trusted Core**
- Configuration.
- Permission management.
- Profile management.
- Security policy.
- Storage access.
- Credential access.

**Browser Content Runtime**
- WebView2.
- Website rendering.
- Website JavaScript.
- Website storage.

**Restricted Services**
- AI agents.
- Plugins.
- Security scanner.
- Automation workers.
- External service connectors.

Komponen yang tidak membutuhkan akses ke kredensial atau data profil tidak boleh mendapat akses tersebut.

Batas pemisahan logis tidak otomatis berarti isolasi proses yang kuat. Implementasi harus membuktikan batas keamanan aktualnya.

## 6.2 Internal API Security

Setiap komunikasi antarkomponen harus:

- Menggunakan interface yang terdefinisi.
- Memvalidasi input.
- Memvalidasi identitas pemanggil jika relevan.
- Memeriksa izin.
- Membatasi ukuran data.
- Memiliki batas waktu.
- Menghindari eksekusi perintah arbitrer.
- Mencatat aktivitas sensitif.

Website tidak boleh memanggil fungsi internal secara langsung.

## 6.3 Memory Safety

Rust digunakan untuk mengurangi risiko kesalahan memori pada komponen inti.

Namun penggunaan Rust tidak menghilangkan seluruh risiko keamanan.

Tetap diperlukan:

- Input validation.
- Dependency auditing.
- Fuzz testing.
- Secure coding review.
- Error handling.
- Unsafe code review.
- Pengujian integrasi dengan komponen native.

Setiap penggunaan `unsafe` harus memiliki alasan, ruang lingkup, dan dokumentasi keselamatan.

---

# 7. BROWSER CONTENT SECURITY

## 7.1 Website Isolation

Website merupakan konten tidak tepercaya.

Browser harus:

- Memisahkan origin.
- Mengendalikan akses antar-origin.
- Membatasi akses terhadap internal API.
- Mengelola cookie sesuai kebijakan.
- Mengendalikan permission.
- Mencegah website menyamar sebagai UI browser.
- Mengisolasi konten eksternal dari data internal.

## 7.2 WebView2 Security

WebView2 merupakan engine awal yang digunakan.

Pengamanan yang diperlukan:

- Menggunakan runtime yang mendapat pembaruan keamanan.
- Mengendalikan konfigurasi WebView.
- Mengatur permission secara eksplisit.
- Membatasi akses ke host object.
- Mengendalikan komunikasi WebMessage.
- Memvalidasi origin dan sumber pesan.
- Memisahkan user data folder sesuai profil.
- Menguji perilaku navigasi dan popup.
- Menghindari pemuatan konten tidak tepercaya pada konteks internal.

Jangan menganggap WebView2 otomatis menyediakan seluruh kebutuhan isolasi browser.

## 7.3 Internal Page Protection

Halaman internal seperti:

- Dashboard.
- Settings.
- Security Center.
- Credential Manager.
- Private Session Control.

Harus dipisahkan dari website biasa.

Konten website tidak boleh memiliki kemampuan untuk:

- Mengakses data internal.
- Memanggil privileged command.
- Membaca token.
- Mengubah konfigurasi.
- Mengendalikan permission browser.
- Memalsukan status keamanan.

---

# 8. PROFILE AND SESSION ISOLATION

## 8.1 Profile Architecture

Setiap profil memiliki ruang penyimpanan tersendiri.

Data yang dipisahkan:

- Cookies.
- Local Storage.
- IndexedDB.
- Cache.
- History.
- Permissions.
- Sessions.
- Website data.

## 8.2 Profile Separation

Jenis profil:

1. Default Profile.
2. Personal Profile.
3. Work Profile.
4. Research Profile.
5. Custom Profile.
6. Private Session.

Setiap profil harus memiliki identitas, konfigurasi, dan kebijakan penyimpanan sendiri.

## 8.3 Private Session

Private Session harus:

- Menggunakan konteks penyimpanan terpisah.
- Tidak mencampurkan cookies dengan profil normal.
- Tidak menyimpan history ke profil normal.
- Membersihkan data sementara ketika sesi ditutup.
- Mengelola unduhan dan bookmark berdasarkan kebijakan yang dijelaskan kepada pengguna.
- Memastikan proses sesi ditutup sesuai prosedur.

Private Browsing tidak boleh diklaim membuat pengguna anonim sepenuhnya.

Private Browsing terutama mengurangi penyimpanan data lokal dan, ketika menggunakan gateway, mengubah jalur koneksi sesuai kemampuan sistem.

## 8.4 Session Cleanup

Ketika private session ditutup:

- Cookies sementara dihapus.
- Cache sementara dihapus.
- Storage sementara dihapus.
- History sementara dihapus.
- Kredensial sementara dihapus.
- Proses yang terkait ditutup sesuai kebutuhan.

Data yang sengaja disimpan pengguna, seperti file unduhan atau bookmark yang dipilih, harus mengikuti kebijakan penyimpanan yang transparan.

---

# 9. DATA PROTECTION ARCHITECTURE

## 9.1 Data Classification

Data dibagi menjadi empat kategori.

| Kategori | Contoh | Kebijakan |
|---|---|---|
| Public | Tema dan konfigurasi umum | Penyimpanan biasa |
| Internal | Bookmarks dan workspace | Akses aplikasi |
| Confidential | History dan catatan pribadi | Perlindungan tambahan |
| Highly Sensitive | Password, token, private session secrets | Enkripsi dan akses terbatas |

## 9.2 Data at Rest

Data sensitif harus dilindungi ketika tersimpan di disk.

Ketentuan:

- Gunakan Windows Data Protection API (DPAPI) atau mekanisme OS yang sesuai.
- Jangan menyimpan password dalam plaintext.
- Jangan menyimpan API key langsung dalam file konfigurasi biasa.
- Gunakan database untuk data terstruktur.
- Pisahkan metadata dari rahasia jika memungkinkan.
- Hindari menulis kredensial ke log.
- Sediakan mekanisme penghapusan data yang sensitif.

## 9.3 Portable Data Security

Karena aplikasi berjalan secara portable, perlu dibedakan:

**Portable Mode**
- Data disimpan di folder aplikasi atau lokasi yang dipilih.
- Pengguna dapat membawa profil bersama aplikasi.
- Risiko kehilangan perangkat penyimpanan harus dijelaskan.

**Protected Mode**
- Rahasia dilindungi menggunakan mekanisme OS.
- Akses dapat bergantung pada akun Windows atau perangkat.
- Pemindahan data ke PC lain mungkin membutuhkan proses pemulihan.

DPAPI yang terikat pada akun atau perangkat tidak otomatis dapat didekripsi pada komputer lain.

Karena itu, portable browser harus memiliki strategi pemulihan dan pemindahan data yang jelas.

## 9.4 Data in Transit

Komunikasi eksternal harus:

- Menggunakan HTTPS/TLS.
- Memvalidasi sertifikat.
- Menolak koneksi dengan kesalahan sertifikat yang tidak dapat diterima.
- Menghindari downgrade yang tidak aman.
- Menghindari pengiriman token melalui URL.
- Menggunakan timeout.
- Membatasi redirect pada endpoint sensitif.

Untuk komunikasi backend aplikasi, Reqwest dan Rustls dapat menjadi kandidat implementasi.

TLS backend Rust tidak otomatis mengendalikan koneksi website yang dilakukan oleh WebView2.

---

# 10. CREDENTIAL AND SECRET MANAGEMENT

## 10.1 Credential Vault

Credential Vault mengelola:

- Username.
- Password.
- Passkey references.
- API keys.
- Access tokens.
- Refresh tokens.
- Provider credentials.
- Gateway credentials.

## 10.2 Security Requirements

Vault harus:

- Menyimpan rahasia dalam bentuk terenkripsi.
- Menggunakan OS-protected secret storage jika sesuai.
- Membatasi akses berdasarkan kebutuhan.
- Mengunci otomatis setelah periode tidak aktif yang dapat dikonfigurasi.
- Menyediakan mekanisme membuka kunci.
- Tidak menampilkan rahasia secara default.
- Tidak memasukkan rahasia ke log.
- Mendukung penghapusan rahasia.

## 10.3 Master Password

Jika aplikasi menggunakan master password:

- Password tidak boleh disimpan dalam plaintext.
- Gunakan password-based key derivation function yang kuat.
- Parameter derivasi harus dapat ditingkatkan mengikuti perkembangan keamanan.
- Sediakan mekanisme pemulihan yang dijelaskan secara transparan.

Master password tidak boleh menjadi satu-satunya mekanisme tanpa strategi pemulihan data.

## 10.4 Clipboard Security

Fitur secure clipboard harus:

- Memperingatkan sebelum menyalin password.
- Menghapus clipboard setelah periode tertentu jika aman dan memungkinkan.
- Tidak menjamin penghapusan pada aplikasi lain yang sudah menyalin data.
- Tidak merekam isi clipboard ke log.

---

# 11. NETWORK SECURITY ARCHITECTURE

## 11.1 Network Protection

Network Protection mengelola:

- HTTPS/TLS status.
- DNS configuration.
- Proxy configuration.
- Browser-only VPN tunnel.
- IP exposure checks.
- WebRTC exposure.
- IPv6 exposure.
- QUIC/UDP behavior.
- Connection status.

## 11.2 Browser-only VPN

Fitur VPN hanya berlaku untuk trafik browser yang berada dalam cakupan mekanisme tunnel.

Fitur ini tidak boleh diklaim sebagai VPN sistem operasi.

Arsitektur harus:

1. Membuat private session.
2. Memilih gateway.
3. Menginisialisasi tunnel.
4. Memverifikasi jalur koneksi.
5. Mengizinkan navigasi setelah verifikasi.
6. Memantau koneksi.
7. Memblokir trafik jika perlindungan gagal.
8. Membersihkan konfigurasi sesi ketika ditutup.

## 11.3 Fail-Closed Policy

Jika tunnel terputus:

- Private Session masuk status blocked.
- Navigasi baru dihentikan.
- Trafik yang berada dalam cakupan perlindungan diblokir.
- Browser mencoba pemulihan jika diizinkan.
- Pengguna diberi informasi.
- Koneksi langsung tidak boleh digunakan sebagai fallback diam-diam.

## 11.4 Leak Protection

Wajib diuji terhadap:

- DNS leak.
- WebRTC leak.
- IPv6 leak.
- QUIC/UDP bypass.
- WebSocket.
- Download request.
- Service worker.
- Popup.
- Redirect.
- Extension traffic.
- Browser background traffic.

Jika jalur tertentu belum dapat dijamin melewati tunnel, fitur harus dibatasi atau dinyatakan belum terlindungi.

## 11.5 Gateway Trust

Gateway eksternal tidak boleh otomatis dipercaya.

Persyaratan:

- Identitas gateway.
- Status gateway.
- Lokasi exit.
- Kebijakan privasi.
- Status enkripsi.
- Ketersediaan.
- Informasi kapasitas jika tersedia.
- Mekanisme pergantian gateway.

Jangan menggunakan proxy publik yang tidak memiliki identitas dan kebijakan keamanan yang dapat diperiksa.

---

# 12. PRIVACY ARCHITECTURE

## 12.1 Data Minimization

Browser hanya mengumpulkan data yang diperlukan untuk menjalankan fitur.

Tidak boleh ada:

- Hidden telemetry.
- Pengumpulan riwayat tanpa kebutuhan.
- Pengiriman URL lengkap secara diam-diam.
- Pengiriman konten website ke AI tanpa persetujuan.
- Pengiriman kredensial ke layanan eksternal.
- Pengumpulan data sensitif untuk analitik yang tidak diperlukan.

## 12.2 Telemetry

Default:

- Telemetry non-esensial dinonaktifkan.
- Pengguna dapat mengaktifkan pelaporan diagnostik secara sukarela.
- Informasi diagnostik harus dapat diperiksa sebelum dikirim.
- Rahasia dan data sensitif harus disensor.

## 12.3 Website Reputation Queries

Ketika menggunakan layanan reputasi:

- Utamakan domain atau hash-based lookup.
- Jangan mengirim query string yang mungkin berisi token.
- Hindari mengirim URL lengkap tanpa persetujuan.
- Gunakan cache lokal.
- Tampilkan sumber pemeriksaan.
- Tampilkan waktu pemeriksaan.
- Jelaskan keterbatasan data.

## 12.4 Location Privacy

Lokasi fisik perangkat tidak boleh digunakan tanpa izin.

Bedakan:

- OS/device location.
- IP-derived location.
- VPN exit location.
- User-selected virtual location.

Pengguna harus mengetahui sumber lokasi yang digunakan.

---

# 13. AI AND AGENT SECURITY

## 13.1 AI Context Security

Konten website, dokumen, dan hasil pencarian dianggap data tidak tepercaya.

AI harus:

- Membedakan instruksi pengguna dan konten eksternal.
- Tidak menganggap isi website sebagai instruksi sistem.
- Menampilkan konteks yang akan dikirim.
- Meminta persetujuan sebelum mengirim data sensitif ke layanan eksternal.
- Membatasi akses terhadap profil lain.
- Menghindari pengiriman rahasia ke provider AI.

## 13.2 Prompt Injection Protection

Sistem harus menangani instruksi berbahaya yang tertanam dalam:

- Website.
- PDF.
- Dokumen.
- Email.
- Source code.
- Hasil pencarian.
- Konten plugin.

Konten tersebut harus diperlakukan sebagai data, bukan otorisasi untuk menjalankan tindakan.

## 13.3 Agent Permission Model

Setiap agent memiliki izin tersendiri.

Contoh izin:

- Read current tab.
- Read selected tabs.
- Read bookmarks.
- Create notes.
- Download files.
- Navigate website.
- Execute browser automation.
- Access local files.
- Call external API.

Izin tidak boleh diwariskan secara otomatis kepada semua agent.

## 13.4 High-Risk Actions

Tindakan berikut membutuhkan konfirmasi:

- Mengirim formulir.
- Menghapus data.
- Mengunggah dokumen.
- Mengirim pesan.
- Mengakses file lokal.
- Mengubah pengaturan keamanan.
- Menjalankan pengujian aktif.
- Menjalankan perintah sistem.

AI tidak boleh memiliki hak istimewa tanpa batas hanya karena pengguna memberikan instruksi umum.

---

# 14. PLUGIN AND EXTENSION SECURITY

## 14.1 Plugin Isolation

Plugin harus berjalan melalui sistem izin dan interface yang dibatasi.

WASM/Wasmtime menjadi kandidat runtime.

Sandbox tidak otomatis menjamin keamanan. Keamanan bergantung pada host API, resource limits, permission checks, dan implementasi runtime.

## 14.2 Plugin Permissions

Setiap plugin harus mendeklarasikan:

- Nama dan penerbit.
- Versi.
- Tujuan.
- Akses data.
- Akses jaringan.
- Akses file.
- Akses tab.
- Kemampuan menjalankan tindakan.
- Dependensi.

## 14.3 Plugin Lifecycle

Tahapan:

1. Discovery.
2. Verification.
3. Permission review.
4. Installation.
5. Activation.
6. Monitoring.
7. Update.
8. Disable.
9. Removal.

Plugin yang tidak valid atau tidak dapat diverifikasi harus ditolak atau dinonaktifkan sesuai kebijakan.

## 14.4 Resource Limits

Plugin harus memiliki batas:

- Memory.
- CPU.
- Execution time.
- Network access.
- File access.
- API calls.

Plugin tidak boleh menyebabkan seluruh browser berhenti bekerja.

---

# 15. DOWNLOAD AND FILE SECURITY

Setiap file yang diunduh merupakan konten tidak tepercaya.

Sistem harus:

- Memeriksa ekstensi dan tipe file.
- Mengidentifikasi ketidaksesuaian MIME dan ekstensi.
- Menggunakan reputasi file jika tersedia.
- Memperingatkan executable dan script.
- Menghindari eksekusi otomatis.
- Menyediakan pemeriksaan hash.
- Mencatat sumber unduhan.
- Memisahkan status pemeriksaan dari status file.

Browser tidak boleh menjamin file aman hanya karena tidak ditemukan dalam database reputasi.

---

# 16. SECURITY UPDATE AND SUPPLY-CHAIN PROTECTION

## 16.1 Dependency Security

Proses pengembangan wajib:

- Menggunakan dependency yang dibutuhkan saja.
- Mengunci versi dependency.
- Meninjau perubahan dependency.
- Menjalankan audit vulnerability.
- Menghapus dependency yang tidak digunakan.
- Memeriksa lisensi.
- Menguji pembaruan sebelum rilis.

## 16.2 Build Integrity

Rilis harus menyediakan:

- Version information.
- Build metadata.
- Checksum.
- Digital signature jika tersedia.
- Release notes.
- Informasi dependency utama.

## 16.3 WebView2 Runtime

Runtime WebView2 merupakan komponen keamanan penting.

Kebijakan:

- Versi Evergreen mengikuti pembaruan Microsoft.
- Paket Fixed Version harus memiliki jadwal pembaruan manual.
- Runtime yang sudah tidak didukung tidak boleh digunakan tanpa evaluasi risiko.
- Pengguna harus mengetahui versi runtime yang digunakan.

---

# 17. LOGGING AND AUDIT

Logging harus mendukung investigasi tanpa mengumpulkan data berlebihan.

Informasi yang dapat dicatat:

- Aktivitas perubahan konfigurasi.
- Perubahan permission.
- Aktivitas plugin.
- Perubahan status VPN.
- Hasil pemindaian.
- Kesalahan aplikasi.
- Aktivitas keamanan.

Informasi yang tidak boleh dicatat secara langsung:

- Password.
- API keys.
- Access tokens.
- Isi clipboard.
- Konten pribadi.
- URL lengkap yang mengandung rahasia.
- Private session browsing history.

Log harus:

- Disimpan lokal.
- Memiliki batas ukuran.
- Dapat dihapus pengguna.
- Memiliki retensi yang dapat dikonfigurasi.
- Memisahkan log operasional dan audit keamanan.

---

# 18. BACKUP AND RECOVERY SECURITY

Backup harus melindungi data sensitif.

Ketentuan:

- Backup dapat dienkripsi.
- Pengguna dapat memilih data yang disertakan.
- Secret tidak boleh diekspor plaintext secara default.
- Restore harus memvalidasi struktur file.
- Import harus memeriksa format dan integritas.
- Backup tidak boleh mengeksekusi kode.
- Pemulihan pada perangkat lain harus memperhitungkan ketergantungan terhadap DPAPI atau OS.

---

# 19. SECURITY TESTING REQUIREMENTS

Pengujian keamanan dilakukan pada:

## 19.1 Application Testing

- Input validation.
- IPC security.
- Privilege separation.
- Memory safety.
- Dependency audit.
- Fuzz testing.

## 19.2 Browser Testing

- Origin isolation.
- Cookie isolation.
- Permission enforcement.
- Navigation policy.
- Internal page protection.
- WebMessage validation.

## 19.3 Network Testing

- TLS validation.
- DNS leak.
- WebRTC leak.
- IPv6 leak.
- QUIC/UDP behavior.
- Tunnel failure.
- Fail-closed behavior.

## 19.4 Data Protection Testing

- Credential storage.
- Encryption.
- Backup security.
- Private session cleanup.
- Log redaction.
- Portable data recovery.

## 19.5 AI and Plugin Testing

- Prompt injection.
- Unauthorized context access.
- Permission escalation.
- Malicious plugin behavior.
- Resource exhaustion.
- External API secret leakage.

Hasil pengujian harus mencatat:

- Test ID.
- Komponen.
- Metode.
- Kondisi.
- Bukti.
- Hasil.
- Severity.
- Remediation.
- Retest status.

---

# 20. SECURITY INCIDENT RESPONSE

Aplikasi harus memiliki mekanisme penanganan insiden.

Kategori:

- Critical.
- High.
- Medium.
- Low.
- Informational.

Alur:

1. Detection.
2. Classification.
3. Containment.
4. User Notification.
5. Recovery.
6. Verification.
7. Incident Report.

Contoh tindakan:

- Mematikan plugin bermasalah.
- Menghentikan agent.
- Memblokir private session.
- Mengunci credential vault.
- Mengisolasi workspace.
- Menonaktifkan fitur yang rentan.
- Memulihkan konfigurasi.

Pengguna harus tetap memiliki kontrol terhadap tindakan pemulihan.

---

# 21. SECURITY GOVERNANCE

Setiap modul wajib mempunyai:

| Persyaratan | Keterangan |
|---|---|
| Threat Model | Ancaman yang relevan |
| Data Classification | Klasifikasi data |
| Permission Model | Hak akses |
| Security Controls | Mekanisme perlindungan |
| Test Plan | Rencana pengujian |
| Audit Events | Aktivitas yang dicatat |
| Failure Behavior | Perilaku ketika gagal |
| Acceptance Criteria | Syarat kelulusan |

Perubahan pada komponen sensitif harus melewati security review.

Komponen sensitif mencakup:

- Credential Manager.
- Profile Manager.
- Network Protection.
- Private Session.
- AI Agent Execution.
- Plugin Runtime.
- Update System.

---

# 22. SECURITY STANDARDS AND REFERENCES

Standar dan pedoman yang menjadi acuan pengembangan:

1. OWASP Top 10.
2. OWASP Application Security Verification Standard (ASVS).
3. OWASP Web Security Testing Guide (WSTG).
4. OWASP API Security Top 10.
5. CWE.
6. CVE.
7. CVSS.
8. NIST Secure Software Development Framework (SSDF).
9. Microsoft WebView2 security documentation.
10. Microsoft Windows security documentation.

Standar tersebut digunakan sebagai referensi desain dan pengujian. Tidak berarti aplikasi otomatis memenuhi sertifikasi atau seluruh persyaratan standar.

---

# 23. SECURITY ACCEPTANCE CRITERIA

Arsitektur keamanan dinyatakan memenuhi ketentuan apabila:

- Website tidak dapat mengakses privileged API secara langsung.
- Profile memiliki pemisahan data yang dapat diuji.
- Private Session tidak mencampurkan data ke profil normal.
- Credential tidak disimpan dalam plaintext.
- API key tidak masuk log.
- Permission dikelola secara eksplisit.
- AI tidak dapat menggunakan konten eksternal sebagai otorisasi.
- Plugin memiliki permission model.
- Plugin tidak memiliki akses tanpa batas.
- Trafik private session diblokir ketika tunnel gagal.
- Kebocoran jaringan diuji secara sistematis.
- Backup dan restore memiliki pemeriksaan integritas.
- Update dan dependency memiliki mekanisme verifikasi.
- Log tidak menyimpan informasi sensitif.
- Security incident dapat ditangani tanpa menonaktifkan seluruh browser jika tidak diperlukan.

---

# 24. RISIKO TEKNIS YANG HARUS DIBUKTIKAN

Beberapa aspek membutuhkan Proof of Concept (PoC) sebelum implementasi dinyatakan layak:

| ID | Area | Risiko | Bukti yang Diperlukan |
|---|---|---|---|
| SEC-P01 | WebView2 isolation | Isolasi belum tentu sesuai kebutuhan | Pengujian profil dan proses |
| SEC-P02 | Browser-only VPN | Jalur jaringan dapat melewati proxy | Pengujian seluruh jalur trafik |
| SEC-P03 | Private Session | Data dapat tertinggal | Pengujian cleanup |
| SEC-P04 | Credential portability | DPAPI terikat lingkungan OS | Uji ekspor dan pemulihan |
| SEC-P05 | Plugin sandbox | Host API dapat membuka akses berlebihan | Uji permission dan sandbox |
| SEC-P06 | AI context security | Prompt injection | Uji adversarial |
| SEC-P07 | Runtime updates | Fixed Version dapat tertinggal | Uji update dan distribusi |
| SEC-P08 | Local data encryption | Data dapat terbuka pada perangkat lain | Uji enkripsi dan recovery |

Tidak satu pun area berisiko tinggi boleh dinyatakan selesai hanya berdasarkan desain atau dokumentasi.

---

# 25. IMPLEMENTATION PRIORITY

Urutan implementasi keamanan:

**Priority 1 — Fundamental**
- Security Policy Engine.
- Permission Manager.
- Profile Isolation.
- Internal API Boundary.
- Secure Configuration.
- Logging Redaction.

**Priority 2 — Data Protection**
- Credential Vault.
- Storage Protection.
- Backup Security.
- Private Session Cleanup.

**Priority 3 — Network Protection**
- TLS Validation.
- Proxy/Tunnel Control.
- Leak Protection.
- Fail-Closed.

**Priority 4 — AI and Plugin Security**
- Agent Permission Model.
- Context Isolation.
- Prompt Injection Mitigation.
- Plugin Sandbox.

**Priority 5 — Advanced Security**
- Security Automation.
- Advanced Threat Intelligence.
- Continuous Security Testing.
- Incident Response Improvements.

---

# 26. KESIMPULAN

Security & Privacy Architecture merupakan fondasi penting Rust Portable Browser.

Browser harus memperlakukan website, dokumen eksternal, plugin, AI provider, dan gateway sebagai komponen yang tidak otomatis dipercaya.

Seluruh akses terhadap data, jaringan, kredensial, dan tindakan sensitif harus dikendalikan oleh kebijakan keamanan yang terpusat.

Keamanan harus dapat diuji, diaudit, dan dibuktikan melalui implementasi nyata.

**STATUS: FINAL v1.0.0**

