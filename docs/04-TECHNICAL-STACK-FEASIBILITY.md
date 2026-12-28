# 04 — TECHNICAL STACK & FEASIBILITY STUDY

# RUST PORTABLE BROWSER

**Personal Intelligent Browser & Digital Operations Platform**

| Informasi | Nilai |
|---|---|
| Document ID | RPB-DOC-04 |
| Version | 1.0.0-draft |
| Status | Technical Evaluation Baseline |
| Date | 2026-12-28 |
| Parent Document | RPB-DOC-03 |
| Target Platform | Windows x64 |
| Development Language | Rust |
| Initial UI | React + TypeScript |
| Initial Browser Engine Candidate | Microsoft WebView2 |

---

# 1. PURPOSE

Dokumen ini mengevaluasi kelayakan teknologi yang akan digunakan untuk membangun Rust Portable Browser.

Tujuan utamanya:

- Memastikan teknologi yang dipilih sesuai dengan kebutuhan produk.
- Membandingkan alternatif teknologi.
- Mengidentifikasi keterbatasan teknis.
- Menentukan teknologi yang dapat dijadikan baseline.
- Menentukan teknologi yang masih memerlukan proof of concept.
- Menentukan risiko implementasi.
- Menyusun urutan validasi teknis sebelum pengembangan penuh.

Dokumen ini bukan sekadar daftar pustaka atau framework. Setiap pilihan harus mempertimbangkan performa, keamanan, portability, kompatibilitas Windows, biaya pemeliharaan, dan kemampuan pengembangan jangka panjang.

---

# 2. TECHNICAL REQUIREMENTS

## 2.1 Product Requirements

Teknologi harus mendukung:

- Browser desktop modern.
- Multi-tab browsing.
- Profile management.
- Browser engine integration.
- Modular application.
- Local database.
- Offline functionality.
- AI integration.
- Browser automation.
- Security assessment.
- Browser-only encrypted gateway.
- Plugin architecture.
- Portable ZIP distribution.
- Windows integration.

## 2.2 Development Requirements

- Source code utama menggunakan Rust.
- Frontend menggunakan React dan TypeScript.
- Build dapat dilakukan pada Windows.
- Mendukung Git.
- Memiliki unit dan integration testing.
- Dependency dapat diaudit.
- Build dapat direproduksi sejauh memungkinkan.
- Memiliki dokumentasi teknis.
- Tidak bergantung pada layanan cloud untuk menjalankan browser inti.

## 2.3 Hardware Baseline

Perangkat referensi untuk pengembangan dan pengujian:

| Komponen | Spesifikasi |
|---|---|
| CPU | Intel Core i5-12400 |
| RAM | 16 GB |
| GPU | NVIDIA RTX 3050 |
| Storage | 500 GB |
| OS | Windows 11 |
| Target architecture | x86_64 |

Target ini cukup masuk akal untuk pengembangan aplikasi desktop, browser, database lokal, dan pengujian AI berbasis API.

Namun, menjalankan browser dengan banyak tab, model AI lokal berukuran besar, indexing, dan security assessment secara bersamaan dapat membatasi kapasitas RAM dan GPU.

---

# 3. TECHNOLOGY STACK OVERVIEW

## 3.1 Proposed Stack

| Layer | Technology | Status |
|---|---|---|
| Core Language | Rust | Recommended |
| Desktop Shell | Wry + Tao | Feasibility Required |
| Alternative Shell | Tauri 2 | Comparative Evaluation |
| Browser Engine | Microsoft WebView2 | Recommended Initial Candidate |
| Frontend | React | Recommended |
| Frontend Language | TypeScript | Recommended |
| UI Components | shadcn/ui | Recommended |
| Styling | CSS / Tailwind CSS | Recommended |
| Async Runtime | Tokio | Recommended |
| Serialization | Serde | Recommended |
| Database | SQLite | Recommended |
| SQLite Access | rusqlite or SQLx | Evaluation Required |
| HTTP Client | Reqwest | Recommended |
| TLS | Rustls / Platform Certificate Integration | Evaluation Required |
| Logging | tracing | Recommended |
| Plugin Runtime | Wasmtime / WASM | Feasibility Required |
| AI Integration | Provider Adapter | Recommended |
| Local AI | Ollama Integration | Optional |
| Version Control | Git | Recommended |
| Build System | Cargo + npm | Recommended |

Seluruh pilihan di atas merupakan baseline evaluasi. Status Recommended bukan berarti implementasi sudah diuji dalam proyek ini.

---

# 4. RUST AS CORE LANGUAGE

## 4.1 Evaluation

Rust dipilih sebagai bahasa utama karena:

- Memory safety.
- Strong type system.
- Concurrency support.
- Performance.
- Error handling.
- Native Windows integration.
- Ekosistem crate yang luas.

