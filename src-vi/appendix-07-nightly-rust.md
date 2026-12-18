## Phụ lục G - Rust được tạo ra như thế nào và “Rust Nightly”

Phụ lục này nói về cách Rust được tạo ra và điều đó ảnh hưởng đến bạn với tư cách là nhà phát triển Rust như thế nào.

### Ổn định mà không trì trệ

Là một ngôn ngữ, Rust rất coi trọng tính ổn định của mã nguồn. Chúng tôi muốn Rust là một nền tảng vững chắc để bạn xây dựng dựa trên đó; nếu mọi thứ liên tục thay đổi thì điều đó sẽ không thể thực hiện được. Đồng thời, nếu không thể thử nghiệm các tính năng mới, chúng ta có thể sẽ không phát hiện ra những lỗi quan trọng cho đến sau khi phát hành, khi đã không thể thay đổi mọi thứ nữa.

Giải pháp của chúng tôi cho vấn đề này được gọi là “ổn định mà không trì trệ”, với nguyên tắc chỉ đạo như sau: bạn không bao giờ phải lo sợ khi nâng cấp lên phiên bản Rust stable mới. Mỗi lần nâng cấp đều không gây phiền toái, đồng thời mang đến cho bạn các tính năng mới, ít lỗi hơn và thời gian biên dịch nhanh hơn.

### Xình xịch, xình xịch! Kênh phát hành và những chuyến tàu

Quá trình phát triển Rust vận hành theo _lịch trình tàu_. Nghĩa là mọi hoạt động phát triển đều diễn ra trong nhánh chính của repository Rust. Các bản phát hành tuân theo mô hình tàu phát hành phần mềm, vốn được Cisco IOS và các dự án phần mềm khác sử dụng. Rust có ba _kênh phát hành_:

- Nightly
- Beta
- Stable

Phần lớn nhà phát triển Rust chủ yếu dùng kênh stable, nhưng những ai muốn thử các tính năng mới đang trong giai đoạn thử nghiệm có thể dùng nightly hoặc beta.

Sau đây là ví dụ về cách quy trình phát triển và phát hành hoạt động: giả sử nhóm Rust đang làm việc để phát hành Rust 1.5. Bản phát hành đó diễn ra vào tháng 12 năm 2015, nhưng sẽ giúp chúng ta có các số phiên bản thực tế. Một tính năng mới được thêm vào Rust: một commit mới được đưa vào nhánh chính. Mỗi đêm, một phiên bản nightly mới của Rust được tạo ra. Ngày nào cũng là ngày phát hành, và các bản phát hành này được hệ thống phát hành của chúng tôi tự động tạo ra. Vì vậy, theo thời gian, mỗi đêm các bản phát hành sẽ trông như thế này:

```text
nightly: * - - * - - *
```

Cứ sáu tuần một lần, đã đến lúc chuẩn bị một bản phát hành mới! Nhánh `beta` của
repository Rust được tách ra từ nhánh chính dùng cho nightly. Lúc này, có hai bản phát hành:

```text
nightly: * - - * - - *
                     |
beta:                *
```

Phần lớn người dùng Rust không chủ động dùng các bản phát hành beta, nhưng kiểm thử với beta trong hệ thống CI của họ để giúp Rust phát hiện các lỗi hồi quy có thể xảy ra. Trong thời gian đó, mỗi đêm vẫn có một bản phát hành nightly:

```text
nightly: * - - * - - * - - * - - *
                     |
beta:                *
```

Giả sử phát hiện được một lỗi hồi quy. Thật may là chúng ta đã có thời gian kiểm thử bản beta trước khi lỗi hồi quy lọt vào bản stable! Bản sửa lỗi được áp dụng vào nhánh chính để sửa nightly, sau đó được backport vào nhánh `beta`, rồi một bản beta mới được phát hành:

```text
nightly: * - - * - - * - - * - - * - - *
                     |
beta:                * - - - - - - - - *
```

