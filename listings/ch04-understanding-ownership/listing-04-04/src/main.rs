fn main() {
    let s1 = gives_ownership();        // gives_ownership chuyển giá trị trả về
                                       // vào s1

    let s2 = String::from("hello");    // s2 đi vào phạm vi

    let s3 = takes_and_gives_back(s2); // s2 được chuyển vào
                                       // takes_and_gives_back, hàm này cũng
                                       // chuyển giá trị trả về vào s3
} // Ở đây, s3 rời khỏi phạm vi và bị hủy. s2 đã được chuyển đi nên không có gì
  // xảy ra. s1 rời khỏi phạm vi và bị hủy.

fn gives_ownership() -> String {       // gives_ownership sẽ chuyển
                                       // giá trị trả về vào hàm
                                       // gọi nó

    let some_string = String::from("yours"); // some_string đi vào phạm vi

    some_string                        // some_string được trả về và
                                       // chuyển ra hàm
                                       // gọi nó
}

// Hàm này nhận một String và trả về một String.
fn takes_and_gives_back(a_string: String) -> String {
    // a_string đi vào
    // phạm vi

    a_string  // a_string được trả về và chuyển ra hàm gọi nó
}
