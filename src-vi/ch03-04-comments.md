## Chú thích

Tất cả lập trình viên đều cố gắng viết code sao cho dễ hiểu, nhưng đôi khi cần giải thích thêm. Trong những trường hợp này, lập trình viên thêm _chú thích_ vào mã nguồn. Trình biên dịch sẽ bỏ qua các chú thích này, nhưng chúng có thể hữu ích cho người đọc mã nguồn.

Sau đây là một chú thích đơn giản:

```rust
// xin chào, thế giới
```

Trong Rust, cách viết chú thích phổ biến là bắt đầu chú thích bằng hai dấu gạch chéo, rồi viết tiếp cho đến hết dòng. Với chú thích dài hơn một dòng, bạn cần thêm `//` vào mỗi dòng, như sau:

```rust
// Vậy là chúng ta đang làm một việc phức tạp, đủ dài để cần
// nhiều dòng chú thích mới giải thích được! Phù! Hy vọng chú thích này sẽ
// giải thích được chuyện gì đang diễn ra.
```

Chú thích cũng có thể được đặt ở cuối dòng chứa code:

<span class="filename">Filename: src/main.rs</span>

```rust
{{#rustdoc_include ../listings/ch03-common-programming-concepts/no-listing-24-comments-end-of-line/src/main.rs}}
```

Tuy nhiên, bạn sẽ thường thấy chúng được viết theo định dạng này hơn, với chú thích nằm trên một dòng riêng, phía trên đoạn code mà nó chú thích:

<span class="filename">Filename: src/main.rs</span>

```rust
{{#rustdoc_include ../listings/ch03-common-programming-concepts/no-listing-25-comments-above-line/src/main.rs}}
```

Rust còn có một loại chú thích khác, gọi là chú thích tài liệu. Chúng ta sẽ thảo luận về loại chú thích này trong phần [“Xuất bản một crate lên Crates.io”][publishing]<!-- ignore --> ở Chương 14.

[publishing]: ch14-02-publishing-to-crates-io.html