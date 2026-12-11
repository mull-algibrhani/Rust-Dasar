# Rust Dasar

Repository ini berisi latihan untuk mempelajari dasar-dasar bahasa pemrograman Rust. Contoh kode dan penjelasan berada di `src/main.rs`, dengan topik yang ditambahkan secara bertahap.

## Materi saat ini

- Fungsi `main` sebagai titik awal program
- Variabel immutable dan mutable
- Static typing
- Shadowing
- Tipe data scalar: integer, floating-point, boolean, dan character

Sebagian contoh ditulis sebagai unit test dengan atribut `#[test]` agar dapat dijalankan menggunakan Cargo.

## Persyaratan

- Rust dan Cargo: https://www.rust-lang.org/tools/install

Periksa instalasi dengan:

```bash
rustc --version
cargo --version
```

## Menjalankan program

Dari direktori repo, jalankan:

```bash
cargo run
```

Program saat ini menampilkan:

```text
Hello, world!
```

## Menjalankan contoh dan test

```bash
cargo test
```

Untuk melihat output dari `println!` dan `print!` di dalam test:

```bash
cargo test -- --show-output
```

## Struktur proyek

```text
rust-dasar/
|-- src/
|   `-- main.rs   # Program utama dan contoh pembelajaran
|-- Cargo.toml    # Metadata paket dan konfigurasi Cargo
`-- README.md
```

## Menambahkan materi

Tambahkan contoh beserta penjelasannya di `src/main.rs`. Contoh yang ingin dijalankan sebagai test dapat dibuat menjadi fungsi dan diberi atribut `#[test]`.