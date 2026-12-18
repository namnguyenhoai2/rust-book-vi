# Enum và pattern matching

Trong chương này, chúng ta sẽ tìm hiểu về các kiểu liệt kê, còn gọi là _enum_.
Enum cho phép bạn định nghĩa một kiểu bằng cách liệt kê các biến thể có thể có của kiểu đó. Trước tiên,
chúng ta sẽ định nghĩa và sử dụng một enum để minh họa cách enum có thể mã hóa ý nghĩa cùng với
dữ liệu. Tiếp theo, chúng ta sẽ khám phá một enum đặc biệt hữu ích có tên là `Option`, thể hiện
rằng một giá trị có thể là một thứ gì đó hoặc không có gì cả. Sau đó, chúng ta sẽ tìm hiểu cách
pattern matching trong biểu thức `match` giúp dễ dàng chạy các đoạn mã khác nhau
cho những giá trị enum khác nhau. Cuối cùng, chúng ta sẽ tìm hiểu cách cấu trúc `if let`
là một cách viết tiện lợi và súc tích khác để xử lý enum trong
mã của bạn.