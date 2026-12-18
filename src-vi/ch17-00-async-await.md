# Những kiến thức cơ bản về lập trình bất đồng bộ: Async, Await, Futures và Streams

Nhiều thao tác mà chúng ta yêu cầu máy tính thực hiện có thể mất một lúc mới hoàn tất. Sẽ thật tuyệt nếu trong lúc chờ các tiến trình chạy lâu hoàn tất, chúng ta có thể làm việc khác. Máy tính hiện đại cung cấp hai kỹ thuật để xử lý nhiều thao tác cùng lúc: xử lý song song (parallelism) và xử lý đồng thời (concurrency). Tuy nhiên, logic trong chương trình của chúng ta thường được viết theo cách tuyến tính. Chúng ta muốn có thể chỉ định những thao tác mà chương trình cần thực hiện và những điểm mà tại đó một hàm có thể tạm dừng để một phần khác của chương trình chạy thay thế, mà không cần xác định trước chính xác thứ tự và cách thức chạy từng đoạn mã. _Lập trình bất đồng bộ_ là một lớp trừu tượng cho phép chúng ta diễn đạt mã theo các điểm có thể tạm dừng và các kết quả sẽ có sau này, đồng thời xử lý giúp chúng ta những chi tiết về việc điều phối.

Chương này tiếp nối nội dung sử dụng thread để xử lý song song và đồng thời trong Chương 16, bằng cách giới thiệu một phương pháp viết mã khác: futures, streams và cú pháp `async` cùng `await` của Rust, cho phép chúng ta diễn đạt cách các thao tác có thể chạy bất đồng bộ; cùng với các crate bên thứ ba triển khai runtime bất đồng bộ: mã quản lý và điều phối việc thực thi các thao tác bất đồng bộ.

Hãy xem xét một ví dụ. Giả sử bạn đang xuất video về một buổi họp mặt gia đình mà bạn đã tạo. Thao tác này có thể mất từ vài phút đến vài giờ. Quá trình xuất video sẽ sử dụng tối đa sức mạnh CPU và GPU có thể. Nếu bạn chỉ có một lõi CPU và hệ điều hành không tạm dừng quá trình xuất cho đến khi hoàn tất—nói cách khác, nếu quá trình xuất được thực thi _đồng bộ_—thì bạn sẽ không thể làm việc gì khác trên máy tính trong khi tác vụ đó đang chạy. Trải nghiệm ấy hẳn sẽ rất khó chịu. May mắn là hệ điều hành trên máy tính của bạn có thể và thực sự thường xuyên ngắt quá trình xuất một cách vô hình, đủ để bạn làm những việc khác cùng lúc.

Giờ hãy giả sử bạn đang tải video do người khác chia sẻ. Việc này cũng có thể mất một lúc, nhưng không chiếm nhiều thời gian CPU. Trong trường hợp này, CPU phải chờ dữ liệu được gửi đến qua mạng. Bạn có thể bắt đầu đọc dữ liệu ngay khi dữ liệu bắt đầu đến, nhưng có thể sẽ mất một lúc để nhận đủ toàn bộ dữ liệu. Ngay cả khi đã có đủ dữ liệu, nếu video khá lớn thì việc tải toàn bộ video cũng có thể mất ít nhất một hoặc hai giây. Nghe thì không lâu, nhưng với một bộ xử lý hiện đại có thể thực hiện hàng tỷ thao tác mỗi giây, khoảng thời gian đó là rất dài. Một lần nữa, hệ điều hành sẽ ngắt chương trình của bạn một cách vô hình để CPU có thể thực hiện các công việc khác trong khi chờ lệnh gọi mạng hoàn tất.

Quá trình xuất video là một ví dụ về thao tác _giới hạn bởi CPU_ hoặc _giới hạn bởi tính toán_. Tốc độ của thao tác này bị giới hạn bởi khả năng xử lý dữ liệu của CPU hoặc GPU trong máy tính, cũng như lượng tài nguyên có thể dành cho thao tác đó. Quá trình tải video là một ví dụ về thao tác _giới hạn bởi I/O_, vì nó bị giới hạn bởi tốc độ _nhập và xuất_ dữ liệu của máy tính; tốc độ chỉ có thể bằng tốc độ dữ liệu được gửi qua mạng.

