## Tùy chỉnh bản build bằng release profile

Trong Rust, _release profile_ là các profile được xác định trước và có thể tùy chỉnh, với các cấu hình khác nhau cho phép lập trình viên kiểm soát tốt hơn nhiều tùy chọn biên dịch mã. Mỗi profile được cấu hình độc lập với các profile khác.

Cargo có hai profile chính: profile `dev` mà Cargo sử dụng khi bạn chạy `cargo
build`, and the `release` profile Cargo uses when you run `cargo build
--release`. The `dev` profile được xác định với các giá trị mặc định phù hợp cho quá trình phát triển, còn profile `release` có các giá trị mặc định phù hợp cho các bản build phát hành.

Có thể bạn đã thấy tên các profile này trong kết quả build:

<!-- manual-regeneration
ở bất kỳ đâu, hãy chạy:
cargo build
cargo build --release
và đảm bảo kết quả bên dưới chính xác
-->

```console
$ cargo build
    Finished `dev` profile [unoptimized + debuginfo] target(s) in 0.00s
$ cargo build --release
    Finished `release` profile [optimized] target(s) in 0.32s
```

`dev` và `release` là hai profile khác nhau mà compiler sử dụng.

Cargo có các thiết lập mặc định cho từng profile, áp dụng khi bạn chưa thêm rõ ràng bất kỳ phần `[profile.*]` nào vào tệp _Cargo.toml_ của dự án. Bằng cách thêm các phần `[profile.*]` cho bất kỳ profile nào bạn muốn tùy chỉnh, bạn có thể ghi đè một phần bất kỳ trong các thiết lập mặc định. Ví dụ, sau đây là các giá trị mặc định của thiết lập `opt-level` cho profile `dev` và `release`:

<span class="filename">Tên tệp: Cargo.toml</span>

```toml
[profile.dev]
opt-level = 0

[profile.release]
opt-level = 3
```

Thiết lập `opt-level` kiểm soát số lượng tối ưu hóa mà Rust áp dụng cho mã của bạn, trong khoảng từ 0 đến 3. Áp dụng nhiều tối ưu hóa hơn sẽ làm tăng thời gian biên dịch. Vì vậy, nếu đang phát triển và thường xuyên biên dịch mã, bạn nên dùng ít tối ưu hóa hơn để biên dịch nhanh hơn, dù mã tạo ra sẽ chạy chậm hơn. Do đó, giá trị mặc định của `opt-level` cho `dev` là `0`. Khi sẵn sàng phát hành mã, bạn nên dành nhiều thời gian hơn cho việc biên dịch. Bạn chỉ biên dịch ở chế độ phát hành một lần, nhưng sẽ chạy chương trình đã biên dịch nhiều lần, vì vậy chế độ phát hành đánh đổi thời gian biên dịch lâu hơn để có mã chạy nhanh hơn. Đó là lý do giá trị mặc định của `opt-level` cho profile `release` là `3`.

Bạn có thể ghi đè một thiết lập mặc định bằng cách thêm giá trị khác cho thiết lập đó vào _Cargo.toml_. Ví dụ, nếu muốn dùng mức tối ưu hóa 1 trong profile phát triển, chúng ta có thể thêm hai dòng sau vào tệp _Cargo.toml_ của dự án:

<span class="filename">Tên tệp: Cargo.toml</span>

```toml
[profile.dev]
opt-level = 1
```

Đoạn mã này ghi đè thiết lập mặc định `0`. Giờ đây, khi chạy `cargo build`, Cargo sẽ dùng các giá trị mặc định của profile `dev` cùng với tùy chỉnh `opt-level` của chúng ta. Vì đặt `opt-level` thành `1`, Cargo sẽ áp dụng nhiều tối ưu hóa hơn so với mặc định, nhưng không nhiều bằng khi build ở chế độ phát hành.

Để xem danh sách đầy đủ các tùy chọn cấu hình và giá trị mặc định cho từng profile, hãy xem [tài liệu của Cargo](https://doc.rust-lang.org/cargo/reference/profiles.html).