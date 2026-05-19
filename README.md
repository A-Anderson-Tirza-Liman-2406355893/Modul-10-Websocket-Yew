## Experiment 3.2: Kreativitas UI/UX - YewChat Modern Design 🎨

### Deskripsi Proyek
YewChat adalah aplikasi web chat real-time yang dibangun menggunakan **Yew Framework** (Rust WebAssembly) dan **WebSocket**. Pada eksperimen ini, kami menambahkan kreativitas UI/UX modern dengan:

✨ **Fitur Kreativitas yang Ditambahkan:**

1. **Login Page yang Menarik**
   - Gradien warna modern (purple → blue → cyan)
   - Header dengan brand identity YewChat
   - Form input yang responsif dengan efek fokus
   - Tombol animasi dengan indikator status

2. **Chat Interface Modern**
   - Dark theme dengan gradient header (purple → blue → cyan)
   - Sidebar pengguna dengan indicator online (pulsing green dot)
   - User list menampilkan avatar unik dari API dicebear
   - Pesan terorganisir dengan bubble chat yang berbeda untuk user sendiri vs user lain

3. **Animasi & Interaktivitas**
   - `slideIn` animation untuk pesan baru
   - `pulse-glow` animation untuk status online indicator
   - Hover effects pada tombol dan elemen interaktif
   - Smooth transitions dan scaling pada button

4. **Responsive Design**
   - Layout fleksibel dengan Tailwind CSS
   - Sidebar user list (w-64) dan main chat area (grow)
   - Input area yang sticky di bawah
   - Message area dengan auto-scroll

5. **User Experience Improvements**
   - Emoji icons di berbagai tempat untuk visual appeal
   - Welcome message saat tidak ada chat
   - Username indicator ("You") untuk pesan user sendiri
   - Placeholder text yang lebih friendly
   - Real-time user presence status

### Screenshot & Demonstrasi

#### Tampilan Interface Awal (Original Version)
![Web Chat on Websocket](YewChat/image.png)

*Gambar di atas menunjukkan interface chat yang sudah berfungsi dengan desain minimalis. User dapat melihat daftar user di sidebar dan pesan di area utama.*

#### Build Process
![Build Output](YewChat/image-1.png)

*Proses build menggunakan:*
- `wasm-pack build` untuk kompilasi Rust ke WebAssembly
- `webpack` untuk bundling dan minification
- Output berhasil dengan assets 189 KiB (JS) + 392 KiB (WASM)

#### Running Server
![Server running](YewChat/image-2.png)

*Server berjalan di `http://localhost:8000` dengan:*
- SimpleWebsocketServer di port 8080 (backend)
- YewChat development server di port 8000 (frontend)
- Real-time WebSocket connection untuk komunikasi

### Teknologi yang Digunakan

| Component | Technology | Purpose |
|-----------|-----------|---------|
| Frontend | Yew (Rust WebAssembly) | UI Components & Logic |
| Styling | Tailwind CSS | Modern responsive design |
| Backend | Rust WebSocket | Real-time communication |
| Build Tool | wasm-pack | Rust to WASM compilation |
| Module Bundler | Webpack 5 | Asset bundling & optimization |
| Runtime | Node.js | Development server |

### Fitur Kreativitas Kode

#### 1. Gradien Background & Modern Colors
```rust
<div class="w-screen h-screen bg-gradient-to-br from-purple-600 via-blue-500 to-cyan-400 flex flex-col">
```

#### 2. Animated Message Bubbles
```rust
<div class="message-animate flex flex-col items-center justify-center h-full text-gray-400">
```

#### 3. Online Status Indicator dengan Pulse Animation
```css
.online-indicator {
    animation: pulse-glow 2s infinite;
}
```

#### 4. User Avatar dari API
```rust
avatar: format!(
    "https://avatars.dicebear.com/api/adventurer-neutral/{}.svg",
    u
)
```

#### 5. Conditional Message Display (User Own vs Others)
```rust
let is_own_message = m.from == current_user;
if is_own_message { 
    "bg-gradient-to-r from-blue-500 to-blue-600 text-white rounded-br-none" 
} else { 
    "bg-gray-700 text-gray-100 rounded-bl-none" 
}
```

### Instalasi & Running

```bash
# 1. Navigate ke YewChat directory
cd tutorial10-c/YewChat

# 2. Install dependencies
npm install

# 3. Run development server
npm start

# 4. Buka browser
# http://localhost:8000
```

### Penjelasan Kreativitas

Dalam mengembangkan YewChat, saya fokus pada **3 aspek kreativitas**:

1. **Visual Design** 🎨
   - Menggunakan gradient modern dan dark theme untuk UX yang premium
   - Setiap elemen memiliki purpose yang jelas

2. **Interactivity** ⚡
   - Animasi smooth membuat aplikasi terasa lebih responsive
   - Feedback visual untuk setiap user action

3. **User Experience** 👥
   - Clear information hierarchy
   - Empati terhadap user dengan helpful hints
   - Status indicator yang intuitif

Kombinasi ini mencerminkan filosofi bahwa **kreativitas bukan hanya tentang estetika, tetapi juga tentang menciptakan pengalaman yang meaningful dan fungsional**.

---

### Screenshot Asli:
Web Chat/YewChat:

![Web Chat on Websocket](YewChat/image.png)

Running Server:

![Server running](YewChat/image-2.png)

---

### Modified YewChat

![alt text](image.png)

![alt text](image-1.png)

