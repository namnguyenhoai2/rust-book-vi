fn main() {
    // ANCHOR: here
    let mut s = String::from("hello");

    {
        let r1 = &mut s;
    } // r1 rời khỏi phạm vi tại đây, nên ta có thể tạo tham chiếu mới mà không gặp vấn đề gì.

    let r2 = &mut s;
    // ANCHOR_END: here
}
