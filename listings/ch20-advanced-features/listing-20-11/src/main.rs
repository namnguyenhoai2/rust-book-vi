static mut COUNTER: u32 = 0;

/// AN TOÀN: Gọi hàm này đồng thời từ nhiều luồng sẽ dẫn đến hành vi không xác định,
/// vì vậy bạn *phải* đảm bảo rằng mỗi lần chỉ gọi hàm này từ một luồng.
unsafe fn add_to_count(inc: u32) {
    unsafe {
        COUNTER += inc;
    }
}

fn main() {
    unsafe {
        // AN TOÀN: Hàm này chỉ được gọi từ một luồng trong `main`.
        add_to_count(3);
        println!("COUNTER: {}", *(&raw const COUNTER));
    }
}