Sáu tuần sau khi bản beta đầu tiên được tạo, đã đến lúc phát hành bản stable! Nhánh `stable` được tạo từ nhánh `beta`:

```text
nightly: * - - * - - * - - * - - * - - * - * - *
                     |
beta:                * - - - - - - - - *
                                       |
stable:                                *
```

Hoan hô! Rust 1.5 đã hoàn tất! Tuy nhiên, chúng ta đã quên mất một điều: vì sáu tuần đã trôi qua, chúng ta cũng cần một bản beta mới cho phiên bản Rust _tiếp theo_, 1.6. Vì vậy, sau khi `stable` được tách ra từ `beta`, phiên bản `beta` tiếp theo lại được tách ra từ `nightly`:

```text
nightly: * - - * - - * - - * - - * - - * - * - *
                     |                         |
beta:                * - - - - - - - - *       *
                                       |
stable:                                *
```

Mô hình này được gọi là “mô hình tàu” vì cứ sáu tuần, một bản phát hành “rời nhà ga”, nhưng vẫn phải trải qua hành trình trên kênh beta trước khi đến đích là bản phát hành stable.

Rust phát hành sáu tuần một lần, đều đặn như kim đồng hồ. Nếu biết ngày của một bản phát hành Rust, bạn có thể biết ngày của bản tiếp theo: sau đó sáu tuần. Một ưu điểm của việc lên lịch phát hành sáu tuần một lần là chuyến tàu tiếp theo sẽ sớm đến. Nếu một tính năng lỡ một bản phát hành cụ thể, bạn không cần lo lắng: chỉ một thời gian ngắn sau sẽ có bản phát hành khác! Điều này giúp giảm áp lực phải đưa vào những tính năng có thể chưa hoàn thiện ngay sát hạn phát hành.

Nhờ quy trình này, bạn luôn có thể dùng thử bản dựng Rust tiếp theo và tự xác minh rằng việc nâng cấp rất dễ dàng: nếu bản beta không hoạt động như mong đợi, bạn có thể báo cho nhóm và được sửa lỗi trước khi bản stable tiếp theo ra mắt! Lỗi trong bản beta tương đối hiếm, nhưng `rustc` vẫn là phần mềm, và phần mềm thì vẫn có lỗi.

### Thời gian bảo trì

Dự án Rust hỗ trợ phiên bản stable mới nhất. Khi một phiên bản stable mới được phát hành, phiên bản cũ kết thúc vòng đời (EOL). Điều này có nghĩa là mỗi phiên bản được hỗ trợ trong sáu tuần.

### Các tính năng không ổn định

Mô hình phát hành này còn có một điểm cần lưu ý: các tính năng không ổn định. Rust sử dụng kỹ thuật gọi là “feature flags” để xác định những tính năng nào được bật trong một bản phát hành nhất định. Nếu một tính năng mới đang được tích cực phát triển, nó sẽ được đưa vào nhánh chính, và do đó có trong nightly, nhưng nằm sau một _feature flag_. Nếu bạn là người dùng và muốn thử tính năng đang trong quá trình phát triển, bạn có thể làm vậy, nhưng phải dùng bản phát hành nightly của Rust và chú thích mã nguồn bằng flag phù hợp để bật tính năng đó.

Nếu bạn dùng bản phát hành beta hoặc stable của Rust, bạn không thể dùng bất kỳ feature flag nào. Đây chính là chìa khóa giúp chúng ta có thể sử dụng các tính năng mới trong thực tế trước khi tuyên bố chúng ổn định mãi mãi. Những ai muốn tiếp cận công nghệ tiên tiến nhất có thể chọn tham gia, còn những ai muốn có trải nghiệm vững chắc có thể dùng stable và yên tâm rằng mã của họ sẽ không bị hỏng. Ổn định mà không trì trệ.

