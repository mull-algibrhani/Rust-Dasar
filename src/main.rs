// Main Function adalah gerbang utama dari program Rust. Ini adalah titik masuk di mana eksekusi program dimulai.
fn main() {
    println!("Hello, world!");
}

// PEMBAHASAN VARIABLE, STATIC TYPING, DAN SHADOWING

#[test]
fn hello_world() {
    let name = "Mull";
    print!("Hello, {}!", name);
    println!();
    println!("Hello, {}!", name);
}

#[test]
// Variable adalah tempat untuk menyimpan data. Dalam Rust, variabel bersifat immutable secara default, artinya nilainya tidak dapat diubah setelah ditetapkan. Namun, kita dapat membuat variabel mutable dengan menggunakan kata kunci `mut`.
fn variable() {
    let a = 10;
    println!("Nilai dari variable a adalah : {}", a);
    //a = 20; // Ini akan menghasilkan error karena variabel a bersifat immutable
}

#[test]
// Variable mutable adalah variabel yang dapat diubah nilainya setelah ditetapkan. Untuk membuat variabel mutable, kita menggunakan kata kunci `mut` sebelum nama variabel.
fn variable_mutable() {
    let mut nama = "Mull Algibrhani";
    println!("Nilai dari variable nama adalah : {}", nama);
    nama = "Mull";
    println!(
        "Nilai dari variable nama setelah mutable/diubah adalah : {}",
        nama
    );
}

#[test]
// Static typing adalah konsep di mana tipe data dari sebuah variabel ditentukan pada saat kompilasi dan tidak dapat diubah selama runtime. Rust adalah bahasa pemrograman dengan tipe statis, sehingga kita tidak dapat mengubah tipe data dari sebuah variabel setelah ditetapkan.
fn static_typing() {
    let mut usia = "32";
    println!("Usia saya adalah : {}", usia);
    //usia = 32; // Ini akan menghasilkan error karena Rust adalah bahasa pemrograman dengan tipe statis, sehingga kita tidak dapat mengubah tipe data dari sebuah variabel setelah ditetapkan.
    usia = "33"; // Ini diperbolehkan karena tipe data dari variabel usia tetap string
    println!("Usia saya adalah : {}", usia);
}

#[test]
// Shadowing adalah konsep di mana kita dapat mendeklarasikan variabel baru dengan nama yang sama dengan variabel sebelumnya, sehingga variabel baru akan "menimpa" variabel sebelumnya.
fn shadowing() {
    let umur = "32";
    println!("Umur saya adalah : {}", umur);
    let umur = 35; // Ini diperbolehkan karena kita mendeklarasikan variabel baru dengan nama yang sama dengan variabel sebelumnya
    println!("Umur saya adalah : {}", umur);
}

// PEMBAHASAN TIPE DATA
// Type data pada rust dibagi menjadi dua type data secara garis besar yaitu type data scalar dan type data compound. Type data scalar adalah tipe data yang hanya memiliki satu nilai, sedangkan type data compound adalah tipe data yang dapat menyimpan beberapa nilai seperti type data tuple dan array.

//PEMBAHASAN TIPE DATA SCALAR
#[test]
fn type_data_scalar() {
    // Type data scalar pada rust dibagi menjadi 4 type data yaitu integer, floating-point/bilangan desimal, boolean, dan character.
    // Type data integer adalah tipe data yang digunakan untuk menyimpan bilangan bulat. Tipe data integer pada rust dibagi menjadi beberapa tipe data yaitu i8, i16, i32, i64, i128, u8, u16, u32, u64, u128, isize, dan usize. Tipe data integer yang diawali dengan huruf 'i' adalah tipe data integer yang dapat menyimpan bilangan bulat negatif dan positif, sedangkan tipe data integer yang diawali dengan huruf 'u' adalah tipe data integer yang hanya dapat menyimpan bilangan bulat positif. Tipe data isize dan usize adalah tipe data integer yang ukurannya tergantung pada arsitektur komputer yang digunakan.
    let a: i32 = 10; // Tipe data integer i32
    let b: u32 = 20; // Tipe data integer u32
    let c: isize = 30; // Tipe data integer isize
    let d: usize = 40; // Tipe data integer usize
    println!("Nilai dari variable a i32 adalah : {}", a);
    println!("Nilai dari variable b u32 adalah : {}", b);
    println!("Nilai dari variable c isize adalah : {}", c);
    println!("Nilai dari variable d usize adalah : {}", d);
    let nilai: f64 = 30.5; // Tipe data floating-point 64-bit
    println!("Nilai dari variable nilai f64 adalah : {}", nilai);
    let benar: bool = true; // Tipe data boolean
    println!("Nilai dari variable benar bool adalah : {}", benar);
    let karakter: char = 'A'; // Tipe data character hanya dapat menyimpan satu karakter. Tipe data character pada rust menggunakan tanda petik tunggal ('') dan dapat menyimpan karakter unicode.
    let karakter2: char = '😊'; // Tipe data character dapat menyimpan karakter unicode
    println!("Nilai dari variable karakter char adalah : {}", karakter);
    println!("Nilai dari variable karakter2 char adalah : {}", karakter2);
    //let karakter3: char = 'mull all'; // Ini akan menghasilkan error karena tipe data character hanya dapat menyimpan satu karakter. Tipe data character pada rust menggunakan tanda petik tunggal ('') dan dapat menyimpan karakter unicode.
}
