fn main() {
    let s1 = String::from("hello");

    let len = calculate_length(&s1);

    println!("The length of '{s1}' is {len}.");
}

// ANCHOR: here
fn calculate_length(s: &String) -> usize { // s là một tham chiếu đến String
    s.len()
} // Ở đây, s rời khỏi phạm vi. Nhưng vì s không sở hữu giá trị mà nó
  // tham chiếu đến, String không bị hủy.
// ANCHOR_END: here
