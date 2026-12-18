// ANCHOR: here
fn first_word(s: &str) -> &str {
    // ANCHOR_END: here
    let bytes = s.as_bytes();

    for (i, &item) in bytes.iter().enumerate() {
        if item == b' ' {
            return &s[0..i];
        }
    }

    &s[..]
}

// ANCHOR: usage
fn main() {
    let my_string = String::from("hello world");

    // `first_word` hoạt động với lát cắt của `String`, dù là một phần hay toàn bộ.
    let word = first_word(&my_string[0..6]);
    let word = first_word(&my_string[..]);
    // `first_word` cũng hoạt động với tham chiếu đến `String`, tương đương
    // với lát cắt toàn bộ `String`.
    let word = first_word(&my_string);

    let my_string_literal = "hello world";

    // `first_word` hoạt động với lát cắt của chuỗi literal, dù là một phần
    // hay toàn bộ.
    let word = first_word(&my_string_literal[0..6]);
    let word = first_word(&my_string_literal[..]);

    // Vì chuỗi literal vốn đã là lát cắt chuỗi,
    // cách này cũng hoạt động mà không cần cú pháp lát cắt!
    let word = first_word(my_string_literal);
}
// ANCHOR_END: usage
