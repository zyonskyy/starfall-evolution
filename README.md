# STARFALL: EVOLUTION

Auto-shooter survival bertema galaksi, terinspirasi **Drifter Star: Evolution** (evolusi asteroid -> planet -> bintang -> lubang hitam) dan **Magic Survival** (serangan otomatis, level-up, pilih mutasi). Dibuat dengan **Rust + macroquad**, tanpa asset gambar/audio eksternal: semua visual dan suara diproses secara prosedural.

## Fitur

- **Evolusi celestial**: Asteroid -> Bulan -> Planet -> Bintang -> Raksasa -> Lubang Hitam.
- **3 jalur evolusi**: CRYO (armor + slow), BIO (regen + lifesteal), WAR (damage + crit).
- **7 senjata auto-attack**: Pulsa Quasar, Halo Orbit, Nova, Busur Nebula, Rudal Komet, Aura Fros, Singularitas.
- **Evolusi senjata** saat level 5 + stage Bintang.
- **Level-up**: pilih 1 dari 3 mutasi (senjata baru, upgrade, passive, mastery, heal).
- **Galaksi prosedural**: spiral arms, nebula tekstur fractal, bintang berkelap-kelip, planet dengan ring.
- **Bos setiap 2 menit** + elite + splitter + shooter.
- **Kontrol desktop & Android**: WASD/geser, dash, tap kartu.
- **Ringan**: entity cap, collision sederhana, tidak ada file asset, satu dependency (`macroquad`).

## Menjalankan (desktop)

```bash
cd starfall-evolution
cargo run --release
```

Butuh Rust stable. Build pertama akan mengunduh `macroquad`. Perintah ini untuk
PC/laptop (Linux, Windows, macOS); di Termux lihat catatan di bawah.

Status pengembangan: `cargo check`, `cargo clippy --all-targets`, dan 6 unit test
lolos tanpa warning dengan Rust 1.100 dan macroquad 0.4.16. Proyek tidak memakai
file gambar/audio sama sekali.

```bash
cargo test          # uji ambang evolusi, cooldown, RNG
cargo clippy --all-targets
```

> Catatan Termux: build di Termux menghasilkan executable **Android**. `cargo run`
> dari shell Termux akan langsung keluar (exit 0) tanpa jendela karena macroquad
> memakai backend NativeActivity, bukan X11. Untuk memainkan di Android, build
> APK (lihat bawah) lalu instal. Untuk menjalankan di Termux:X11, kompilasi di
> proot-distro Linux dengan target Linux, bukan target Android.

## Tips bermain

- Jangan berhenti bergerak: kontak musuh memberi damage, dash memberi
  invulnerability singkat.
- Ambil mote emas (mass) sebanyak mungkin; stage naik saat ambang massa
  tercapai, bukan saat level naik.
- Di stage **Bulan** kamu memilih jalur. Pilih sesuai senjata yang sudah kamu
  punya: CRYO cocok untuk bertahan, WAR untuk damage, BIO untuk sustain.
- Simpan evolusi senjata untuk stage **Bintang**: senjata level 5 bisa menjadi
  bentuk ultimate dengan damage/area jauh lebih besar.
- Boss muncul tiap 2 menit dan memanggil swarm; fokus menghindar dulu, lalu
  balas saat cooldown serangan boss selesai.

## Build APK (langsung di Termux)

APK **arm64-v8a** sudah tersedia di `starfall-evolution.apk` (sekitar 450 KB)
dan bisa langsung diinstal dengan `termux-open starfall-evolution.apk`.

Untuk membangun ulang tanpa Android Studio/NDK:

```bash
pkg install rust aapt2 d8 apksigner openjdk-21 zip unzip
mkdir -p ~/android-platform
# unduh platform-35_r02.zip dari dl.google.com/android/repository,
# ekstrak android-35/android.jar ke ~/android-platform/android.jar
scripts/build-apk.sh
termux-open starfall-evolution.apk
```

Skrip membangun `libstarfall_evolution.so` sebagai cdylib, mengompilasi wrapper
Java miniquad, lalu memaket dan menandatangani APK dengan debug keystore.
`android.jar` hanya dipakai saat kompilasi dan tidak ikut ke APK. Target:
minSdk 24, targetSdk 35, arsitektur arm64-v8a.

## Kontrol

| Aksi | Desktop | Android |
| --- | --- | --- |
| Bergerak | WASD / panah | Geser jari |
| Dash | Space / Shift | Tap tombol DASH |
| Pause | Esc / P | Tap tombol pause |
| Pilih kartu | Klik / 1-2-3 | Tap kartu |
| Serang | Otomatis | Otomatis |

## Loop gameplay

1. Kumpulkan **mass** dari musuh dan mote emas untuk naik stage evolusi.
2. Kumpulkan **XP** biru untuk level-up dan pilih mutasi.
3. Di stage **Bulan**, pilih jalur evolusi.
4. Di stage **Bintang**, senjata level 5 bisa dievolusikan.
5. Capai **Lubang Hitam** untuk menang. Kalau hull habis, run berakhir.

## Struktur

```
src/
  main.rs        loop utama + konfigurasi window
  game.rs        simulasi, entity, evolusi, upgrade
  render.rs      render world (shape-based)
  ui.rs          HUD, menu, kartu evolusi, layout sentuh
  background.rs  galaksi, nebula, bintang, planet
  audio.rs       sintesis SFX + musik ambient (WAV in-memory)
  rng.rs         PRNG xorshift tanpa dependency
```

## Tuning cepat

- Threshold evolusi: `Stage::threshold()` di `src/game.rs`.
- Stat musuh & spawn: `spawn_enemy()` / `update_spawning()`.
- Damage/cooldown senjata: `fire_*()` dan `weapon_cooldown()`.
- Warna & bentuk player per stage: `render.rs` (`draw_asteroid`, `draw_moon`, dst).
- Jumlah entity maksimum: konstanta `*_CAP` di awal `game.rs`.

## Lisensi

MIT. Terinspirasi oleh Drifter Star: Evolution dan Magic Survival, tetapi tidak
menggunakan asset atau kode dari game tersebut.
