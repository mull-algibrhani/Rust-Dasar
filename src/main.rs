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

#[test]
fn test_type_data_scalar() {
    println!("-- Tipe Data Scalar Tuple --");
    let tuple: (i32, f64, u8) = (500, 6.4, 1); // Tipe data tuple adalah tipe data compound yang dapat menyimpan beberapa nilai dengan tipe data yang berbeda. Tipe data tuple pada rust menggunakan tanda kurung () dan setiap nilai dipisahkan dengan tanda koma (,).
    let (x, y, z) = tuple; // Destructuring tuple
    println!("Nilai dari variable x adalah : {}", x);
    println!("Nilai dari variable y adalah : {}", y);
    println!("Nilai dari variable z adalah : {}", z);
    println!();
    println!("-- Tipe Data Scalar Array --");
    let array: [i32; 5] = [1, 2, 3, 4, 5]; // Tipe data array adalah tipe data compound yang dapat menyimpan beberapa nilai dengan tipe data yang sama. Tipe data array pada rust menggunakan tanda kurung [] dan setiap nilai dipisahkan dengan tanda koma (,). Tipe data array juga memiliki ukuran tetap.
    println!("Nilai dari variable array adalah : {:?}", array); // Menampilkan nilai dari array dengan format debug
    println!("Panjang dari variable array adalah : {}", array.len()); // Panjang dari array
    println!("Nilai dari variable array index ke-0 adalah : {}", array[0]); // Mengakses nilai dari array dengan index
    println!("Nilai dari variable array index ke-1 adalah : {}", array[1]); // Mengakses nilai dari array dengan index
    println!("Nilai dari variable array index ke-2 adalah : {}", array[2]); // Mengakses nilai dari array dengan index
    println!("Nilai dari variable array index ke-3 adalah : {}", array[3]); // Mengakses nilai dari array dengan index
    println!("Nilai dari variable array index ke-4 adalah : {}", array[4]); // Mengakses nilai dari array dengan index
}

//EXPLISIT DAN IMPLISIT TIPE DATA
#[test]
fn explicit_type_data() {
    // Tipe data pada rust dapat ditentukan secara eksplisit dengan menambahkan tipe data setelah nama variabel dengan menggunakan tanda titik dua (:). Namun, jika kita tidak menentukan tipe data secara eksplisit, rust akan mencoba untuk menebak tipe data dari nilai yang diberikan.
    let a: i32 = 10; // Tipe data integer i32
    let b: f64 = 20.5; // Tipe data floating-point 64-bit
    let c: bool = true; // Tipe data boolean
    let d: char = 'A'; // Tipe data character
    println!("Nilai dari variable explicit a i32 adalah : {}", a);
    println!("Nilai dari variable explicit b f64 adalah : {}", b);
    println!("Nilai dari variable explicit c bool adalah : {}", c);
    println!("Nilai dari variable explicit d char adalah : {}", d);
}

#[test]
fn implicit_type_data() {
    // Tipe data pada rust dapat ditentukan secara implisit dengan tidak menambahkan tipe data setelah nama variabel. Rust akan mencoba untuk menebak tipe data dari nilai yang diberikan.
    let a = 10; // Tipe data integer i32
    let b = 20.5; // Tipe data floating-point 64-bit
    let c = true; // Tipe data boolean
    let d = 'A'; // Tipe data character
    println!("Nilai dari variable implicit a i32 adalah : {}", a);
    println!("Nilai dari variable implicit b f64 adalah : {}", b);
    println!("Nilai dari variable implicit c bool adalah : {}", c);
    println!("Nilai dari variable implicit d char adalah : {}", d);
}

