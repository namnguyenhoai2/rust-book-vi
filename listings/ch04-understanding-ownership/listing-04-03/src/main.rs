fn main() {
    let s = String::from("hello");  // s đi vào phạm vi

    takes_ownership(s);             // giá trị của s được chuyển vào hàm...
                                    // ... nên không còn hợp lệ ở đây

    let x = 5;                      // x đi vào phạm vi

    makes_copy(x);                  // Vì i32 triển khai trait Copy,
                                    // x KHÔNG được chuyển vào hàm,
                                    // nên ta có thể dùng x sau đó.

} // Ở đây, x rời khỏi phạm vi, sau đó đến s. Tuy nhiên, vì giá trị của s đã được chuyển đi,
  // nên không có điều gì đặc biệt xảy ra.

fn takes_ownership(some_string: String) { // some_string đi vào phạm vi
    println!("{some_string}");
} // Ở đây, some_string rời khỏi phạm vi và `drop` được gọi. Bộ nhớ nền
  // được giải phóng.

fn makes_copy(some_integer: i32) { // some_integer đi vào phạm vi
    println!("{some_integer}");
} // Ở đây, some_integer rời khỏi phạm vi. Không có điều gì đặc biệt xảy ra.
