fn main() {
    // ANCHOR: here
    {
        let s = String::from("hello"); // s hợp lệ kể từ thời điểm này

        // thực hiện các thao tác với s
    }                                  // phạm vi này đã kết thúc, và s không còn
                                       // hợp lệ
    // ANCHOR_END: here
}