Cuốn sách này chỉ trình bày các tính năng stable, vì những tính năng đang trong quá trình phát triển vẫn còn thay đổi và chắc chắn sẽ khác giữa thời điểm viết sách này với lúc chúng được bật trong các bản dựng stable. Bạn có thể tìm tài liệu về các tính năng chỉ có trong nightly trên mạng.

### Rustup và vai trò của Rust Nightly

Rustup giúp bạn dễ dàng chuyển đổi giữa các kênh phát hành Rust khác nhau, trên phạm vi toàn cục hoặc cho từng dự án. Theo mặc định, bạn sẽ cài đặt Rust stable. Ví dụ, để cài đặt nightly:

```console
$ rustup toolchain install nightly
```

Bạn cũng có thể dùng `rustup` để xem tất cả _toolchain_ (các bản phát hành Rust và những thành phần đi kèm) đã cài đặt. Sau đây là ví dụ trên máy tính Windows của một trong các tác giả:

```powershell
> rustup toolchain list
stable-x86_64-pc-windows-msvc (default)
beta-x86_64-pc-windows-msvc
nightly-x86_64-pc-windows-msvc
```

Như bạn thấy, toolchain stable là mặc định. Phần lớn người dùng Rust thường dùng stable. Bạn có thể muốn dùng stable hầu hết thời gian, nhưng dùng nightly cho một dự án cụ thể vì quan tâm đến một tính năng tiên tiến. Để làm vậy, bạn có thể dùng `rustup override` trong thư mục dự án đó để đặt toolchain nightly làm toolchain mà `rustup` sẽ dùng khi bạn ở trong thư mục này:

```console
$ cd ~/projects/needs-nightly
$ rustup override set nightly
```

Từ giờ, mỗi khi gọi `rustc` hoặc `cargo` bên trong
_~/projects/needs-nightly_, `rustup` sẽ đảm bảo bạn đang dùng Rust nightly thay vì Rust stable mặc định. Điều này rất hữu ích khi bạn có nhiều dự án Rust!

### Quy trình RFC và các nhóm

Vậy làm thế nào để tìm hiểu về các tính năng mới này? Mô hình phát triển của Rust tuân theo _quy trình Yêu cầu Ý kiến (Request For Comments, RFC)_. Nếu muốn cải thiện Rust, bạn có thể viết một đề xuất, gọi là RFC.

Bất kỳ ai cũng có thể viết RFC để cải thiện Rust, và các đề xuất sẽ được nhóm Rust xem xét, thảo luận. Nhóm này gồm nhiều nhóm nhỏ phụ trách các chủ đề khác nhau. Có danh sách đầy đủ các nhóm [trên trang web của Rust](https://www.rust-lang.org/governance), bao gồm các nhóm phụ trách từng lĩnh vực của dự án: thiết kế ngôn ngữ, triển khai compiler, cơ sở hạ tầng, tài liệu và nhiều lĩnh vực khác. Nhóm phù hợp sẽ đọc đề xuất và các bình luận, tự viết thêm bình luận, rồi cuối cùng đạt được đồng thuận để chấp nhận hoặc từ chối tính năng.

Nếu tính năng được chấp nhận, một issue sẽ được mở trong repository Rust và có người có thể triển khai tính năng đó. Người triển khai tính năng rất có thể không phải là người đề xuất tính năng ban đầu! Khi phần triển khai sẵn sàng, nó sẽ được đưa vào nhánh chính phía sau một feature gate, như đã thảo luận trong phần [“Các tính năng không ổn định”](#unstable-features)<!-- ignore -->.

Sau một thời gian, khi các nhà phát triển Rust dùng bản nightly đã có thể thử tính năng mới, các thành viên nhóm sẽ thảo luận về tính năng đó, xem nó hoạt động ra sao trên nightly, rồi quyết định có nên đưa vào Rust stable hay không. Nếu quyết định là tiếp tục, feature gate sẽ bị gỡ bỏ và tính năng được xem là ổn định! Tính năng đó sẽ theo những chuyến tàu để đến với một bản phát hành Rust stable mới.