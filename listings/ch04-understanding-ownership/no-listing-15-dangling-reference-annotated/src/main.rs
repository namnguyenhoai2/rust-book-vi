fn main() {
    let reference_to_nothing = dangle();
}

// ANCHOR: here
fn dangle() -> &String { // dangle trả về một tham chiếu đến String

    let s = String::from("hello"); // s là một String mới

    &s // ta trả về một tham chiếu đến String s
} // Ở đây, s rời khỏi phạm vi và bị hủy, nên vùng nhớ của nó được giải phóng.
  // Nguy hiểm!
  // ANCHOR_END: here