Trong cả hai ví dụ này, những lần ngắt vô hình của hệ điều hành tạo ra một dạng xử lý đồng thời. Tuy nhiên, việc xử lý đồng thời đó chỉ diễn ra ở cấp độ toàn bộ chương trình: hệ điều hành ngắt một chương trình để các chương trình khác có thể thực hiện công việc. Trong nhiều trường hợp, vì chúng ta hiểu chương trình của mình ở mức chi tiết hơn nhiều so với hệ điều hành, nên có thể nhận ra những cơ hội xử lý đồng thời mà hệ điều hành không nhìn thấy.

Ví dụ, nếu đang xây dựng một công cụ quản lý các lượt tải tệp, chúng ta cần viết chương trình sao cho việc bắt đầu tải một tệp không làm giao diện người dùng bị treo, đồng thời người dùng có thể bắt đầu tải nhiều tệp cùng lúc. Tuy nhiên, nhiều API của hệ điều hành dùng để tương tác với mạng là _blocking_ (chặn); tức là chúng chặn tiến trình của chương trình cho đến khi dữ liệu mà chúng đang xử lý hoàn toàn sẵn sàng.

> Lưu ý: Nếu nghĩ kỹ thì đây là cách hoạt động của _hầu hết_ các lời gọi hàm. Tuy nhiên, thuật ngữ _blocking_ thường chỉ được dùng cho những lời gọi hàm tương tác với tệp, mạng hoặc các tài nguyên khác trên máy tính, vì trong những trường hợp đó, một chương trình sẽ được lợi nếu thao tác _không_ chặn.

Chúng ta có thể tránh chặn thread chính bằng cách tạo một thread riêng để tải từng tệp. Tuy nhiên, chi phí tài nguyên hệ thống mà các thread này sử dụng rồi sẽ trở thành vấn đề. Tốt hơn hết là lời gọi không chặn ngay từ đầu; thay vào đó, chúng ta có thể xác định một số tác vụ mà chương trình cần hoàn thành, rồi để runtime lựa chọn thứ tự và cách thức chạy chúng tối ưu nhất.

Đó chính là điều mà lớp trừu tượng _async_ (viết tắt của _asynchronous_, nghĩa là bất đồng bộ) trong Rust cung cấp. Trong chương này, bạn sẽ tìm hiểu đầy đủ về async qua các chủ đề sau:

- Cách sử dụng cú pháp `async` và `await` của Rust, cũng như cách thực thi các hàm bất đồng bộ bằng runtime
- Cách dùng mô hình async để giải quyết một số vấn đề tương tự như những vấn đề đã tìm hiểu trong Chương 16
- Cách đa luồng và async cung cấp những giải pháp bổ trợ cho nhau mà bạn có thể kết hợp trong nhiều trường hợp

Tuy nhiên, trước khi xem async hoạt động như thế nào trong thực tế, chúng ta cần tạm dừng một chút để bàn về sự khác nhau giữa xử lý song song và xử lý đồng thời.

## Xử lý song song và xử lý đồng thời

Cho đến giờ, chúng ta đã xem xử lý song song và xử lý đồng thời là gần như có thể thay thế cho nhau. Giờ đây, chúng ta cần phân biệt chúng chính xác hơn, vì những khác biệt này sẽ thể hiện rõ khi bắt đầu thực hành.

Hãy xem xét những cách khác nhau mà một nhóm có thể phân chia công việc trong một dự án phần mềm. Bạn có thể giao nhiều tác vụ cho một thành viên, giao mỗi thành viên một tác vụ, hoặc kết hợp cả hai cách này.

Khi một người làm nhiều tác vụ khác nhau trước khi hoàn thành bất kỳ tác vụ nào, đó là _xử lý đồng thời_. Một cách hình dung việc triển khai xử lý đồng thời là tưởng tượng bạn đã checkout hai dự án khác nhau trên máy tính; khi thấy chán hoặc gặp bế tắc ở một dự án, bạn chuyển sang dự án còn lại. Bạn chỉ là một người, nên không thể tiến hành cả hai tác vụ chính xác cùng lúc, nhưng bạn có thể làm nhiều việc bằng cách luân phiên giữa chúng, tiến hành từng tác vụ một (xem Hình 17-1).

<figure>

