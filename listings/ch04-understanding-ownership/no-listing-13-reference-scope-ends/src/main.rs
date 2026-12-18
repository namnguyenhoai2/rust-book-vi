fn main() {
    // ANCHOR: here
    let mut s = String::from("hello");

    let r1 = &s; // không vấn đề gì
    let r2 = &s; // không vấn đề gì
    println!("{r1} and {r2}");
    // Các biến r1 và r2 sẽ không được sử dụng sau thời điểm này.

    let r3 = &mut s; // không vấn đề gì
    println!("{r3}");
    // ANCHOR_END: here
}