// TYPE DATA INTEGER
#[test]
fn type_data_integer() {
    // Tipe data integer pada rust dibagi menjadi beberapa tipe data yaitu i8, i16, i32, i64, i128, u8, u16, u32, u64, u128, isize, dan usize. Tipe data integer yang diawali dengan huruf 'i' adalah tipe data integer yang dapat menyimpan bilangan bulat negatif dan positif, sedangkan tipe data integer yang diawali dengan huruf 'u' adalah tipe data integer yang hanya dapat menyimpan bilangan bulat positif. Tipe data isize dan usize adalah tipe data integer yang ukurannya tergantung pada arsitektur komputer yang digunakan.
    let a: i8 = 127; // Tipe data integer i8
    let b: i16 = 32767; // Tipe data integer i16
    let c: i32 = 2147483647; // Tipe data integer i32
    let d: i64 = 9223372036854775807; // Tipe data integer i64
    let e: i128 = 170141183460469231731687303715884105727; // Tipe data integer i128
    let f: u8 = 255; // Tipe data integer u8
    let g: u16 = 65535; // Tipe data integer u16
    let h: u32 = 4294967295; // Tipe data integer u32
    let i: u64 = 18446744073709551615; // Tipe data integer u64
    let j: u128 = 340282366920938463463374607431768211455; // Tipe data integer u128
    let k: isize = 9223372036854775807; // Tipe data integer isize
    let l: usize = 18446744073709551615; // Tipe data integer usize adalah tipe data integer yang ukurannya tergantung pada arsitektur komputer yang digunakan. Pada arsitektur 64-bit, isize dan usize memiliki ukuran 64-bit, sedangkan pada arsitektur 32-bit, isize dan usize memiliki ukuran 32-bit.
    println!("Nilai dari variable a i8 adalah : {}", a);
    println!("Nilai dari variable b i16 adalah : {}", b);
    println!("Nilai dari variable c i32 adalah : {}", c);
    println!("Nilai dari variable d i64 adalah : {}", d);
    println!("Nilai dari variable e i128 adalah : {}", e);
    println!("Nilai dari variable f u8 adalah : {}", f);
    println!("Nilai dari variable g u16 adalah : {}", g);
    println!("Nilai dari variable h u32 adalah : {}", h);
    println!("Nilai dari variable i u64 adalah : {}", i);
    println!("Nilai dari variable j u128 adalah : {}", j);
    println!("Nilai dari variable k isize adalah : {}", k);
    println!("Nilai dari variable l usize adalah : {}", l);
}

// TYPE DATA FLOATING-POINT
#[test]
fn type_data_floating_point() {
    // Tipe data floating-point pada rust dibagi menjadi dua tipe data yaitu f32 dan f64. Tipe data floating-point f32 adalah tipe data floating-point 32-bit, sedangkan tipe data floating-point f64 adalah tipe data floating-point 64-bit. Tipe data floating-point pada rust menggunakan tanda titik (.) untuk memisahkan bilangan bulat dan bilangan desimal.
    let a: f32 = 3.14; // Tipe data floating-point 32-bit
    let b: f64 = 3.141592653589793; // Tipe data floating-point 64-bit
    println!("Nilai dari variable a f32 adalah : {}", a);
    println!("Nilai dari variable b f64 adalah : {}", b);
}

#[test]
fn type_number_default() {
    // Tipe data number default pada rust adalah tipe data integer i32 dan tipe data floating-point f64. Jika kita tidak menentukan tipe data secara eksplisit, rust akan menggunakan tipe data default ini.
    let a = 10; // Tipe data integer i32
    let b = 3.14; // Tipe data floating-point f64
    println!("Nilai dari variable a default i32 adalah : {}", a);
    println!("Nilai dari variable b default f64 adalah : {}", b);
}

#[test]
fn konversi_type_data_number() {
    // Konversi tipe data number pada rust dapat dilakukan dengan menggunakan metode `as`. Namun, perlu diingat bahwa konversi tipe data number dapat menyebabkan kehilangan data jika nilai yang dikonversi tidak dapat ditampung oleh tipe data yang dituju.
    let a: i32 = 10; // Tipe data integer i32
    let b: f64 = a as f64; // Konversi tipe data integer i32 ke tipe data floating-point f64
    println!("Nilai dari variable a i32 adalah : {}", a);
    println!(
        "Nilai dari variable b f64 setelah konversi dari a i32 adalah : {}",
        b
    );
    println!();

    let c: i32 = 2147483647; // Tipe data integer i32
    let d: i8 = c as i8; // Konversi tipe data integer i32 ke tipe data integer i8. Ini akan menyebabkan integer overflow atau kehilangan data karena nilai dari c tidak dapat ditampung oleh tipe data i8 yang hanya dapat menyimpan nilai dari -128 hingga 127.
    println!("Nilai dari variable c i32 adalah : {}", c);
    println!(
        "Nilai dari variable d i8 setelah konversi dari c i32 adalah : {}",
        d
    );
}