<img src="img/trpl17-01.svg" class="center" alt="A diagram with stacked boxes labeled Task A and Task B, with diamonds in them representing subtasks. Arrows point from A1 to B1, B1 to A2, A2 to B2, B2 to A3, A3 to A4, and A4 to B3. The arrows between the subtasks cross the boxes between Task A and Task B." />

<figcaption>Hình 17-1: Quy trình làm việc đồng thời, luân phiên giữa Tác vụ A và Tác vụ B</figcaption>

</figure>

Khi nhóm chia một nhóm tác vụ bằng cách để mỗi thành viên nhận một tác vụ và tự làm tác vụ đó, đây là _xử lý song song_. Mỗi người trong nhóm có thể tiến hành công việc chính xác cùng lúc (xem Hình 17-2).

<figure>

<img src="img/trpl17-02.svg" class="center" alt="A diagram with stacked boxes labeled Task A and Task B, with diamonds in them representing subtasks. Arrows point from A1 to A2, A2 to A3, A3 to A4, B1 to B2, and B2 to B3. No arrows cross between the boxes for Task A and Task B." />

<figcaption>Hình 17-2: Quy trình làm việc song song, trong đó Tác vụ A và Tác vụ B được thực hiện độc lập</figcaption>

</figure>

Trong cả hai quy trình làm việc này, bạn có thể cần điều phối các tác vụ với nhau. Có thể bạn nghĩ rằng tác vụ giao cho một người hoàn toàn độc lập với công việc của những người khác, nhưng thực tế người đó cần chờ một thành viên khác trong nhóm hoàn thành tác vụ của họ trước. Một phần công việc có thể được thực hiện song song, nhưng một phần khác thực chất là _tuần tự_: chỉ có thể thực hiện lần lượt từng tác vụ, như trong Hình 17-3.

<figure>

<img src="img/trpl17-03.svg" class="center" alt="A diagram with stacked boxes labeled Task A and Task B, with diamonds in them representing subtasks. In Task A, arrows point from A1 to A2, from A2 to a pair of thick vertical lines like a “pause” symbol, and from that symbol to A3. In task B, arrows point from B1 to B2, from B2 to B3, from B3 to A3, and from B3 to B4." />

<figcaption>Hình 17-3: Quy trình làm việc song song một phần, trong đó Tác vụ A và Tác vụ B được thực hiện độc lập cho đến khi Tác vụ A3 phải chờ kết quả của Tác vụ B3.</figcaption>

</figure>

Tương tự, bạn có thể nhận ra một tác vụ của mình phụ thuộc vào một tác vụ khác cũng do bạn đảm nhận. Lúc này, công việc đồng thời của bạn cũng trở thành công việc tuần tự.

Xử lý song song và xử lý đồng thời cũng có thể giao thoa với nhau. Nếu biết một đồng nghiệp đang bị mắc kẹt cho đến khi bạn hoàn thành một trong các tác vụ của mình, có lẽ bạn sẽ tập trung toàn bộ nỗ lực vào tác vụ đó để “gỡ bế tắc” cho đồng nghiệp. Bạn và đồng nghiệp không còn có thể làm việc song song, đồng thời bạn cũng không còn có thể thực hiện đồng thời các tác vụ của riêng mình.

Những động lực cơ bản tương tự cũng xuất hiện trong phần mềm và phần cứng. Trên máy chỉ có một lõi CPU, CPU chỉ có thể thực hiện một thao tác tại một thời điểm, nhưng vẫn có thể làm việc đồng thời. Bằng cách sử dụng các công cụ như thread, process và async, máy tính có thể tạm dừng một hoạt động, chuyển sang hoạt động khác rồi cuối cùng quay lại hoạt động ban đầu. Trên máy có nhiều lõi CPU, máy tính cũng có thể xử lý công việc song song. Một lõi có thể thực hiện một tác vụ trong khi lõi khác thực hiện một tác vụ hoàn toàn không liên quan, và các thao tác đó thực sự diễn ra cùng lúc.

Việc chạy mã async trong Rust thường diễn ra theo cách đồng thời. Tùy vào phần cứng, hệ điều hành và runtime async mà chúng ta sử dụng (chúng ta sẽ tìm hiểu thêm về runtime async trong giây lát), việc xử lý đồng thời đó cũng có thể sử dụng khả năng xử lý song song ở bên dưới.

Giờ hãy cùng tìm hiểu cách lập trình async trong Rust thực sự hoạt động.