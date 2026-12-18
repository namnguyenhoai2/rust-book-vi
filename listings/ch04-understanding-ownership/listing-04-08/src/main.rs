fn first_word(s: &String) -> usize {
    let bytes = s.as_bytes();

    for (i, &item) in bytes.iter().enumerate() {
        if item == b' ' {
            return i;
        }
    }

    s.len()
}

// ANCHOR: here
fn main() {
    let mut s = String::from("hello world");

    let word = first_word(&s); // word sẽ nhận giá trị 5

    s.clear(); // thao tác này làm rỗng String, khiến nó bằng ""

    // word vẫn có giá trị 5 ở đây, nhưng s không còn nội dung nào để ta có thể
    // sử dụng hợp lý giá trị 5, vì vậy word giờ hoàn toàn không còn hợp lệ!
}
// ANCHOR_END: here
