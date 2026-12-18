fn main() {
    // ANCHOR: here
    let mut s = String::from("hello");

    s.push_str(", world!"); // push_str() nối thêm một chuỗi literal vào String

    println!("{s}"); // lệnh này sẽ in ra `hello, world!`
    // ANCHOR_END: here
}
