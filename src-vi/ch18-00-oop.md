# Các tính năng của lập trình hướng đối tượng

<!-- Old headings. Do not remove or links may break. -->

<a id="object-oriented-programming-features-of-rust"></a>

Lập trình hướng đối tượng (OOP) là một cách mô hình hóa chương trình. Các đối tượng với tư cách là một khái niệm lập trình được giới thiệu trong ngôn ngữ lập trình Simula vào những năm 1960. Các đối tượng đó đã ảnh hưởng đến kiến trúc lập trình của Alan Kay, trong đó các đối tượng gửi thông điệp cho nhau. Để mô tả kiến trúc này, ông đã đặt ra thuật ngữ _lập trình hướng đối tượng_ vào năm 1967. Có nhiều định nghĩa khác nhau về OOP, và theo một số định nghĩa, Rust là ngôn ngữ hướng đối tượng, nhưng theo những định nghĩa khác thì không. Trong chương này, chúng ta sẽ tìm hiểu một số đặc điểm thường được xem là hướng đối tượng và cách những đặc điểm đó được thể hiện theo phong cách Rust chuẩn. Sau đó, chúng ta sẽ hướng dẫn bạn cách triển khai một mẫu thiết kế hướng đối tượng trong Rust và thảo luận về những đánh đổi khi làm như vậy so với việc triển khai giải pháp bằng một số thế mạnh của Rust.