Rust sesuai untuk membangun:

- Browser application core.
- Module services.
- Network services.
- Security services.
- Database layer.
- AI orchestration.
- Plugin management.
- Background workers.

## 4.2 Limitations

Rust memiliki kurva pembelajaran yang relatif tinggi.

Risiko:

- Borrow checker complexity.
- Async runtime complexity.
- FFI integration.
- Dependency compatibility.
- Native Windows API integration.
- Build configuration complexity.

Mitigasi:

- Gunakan modul dengan tanggung jawab kecil.
- Tetapkan coding conventions.
- Gunakan error types yang konsisten.
- Hindari abstraction berlebihan.
- Buat prototype integrasi native sejak awal.
- Gunakan automated testing.

## 4.3 Decision

**Recommended:** Rust ditetapkan sebagai bahasa utama backend dan application core.

---

# 5. DESKTOP FRAMEWORK EVALUATION

Dua pilihan utama perlu dibandingkan.

## 5.1 Option A — Tao + Wry

Tao menyediakan window creation dan event-loop management.

Wry menyediakan WebView rendering lintas platform dan dapat menggunakan Tao atau Winit sebagai windowing layer.

Referensi:
- [Tao documentation](https://docs.rs/tao/latest/tao/)
- [Wry documentation](https://docs.rs/wry/latest/wry/)

Kelebihan:

- Kontrol langsung terhadap desktop shell.
- Integrasi Rust yang relatif langsung.
- Cocok untuk kebutuhan custom desktop browser.
- Tidak memaksakan struktur aplikasi Tauri.
- Memberikan ruang untuk mengembangkan browser chrome sendiri.

Kekurangan:

- Lebih banyak tanggung jawab harus diimplementasikan sendiri.
- IPC dan command system perlu dirancang.
- Lifecycle dan error handling perlu dikelola.
- Integrasi frontend membutuhkan pekerjaan tambahan.
- Integrasi fitur WebView2 khusus mungkin memerlukan native API atau ekstensi.

## 5.2 Option B — Tauri 2

Tauri menyediakan framework desktop berbasis Rust dan WebView dengan mekanisme komunikasi frontend-backend.

Referensi:
- [Tauri Architecture](https://v2.tauri.app/concept/architecture/)
- [Tauri Windows Prerequisites](https://tauri.app/start/prerequisites/)

Kelebihan:

- Framework desktop yang lebih terintegrasi.
- IPC dan command system tersedia.
- Integrasi React relatif mudah.
- Ekosistem plugin.
- Struktur aplikasi lebih terstandarisasi.

Kekurangan:

- Sebagian abstraction mungkin perlu diperluas untuk kebutuhan browser.
- Fitur browser khusus tetap memerlukan integrasi WebView2.
- Perlu evaluasi apakah lifecycle dan konfigurasi WebView memberi kontrol yang cukup untuk kebutuhan profile dan network isolation.

## 5.3 Comparison

| Criteria | Tao + Wry | Tauri 2 |
|---|---|---|
| Custom browser shell | Sangat fleksibel | Fleksibel |
| Rust integration | Langsung | Terintegrasi |
| Frontend integration | Perlu dirancang | Lebih siap |
| IPC | Implementasi sendiri | Framework tersedia |
| Learning curve | Lebih tinggi | Relatif lebih rendah |
| Browser-specific customization | Perlu native integration | Perlu native integration |
| Initial development speed | Lebih lambat | Lebih cepat |
| Architecture control | Tinggi | Tinggi dengan framework constraints |

## 5.4 Recommendation

Pilihan awal: **Tao + Wry**.

Alasannya adalah Rust Portable Browser bukan sekadar aplikasi desktop yang menampilkan satu halaman web. Produk ini harus mengelola tabs, browser profiles, navigation, browser sessions, security controls, dan integrasi WebView2 secara lebih mendalam.

Tao + Wry memberi kontrol langsung terhadap desktop shell dan lifecycle WebView.

Namun, keputusan ini harus diuji dengan prototype.

Tauri 2 tetap menjadi alternatif yang layak jika hasil evaluasi menunjukkan bahwa framework tersebut dapat memenuhi kebutuhan browser tanpa membatasi kontrol yang dibutuhkan.

Status: **Feasibility Required**.

---

# 6. BROWSER ENGINE EVALUATION

## 6.1 Microsoft WebView2

**Recommended Initial Candidate**

WebView2 menggunakan Microsoft Edge Chromium engine untuk menampilkan konten web pada aplikasi native.

Referensi:
- [Microsoft WebView2 Documentation](https://learn.microsoft.com/en-us/microsoft-edge/webview2/)

Kelebihan:

- Kompatibilitas Chromium.
- Website modern.
- Windows integration.
- Browser process model.
- Web rendering.
- JavaScript execution.
- Browser profile capabilities.
- Network request events.
- Developer tools integration.

Kekurangan:

- Bergantung pada WebView2 Runtime.
- Runtime update harus dikelola.
- Tidak menyediakan kebebasan penuh seperti membangun browser engine sendiri.
- Tidak semua fitur Chromium browser tersedia sebagai API aplikasi.
- Pengendalian trafik dan isolasi jaringan memiliki keterbatasan yang harus diuji.

## 6.2 WebView2 Profile Support

WebView2 memiliki Multiple Profiles API.

Setiap profile dapat memiliki direktori data tersendiri untuk menyimpan cookies, preferences, dan cache.

Microsoft juga menjelaskan bahwa penggunaan user data folder terpisah untuk setiap WebView dapat menghasilkan beberapa kelompok proses browser dan meningkatkan konsumsi resource.

Referensi:
- [WebView2 Multiple Profile Support](https://learn.microsoft.com/en-us/microsoft-edge/webview2/concepts/multi-profile-support)

Implikasi:

- Gunakan profile API bila memungkinkan.
- Hindari membuat user data folder baru untuk setiap tab.
- Gunakan satu profile untuk beberapa tab yang memang berbagi identitas.
- Private session harus memiliki kebijakan dan lifecycle tersendiri.
- Pengujian isolasi tetap diperlukan.

## 6.3 WebView2 Process Model

WebView2 memiliki browser process, renderer processes, GPU process, dan proses pendukung lainnya.

Jumlah dan distribusi proses dapat berubah sesuai kebutuhan engine.

Referensi:
- [WebView2 Process Model](https://learn.microsoft.com/en-us/microsoft-edge/webview2/concepts/process-model)

Implikasi:

- Browser Process bukan satu-satunya proses yang harus dimonitor.
- Aplikasi harus mengelola:
  - Process failure.
  - Renderer failure.
  - Runtime exit.
  - Memory consumption.
  - User data folder lifecycle.
  - Shutdown behavior.

## 6.4 Servo as Future Alternative

Servo merupakan browser engine yang dikembangkan dengan Rust dan menyediakan API untuk embedding.

Referensi:
- [Servo Project](https://servo.org/)
- [Servo Embedding Documentation](https://doc.servo.org/servo/)

Kelebihan:

- Ditulis dengan Rust.
- Modular.
- Dapat di-embed.
- Memberikan peluang integrasi lebih dalam.

Kekurangan:

- Kompatibilitas website perlu dievaluasi.
- Ekosistem embedding masih harus dipelajari.
- Stabilitas dan API production harus diuji.
- Tidak dapat diasumsikan sebagai pengganti Chromium langsung.

Keputusan: Servo hanya menjadi kandidat penelitian masa depan, bukan engine utama pada tahap awal.

---

# 7. WEBVIEW2 RUNTIME DISTRIBUTION

Ini merupakan salah satu keputusan teknis paling penting.

Microsoft menyediakan dua model distribusi.

## 7.1 Evergreen Runtime

Karakteristik:

- Runtime dikelola secara terpisah.
- Mendapat pembaruan otomatis.
- Berbagi runtime dengan aplikasi WebView2 lain.
- Ukuran distribusi aplikasi lebih kecil.
- Membutuhkan runtime yang tersedia pada perangkat.

Microsoft merekomendasikan Evergreen untuk sebagian besar aplikasi.

Referensi:
- [Evergreen vs Fixed Version](https://learn.microsoft.com/en-us/microsoft-edge/webview2/concepts/evergreen-vs-fixed-version)

## 7.2 Fixed Version Runtime

Karakteristik:

- Runtime disertakan bersama aplikasi.
- Versi runtime lebih terkendali.
- Tidak otomatis menerima pembaruan keamanan.
- Pengembang harus mengelola update sendiri.
- Menambah ukuran paket secara signifikan.

Dokumentasi distribusi Microsoft menyebutkan ukuran Fixed Version Runtime lebih dari 250 MB.

Referensi:
- [WebView2 Runtime Distribution](https://learn.microsoft.com/en-us/microsoft-edge/webview2/concepts/distribution)

## 7.3 Comparison

| Criteria | Evergreen | Fixed Version |
|---|---|---|
| Runtime included | Tidak wajib | Ya |
| Auto update | Ya | Tidak |
| Package size | Lebih kecil | Lebih besar |
| Version control | Terbatas | Lebih besar |
| Security maintenance | Microsoft update | Developer update |
| Offline deployment | Perlu runtime tersedia | Dapat dibundel |
| Portable suitability | Baik dengan dependency | Baik untuk self-contained package, tetapi besar |

## 7.4 Recommendation

Gunakan strategi distribusi bertingkat.

**Standard Portable Package**
- Menggunakan Evergreen Runtime.
- Memeriksa runtime ketika startup.
- Menyediakan petunjuk jika runtime belum tersedia.
- Tidak melakukan instalasi diam-diam.

**Offline Portable Package**
- Menyertakan Fixed Version Runtime.
- Menyediakan dokumentasi ukuran dan kebutuhan storage.
- Memiliki mekanisme pembaruan runtime yang jelas.
- Tidak boleh mengabaikan security patch.

Dengan pendekatan ini, pengguna dapat memilih antara ukuran paket yang lebih kecil dan paket offline yang lebih mandiri.

---

# 8. FRONTEND TECHNOLOGY

## 8.1 React

**Recommended**

React digunakan untuk:

- Dashboard.
- Browser interface.
- Tabs.
- Sidebar.
- Workspace.
- Settings.
- Security Center.
- AI interface.
- Productivity interface.

## 8.2 TypeScript

**Recommended**

TypeScript digunakan untuk:

- Type-safe UI components.
- IPC request definitions.
- Application state.
- Module interfaces.
- API response models.

## 8.3 shadcn/ui

**Recommended**

shadcn/ui menjadi fondasi komponen visual.

Kelebihan:

- Komponen dapat dikustomisasi.
- Berbasis React.
- Cocok untuk dashboard modular.
- Tidak mengharuskan UI mengikuti desain yang kaku.

Komponen awal:

- Button.
- Dialog.
- Dropdown.
- Tabs.
- Sidebar.
- Command.
- Tooltip.
- Table.
- Popover.
- Toast.
- Form.
- Context menu.

## 8.4 Styling

Rekomendasi:

- Tailwind CSS.
- CSS variables.
- Design tokens.
- Theme configuration.
- Responsive layout.

UI harus mengutamakan efisiensi ruang, konsistensi, dan aksesibilitas.

---

# 9. ASYNC RUNTIME

## 9.1 Tokio

**Recommended**

Tokio menjadi kandidat utama untuk background asynchronous operations.

Referensi:
- [Tokio Runtime Documentation](https://docs.rs/tokio/latest/tokio/runtime/)

Penggunaan:

- HTTP requests.
- API calls.
- Background tasks.
- Downloads.
- Database operations.
- Indexing.
- Security scanning.
- Scheduled tasks.

Catatan:
Event loop Tao/Wry memiliki lifecycle dan thread constraints sendiri. Tokio tidak boleh mengendalikan event loop GUI secara sembarangan.

Integrasi asynchronous harus melalui mekanisme yang menjaga operasi GUI tetap berada pada thread yang sesuai.

## 9.2 Task Management

Setiap task memiliki:

- Task ID.
- Module owner.
- Priority.
- Timeout.
- Cancellation token.
- Resource limits.
- Execution status.
- Error handling.

Task yang berhubungan dengan security enforcement harus memiliki prioritas lebih tinggi daripada background indexing.

---

# 10. DATABASE EVALUATION

## 10.1 SQLite

**Recommended**

SQLite dipilih karena:

- Embedded database.
- Tidak memerlukan database server.
- Mendukung offline operation.
- Mendukung transaksi.
- Cocok untuk data aplikasi personal.
- Mudah di-backup.

## 10.2 Rust SQLite Libraries

Dua kandidat:

**rusqlite**
- API relatif langsung.
- Cocok untuk database access yang terkontrol.
- Lebih sederhana untuk penggunaan sinkron dengan connection management yang tepat.
- Dokumentasi: [rusqlite](https://docs.rs/rusqlite/latest/rusqlite/)

**SQLx**
- Async SQL toolkit.
- Mendukung SQLite.
- Terintegrasi dengan Tokio.
- Menyediakan query checking capabilities.
- Dokumentasi: [SQLx](https://docs.rs/sqlx/latest/sqlx/)

## 10.3 Recommendation

Mulai dengan SQLite dan pilih satu library utama setelah prototype.

Rekomendasi awal: `rusqlite` untuk implementasi database lokal sederhana, dengan akses database dipusatkan pada Data Service.

Jika kebutuhan asynchronous database dan query abstraction berkembang, SQLx dapat dievaluasi.

Hindari menggunakan dua library sekaligus untuk domain database yang sama tanpa alasan arsitektural.

## 10.4 Database Governance

- Database migrations.
- Schema versioning.
- Transaction management.
- Parameterized queries.
- Integrity checking.
- Backup validation.
- Encryption for sensitive data.
- Cache cleanup.

---

# 11. NETWORK & HTTP STACK

## 11.1 Reqwest

**Recommended**

Reqwest digunakan untuk HTTP requests dari backend.

Penggunaan:

- AI APIs.
- Threat intelligence APIs.
- Weather APIs.
- Search APIs.
- Update checks.
- External service integration.

Reqwest bukan pengganti browser networking stack.

Trafik website yang dirender WebView2 tetap dikendalikan oleh WebView2 dan konfigurasi jaringan browsernya.

## 11.2 Rustls

**Recommended with Compatibility Validation**

Rustls merupakan implementasi TLS untuk Rust.

Referensi:
- [Rustls Documentation](https://docs.rs/rustls/latest/rustls/)

Penggunaan:

- Backend HTTP clients.
- External API communication.
- TLS-enabled network services.

Validasi sertifikat harus mempertimbangkan Windows certificate store dan kebutuhan kompatibilitas jaringan pengguna.

Jangan menganggap konfigurasi TLS backend otomatis identik dengan validasi sertifikat WebView2.

## 11.3 Network Architecture Rule

Pisahkan:

- Browser website traffic.
- Backend API traffic.
- AI provider traffic.
- Threat intelligence traffic.
- VPN tunnel traffic.
- Security assessment traffic.

Setiap kategori harus memiliki routing dan kebijakan privasi yang jelas.

---

# 12. BROWSER-ONLY VPN FEASIBILITY

**High Risk — Mandatory Proof of Concept**

Fitur ini memiliki risiko teknis tinggi.

## 12.1 Current Capability

WebView2 menyediakan sejumlah kemampuan untuk mengatur perilaku browser dan menangani request.

Namun, Microsoft mendokumentasikan bahwa flag `proxy-server` hanya memengaruhi HTTP dan HTTPS requests.

Referensi:
- [WebView2 Browser Flags](https://learn.microsoft.com/en-us/microsoft-edge/webview2/concepts/webview-features-flags)

WebView2 juga memiliki `WebResourceRequested` untuk mengintersepsi dan memodifikasi request tertentu.

Referensi:
- [WebView2 Custom Network Request Management](https://learn.microsoft.com/en-us/microsoft-edge/webview2/how-to/webresourcerequested)

Kedua kemampuan tersebut tidak boleh dianggap sebagai bukti bahwa seluruh trafik browser sudah berada di dalam tunnel.

## 12.2 Technical Risks

| Area | Risk |
|---|---|
| HTTP/HTTPS | Proxy configuration |
| DNS | Direct DNS resolution |
| QUIC | UDP traffic bypass |
| WebRTC | Alternative network path |
| IPv6 | Uncontrolled network path |
| WebSocket | Proxy compatibility |
| Downloads | Separate request behavior |
| Background requests | Unexpected network activity |
| Service Workers | Persistent background behavior |

## 12.3 Required Prototype

Prototype harus membuktikan:

- Private session menggunakan routing yang ditentukan.
- DNS tidak bocor.
- IPv6 tidak melewati jalur langsung.
- WebRTC tidak mengungkap alamat IP yang seharusnya terlindungi.
- QUIC tidak membuat jalur bypass.
- Download menggunakan routing yang benar.
- WebSocket menggunakan routing yang benar.
- Background requests mengikuti kebijakan.
- Gateway failure memblokir trafik.
- Private session tidak kembali ke direct connection.

## 12.4 Architecture Alternatives

Jika proxy bawaan WebView2 tidak memenuhi kebutuhan:

- Evaluasi local forwarding gateway.
- Evaluasi isolated browser networking architecture.
- Evaluasi controlled tunnel process.
- Evaluasi engine alternatif.
- Evaluasi dedicated network isolation mechanism.

Setiap pendekatan harus mempertimbangkan hak administrator, driver, Windows networking API, dan portability.

## 12.5 Decision

Jangan menyatakan fitur VPN siap digunakan sebelum seluruh pengujian lulus.

Nama UI boleh menggunakan istilah VPN, tetapi dokumentasi harus menjelaskan bahwa perlindungannya khusus trafik browser, bukan VPN sistem operasi.

---

# 13. PLUGIN RUNTIME

## 13.1 WebAssembly

WASM merupakan kandidat untuk menjalankan plugin dalam lingkungan yang lebih terkontrol.

## 13.2 Wasmtime

Wasmtime dapat dievaluasi sebagai runtime WASM.

Referensi:
- [Wasmtime Documentation](https://docs.wasmtime.dev/)

Keuntungan yang diharapkan:

- Runtime terpisah.
- Capability-based access.
- Resource limits.
- Controlled execution.
- Plugin isolation.

Namun, WASM tidak otomatis menjamin keamanan. Host API, filesystem access, network access, dan permission model tetap harus dirancang.

## 13.3 Recommendation

Gunakan WASM sebagai kandidat plugin runtime.

Jangan memulai dengan sistem plugin yang dapat menjalankan arbitrary native DLL atau executable dengan akses penuh ke aplikasi.

Plugin API harus berbasis capability dan permission.

---

# 14. AI INTEGRATION

## 14.1 AI Provider Adapter

AI tidak boleh terikat pada satu penyedia.

Struktur:

```text
AI Provider Interface
│
├── Local Provider
│   └── Ollama
│
├── External API Provider
│
├── Future Provider
│
└── Model Router
```

## 14.2 Local AI

Ollama dapat menjadi adapter untuk model lokal.

Kelebihan:

- Data dapat diproses secara lokal.
- Tidak selalu membutuhkan koneksi internet.
- Dapat menggunakan model berbeda.
- Mendukung pengembangan AI workflow.

Keterbatasan:

- Konsumsi RAM dan VRAM.
- Waktu inferensi.
- Kapasitas model.
- Ketersediaan model.
- Performa bersamaan dengan browser.

## 14.3 External AI

External API menjadi pilihan untuk:

- Model reasoning lebih besar.
- Coding assistance.
- Long-context analysis.
- Research assistance.

Aturan:

- API key disimpan secara aman.
- Penggunaan provider dapat dikonfigurasi.
- Sensitive data tidak dikirim otomatis.
- Kegagalan provider tidak mengganggu browser.
- Model routing dapat diubah.

## 14.4 Recommendation

Bangun AI Provider Interface terlebih dahulu.

Integrasi provider dilakukan secara bertahap.

Jangan mengintegrasikan seluruh layanan AI pada Stage 1.

---

# 15. LOGGING & OBSERVABILITY

## 15.1 tracing

**Recommended**

Gunakan `tracing` untuk:

- Application logs.
- Module logs.
- Background tasks.
- Network diagnostics.
- Performance traces.
- Error reporting.

Dokumentasi: [tracing](https://docs.rs/tracing/latest/tracing/)

## 15.2 Logging Rules

- Jangan menyimpan password.
- Jangan menyimpan API keys.
- Jangan mencatat token.
- Hindari full private URLs.
- Gunakan structured logging.
- Batasi retensi.
- Sediakan export diagnostic report.

---

# 16. WINDOWS COMPATIBILITY

## 16.1 Windows 11

Windows 11 menjadi platform utama pengembangan dan pengujian.

## 16.2 Windows 10

Terdapat perubahan penting pada status dukungan sistem operasi.

Microsoft menyatakan bahwa Windows 10 Home dan Pro mencapai end of support pada 14 Oktober 2025. Edisi LTSC memiliki siklus hidup yang berbeda.

Referensi:
- [Windows 10 Lifecycle](https://learn.microsoft.com/en-us/lifecycle/products/windows-10-home-and-pro)

Implikasi untuk proyek:

- Windows 11 menjadi platform utama.
- Windows 10 tetap menjadi target kompatibilitas teknis sejauh runtime dan dependensi mendukung.
- Jangan menganggap Windows 10 Home/Pro tanpa ESU masih menerima security updates.
- Dokumentasikan risiko penggunaan pada OS yang sudah tidak didukung.
- Uji versi Windows 10 yang memang menjadi target distribusi.

## 16.3 Windows Development Dependencies

Lingkungan pengembangan memerlukan:

- Rust toolchain.
- Cargo.
- Node.js.
- npm.
- Git.
- Microsoft C++ Build Tools.
- Windows SDK.
- WebView2 Runtime.

Tauri juga mendokumentasikan kebutuhan Microsoft C++ Build Tools dan WebView2 pada Windows.

Referensi:
- [Tauri Windows Prerequisites](https://tauri.app/start/prerequisites/)

---

# 17. PORTABLE DISTRIBUTION FEASIBILITY

## 17.1 Target

Distribusi dalam bentuk:

`RustPortableBrowser-Windows-x64.zip`

## 17.2 Requirements

- No conventional installer.
- No mandatory cloud account.
- No mandatory Windows service.
- No unnecessary administrator privileges.
- Relative-path support.
- Portable data mode.
- Local backup.
- Runtime verification.
- Clear dependency status.

## 17.3 Storage Modes

**Portable Mode**
- Data berada di direktori aplikasi.
- Cocok untuk USB dan perpindahan perangkat.

**Local Mode**
- Data berada pada direktori lokal pengguna.
- Cocok untuk penggunaan harian.

## 17.4 Distribution Profiles

| Package | Runtime | Use |
|---|---|---|
| Standard | Evergreen dependency | Normal use |
| Offline | Fixed Version bundled | Offline deployment |
| Development | Development runtime | Testing |

## 17.5 Feasibility Decision

Portable ZIP layak dijadikan target distribusi.

Namun, portable tidak otomatis berarti seluruh dependency ikut berada dalam ZIP. Ketergantungan WebView2 harus diperiksa saat startup.

---

# 18. RESOURCE FEASIBILITY

## 18.1 Hardware Baseline

Pengujian dilakukan pada:

- i5-12400.
- RAM 16 GB.
- RTX 3050.
- SSD atau storage setara.

## 18.2 Resource Risks

| Feature | Resource Risk |
|---|---|
| Multi-tab browsing | Medium–High |
| AI local inference | High |
| Document indexing | Medium–High |
| Semantic search | Medium |
| Visual browser agent | High |
| Security assessment | Variable |
| Multiple WebView profiles | Medium–High |
| Fixed Version runtime | High storage impact |

## 18.3 Resource Optimization

- Lazy initialization.
- Tab suspension.
- Background task scheduling.
- Memory monitoring.
- Cache limits.
- Model loading on demand.
- AI task concurrency limits.
- Worker lifecycle management.

## 18.4 Performance Baseline

Angka target performa belum ditetapkan.

Tahap prototype harus mengukur:

- Startup time.
- Idle RAM.
- RAM per active tab.
- CPU usage.
- GPU usage.
- Database response.
- Browser navigation.
- AI inference.
- Background task load.
- Long-duration stability.

Setelah data diperoleh, tetapkan batas kuantitatif per modul.

---

# 19. TECHNICAL FEASIBILITY MATRIX

| Technology / Feature | Initial Assessment | Decision |
|---|---|---|
| Rust | High feasibility | Recommended |
| React | High feasibility | Recommended |
| TypeScript | High feasibility | Recommended |
| shadcn/ui | High feasibility | Recommended |
| Tokio | High feasibility | Recommended |
| SQLite | High feasibility | Recommended |
| Reqwest | High feasibility | Recommended |
| Rustls | High feasibility | Recommended with validation |
| Tao + Wry | Feasible, integration required | Prototype |
| Tauri 2 | Feasible | Compare |
| WebView2 | High feasibility for initial browser shell | Recommended |
| WebView2 multi-profile | Supported capability | Prototype integration |
| Servo | Development and compatibility uncertainty | Future research |
| Browser-only VPN | High technical uncertainty | Mandatory PoC |
| WASM plugins | Feasible approach | Prototype |
| AI provider adapters | High feasibility | Recommended |
| Portable ZIP | Feasible with runtime constraints | Recommended |

---

# 20. REQUIRED PROOF OF CONCEPT

Sebelum implementasi besar, lakukan eksperimen teknis berikut.

### PoC-01 — Desktop Shell

Tujuan:
Membuktikan integrasi Tao, Wry, dan WebView2.

Acceptance:
- Window dapat dibuat.
- WebView dapat ditampilkan.
- Navigation berfungsi.
- Application lifecycle berjalan.
- Aplikasi dapat ditutup dengan benar.

### PoC-02 — Frontend Integration

Tujuan:
Membuktikan React dan TypeScript berjalan di dalam aplikasi.

Acceptance:
- Frontend berhasil di-load.
- Rust command dapat dipanggil.
- Response dapat diterima.
- IPC dapat divalidasi.
- Tidak ada akses privileged langsung dari website.

### PoC-03 — Multi-tab Browser

Tujuan:
Membuktikan browser dapat mengelola banyak tab.

Acceptance:
- Tab dapat dibuat.
- Tab dapat ditutup.
- Navigation terpisah.
- Active tab dapat diganti.
- Session state dapat dikelola.

### PoC-04 — Profile Isolation

Tujuan:
Membuktikan profile dapat dipisahkan.

Acceptance:
- Cookies terpisah.
- Storage terpisah.
- Session tidak tercampur.
- Profile dapat ditutup.
- Data profile dapat dipertahankan sesuai konfigurasi.

### PoC-05 — Portable Runtime

Tujuan:
Menguji distribusi ZIP.

Acceptance:
- Aplikasi dapat dijalankan dari folder portable.
- Data dapat ditulis.
- Runtime dapat dideteksi.
- Tidak ada ketergantungan path absolut.
- Tidak membutuhkan administrator untuk fungsi inti.

### PoC-06 — Database

Tujuan:
Membuktikan SQLite integration.

Acceptance:
- Database dapat dibuat.
- Migration berjalan.
- CRUD berfungsi.
- Data tetap tersedia setelah restart.
- Integrity check berjalan.

### PoC-07 — Browser-only VPN

Tujuan:
Menguji routing browser private session.

Acceptance:
- Tunnel dapat digunakan.
- DNS tidak bocor.
- IPv6 diuji.
- WebRTC diuji.
- QUIC diuji.
- Download diuji.
- WebSocket diuji.
- Fail-closed terbukti.

### PoC-08 — Plugin Isolation

Tujuan:
Menguji plugin berbasis WASM.

Acceptance:
- Plugin dapat dijalankan.
- Permission dapat dibatasi.
- Filesystem access dibatasi.
- Network access dibatasi.
- Resource limits diterapkan.
- Plugin dapat dihentikan.

### PoC-09 — AI Provider

Tujuan:
Membuktikan AI provider abstraction.

Acceptance:
- Local provider dapat didaftarkan.
- External provider dapat didaftarkan.
- Model dapat dipilih.
- Error provider ditangani.
- API credential tidak muncul dalam log.

---

# 21. TECHNICAL DECISION SUMMARY

Keputusan sementara:

| ID | Decision | Status |
|---|---|---|
| TD-001 | Rust as primary language | Recommended |
| TD-002 | React + TypeScript | Recommended |
| TD-003 | shadcn/ui | Recommended |
| TD-004 | WebView2 initial engine | Recommended |
| TD-005 | Tao + Wry desktop shell | Prototype Required |
| TD-006 | Tauri 2 as alternative | Comparative Evaluation |
| TD-007 | Tokio async runtime | Recommended |
| TD-008 | SQLite database | Recommended |
| TD-009 | rusqlite / SQLx | Evaluation Required |
| TD-010 | Reqwest | Recommended |
| TD-011 | Rustls | Recommended with validation |
| TD-012 | tracing | Recommended |
| TD-013 | WASM plugin runtime | Prototype Required |
| TD-014 | Browser-only VPN | High-risk PoC |
| TD-015 | Evergreen / Fixed Version strategy | Hybrid Distribution |
| TD-016 | Windows 11 primary platform | Recommended |
| TD-017 | Windows 10 compatibility | Conditional Support |

---

# 22. DEVELOPMENT ENVIRONMENT

## 22.1 Required Tools

| Tool | Purpose |
|---|---|
| Rustup | Rust toolchain |
| Cargo | Build and dependencies |
| Node.js | Frontend tooling |
| npm | Package management |
| Git | Version control |
| Antigravity IDE | Development environment |
| C++ Build Tools | Native Windows compilation |
| Windows SDK | Windows API development |
| WebView2 Runtime | Browser rendering |

## 22.2 Repository Governance

- `Cargo.lock` harus disimpan untuk application binary.
- `package-lock.json` harus disimpan.
- Dependency updates harus direview.
- Security audit harus dilakukan.
- Build artifacts tidak dicampur dengan source.
- Version tagging harus konsisten.

## 22.3 Development Workflow

```text
Requirements
     │
     ▼
Technical Design
     │
     ▼
Proof of Concept
     │
     ▼
Architecture Validation
     │
     ▼
Implementation
     │
     ▼
Unit Testing
     │
     ▼
Integration Testing
     │
     ▼
Security Testing
     │
     ▼
Portable Build
     │
     ▼
Release Validation
```

---

# 23. FINAL TECHNICAL RECOMMENDATION

Baseline teknologi yang direkomendasikan:

- **Core:** Rust.
- **Desktop:** Tao + Wry sebagai kandidat utama. Tauri 2 sebagai alternatif yang diuji.
- **Browser:** Microsoft WebView2.
- **Frontend:** React, TypeScript, shadcn/ui, Tailwind CSS.
- **Backend:** Tokio, Serde, Reqwest, Rustls, tracing.
- **Database:** SQLite (`rusqlite` atau `SQLx` setelah prototype).
- **Plugin:** WASM / Wasmtime sebagai kandidat.
- **AI:** Provider abstraction, Ollama sebagai opsi local provider, External model API adapters.
- **Distribution:** Portable ZIP, Evergreen sebagai distribusi standar, Fixed Version sebagai opsi offline.

Keputusan teknologi yang menyangkut isolasi profile, routing VPN, plugin sandbox, dan runtime distribution harus melewati proof of concept sebelum dianggap final.

---

# 24. FINAL DECLARATION

Technical Stack & Feasibility Study menjadi dasar pemilihan teknologi Rust Portable Browser.

Tujuan proyek bukan menggunakan sebanyak mungkin teknologi, tetapi memilih kombinasi yang paling stabil, aman, efisien, dapat dipelihara, dan sesuai dengan kemampuan perangkat.

Pengembangan harus dimulai dari validasi fondasi desktop dan browser, bukan langsung membangun seluruh fitur yang telah direncanakan.

**Document ID:** RPB-DOC-04  
**Version:** 1.0.0-draft  
**Status:** Technical Evaluation Baseline  
**Project:** Rust Portable Browser  
**Date:** 2026-12-28

