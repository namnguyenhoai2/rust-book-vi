fn main() {
    // ANCHOR: here
    {                      // s chưa hợp lệ ở đây vì nó chưa được khai báo
        let s = "hello";   // s hợp lệ kể từ thời điểm này

        // thực hiện các thao tác với s
    }                      // phạm vi này đã kết thúc, và s không còn hợp lệ
    // ANCHOR_END: here
}
