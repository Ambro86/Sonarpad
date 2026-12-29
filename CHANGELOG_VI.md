# Nhật ký thay đổi

Version 0.9.39 – 2026-12-29

1. Nếu YouTube yêu cầu đăng nhập, hãy đăng nhập vào YouTube bằng Firefox. Sau đó, vào Tùy chọn → Âm thanh và đánh dấu “Dùng cookie Firefox cho YouTube (thử nghiệm)”. Khi đó, yt-dlp có thể dùng cookie của trình duyệt để phát, tải nội dung và lấy bản chép lời. Tùy chọn này mặc định bị tắt. Sonarpad ghi nhớ lựa chọn của bạn sau khi khởi động lại.
2. Khi cần yt-dlp cho YouTube, Sonarpad tự động dùng Deno hoặc Node.js để thực hiện các bước kiểm tra JavaScript. Nếu không tìm thấy phiên bản tương thích, Sonarpad sẽ tải Deno và kiểm tra tính toàn vẹn của tệp.
3. Khi trình phát báo tải thất bại, Sonarpad không còn chờ 60 giây trước khi thử lại hoặc hiển thị lỗi. Thời gian chờ đối với video tải chậm vẫn giữ nguyên.

Version 0.9.38 – 2026-12-29

1. SonarTube hiện dùng danh mục tích hợp để duyệt các kênh có địa chỉ @tên, danh sách phát và bản phối YouTube. Bạn có thể sắp xếp video của kênh theo mức độ phổ biến hoặc ngày đăng. Các mục trùng lặp không còn chiếm chỗ ở các trang tiếp theo.
2. Khi bạn cố lưu một video đã bị xóa trong DailyEmotion, Sonarpad sẽ thông báo trước khi yêu cầu bạn chọn định dạng và thư mục đích. Trước đây, thông báo lỗi kỹ thuật xuất hiện trong khi tải xuống.
3. Đã sửa lỗi đôi khi khiến bạn không thể nhập bản phụ đề YouTube sau khi chọn ngôn ngữ.
4. SonarTube và SonarMusic có thể phát liên tiếp cả danh sách. SonarMusic cũng hỗ trợ phát cả album. Nhấn phím Ứng dụng và chọn “Phát từ đây” để bắt đầu từ bài đã chọn. Ctrl+Page Down và Ctrl+Page Up chuyển bài. Esc dừng phát và quay lại danh sách.
5. Trong SonarTube, lệnh “Xem bình luận” giờ đây mở các bình luận và phản hồi ngay cả khi định dạng video không khả dụng. Lệnh này cũng có trong menu ngữ cảnh của các bài hát trong SonarMusic.
6. Trong Hiển thị → Phông chữ, trình đọc màn hình giờ đây có thể thông báo phông chữ đang được chọn khi bạn duyệt danh sách bằng các phím mũi tên.
7. Khi bạn mở một đài phát thanh, trình đọc màn hình sẽ đọc tên đài, sau đó đọc tên bài hát hoặc chương trình đang phát nếu đài cung cấp thông tin này.

### Mô tả âm thanh bằng trí tuệ nhân tạo

Giờ đây, bạn có thể chọn Qwen 3.8 Omni Flash thay cho Gemini khi tạo bản mô tả âm thanh qua Sonarpad AI. Bạn vẫn dùng mã cá nhân cũ và số dư hiện có.

Từ ngày 1 tháng 1 năm 2027, Google sẽ tăng gấp đôi mức phí của Gemini 3.8 Flash. Chi phí tạo bản mô tả âm thanh bằng mô hình này cũng sẽ tự động điều chỉnh theo mức phí mới kể từ ngày đó.

Mức phí của Qwen vẫn giữ nguyên, vì vậy đây là lựa chọn tiết kiệm hơn.

**Qwen có thể áp dụng bộ lọc nội dung nghiêm ngặt hơn Gemini.** Chúng tôi khuyên bạn nên dùng Gemini cho những bộ phim có cảnh tình dục rõ ràng, cảnh bạo lực đặc biệt dữ dội hoặc nội dung nhạy cảm khác.

Trong các thử nghiệm của chúng tôi, Qwen đặc biệt hiệu quả khi tạo bản mô tả âm thanh cho phim. Mô hình này chú ý đến từng chi tiết, sử dụng ngôn ngữ tự nhiên và mô tả cảnh phim vào đúng thời điểm. Qwen cũng không tiết lộ trước diễn biến của phim, một điểm mà chúng tôi từng phải khắc phục ở Gemini.

Số dư bạn đã nạp sẽ giữ nguyên toàn bộ giá trị tính bằng euro.

Version 0.9.37 – 2026-12-13

1. Khi bạn dùng lệnh “Lưu thành” để lưu tệp Markdown dưới dạng HTML, các tiêu đề, chữ đậm, chữ nghiêng, danh sách và liên kết giờ đây được chuyển thành các phần tử HTML tương ứng.
2. Trong DailyEmotion, bạn có thể chọn “Tạo thuyết minh hình ảnh bằng AI” từ trình đơn Phát lại khi đang phát video, hoặc từ trình đơn ngữ cảnh của video trong kết quả tìm kiếm, danh sách video gần đây hay mục yêu thích. Từ trình đơn ngữ cảnh này, bạn cũng có thể lưu video hoặc chuyển âm thanh của video thành văn bản.
3. Đã sửa lỗi và cập nhật SonarTube và SonarMusic để khôi phục tính năng phát và tải xuống âm thanh, video.
4. Bật “Phiên âm đa ngôn ngữ” trong phần cài đặt Whisper để phát hiện khi ngôn ngữ thay đổi trong cùng một bản ghi. Sonarpad ghi nhớ lựa chọn của bạn.
5. Bạn có thể chọn ngôn ngữ đọc chính tả trong phần cài đặt Whisper. SonarPad ghi nhớ lựa chọn này sau khi khởi động lại và giữ nguyên khi bạn phiên âm tệp âm thanh hoặc video bằng ngôn ngữ khác.
6. Giờ đây, bạn có thể chọn giọng Microsoft trong phần cài đặt và khi tạo mô tả âm thanh ngay cả khi không cập nhật được danh mục trực tuyến. Tính năng tổng hợp giọng nói vẫn cần kết nối Internet.
7. Khi tạo mô tả âm thanh, bạn có thể sao chép video trong File Explorer bằng Ctrl+C rồi dán vào ô video bằng Ctrl+V. SonarPad tự động điền đường dẫn đến tệp đầu ra và giữ nguyên đường dẫn bạn đã chọn.

Version 0.9.36 – 2026-12-03

1. Trong SonarTube, nếu lần đầu chuyển bản âm thanh của video YouTube không thành công, SonarPad sẽ tự động thử lại bằng một liên kết khác đến cùng bản âm thanh. Điều này giúp bạn chuyển giữa âm thanh gốc tiếng Anh và bản mô tả âm thanh tiếng Anh, chẳng hạn.
2. Trong menu Tệp, bạn có thể chia tài liệu đang mở thành các tệp .txt được đánh số. Chọn từ 2 đến 10 phần hoặc chọn số ký tự cho mỗi phần. Cả hai chế độ đều cho phép nhập giá trị tùy chỉnh.
3. Khi đang mở một tệp âm thanh hoặc video trên máy, bạn có thể dùng menu phát để chia tệp thành 2 đến 10 phần hoặc nhập số phần khác. Sau khi hoàn tất, nhấn OK để quay lại tệp gốc.
4. Khi tạo mô tả âm thanh, SonarPad ghi nhớ các hướng dẫn tùy chọn dành cho Gemini cho đến khi bạn sửa hoặc xóa chúng, ngay cả khi bạn đóng cửa sổ trước khi bắt đầu.
5. Tính năng tìm chuyến đi của SonarPad Mobile nay đã có trên Windows. Bạn có thể tìm chuyến tàu hỏa, máy bay, xe khách và phà, chọn chuyến phù hợp rồi mua vé trên Omio. SonarPad không nhận hoa hồng từ giao dịch và không dùng thông tin tìm kiếm để theo dõi bạn.
6. Trong trình đơn Công cụ, bạn có thể tìm buổi hòa nhạc, suất chiếu phim, sự kiện thể thao và các sự kiện khác. Lọc theo quốc gia, thành phố, danh mục hoặc ngày rồi mở sự kiện để xem các lựa chọn vé.
7. Với DailyEmotion, bạn có thể tìm video và kênh, phát video và lưu vào danh sách yêu thích như trong SonarTube. Tên gọi này là một cách chơi chữ có chủ ý của tác giả.
8. Khi ghép các video MP4 tương thích, SonarPad giữ nguyên chất lượng hình ảnh và chỉ mã hóa lại âm thanh nếu tốc độ bit đã chọn yêu cầu. Bạn cũng có thể ghép các tệp MP3 và WAV tương thích mà không cần mã hóa lại. Nếu không ghép trực tiếp được, SonarPad sẽ thử lại bằng cách mã hóa lại.
9. Khi chuyển đổi tệp, bạn có thể giữ chất lượng video gốc hoặc chọn 1080p, 720p, 480p hay 360p để giảm dung lượng, kể cả khi giữ định dạng MP4.
10. Mục Rạp chiếu phim hiện phát được đoạn giới thiệu trên YouTube có phần âm thanh và hình ảnh riêng biệt. Nếu đoạn giới thiệu không có ở quốc gia của bạn hoặc không có định dạng phát được, SonarPad sẽ cho biết lý do.

Version 0.9.35 – 2026-11-30

1. Đã sửa lỗi có thể làm gián đoạn quá trình xuất sách nói dài dùng giọng SAPI thành một tệp MP3 khi gần hoàn tất.
2. Kết quả tìm kiếm trên SonarTube giờ đây cho biết video được đăng khi nào, chẳng hạn như “4 giờ trước”, nếu YouTube cung cấp thông tin này. Bên cạnh số lượt xem, bạn cũng có thể đọc thời lượng bằng lời, chẳng hạn như “5 phút 35 giây”.
3. Lưu mới thành → HTML, PDF, Markdown, TXT. Khi chuyển HTML sang Markdown, các tiêu đề, liên kết, danh sách, chữ đậm và chữ nghiêng được giữ lại. Ctrl+S lưu các thay đổi tiếp theo theo định dạng đã chọn.
4. Khi xem video, nhấn F hoặc chọn “Phát lại → Video toàn màn hình” để chuyển sang chế độ toàn màn hình. Nhấn Esc để khôi phục kích thước cửa sổ trước đó trong khi video tiếp tục phát. Mục này chỉ xuất hiện trong trình đơn khi tùy chọn “Hiển thị → Hiển thị video trong khi phát” được bật.
5. Khi ghi podcast, bạn có thể sửa tiêu đề gợi ý trong ô trước đường dẫn lưu. Bạn có thể thêm nhạc mở đầu, nhạc kết thúc và nhạc nền lặp lại trong phần lời nói. Âm lượng nhạc nền ban đầu là 20% và có thể điều chỉnh. Để nghe nhạc trong khi ghi, hãy đánh dấu ô nghe nhạc nền. Theo mặc định, ô này không được đánh dấu. Hãy dùng tai nghe để micrô không thu nhạc nền lần thứ hai. Nhạc tạm dừng và phát tiếp cùng với quá trình ghi.
6. Khi tạo phần mô tả âm thanh, bạn có thể thêm chỉ dẫn cho Gemini, chẳng hạn “Hãy tập trung mô tả trang phục” hoặc “Hãy chú ý đến ánh mắt các nhân vật trao nhau”. Với một trận đấu thể thao, hãy thử “Tập trung mô tả các pha bóng”. Bạn cũng có thể yêu cầu dùng từ ngữ đơn giản hơn hoặc giọng văn bớt trang trọng. Để trống trường này nếu muốn tạo phần mô tả như trước.

Version 0.9.34 – 2026-11-25

1. Trong SonarTube, mở một kênh rồi nhấn Enter ở mục đầu tiên, “Lọc nội dung”, để chọn video, danh sách phát, Shorts, khóa học hoặc podcast. Bạn vẫn có thể chuyển mục ngay cả khi kênh không có thẻ Video.
2. Khi chuyển âm thanh thành văn bản, bạn có thể chọn một trong 73 ngôn ngữ, bao gồm cả tiếng Do Thái. Tên các ngôn ngữ được hiển thị bằng ngôn ngữ giao diện.
3. Mỗi khi bạn bắt đầu chuyển âm thanh thành văn bản, Sonarpad sẽ yêu cầu bạn chọn ngôn ngữ của bản ghi. Nhờ vậy, bạn có thể đổi ngôn ngữ mà không cần mở phần cài đặt.

Version 0.9.33 – 2026-11-24

1. Đã sửa lỗi hiển thị ký tự khó đọc trong một số tài liệu Word định dạng .doc. Văn bản và số trong bảng hiện được đọc theo thứ tự các ô.
2. Khi cắt âm thanh đơn giản, tệp giờ đây được lưu mà không cần mã hóa lại nếu bạn giữ định dạng gốc được hỗ trợ. Nếu sao chép thất bại, Sonarpad tự động thử lại bằng cách mã hóa lại. Để cắt chính xác, hãy chọn hộp kiểm mã hóa lại.
3. Nếu lỗi ở phần đầu tệp khiến việc chuẩn bị các đoạn video thất bại cả khi có và không có âm thanh, Sonarpad sẽ tự động thử tạo lại bản mô tả âm thanh bằng một bản sao MP4 tạm thời để phân tích. Tệp gốc được giữ nguyên.
4. Đã cải thiện việc cập nhật màn hình chữ nổi khi bắt đầu nhập ngay sau khi mở Sonarpad. Trình soạn thảo giờ đây thông báo vị trí con trỏ cho trình đọc màn hình ngay từ ký tự đầu tiên được nhập.

Version 0.9.32 – 2026-11-19

1. Các nguồn RSS được tạo bằng từ khóa hiện tải ổn định hơn. Nếu yêu cầu tới Google Tin tức mất hơn 4 giây, Sonarpad sẽ tự động thử cách khác để lấy bài viết.
2. Trong SonarTube và SonarMusic, nếu video có nhiều bản âm thanh, bạn có thể chuyển sang bản khác ngay khi đang xem bằng menu phát.

Version 0.9.31 – 2026-11-19

1. Nếu Gemini chặn một đoạn khi tạo mô tả âm thanh, Sonarpad sẽ thử lại từng đoạn một phút. Nếu một đoạn vẫn bị chặn, Sonarpad giữ nguyên âm thanh gốc của đoạn đó và tiếp tục xử lý phần còn lại của video.

2. Trong mục bài viết RSS, khi chọn tiếng Thổ Nhĩ Kỳ, tin nổi bật, các chuyên mục và các lượt tìm kiếm mới theo từ khóa sẽ dùng Google Tin tức phiên bản Thổ Nhĩ Kỳ. Đã loại bỏ yêu cầu trùng lặp khi mở nguồn tin.

Version 0.9.30 – 2026-11-19

1. Yêu thích: thêm “Sắp xếp theo bảng chữ cái” vào menu ngữ cảnh của SonarTube, SonarMusic và radio, cũng có sẵn trực tiếp cho các podcast đã đăng ký. Thứ tự được lưu và trình đọc màn hình thông báo khi hoàn tất.

2. Khi TMDB xác định một phim điện ảnh hoặc phim bộ là phim hoạt hình, Sonarpad tự động tìm tên phim trên AniList. Hình minh họa nhân vật giúp Gemini nhận ra ai đang xuất hiện trong cảnh. Nếu không tìm được kết quả khớp đáng tin cậy hoặc không có hình ảnh, quá trình tạo mô tả âm thanh vẫn tiếp tục như thường lệ.

3. Sonarpad cho Windows đã được dịch đầy đủ sang tiếng Thổ Nhĩ Kỳ, bao gồm giao diện, tùy chọn, lịch với 365 ngày kỷ niệm và 128 câu trích dẫn, mô tả âm thanh, mục chọn ngôn ngữ, trợ giúp, quyên góp và nhật ký thay đổi.

4. Sonarpad hiện mở được cả những sách EPUB có cách viết hoa hoặc viết thường khác trong đường dẫn nội bộ đến container.xml. Trước đây, khi mở những sách này, ứng dụng báo không tìm thấy tệp trong kho lưu trữ.

Version 0.9.29 – 2026-11-16

1. Mô tả âm thanh với dàn diễn viên và ảnh từ TMDB: nhập tên phim hoặc loạt phim, thêm năm nếu muốn, rồi chọn tác phẩm, mùa và tập. Gemini nhận tên và ảnh diễn viên làm bằng chứng hỗ trợ, không coi là danh tính đã xác nhận. Danh mục lưu liên kết ảnh để dùng lại. Đối với nội dung hoạt hình, mô tả âm thanh không thể sử dụng dịch vụ này vì dịch vụ cung cấp ảnh diễn viên lồng tiếng, vốn không giúp nhận diện các nhân vật hoạt hình. Việc triển khai hệ thống này không đảm bảo nhận diện nhân vật chính xác 100%, vì đôi khi TMDB không cung cấp ảnh cho tất cả các nhân vật trong dàn diễn viên. Tuy nhiên, hệ thống giúp tăng đáng kể độ tin cậy của việc nhận diện.

2. **Mới: giọng Gemini trong toàn bộ Sonarpad!** Giọng nói tự nhiên, biểu cảm, gần với giọng người thật để tạo sách nói và mô tả âm thanh, đọc tin tức, sách và tài liệu cũng như sử dụng tổng hợp giọng nói trong các chức năng của chương trình. Bạn có thể chọn Sonarpad AI với mã truy cập hoặc khóa API Gemini cá nhân.

Version 0.9.28 – 2026-11-13

1. Trình soạn thảo: Ctrl+X và Sửa > Cắt giờ thông báo ngắn “Đã cắt” qua NVDA hoặc JAWS khi văn bản được chọn thực sự bị xóa.

2. Tìm đài phát thanh: thêm Rock thay thế, Nhạc phim và Nhạc trò chơi. Bạn cũng có thể nhập thể loại tùy chỉnh và ứng dụng sẽ ghi nhớ.

3. Dịch văn bản: đã loại bỏ tích hợp DeepL không còn hoạt động. Bản dịch hiện chỉ sử dụng Google Translate, giống như trên iPhone.

4. Đồng bộ đám mây: thêm đồng bộ mục yêu thích SonarMusic giữa Windows, Mac và thiết bị di động, bao gồm bài hát, album, nghệ sĩ và danh sách phát. Các danh sách hiện có được hợp nhất và thao tác xóa rõ ràng được đồng bộ.

5. Podcast: dấu trang tự động và vị trí nghe được đồng bộ giữa Windows, Mac và thiết bị di động, kể cả các tập phát từ bộ nhớ đệm Windows. Vị trí cũ không ghi đè vị trí mới; việc nghe xong và xóa dấu trang cũng được đồng bộ.

Version 0.9.27 – 2026-11-11

1. SonarTube và SonarMusic: sửa lỗi không thể tiếp tục phát sau khi tạm dừng lâu. Âm thanh và video tiếp tục từ vị trí đã lưu.

2. Tìm địa điểm và doanh nghiệp: các nút “Tìm kiếm mới” và “Mở tất cả”, trước đây vẫn hiển thị bằng tiếng Ý, đã được dịch sang tất cả ngôn ngữ được hỗ trợ.

3. YouTube: khi video yêu cầu đăng nhập, ứng dụng hiển thị thông báo rõ ràng thay cho lỗi chung “yt-dlp failed” và tránh thử lại không cần thiết.

4. Từ điển phát âm: bổ sung bảo vệ chống mất dữ liệu khi cập nhật và khi lưu từ cửa sổ khác, cùng bản sao lưu cài đặt để khôi phục nếu tệp bị hỏng.

5. Lộ trình: nhấn Esc từ lộ trình đã chọn để quay lại danh sách phương án, giữ nguyên lựa chọn trước đó mà không cần tìm kiếm lại.

Version 0.9.26 – 2026-11-07

1. Thêm tìm kiếm địa điểm và doanh nghiệp cho mọi ngôn ngữ, với kết quả quốc tế, mô tả, điểm đánh giá, số lượt đánh giá, giờ mở cửa và trang web khi có. Trong giao diện tiếng Ý, tính năng này thay thế Trang Trắng và Trang Vàng nhưng vẫn giữ kết quả cũ cùng tìm kiếm theo tên và số điện thoại. Các ngôn ngữ khác chỉ có tìm kiếm địa điểm và doanh nghiệp.

2. Cải thiện tìm kiếm tuyến đường với kết quả chính xác hơn và bổ sung tuyến đi bằng phương tiện công cộng.

3. Mô tả âm thanh AI: thêm tùy chọn “Cho phép mô tả âm thanh trong khi có hội thoại và bình luận”, mặc định tắt. Tùy chọn này đặc biệt hữu ích cho các trận bóng đá, đấu vật và những sự kiện thể thao khác mà lời bình luận liên tục khiến Sonarpad có rất ít hoặc không có khoảng trống để mô tả, cũng như cho video âm nhạc. Khi bật, mô tả có thể phát trong lúc nói hoặc hát mà không chồng lên nhau. Lựa chọn được lưu trong dự án cho các lần chỉnh sửa và tạo lại sau này. Khi tắt, cơ chế bảo vệ hội thoại thông thường không thay đổi.

Version 0.9.25 – 2026-11-06

1. Đã thêm đồng bộ đám mây giữa Windows, Mac và di động: radio và TV yêu thích, nguồn tin và thư mục cá nhân, podcast và mục yêu thích SonarTube. Kết nối bằng mã tạm thời. Bài viết yêu thích được giữ lại trên nền tảng hỗ trợ. Đồng bộ thủ công xử lý việc xóa và có nhật ký chẩn đoán. Đồng bộ cả tùy chọn mô-đun tương thích: loại tìm kiếm, thành phố thời tiết và chế độ cắt. Điều khiển riêng cho bộ sưu tập và tùy chọn, với giới hạn 32 KB cho tùy chọn. Đơn giản hóa thiết lập: lần đầu chọn bắt đầu hoặc nhập mã; thiết bị đã liên kết hiển thị thao tác đồng bộ. Các tùy chọn được tách riêng. Sửa lỗi mục nội bộ Bài viết yêu thích: mục này giữ cục bộ và không được coi là nguồn RSS. Đồng bộ nền tự động khi khởi động và trong lúc sử dụng gộp các thay đổi. Cửa sổ đám mây hiển thị trạng thái và lần đồng bộ gần nhất. Nếu máy chủ không phản hồi, ứng dụng vẫn dùng được mà không cảnh báo tự động; lỗi được ghi lại và thử lại với thời gian chờ tăng dần. Tùy chọn cũng chuyển kích hoạt Sonarpad mà không cần nhập lại mã.

2. SonarTube là tên mới của chức năng phát âm thanh trực tuyến, giữ nguyên các tính năng quen thuộc. Tìm kiếm YouTube cho phép chọn Tất cả, Video, Danh sách phát, Kênh, Khóa học hoặc Podcast. Lựa chọn được ghi nhớ và không ảnh hưởng đến liên kết trực tiếp.

3. Tải xuống nội dung phát trực tuyến: khắc phục tình trạng bị treo trước khi hoàn tất bằng cách bật thời gian chờ mạng và kết nối lại. Lỗi đọc giờ được thông báo thay vì coi tệp chưa hoàn chỉnh là đã tải xuống thành công.

4. SonarTube và SonarMusic: đã sửa chức năng Đi tới dấu trang. Video và bài hát được mở lại với cách chọn chất lượng luồng phát và các phương án dự phòng tự động giống như khi phát thông thường, sau đó tiếp tục từ vị trí đã lưu. Khả năng tương thích với dấu trang cũ cũng được cải thiện khi có thể khôi phục liên kết gốc.

5. Cắt thông thường và nâng cao: thêm danh sách để lưu toàn bộ tệp đã chỉnh sửa hoặc một phần riêng lẻ mà không xóa các phần khác.

6. Mô tả âm thanh AI: thêm mã hóa lại H.264/AAC làm phương án cuối cùng khi Gemini từ chối video và việc chuẩn bị MP4 cũng thất bại do codec không tương thích, như DIV3 trong AVI cũ. Các phương án hiện có được thử trước; tệp gốc không bị thay đổi.

Version 0.9.24 – 2026-10-31

1. Phát trực tuyến từ YouTube: sửa lỗi video mở nhưng không có tiếng khi luồng trực tiếp kết thúc mà không có dữ liệu âm thanh phát được. Sonarpad nay nhận diện lỗi này và tự động thử lại qua yt-dlp/HLS.
2. PDF được bảo vệ bằng mật khẩu: Sonarpad nay yêu cầu mật khẩu trong một ô nhập hỗ trợ tiếp cận và mở tài liệu sau khi xác minh.
3. Thêm “Lưu PDF không có mật khẩu” vào trình đơn Tệp: sau khi mở tài liệu bằng mật khẩu đúng, bạn có thể lưu một bản sao không được bảo vệ, giữ nguyên bố cục và nội dung mà không thay đổi bản gốc. Trình đọc màn hình thông báo tùy chọn này sau khi mở tài liệu.

Version 0.9.23 – 2026-10-30

1. Mô tả âm thanh cho video YouTube: sửa lỗi tải luồng xuất hiện gần cuối khi âm thanh và video được tải riêng nhưng chưa được ghép lại. Sonarpad nay ghép các luồng đã tải hoàn chỉnh bằng thư viện tích hợp, không mã hóa lại.

2. Mô tả âm thanh cho video YouTube: tệp tải xuống nay dùng tiêu đề video. Nếu tiêu đề không có trong ngữ cảnh phát, Sonarpad lấy tiêu đề trước khi lưu; mã video chỉ được dùng khi không lấy được tiêu đề.

3. Chọn giọng đọc: làm mới danh sách không còn thay thế lựa chọn chưa lưu bằng giọng đã lưu trước đó. Giọng chính và hai giọng hội thoại giữ nguyên lựa chọn; khi chủ động chọn hồ sơ giọng đọc, các thiết lập của hồ sơ vẫn được áp dụng.

4. Mô tả âm thanh AI: cửa sổ tiến độ dễ đọc hơn, kể cả khi tiếp tục công việc bị gián đoạn. Phần trăm, phân đoạn và trạng thái nằm trên các dòng riêng trong ô văn bản có thể đọc bằng phím mũi tên. Tab chuyển giữa ô và nút Hủy; thanh tiến độ gốc vẫn hỗ trợ phản hồi NVDA.

5. Mô tả âm thanh AI: nhấn Hủy hoặc đóng cửa sổ khi đang xử lý nay yêu cầu xác nhận Có/Không. Công việc chỉ dừng sau khi người dùng xác nhận rõ ràng.

Version 0.9.22 – 2026-10-29

1. Mô tả âm thanh: thêm bước khôi phục cuối cùng cho những câu bị loại do ước tính thời lượng ban đầu. Sonarpad kiểm tra thời lượng giọng đọc thực tế và khi cần sẽ thử lại với tốc độ tăng 10% hoặc tối đa 15%, không di chuyển các mô tả đã chèn hay chồng lên lời thoại. Các mô tả được khôi phục và tốc độ riêng của chúng được lưu trong dự án.

2. Giọng Google: đã sửa lỗi khởi động khi Chrome tạm thời khóa một tệp. Sonarpad tự động thử lại và nếu tệp vẫn bị khóa, sẽ thử Microsoft Edge nhưng giữ nguyên giọng Google. Hoạt động bình thường không thay đổi.

3. Tải danh sách phát YouTube: thêm tính năng tự động thử lại với cấu hình yt-dlp thay thế khi một mục thất bại do lỗi máy chủ tạm thời như HTTP 503. Đồng thời sửa trường tiến độ hỗ trợ trình đọc màn hình: phần trăm được cập nhật mà không cần rời trường rồi quay lại bằng Tab.

Version 0.9.21 – 2026-10-27

1. Phát âm thanh trực tuyến và SonarMusic: khắc phục giao diện bị treo khi tải video YouTube, bổ sung cửa sổ chờ và thông báo lỗi được dịch. Nếu máy chủ trả về HTTP 500, ứng dụng tự động thử nguồn HLS thay thế mà không thay đổi cách phát thông thường; lỗi chỉ hiển thị nếu lần thử này cũng thất bại. Cải thiện chẩn đoán lỗi tải.
2. SonarMusic: sửa các thao tác trong menu ngữ cảnh hiển thị bằng tiếng Ý khi đã chọn ngôn ngữ khác. Lưu nội dung đa phương tiện, phiên âm và tạo mô tả âm thanh giờ sử dụng ngôn ngữ đã chọn.

3. Trình quản lý dấu trang toàn cục trong menu Chèn: danh sách mọi tệp, tìm kiếm, sắp xếp, lọc theo tuổi và tệp bị thiếu, mở vị trí đã lưu, xóa nhiều mục có xác nhận và sao lưu. Theo dõi riêng ngày mở và ngày cập nhật; tương thích bookmarks.json cũ và NVDA/JAWS.

4. YouTube: sau khi tạm dừng lâu, Sonarpad làm mới liên kết video và thử phát tiếp từ vị trí trước đó. Bộ theo dõi tiến trình phát sẽ thử khôi phục luồng bị treo với số lần thử giới hạn. Các trang kết quả tìm kiếm được lưu vào bộ nhớ đệm để giữ nguyên thứ tự, mục đã chọn và tiêu điểm khi quay lại từ trình phát. Kết quả giữ nguyên thứ tự ban đầu do dịch vụ cung cấp, vì vậy các kênh có thể xuất hiện ở đầu danh sách nếu được xếp hạng cao. Khả năng khôi phục khi gặp lỗi HTTP 403/500 hoặc định dạng tạm thời không khả dụng đã được mở rộng, nhưng không vượt qua các hạn chế đối với nội dung riêng tư hay được bảo vệ bằng DRM.
5. Tải video: thêm tùy chọn Tự động (định dạng gốc), để yt-dlp tự chọn định dạng mà không ép WebM, MP4 hay luồng cụ thể; tùy chọn WebM vẫn chỉ nhận WebM thật. Tệp được lưu với phần mở rộng thực tế. SonarMusic: sao chép liên kết bài hát, album, nghệ sĩ và danh sách phát bằng Ctrl+C hoặc menu ngữ cảnh, kể cả mục yêu thích.
6. Ghi podcast: thêm nút «Hủy và bỏ» bên cạnh «Dừng và lưu». Sau khi xác nhận, nút này dừng bản ghi hiện tại, kể cả khi đang tạm dừng, và xóa các tệp tạm mà không lưu tệp âm thanh. Nút «Dừng và lưu» vẫn hoạt động như trước.
7. Xuất âm thanh và mô tả âm thanh: sửa lỗi tạo MP3 khi thay đổi tần số lấy mẫu. Cải thiện việc lấy mẫu lại và xử lý các mẫu âm thanh cuối cùng, kể cả với các định dạng khác, cùng khả năng tương thích với tần số mà bộ mã hóa hỗ trợ.

Version 0.9.20 – 2026-10-25

1. Thời tiết: cải thiện nhãn vị trí trong kết quả tìm kiếm và danh sách thành phố gần đây. Khi có dữ liệu, chương trình hiển thị thêm quận hoặc huyện, vùng và quốc gia để phân biệt những địa điểm trùng tên. Tên địa danh lặp lại được loại bỏ và các thành phố đã lưu trước đây vẫn tương thích.
2. Đã cập nhật hướng dẫn sử dụng với chỉ dẫn chi tiết về Cắt tệp đa phương tiện và SonarMusic, gồm phím tắt, điều hướng bằng trình đọc màn hình, chỉnh sửa nâng cao, tìm kiếm và mục yêu thích.
3. Cắt tệp đa phương tiện: thêm phím tắt kiểu GoldWave với dấu ngoặc vuông và Delete, dự án .sonarcut để chỉnh sửa tiếp mà không cần nén lại âm thanh và bản sao lưu trước khi thay thế tệp xuất.
4. Cắt phương tiện: thêm tùy chọn ghi đè tệp gốc sau khi xác nhận, xuất an toàn sang tệp tạm, tạo bản sao lưu tự động và cập nhật dòng thời gian sau khi lưu.
5. Cắt phương tiện: thêm Xóa điểm đánh dấu (Alt+0) để đặt lại vùng chọn sai mà không thay đổi vị trí phát hay các đoạn đã cắt.
6. Cắt phương tiện: thiết lập phím GoldWave và ghi đè tệp gốc được ghi nhớ sau khi khởi động lại, đồng thời giữ xác nhận và bản sao lưu.
7. YouTube và SonarMusic: nhãn kết quả rõ ràng hơn giúp nhận biết kênh, danh sách phát, album và nghệ sĩ. Số lượt xem được hiển thị trở lại khi có sẵn, thời lượng được diễn đạt bằng giờ, phút và giây, không lặp lại siêu dữ liệu.
8. Phát âm thanh trực tuyến: sửa số người đăng ký kênh trong kết quả YouTube mới, phân biệt với tên định danh. Đồng thời kiểm tra thông tin người đăng ký của nghệ sĩ SonarMusic khi có sẵn.
9. Lưu nội dung đa phương tiện: khôi phục tải WEBM qua yt-dlp với chất lượng tốt nhất hiện có. Các luồng âm thanh và video riêng được ghép không mã hóa lại bằng thư viện FFmpeg tích hợp, không dùng ffmpeg.exe bên ngoài.

Version 0.9.19 – 2026-10-24

1. Mô tả âm thanh: việc chia đoạn sau khoảng dài không có chỗ cho lời mô tả nay dùng cùng ngưỡng khoảng nghỉ tối thiểu với mô tả, nhận diện cả khoảng nghỉ ngắn.

Version 0.9.18 – 2026-10-24

1. Thêm Cắt tệp đa phương tiện trong Công cụ → Đa phương tiện: chỉnh sửa âm thanh và video theo hướng dẫn hoặc nâng cao, nghe thử đoạn cắt, điều chỉnh chính xác và khôi phục các phần đã xóa. Phát bỏ qua các đoạn đã cắt. Hỗ trợ xoay video và thêm bản âm thanh với âm lượng tùy chỉnh, lặp lại. Lưu với tiến trình thực và khả năng hủy bằng thư viện FFmpeg đi kèm, không dùng chương trình ngoài; hướng dẫn bằng giọng nói và điều khiển trợ năng.
2. Thêm vùng lệnh trong chức năng cắt tệp đa phương tiện để dùng lệnh bàn phím không cần Alt hay Ctrl. F1 đọc danh sách các phím khả dụng.
3. Thêm Chuyển đổi thư mục trong Công cụ → Đa phương tiện (Alt+Shift+Q), với các điều khiển như bản Mac: chuyển đổi hàng loạt âm thanh và video, chất lượng và ảnh để tạo video từ âm thanh. Có tiến trình thực, hủy, tổng hợp lỗi và bảo vệ tệp hiện có. Chỉ dùng thư viện FFmpeg đi kèm.
4. Đã thêm Ghép tệp phương tiện trong Công cụ → Đa phương tiện (Alt+Shift+Y): ghép tệp âm thanh hoặc video theo thứ tự đã chọn, với các nút thêm, xóa và sắp xếp, chọn định dạng đầu ra, tiến độ thực và hủy. Video cũng có thể được ghép thành một tệp âm thanh.
5. Cắt phương tiện: thêm “Chèn phương tiện trước phần đã chọn…” để chèn âm thanh hoặc video thành phần mới mà vẫn giữ các chỉnh sửa. Phát và xuất theo thứ tự mới; phần đã chèn có thể chia, xóa và khôi phục. Phần chỉ có âm thanh có nền đen trong video.
6. Cải thiện phát sách DAISY: chương tiếp theo tự động bắt đầu và thao tác tua tiến hoặc lùi bằng phím mũi tên có thể vượt qua ranh giới giữa các chương. Các mục con không bị phát lặp lại và thông báo kết thúc đọc chỉ được phát khi hết sách.
7. Đã thêm tiếng Indonesia (Bahasa Indonesia), gồm giao diện, hướng dẫn và bản dịch cho các công cụ đa phương tiện mới. Cảm ơn Muhammad đã đóng góp bản dịch.

8. Thêm SonarMusic trong Đa phương tiện: tìm bài hát, album, nghệ sĩ, danh sách phát và video âm nhạc, gợi ý sau khi nhập và phân trang kết quả. Hỗ trợ phát, lưu, phiên âm và mô tả âm thanh bằng AI qua các công cụ hiện có.
9. Tăng tốc tìm kiếm và mở video YouTube.
10. Cải thiện mô tả âm thanh: khi bật tính năng đọc văn bản trên màn hình, ứng dụng cũng đọc phần danh đề cuối phim mà Gemini nhận diện được.
11. Cải thiện đồng bộ mô tả âm thanh: khắc phục lỗi Gemini có thể tiếp tục mô tả các cảnh trước thay vì cảnh hiện tại sau những đoạn dài không có khoảng trống để thuyết minh.
12. Mô tả âm thanh: nếu một câu không vừa khoảng trống có sẵn, Sonarpad thử tổng hợp lại câu đó với tốc độ giọng nói tăng 10% hoặc, nếu cần, 15%, rồi kiểm tra thời lượng thực tế. Tốc độ chỉ được lưu cho mô tả đó và được giữ khi chỉnh sửa, nghe thử và xuất lại; các câu khác không thay đổi.

13. Mô tả âm thanh: thời gian tạm dừng tối thiểu cần thiết đã giảm xuống còn 1,5 giây. Nhờ đó, Sonarpad có thể tạo thêm mô tả, kể cả trong những khoảng dừng ngắn trước đây chưa được tận dụng.
14. Phát các tệp trong cùng thư mục: Bài trước và Bài tiếp theo, kể cả Ctrl+PageUp và Ctrl+PageDown, nay chuyển giữa các tệp âm thanh và video theo tên. Hộp kiểm mới trong Tùy chọn → Âm thanh, mặc định tắt, cho phép tự động phát tệp phương tiện tiếp theo khi tệp hiện tại kết thúc. Lựa chọn được ghi nhớ; chuyển tệp thủ công vẫn hoạt động khi tùy chọn bị tắt.

Version 0.9.17 – 2026-10-15

1. Thêm kiểm tra Microsoft Visual C++ Redistributable x64 khi khởi động, với hộp thoại dễ tiếp cận và liên kết chính thức nếu thành phần bị thiếu hoặc không dùng được. Khởi động không còn phụ thuộc vào các DLL này nên vẫn hiển thị được thông báo.
2. Khắc phục tình trạng phát có thể bị treo khi tua tới hoặc tua lui: Sonarpad hiện xử lý đúng nhiều thông điệp mpv nhận được cùng lúc và ngừng chờ nếu kênh liên lạc bị đóng.
3. Đã sửa việc tải ngôn ngữ và giọng nói trong cài đặt giọng nói của mô tả âm thanh, kể cả khi tiếp tục: chuyển sang Microsoft sẽ tải các giọng còn thiếu và kết quả từ các bộ máy khác không còn ghi đè lựa chọn hiện tại. Khi tải thất bại, hiển thị thông báo và nút Tải lại giọng nói.
4. Đã thêm gửi chẩn đoán qua email cho tác giả, với tên tùy chọn, mô tả sự cố và tệp ZIP đính kèm. Vẫn có thể lưu thủ công và thử lại khi lỗi; thông tin xác thực được loại bỏ. Địa chỉ email tùy chọn cho phép nhà phát triển trả lời trực tiếp báo cáo.

Phiên bản 0.9.16 – 2026-10-14

1. Sửa cửa sổ tạo mô tả âm thanh bằng AI: trong khi xử lý, phần trăm thể hiện rõ tiến độ mô tả âm thanh, không nhầm với âm lượng phim hoặc tốc độ bit. Cập nhật nhãn trong cả 17 ngôn ngữ.

2. Chuyển đổi âm thanh đổi tên thành Chuyển đổi phương tiện và chuyển từ Giọng nói sang Công cụ → Đa phương tiện, giữ Ctrl+Shift+A. Hỗ trợ chuyển đổi âm thanh, trích xuất âm thanh từ video, MP4/AVI/MOV, tạo video từ âm thanh và hình ảnh, WAV 16/24/32 bit hoặc số thực 32 bit. Chỉ dùng thư viện FFmpeg tích hợp, không dùng ffmpeg.exe.

3. Sửa chuyển đổi OGG, thời gian và cách xen kẽ các luồng AVI. Tệp kết quả tạm thời bảo vệ tệp đích hiện có khi xảy ra lỗi hoặc hủy. Đã thử 60 phép chuyển đổi trên các đoạn thực tế dài khoảng 30 giây.

4. Có thể tạo mô tả âm thanh bằng AI cho luồng video tương thích mở qua phát âm thanh trực tuyến, ngay cả khi không hiển thị video.

5. Sửa lựa chọn định dạng tải cho mô tả âm thanh, kể cả luồng thiếu thông tin codec. Bỏ ưu tiên 720p có thể chọn luồng chậm hơn nhiều so với Lưu phương tiện. Nhật ký ghi tốc độ, kích thước, định dạng, thời gian và tiến độ tải.

6. Cải thiện tiếp tục mô tả âm thanh bị gián đoạn, kể cả điểm lưu cũ và các đoạn tương thích. Khi đổi định dạng, các đoạn đã hoàn tất được giữ nếu ranh giới thời gian khớp; nếu không, quá trình dừng mà không mất tiến độ đã lưu. Lưu tiến độ an toàn hơn và giữ các mốc thời gian của cảnh.

7. Nâng bộ nhớ đệm bridge mô tả âm thanh từ v10 lên v11: tải lại thành phần ở lần dùng đầu tiên sau khi cập nhật. Cần biên dịch lại và phát hành bridge cùng phiên bản này.
8. Cải thiện và mở rộng danh mục đài radio, giúp danh mục phong phú và đầy đủ hơn.


---

Phiên bản 0.9.15 – 2026-10-14

1. Mô tả âm thanh: thêm tùy chọn cho phép mô tả trong các đoạn phát âm không thành lời.

2. Sửa điều hướng bằng bàn phím trong Tùy chọn → Âm thanh: Tab chuyển giữa các điều khiển và Esc đóng cửa sổ đúng cách, kể cả khi sử dụng hẹn giờ tắt.

3. Thêm điều chỉnh âm lượng phim khi tạo mô tả âm thanh và chỉnh sửa dự án, kèm bản nghe thử tự động kết hợp phim với giọng đã chọn và sử dụng cùng cách tự động giảm âm lượng phim (ducking) như bản xuất cuối cùng.

4. Thêm lựa chọn cao độ trong phần điều chỉnh giọng của mô tả âm thanh. Cao độ đã chọn được ghi nhớ và lưu trong dự án.

---

Phiên bản 0.9.14 – 2026-10-12

Giọng Edge, sách nói và mô tả âm thanh
1. Giọng Edge đáng tin cậy hơn. Sonarpad hiện dùng kết nối giọng nói mới hơn của Microsoft Edge để đọc văn bản và tạo sách nói. Nếu kết nối này không hoạt động, ứng dụng có thể tự thử kết nối cũ. Giọng đã chọn vẫn được giữ nguyên.

2. Ít bị gián đoạn hơn. Nếu Microsoft từ chối yêu cầu hoặc kết nối bị ngắt, Sonarpad sẽ tự thử lại và chờ khi cần thiết. Ứng dụng không bỏ cuộc chỉ sau vài lần thử, và bạn luôn có thể chọn Hủy.

3. Không còn câu bị cắt ngang. Nếu một đoạn âm thanh nhận được không đầy đủ, Sonarpad sẽ bỏ đoạn đó và chỉ tạo lại phần chưa hoàn tất, giữ nguyên những phần đã xong. Sách nói và mô tả âm thanh vẫn hỗ trợ tối đa 8 yêu cầu đồng thời.

4. Chẩn đoán dễ hiểu hơn. Nhật ký cho biết kết nối Edge nào thực sự tạo ra âm thanh, giúp tìm nguyên nhân khi có sự cố.

5. Thông báo tiến độ gọn gàng hơn. Khi lưu tệp hoặc xuất mô tả âm thanh, tỷ lệ phần trăm chỉ được ghi khi có thay đổi. Những dòng giống nhau không còn tràn ngập nhật ký, trong khi thanh tiến độ vẫn hoạt động bình thường.

---

Phiên bản 0.9.13 – 2026-10-11

Âm thanh và đọc tài liệu
1. Đã thêm bộ hẹn giờ dừng toàn cục trong Tùy chọn → Âm thanh, mặc định tắt, cho phép chọn từ 10 đến 120 phút với bước 10 phút như trên phiên bản di động. Bộ hẹn giờ áp dụng cho việc đọc tài liệu và phát âm thanh/video, bao gồm cả các luồng được quản lý. Khi hết thời gian, chương trình dừng đọc hoặc phát bằng các lệnh dừng thông thường. Chỉ có thể cài đặt trong tùy chọn âm thanh; không thêm lệnh mới vào menu phát.

Tài liệu PDF
2. Đã sửa lỗi xuất PDF với ký tự có dấu và Unicode (ví dụ è, à và tiếng Việt có dấu). Sonarpad hiện nhúng phông chữ Unicode TrueType có sẵn trong Windows vào PDF, tránh lỗi văn bản như “Ã¨” khi mở lại. Bố cục, đầu trang và số trang được giữ nguyên.



Mô tả âm thanh bằng AI – độ ổn định và khôi phục
3. `generation_in_progress` giờ là trạng thái chờ bình thường. Ứng dụng giữ nguyên khóa chống lặp yêu cầu và thử lại lỗi mạng hoặc máy chủ tạm thời mà không khởi tạo lần tạo nội dung tính phí thứ hai.
4. Khi xóa tệp đã tải lên, lỗi `401 invalid_session` cho phép làm mới phiên một lần.
5. Khi hủy, tiến trình Python thoát mà không báo lỗi nhầm do kênh đầu ra đã đóng. Tính năng tiếp tục công việc và checkpoint hiện có không thay đổi.
6. FFmpeg chỉ áp dụng chế độ dự phòng khi gặp nhiều gói âm thanh bị hỏng liên tiếp; giải mã thông thường không đổi.

7. Bộ nhớ đệm của trình hỗ trợ mô tả âm thanh đã được đổi thành `audio_description_bridge_v9.exe`. Sau khi cập nhật Sonarpad, trình hỗ trợ sẽ được tải lại ở lần sử dụng đầu tiên; các bản lưu đệm cũ được xóa khi có thể. Quy trình Gemini/Pyannote không thay đổi. Trước khi phát hành, cần biên dịch lại trình hỗ trợ Python và thay tệp `audio_description_bridge.exe` trong bản phát hành Sonarpad-Tools 0.7 trên GitHub.

Trình phát, YouTube và phát trực tuyến
8. Đã sửa chức năng Đi tới thời gian (Ctrl+T) cho video YouTube phát bằng MPV. Hộp thoại hiện có giờ có thể chuyển tới mốc thời gian qua MPV và menu cho phép tua video web được hỗ trợ. Các hạn chế đối với TV trực tiếp và luồng BASS trực tiếp không thay đổi.

9. Đi tới thời gian (Ctrl+T) và tua video hiện hoạt động với mọi nội dung theo yêu cầu: RaiPlay, thuyết minh âm thanh Rai và Sonarpad, La7 Play và YouTube. MPV nhận diện trình phát đang hoạt động ngay cả khi nhà cung cấp đổi URL. Các kênh TV và chương trình phát trực tiếp vẫn không được tua. Quy trình tạo thuyết minh âm thanh không thay đổi.

10. Đã sửa Đi tới thời gian (Ctrl+T) cho các tệp video AVI, MP4, MKV và những định dạng cục bộ khác phát bằng MPV. Sonarpad xác định đúng thẻ của tệp đang phát ngay cả khi đường dẫn Windows khác chữ hoa/chữ thường hoặc dấu gạch. BASS và phát lại giữ nguyên; kênh truyền hình và phát trực tiếp vẫn không thể tua.

11. Cải thiện cơ chế phục hồi FFmpeg cho mô tả âm thanh của video có tiếng bị hỏng. Các gói lỗi xen giữa gói hợp lệ cũng được đếm để dừng vòng lặp giải mã. Chỉ khi đó, Sonarpad mới sử dụng các thư viện FFmpeg đã tích hợp (avformat, avcodec và swresample), bỏ qua các đoạn hỏng ngắn trong giới hạn nghiêm ngặt. WAV không đầy đủ sẽ bị từ chối; không cần ffmpeg.exe bên ngoài. Quy trình Gemini/Pyannote thông thường không thay đổi.

Đọc PDF và OCR tiếng Nhật
12. Cải thiện việc mở giáo trình tiếng Nhật và tiếng Anh. PDF dạng ảnh tiếp tục dùng OCR tích hợp của Windows; nếu đã cài thành phần OCR tiếng Nhật (ja-JP), Sonarpad còn nhận dạng hiragana, katakana và kanji. Kết quả được ghép theo vị trí trên trang, giữ các dòng riêng và các cột được nhận diện rõ. PDF có văn bản Unicode tiếng Nhật giữ nguyên dấu xuống dòng và đánh dấu trang. Không cần OCR đám mây hoặc chương trình bên ngoài.

13. Việc cài OCR tiếng Nhật giờ là tùy chọn: không còn lời nhắc khi mở PDF quét. Người cần có thể chọn Công cụ > Đọc và nội dung để cài. Sonarpad yêu cầu xác nhận trước khi cài thành phần Windows chính thức. OCR thông thường và mô tả âm thanh không thay đổi.

15. Việc cài đặt OCR tiếng Nhật tùy chọn nay hiển thị cửa sổ tiến trình hỗ trợ trình đọc màn hình trong Sonarpad. Phần trăm chỉ xuất hiện khi Windows thực sự cung cấp, không có tiến trình giả trong lúc chờ. Sonarpad thông báo kết quả và yêu cầu khởi động lại nếu có. Việc mở PDF bình thường không hiện lời nhắc cài đặt. Cửa sổ hiện có nút Hủy và sử dụng cài đặt qua Windows PowerShell.

16. Khi xuất lại MP3 từ dự án mô tả âm thanh, Sonarpad giờ mở một cửa sổ tiến trình riêng, dễ tiếp cận với nút Hủy. NVDA và JAWS không còn duyệt qua các nút chỉnh sửa dự án đã bị vô hiệu hóa.

Phiên bản 0.9.12 – 2026-10-02

Ghi podcast
1. Đã thêm cơ chế dự phòng chống jitter thích ứng và thận trọng cho việc ghi micro. Trên các hệ thống bình thường, Sonarpad giữ nguyên đường đồng bộ hiện có; chỉ khi một phiên ghi có micro-jitter dấu thời gian WASAPI kéo dài dưới khoảng 1 ms, chương trình mới ngừng kéo giãn hoặc nén từng biến động gói nhỏ và giữ các gói micro liên tục. Sai lệch lớn hơn, gián đoạn WASAPI thực sự và lỗi dấu thời gian vẫn dùng cơ chế hiệu chỉnh hiện có. Chẩn đoán giờ cho biết cơ chế dự phòng có được kích hoạt hay không và bao nhiêu biên jitter nhỏ đã bị bỏ qua.

Mô tả âm thanh bằng AI
1. Đã thêm một fallback thận trọng cho các bản ghi hợp lệ có luồng video bắt đầu với một độ lệch thời gian nhỏ lặp lại, vốn có thể gây lỗi “invalid Gemini chunk timeline”. Sonarpad vẫn luôn thử timeline bình thường và fallback drift hiện có trước; chỉ khi cả hai đều thất bại và các đoạn có start-time nhỏ, nhất quán và lặp lại thì phần lệch này mới được chuẩn hóa chỉ trên các đoạn bị ảnh hưởng. Các độ lệch không nhất quán hoặc quá lớn vẫn bị từ chối, vì vậy những video vốn đã hoạt động tiếp tục dùng pipeline bình thường không thay đổi. Chẩn đoán giờ cũng ghi lại thời lượng và start-time của các đoạn khi timeline vẫn không hợp lệ.

2. Đã sửa thêm một trường hợp `invalid Gemini chunk timeline` xuất hiện với một số bản ghi TV/phát trực tiếp. Khi FFmpeg tạo đúng số lượng đoạn phân tích dự kiến nhưng một số ít container báo thời lượng không hợp lý, Sonarpad giữ nguyên thời lượng đo thực tế của các đoạn bình thường, chỉ thay các giá trị metadata lệch rõ ràng bằng lịch phân đoạn đã biết và chỉ thực hiện tối đa 6% căn chỉnh cuối. Fallback này chỉ chạy sau khi các đường xử lý timeline hiện có thất bại; video bình thường không thay đổi và các bản ghi có lỗi thời gian lan rộng hoặc không nhất quán vẫn bị từ chối.

Trình phát, YouTube và phát trực tuyến
1. Đã sửa việc cô lập tiêu điểm trong khi phát nội dung đa phương tiện. Khi một tab trình phát BASS hoặc MPV được quản lý đang hoạt động, Tab/Shift+Tab không còn có thể đi vào các điều khiển ẩn của trình soạn thảo hoặc bảng giọng nói, và các lệnh trình phát như phím Cách vẫn được dành cho phát/tạm dừng thay vì kích hoạt các điều khiển không liên quan đang bị vô hiệu hóa như Streaming. Các yêu cầu trì hoãn đưa tiêu điểm trở lại trình soạn thảo cũng bị bỏ qua khi tab hiện tại là trình phát, mà không thay đổi các tab soạn thảo bình thường hay hộp thoại dạng modal.

2. Đã sửa đường quay lại YouTube/MPV sau khi xem trước mô tả âm thanh bằng AI. Khi phần xem trước đóng và tab hiện tại vẫn đại diện cho cùng video YouTube, Sonarpad thực hiện đúng một lần kiểm tra khôi phục có trì hoãn và chỉ khởi động lại MPV nếu cả MPV lẫn BASS đều chưa hoạt động. Điều này loại bỏ trạng thái tạm thời “tab trình phát nhưng không có trình phát” mà không tạo tiến trình trùng lặp hoặc vòng lặp khởi động lại.

3. Cải thiện các liên kết YouTube trực tiếp được dán vào “Phát phương tiện từ streaming”. Nếu tiêu đề chưa được biết từ tìm kiếm YouTube, Sonarpad giờ lấy tiêu đề thật của video bằng yt-dlp và dùng tiêu đề đó cho trình phát và tab, thay vì để lại địa chỉ `watch?v=...` khi có thể.

4. Đã sửa tên tệp khi tải xuống từ phát trực tiếp YouTube/streaming. Trước khi Lưu thành, Sonarpad sẽ thử lấy lại tiêu đề YouTube nếu còn thiếu và thông thường đề xuất tiêu đề thật của video. Nếu vẫn không lấy được tiêu đề, YouTube giờ dùng `youtube_<video-id>` thay cho `stream_media` chung; `stream_media` chỉ còn là phương án dự phòng cho các luồng không phải YouTube.

5. Đã sửa vòng lặp Esc vô hạn với các liên kết YouTube trực tiếp có tham số Mix/danh sách phát. Nếu yt-dlp chuyển từ URL như vậy sang một video đơn mà không mở cấp bộ sưu tập hoặc tìm kiếm thực sự, khi dừng phát Sonarpad giờ sẽ quay về trình soạn thảo thay vì mở lại cùng luồng. Các cấp tìm kiếm, danh sách phát và bộ sưu tập lồng nhau thực sự vẫn được khôi phục như trước.

6. Đã sửa các liên kết video YouTube trực tiếp có kèm tham số Mix/danh sách phát. Khi URL được dán có chứa rõ `watch?v=<video-id>`, Sonarpad giờ ưu tiên ID video đó hơn các tham số phụ `list=` và `index=`, vì vậy video hạt giống của YouTube Mix không còn có thể thay thế video được yêu cầu. Các URL `/playlist?list=...` thực sự vẫn tiếp tục được mở dưới dạng bộ sưu tập.


Phiên bản 0.9.11 – 2026-09-22

Lưu tệp
1. Đã sửa Lưu thành: khi một tài liệu đã được mở từ ổ đĩa được lưu với tên mới, hộp thoại lưu giờ sẽ mở ngay trong cùng thư mục với tệp gốc thay vì bắt đầu ở thư mục mặc định đã cấu hình hoặc OneDrive. Tài liệu mới vẫn tiếp tục dùng thư mục lưu đã cấu hình.

Giọng Google
1. Đã thêm cơ chế dự phòng an toàn khi khởi động giọng Google: nếu Chrome đóng trước khi môi trường Google TTS sẵn sàng, Sonarpad sẽ tự động thử lại bằng Microsoft Edge khi có sẵn. Trên những máy mà giọng Google đã hoạt động bình thường, quy trình hiện tại với Chrome vẫn không thay đổi.

2. Cải thiện chẩn đoán cho các lỗi hiếm khi khởi động trình duyệt dùng cho giọng Google: stdout và stderr của Chrome hoặc Edge chỉ được ghi vào chẩn đoán Sonarpad khi trình duyệt thoát trước khi runtime Google TTS sẵn sàng. Các lần khởi động thành công không thêm đầu ra của trình duyệt vào chẩn đoán.

Phiên bản 0.9.10 – 2026-09-16

Mô tả âm thanh
1. Cải thiện mô tả âm thanh bằng cách thay ký tự `_` (dấu gạch dưới) bằng dấu cách, để tổng hợp giọng nói không đọc ký tự này trong phần mô tả âm thanh.

Phiên bản 0.9.9 – 2026-09-15

Mô tả âm thanh bằng AI
1. Đã thêm cơ chế dự phòng tách biệt cho video nguồn không có track âm thanh mà không thay đổi pipeline đang hoạt động. Sonarpad vẫn luôn thử quy trình xuất bình thường trước; chỉ khi FFmpeg báo thiếu luồng âm thanh và Sonarpad xác nhận nguồn thực sự không có bất kỳ track âm thanh nào, chương trình mới tạo nguồn im lặng có cùng thời lượng rồi trộn các mô tả đã tổng hợp lên đó. Khi xuất trở lại video gốc, đường mux video+audio hiện có tiếp tục được tái sử dụng. Video vốn đã có âm thanh vẫn đi đúng quy trình bình thường như trước.

2. Mở rộng phương án dự phòng được cô lập nghiêm ngặt cho trường hợp không còn mô tả có thể dùng mà không thay đổi quy trình mô tả âm thanh bình thường. Sonarpad vẫn luôn chạy phân tích hiện có trước; chỉ khi kết thúc mà không có mô tả dùng được mới đề nghị lần thử thứ hai ở chế độ Ngắn, dùng cùng quy trình và giữ nguyên mọi ràng buộc về khoảng lặng cũng như không chồng lên lời thoại. Nếu lần thử thứ hai cũng không thể đặt mô tả, Sonarpad giờ sẽ xin phép rõ ràng cho một phương án dự phòng cuối cùng. Chỉ sau khi chọn Có, các mô tả ngắn mà Gemini đã tạo và lưu trong checkpoint của lần thử thứ hai mới được sử dụng lại và trộn tại thời điểm hình ảnh tương ứng với ducking, cho phép chồng lên lời thoại trong thời gian ngắn. Pyannote, bridge Gemini, các quy tắc căn chỉnh bình thường, lịch TTS và hai đường phân tích đầu tiên không bị thay đổi. Nếu người dùng từ chối hoặc không có mô tả đã tạo để dùng lại, Sonarpad kết thúc gọn gàng với thông báo đã bản địa hóa.

3. Tinh chỉnh chế độ dự phòng tách biệt khi không còn mô tả có thể sử dụng mà không thay đổi quy trình mô tả âm thanh thông thường. Nếu người dùng ngay từ đầu đã chọn mức Ngắn và quá trình phân tích kết thúc mà không có mô tả dùng được, Sonarpad giờ sẽ bỏ qua lần phân tích Gemini thứ hai dư thừa và, khi có mô tả đã tạo có thể tái sử dụng, sẽ hỏi trực tiếp có dùng chế độ dự phòng cuối cùng cho phép chồng lên lời thoại hay không. Nếu mức ban đầu là Tiêu chuẩn hoặc Chi tiết, lần thử Ngắn vẫn được giữ ngay cả khi các khoảng nghỉ rất ngắn: khi đó nó cũng giúp tạo mô tả ngắn hơn cho chế độ dự phòng cuối cùng nếu cần, giảm thời gian lời mô tả chồng lên hội thoại. Pyannote, bridge Gemini và các quy tắc bình thường về khoảng lặng và căn chỉnh thời gian vẫn không thay đổi.

Ghi podcast
1. Đã thêm fallback thận trọng cho lỗi vị trí thiết bị từ một số driver micro WASAPI có vấn đề, mà không thay đổi ghi âm trên các hệ thống đang hoạt động tốt. Fallback chỉ kích hoạt khi sai lệch vị trí kéo dài: 24 lần liên tiếp hoặc ít nhất 80% trong 64 gói sạch. Các cờ WASAPI `DATA_DISCONTINUITY` thật và lỗi timestamp vẫn được ưu tiên, còn thu âm hệ thống không thay đổi.

YouTube và phát trực tuyến
1. Đã sửa lỗi tải YouTube thất bại khi bắt đầu từ menu ngữ cảnh của kết quả. Các lỗi yt-dlp đã biết đối với video chỉ dành cho thành viên kênh giờ được chuyển thành thông báo Sonarpad đã bản địa hóa thay vì hiển thị nguyên văn tiếng Anh. Sau khi đóng lỗi, Sonarpad chỉ khôi phục tiêu điểm khi vòng lặp menu ngữ cảnh/modal gốc đã thực sự kết thúc, nhờ đó quay lại danh sách kết quả một cách ổn định với bàn phím hoạt động. Quy trình tải xuống thành công bình thường không thay đổi.

2. Bộ lọc phòng ngừa đã được đồng bộ với SonarTube trên di động: trong kết quả tìm kiếm và khi duyệt kênh/danh sách phát, các video mà YouTube/yt-dlp không trả về dữ liệu lượt xem sẽ được ẩn. Kênh và danh sách phát vẫn hiển thị, còn video thực sự có 0 lượt xem vẫn được giữ lại. Xử lý lỗi đã bản địa hóa cho nội dung chỉ dành cho thành viên vẫn là phương án dự phòng thứ hai. Tải hàng loạt danh sách phát không thay đổi.

Phiên bản 0.9.8 – 2026-09-12

Mô tả âm thanh bằng AI
1. Đã thêm cơ chế khôi phục thận trọng cho xuất âm thanh đa kênh mà không thay đổi pipeline của các tệp vốn đã hoạt động. Sonarpad vẫn dùng bố cục kênh gốc trước và chỉ bổ sung khung PCM cuối bị thiếu khi cần. Nếu WAV trung gian đa kênh vẫn thất bại vì số mẫu không phải bội số của số kênh, Sonarpad tự động thử lại riêng lần xuất đó ở stereo. Các lần xuất mono, stereo và đa kênh vốn thành công không thay đổi.

Chế độ tối và khả năng truy cập
1. Đã sửa lỗi chế độ tối can thiệp vào các hộp thoại Windows gốc và thông báo xác nhận. Sonarpad không còn áp dụng subclass giao diện tối tùy chỉnh cho cây hộp thoại hệ thống `#32770`, vì vậy hộp thoại Mở/Lưu, xuất chẩn đoán và MessageBox vẫn do Windows quản lý và nhận đúng focus bàn phím/NVDA. Đồng thời sửa thời gian sống của phần mở rộng ZIP mặc định trong hộp thoại Lưu chẩn đoán.

Phiên bản 0.9.7 – 2026-09-11

Mô tả âm thanh bằng AI
1. Đã thêm tùy chọn tạo mô tả âm thanh trong tệp video gốc. Khi bật, Sonarpad giờ ưu tiên MP4: luồng video gốc được sao chép mà không mã hóa lại và bản âm thanh mô tả đã trộn được chèn vào. Nếu FFmpeg báo lỗi tương thích vùng chứa hoặc ghi gói khi tạo MP4, Sonarpad tự động thử lại cùng lần xuất dưới dạng MKV, vẫn không mã hóa lại video. Người dùng cũng có thể chọn MKV trực tiếp. Các khoảng dừng mở rộng bị bỏ qua trong chế độ này để giữ âm thanh và video đồng bộ.

2. Cải thiện việc phân tích lại phân đoạn trong các dự án mô tả âm thanh đã lưu. Cửa sổ giờ sử dụng quyền truy cập AI đã được cấu hình trong cửa sổ chính Tạo mô tả âm thanh, vì vậy không còn lặp lại khóa API, số dư Sonarpad AI và lựa chọn mô hình. Một phân đoạn được phân tích lại giờ giữ toàn bộ nhóm mô tả của dự án thuộc cùng đoạn phân tích thay vì chỉ mô tả đầu tiên hoặc gần nhất; tất cả mô tả trong nhóm đều được đánh dấu là đã phân tích lại và “Áp dụng phân đoạn và xuất lại MP3” áp dụng toàn bộ nhóm trong một lần. Bản xem trước của các khoảng dừng mở rộng giờ được tổng hợp trực tiếp thay vì tìm vị trí trong MP3 đã xuất, tránh trường hợp xem trước bắt đầu bằng âm thanh phim hoặc cắt mất phần mô tả.

3. Đã cải thiện cơ chế dự phòng thận trọng cho media Gemini mà không thay đổi quy trình đang hoạt động. HTTP 400 `INVALID_ARGUMENT` vẫn kích hoạt các đoạn MKV nhỏ hơn (khoảng 15 MB), sau đó là các đoạn MP4 tương thích. Nếu Gemini chấp nhận đoạn đã tải lên nhưng quá trình xử lý kết thúc ở trạng thái `FAILED`, Sonarpad tải lại chính đoạn đó một lần rồi mới chuyển sang MP4; các lần thử lại do Code 13 của máy chủ được giới hạn ở ba trước khi dùng cùng cơ chế dự phòng, tránh chờ vô hạn. Lỗi mạng, hạn mức, xác thực hoặc tổng hợp không kích hoạt đường này.

4. Đã sửa việc lưu thông tin truy cập AI khi chuyển chế độ. Khóa API Gemini cá nhân và mã truy cập Sonarpad AI giờ được lưu độc lập: chuyển giữa Khóa API cá nhân và Sonarpad AI không còn xóa thông tin của chế độ không hoạt động. Khóa Gemini cũng được lưu khi trường nhập mất tiêu điểm.

5. Đã thêm nút Hủy thực sự cho “Phân tích lại phân đoạn” và “Áp dụng phân đoạn và xuất lại MP3”. Thanh tiến trình vẫn hoạt động, còn Hủy giờ sẽ dừng việc chuẩn bị phân đoạn bằng FFmpeg, tiến trình AI, kiểm tra TTS và lần xuất cuối ngay khi giai đoạn hiện tại có thể dừng an toàn. Việc áp dụng một phân đoạn đã phân tích lại giờ mang tính giao dịch: dự án và tệp phương tiện hiện có chỉ được thay thế sau khi xuất lại thành công; nếu hủy, các tệp trước đó vẫn giữ nguyên và đề xuất phân tích lại vẫn còn để thử lại.

6. Đã sửa việc phân tích lại phân đoạn cho các mô tả nằm ngoài chunk Gemini đầu tiên. Chunk riêng lẻ giờ được gửi tới worker hiện có với dòng thời gian cục bộ bắt đầu từ 0, sau đó được ánh xạ trở lại vị trí tuyệt đối trong dự án, tránh lỗi `Invalid prepared chunk timeline at chunk 1` mà không thay đổi quy trình mô tả âm thanh thông thường.

7. Việc phân tích lại đoạn trong dự án đã lưu được làm lại để dùng cùng các kiểm tra an toàn như khi tạo mô tả âm thanh đầy đủ. Đoạn được chọn giờ trải qua cùng bước trích xuất âm thanh mono 16 kHz và phân tích lời thoại/khoảng lặng bằng Pyannote, cùng quy tắc thời gian và cơ chế dự phòng Gemini, cùng tổng hợp TTS thực tế bằng giọng của dự án và cùng bộ lập lịch cuối để đặt an toàn và dùng khoảng dừng kéo dài. Khi áp dụng đoạn, Sonarpad giữ các mốc thời gian tuyệt đối mới đã được kiểm tra và cập nhật vùng bảo vệ Pyannote của đoạn đó; giải pháp xem trước đặc biệt trước đây cho văn bản phân tích lại quá dài đã bị loại bỏ.

8. Đã sửa việc thay thế cấu trúc của đoạn sau khi phân tích lại đầy đủ. Sonarpad không còn yêu cầu đoạn vừa được kiểm tra phải có đúng cùng số mô tả như dự án đã lưu: các mô tả cũ trong chunk được thay bằng toàn bộ kết quả an toàn của quy trình đầy đủ, vì vậy một đoạn có 10 mô tả có thể đúng đắn trở thành 9 (hoặc 11). Trình chỉnh sửa dự án hiển thị ngay số lượng và thời gian mới để nghe thử, còn dự án và tệp phương tiện đã lưu không thay đổi cho đến khi áp dụng đoạn và xuất lại MP3 hoàn tất thành công.

9. Đã làm lại việc phân tích lại đoạn để coi phần vật lý được chọn như một bộ phim nhỏ độc lập thực sự. Sonarpad giờ chuyển trực tiếp bộ phim nhỏ này vào chính xác cùng hàm `create_audio_description` được dùng khi tạo đầy đủ bình thường, nhờ đó video và đường âm thanh dùng chung một dòng thời gian cục bộ và các kiểm tra Pyannote, Gemini, TTS thực, bộ lập lịch và an toàn thông thường chạy mà không có một triển khai phân tích lại riêng. Chỉ sau khi quy trình bình thường hoàn tất, các thời gian cục bộ mới được cộng độ lệch để trở về vị trí ban đầu trong phim.

Chỉnh sửa văn bản
1. Đã cải tiến “Nối các dòng bị ngắt” trong Chỉnh sửa > Văn bản. Khi không có vùng chọn, lệnh xử lý toàn bộ tài liệu; khi có vùng chọn, lệnh chỉ xử lý các dòng đã chọn. Giờ đây lệnh dựng lại các đoạn văn hoàn chỉnh bằng cách nối các dòng liên tiếp ngay cả khi một câu đã kết thúc bằng dấu câu; dòng trống vẫn là ranh giới đoạn và danh sách đánh số hoặc dấu đầu dòng được giữ nguyên.

Phiên bản 0.9.6 – 2026-09-09

1. Đã sửa lỗi treo ở một số giọng SAPI4 khi bật tính năng di chuyển con trỏ theo lời đọc. Cầu nối giờ chờ tổng hợp giọng nói hoàn tất thực sự và vẫn giữ tính năng theo dõi con trỏ.

2. Đã sửa đồng bộ giữa micrô và âm thanh hệ thống cùng tiếng lách tách do làm tròn dấu thời gian khi ghi podcast. Các bản sửa cũng áp dụng khi lưu riêng từng nguồn âm thanh.

3. Tổng hợp thuyết minh âm thanh SAPI5 giờ chạy trong các tiến trình riêng. Khi thất bại, hệ thống thử lại với ít tiến trình đồng thời hơn, giữ các mô tả đã hoàn tất và ghi nhớ giới hạn hoạt động cho giọng đó.

Phiên bản 0.9.5 – 2026-09-07

Mô tả âm thanh bằng AI
1. Cải thiện độ ổn định khi Gemini tạm thời trả về `MALFORMED_RESPONSE` mà không có nội dung sử dụng được. Sonarpad giờ sẽ thử lại đúng đoạn đó tối đa ba lần, với một khoảng chờ ngắn giữa các lần thử, thay vì dừng toàn bộ quá trình mô tả âm thanh ngay lập tức. Các phản hồi Gemini bình thường, chặn an toàn, lỗi giới hạn token và cách hoạt động hiện tại của checkpoint vẫn không thay đổi.

2. Đã sửa thêm một trường hợp hiếm gặp của lỗi `invalid Gemini chunk timeline` với một số video có các đoạn do FFmpeg chuẩn bị báo cáo độ lệch thời lượng tích lũy nhỏ. Sonarpad giữ nguyên luồng xử lý hiện tại khi timeline hợp lệ và chỉ dùng cơ chế căn chỉnh thận trọng khi timeline thông thường sẽ thất bại và tổng độ lệch nhỏ; các sai lệch lớn hoặc đáng ngờ vẫn tiếp tục báo lỗi.

3. Đã thêm dịch vụ Sonarpad AI tùy chọn cho mô tả âm thanh bằng AI. Người dùng vẫn có thể dùng khóa API Gemini của riêng mình hoặc chọn dịch vụ Sonarpad và nhập mã Sonarpad cá nhân. Mã được bảo vệ bằng Windows DPAPI. Trong chế độ dịch vụ, các đoạn video đã chuẩn bị được tải trực tiếp từ PC của người dùng lên Google thông qua URL tải lên Google tạm thời; sonarpad.com không nhận hoặc lưu trữ dữ liệu video. Backend chỉ xác thực quyền truy cập, áp dụng mô hình Gemini/cấp Standard và giới hạn sử dụng, ghi nhận mức tiêu thụ và trả về phản hồi Gemini.

4. Cải thiện việc chỉnh sửa dự án thuyết minh âm thanh đã lưu. Giờ đây có thể sửa nhiều mô tả liên tiếp mà không cần áp dụng từng thay đổi ngay lập tức. Các thay đổi được giữ trong bộ nhớ; khi nhấn “Áp dụng văn bản”, Sonarpad kiểm tra từng mô tả đã sửa với khoảng thời gian đã lưu rồi lưu tất cả thay đổi hợp lệ cùng lúc. Nếu một mô tả không vừa trong khoảng của nó, tiêu điểm sẽ quay lại mô tả đó mà không làm mất các thay đổi đang chờ khác.

5. Đã thêm “Điều chỉnh giọng nói” ngay trước “Tạo thuyết minh âm thanh”. Cửa sổ mới cho phép chọn công cụ tổng hợp, giọng nói, tốc độ và âm lượng, đồng thời có “Thử giọng”. Khi nhấn OK, tiêu điểm quay lại chính xác “Điều chỉnh giọng nói” và các giá trị đã chọn được áp dụng cho thuyết minh âm thanh sắp tạo. Nếu không dùng cửa sổ này, cách tổng hợp vẫn giữ nguyên như trước.


6. Đã mở rộng các điều khiển giọng nói trong dự án mô tả âm thanh đã lưu. Trong Sửa dự án, ngoài bộ máy và giọng nói, giờ đây còn có tốc độ, âm lượng và “Thử giọng”. Khi áp dụng các tham số giọng nói, Sonarpad kiểm tra lại toàn bộ mô tả hiện có bằng các tham số tổng hợp mới và chỉ tạo lại MP3 nếu tất cả mô tả vẫn nằm trong các khoảng thời gian đã lưu. Các khoảng không có hội thoại, thời điểm Visual Evidence, mô tả Gemini và phân tích thời gian của dự án được tái sử dụng mà không chạy lại phân tích AI.

Phiên bản 0.9.4 – 2026-09-04

Mô tả âm thanh bằng AI
1. Đã sửa lỗi với video Matroska/WebM có dấu thời gian bắt đầu nội bộ cao bất thường, có thể làm quá trình tạo mô tả âm thanh dừng lại với lỗi “invalid Gemini chunk timeline”. Sonarpad giờ chỉ chuẩn hóa thời lượng của tệp nguồn và các đoạn Gemini khi phát hiện kiểu dấu thời gian bất thường này, còn video thông thường và cách hoạt động mô tả âm thanh vốn đã ổn định vẫn không thay đổi.
2. Cải thiện ducking của mô tả âm thanh để bản trộn nghe tự nhiên hơn. Âm thanh gốc giờ được giảm nhẹ trước khi giọng mô tả bắt đầu và trở lại mức bình thường một cách từ từ sau phần mô tả; các đoạn mô tả nằm rất gần nhau sẽ giữ mức nền ổn định, tránh việc âm lượng liên tục hạ xuống rồi tăng lên.
3. Đã sửa lỗi có thể làm quá trình xuất mô tả âm thanh cuối cùng thất bại với một số tệp AVI và các nguồn khác dùng âm thanh 5.1/đa kênh khi quá trình giải mã kết thúc bằng một khung âm thanh xen kẽ chưa đầy đủ. Sonarpad giờ chỉ bổ sung an toàn cho khung cuối cùng bị thiếu đó bằng đúng số mẫu im lặng cần thiết; các khung đã đầy đủ và các tệp mono, stereo hoặc đa kênh thông thường vẫn không thay đổi.


Phiên bản 0.9.3 – 2026-09-03

Giọng SAPI5
1. Đã sửa lỗi khiến một số giọng SAPI5 cục bộ có thể không phát tiếng khi bật di chuyển con trỏ, khi đọc nhiều giọng hoặc khi tạo sách nói/MP3. Sonarpad giờ dùng một đường tổng hợp SAPI5 ra tệp hoạt động ổn định trên Windows và vẫn cho phép hủy trong khi tổng hợp, còn phát trực tiếp thông thường không thay đổi.
2. Đã sửa vị trí con trỏ khi đọc hội thoại bằng nhiều giọng. Các thẻ giọng nói do Sonarpad tự động chèn cho hội thoại giờ chỉ được xem là siêu dữ liệu phát lại, không còn được tính là ký tự trong trình soạn thảo, vì vậy sau F4 hoặc F6 con trỏ không còn nhảy lên trước văn bản thật. Việc đọc bằng một giọng và các thẻ <voice> được viết rõ trong tài liệu vẫn không thay đổi.

Mô tả âm thanh bằng AI
1. Đã thêm hộp kiểm “Hiển thị khóa API” ngay sau trường khóa API Gemini. Theo mặc định hộp này tắt; khi bật, toàn bộ khóa sẽ tạm thời được hiển thị để người dùng kiểm tra xem khóa đã được dán đầy đủ hay chưa. Khi mở lại cửa sổ, khóa luôn được ẩn trở lại.

Podcast và Wikipedia
1. Sau khi lưu bản ghi podcast, Sonarpad giờ sẽ hỏi có muốn mở thư mục chứa tệp đã lưu hay không, giống như sau khi lưu nội dung YouTube/streaming.
2. Khi nhập thêm một bài viết Wikipedia vào trình soạn thảo đã có văn bản, bài viết mới giờ được thêm vào cuối thay vì chèn lên đầu. Con trỏ được đặt ở đầu bài viết vừa nhập.


Phiên bản 0.9.2 – 2026-09-02

Mô tả âm thanh bằng AI
1. Đã sửa lỗi có thể khiến mô tả âm thanh bằng AI thất bại trong bước xuất MP3 cuối cùng với các video có âm thanh đa kênh, chẳng hạn như 5.1. Sonarpad giờ tự động chuyển âm thanh đa kênh xuống stereo chỉ khi cần cho việc mã hóa MP3, không thay đổi các bản xuất mono hoặc stereo.
2. Khi bắt đầu tạo mô tả âm thanh bằng AI cho video có nhiều bản âm thanh, Sonarpad giờ sẽ hỏi bản nào cần dùng trước khi xử lý. Hộp tổ hợp có thể truy cập được có thể thay đổi bằng các phím mũi tên; OK bắt đầu mô tả âm thanh với bản đã chọn, còn Hủy sẽ đóng cửa sổ mô tả âm thanh và đưa tiêu điểm trở lại trình soạn thảo Sonarpad.

YouTube và phát trực tuyến
1. Đã sửa lỗi khiến khi bắt đầu mô tả âm thanh bằng AI cho video ở trang 2 hoặc các trang sau của danh sách phát hay kênh YouTube, cửa sổ chọn YouTube có thể mở lại và lấy tiêu điểm khỏi cửa sổ mô tả âm thanh. Sonarpad giờ đóng bộ chọn đúng cách mà không quay lại các trang trước.
Phiên bản 0.9.1 – 2026-09-01

Tải xuống YouTube
• Đã sửa lỗi khiến cửa sổ tiến trình tải YouTube/streaming có thể liên tục trở lại phía trước sau khi chuyển sang ứng dụng khác bằng Alt+Tab. Việc tải xuống giờ tiếp tục ở chế độ nền mà không giành lại tiêu điểm.
• Cải thiện khả năng tiếp cận của tiến trình tải xuống. Khi quay lại cửa sổ tiến trình, trình đọc màn hình có thể đọc trạng thái hiện tại và phần trăm. Với danh sách phát, Sonarpad cũng thông báo số thứ tự mục hiện tại, tổng số mục và tiêu đề.
• Đã sửa các cảnh báo treo giả từ watchdog trong các lần tải xuống và chuyển đổi dài khi cửa sổ tiến trình vẫn phản hồi.
• Đã thêm hộp kết hợp Định dạng cho tải xuống danh sách phát. Từ danh sách video, nhấn Tab để chọn MP4, MP3, M4A, OPUS, OGG, WAV hoặc FLAC trước khi bắt đầu tải xuống nhiều mục.
• Đã tổ chức lại việc lưu nội dung streaming. Định dạng và chất lượng giờ được chọn khi lưu thay vì trong cửa sổ tìm kiếm streaming ban đầu. “Lưu media” mở một hộp thoại chung cho Định dạng và Chất lượng, còn tải playlist có cả hai hộp kết hợp.

Mô tả âm thanh bằng AI
• Đã sửa lỗi có thể khiến mô tả âm thanh bằng AI không khởi động với một số video MKV. Sonarpad giờ xử lý đáng tin cậy hơn các video có dấu thời gian không đều hoặc bị thiếu.

Phiên bản 0.9.0 – 2026-08-31

Mô tả âm thanh bằng AI — tính năng chính mới
• Đã thêm “Tạo mô tả âm thanh bằng AI” trong Công cụ > Đa phương tiện. Sonarpad phân tích âm thanh để tìm các khoảng không có lời thoại, tạo mô tả bằng Gemini và dùng các bộ máy giọng nói đã có, tránh nói chồng lên hội thoại.
• Cải thiện đồng bộ giữa nội dung đang xảy ra trong video và phần mô tả, đồng thời tự động kiểm tra thời gian do Gemini tạo.
• “Bật khoảng dừng mở rộng” mặc định không được chọn. Có thể bật tùy chọn này với nội dung có nhiều hội thoại hoặc ít khoảng trống để chèn được các mô tả dài hơn.
• Sonarpad có thể thử nhận diện nhân vật và dùng tên của họ. Danh mục nhân vật có thể được giữ giữa các tập của một loạt phim để cải thiện tính liên tục.
• Có thể lưu dự án, chỉnh sửa mô tả sau đó và xuất lại mà không phải tạo lại toàn bộ bằng Gemini.
• Nếu quá trình bị gián đoạn, Sonarpad giữ lại tiến độ và cho phép tiếp tục mô tả âm thanh. Khi hết hạn mức Gemini, có thể chờ, đổi mô hình hoặc dừng mà không mất phần công việc đã hoàn thành.
• Cửa sổ cho phép chọn ngôn ngữ, mức chi tiết, mô hình Gemini, bộ máy giọng nói và giọng đọc, đồng thời ghi nhớ các tùy chọn đã dùng.
• Mô-đun có sẵn trong cả 17 ngôn ngữ của Sonarpad. Trong lúc tạo, giao diện chỉ hiển thị tiến độ, trạng thái hiện tại và Hủy; khi hoàn tất có thể mở MP3 trực tiếp trong trình phát nội bộ.

Sách điện tử và tài liệu
• Đã thêm nhập Kindle không DRM ở các định dạng MOBI, AZW và AZW3, với văn bản và chương có trong trình soạn thảo và chỉ mục.
• Đã thêm hỗ trợ DAISY 2.02 và DAISY 3. Sách nói DAISY dùng trình phát nội bộ của Sonarpad và tôn trọng điều hướng cũng như giới hạn chương.
• Kindle và DAISY được nhập mà không ghi đè tệp gốc; Kindle có DRM bị từ chối rõ ràng.
• Đã sửa “Lưu thành” cho EPUB: khi chọn TXT hoặc định dạng khác, phần mở rộng đã chọn giờ được dùng và EPUB gốc vẫn gắn với tài liệu đang mở.

RSS và bài viết
• Đã thêm chọn nhiều bài viết RSS để xóa nhiều bài trong một thao tác.
• RSS giờ hỗ trợ các thư mục thực sự được giữ nguyên khi nhập và xuất OPML, kể cả thư mục trống.
• Các feed có thể được sắp xếp lại trong thư mục hiện tại bằng Di chuyển lên, Di chuyển xuống, Di chuyển lên đầu, Di chuyển xuống cuối và Di chuyển đến vị trí.

Khả năng tiếp cận, hướng dẫn và giao diện
• Các hướng dẫn Sonarpad đã được sắp xếp lại với mục lục và bổ sung hướng dẫn đầy đủ về Mô tả âm thanh bằng AI.
• Đã sửa lỗi bản dịch tiếng Đức có thể khiến Mở, Lưu thành và các hộp thoại chọn tệp khác không xuất hiện.

Giọng nói và ngôn ngữ
• Danh mục Google TTS có thể tải xuống đã tăng từ 104 lên 156 gói và từ 53 lên 81 biến thể ngôn ngữ.
• Đã thêm các gói Google TTS mới và tên bản địa hóa cho nhiều ngôn ngữ hơn trong toàn bộ giao diện.

Phiên bản 0.8.4 – 2026-07-24

Chỉnh sửa tài liệu EPUB
• Sonarpad giờ đây không chỉ mở được tài liệu EPUB mà còn có thể chỉnh sửa và lưu lại ở định dạng EPUB, đồng thời giữ nguyên định dạng ban đầu, mục lục, chú thích cuối trang, hình ảnh, bảng kiểu, siêu dữ liệu và các liên kết nội bộ.
• Định dạng EPUB có trong hộp thoại “Lưu thành” đối với tài liệu được mở từ tệp EPUB. Khi lưu, chỉ phần văn bản đã thay đổi được cập nhật và cấu trúc của sách vẫn được giữ nguyên.

Độ tin cậy của sách nói
• Đã sửa lỗi không liên tục khiến một đơn vị tổng hợp bị âm thầm loại bỏ sau năm lần Google TTS thất bại, làm sách nói cuối cùng có thể thiếu một phần văn bản.
• Các đơn vị Google giờ được thử lại cho đến khi thành công hoặc người dùng hủy. Việc khởi động các tiến trình được giãn cách để giảm xung đột tạm thời với Chrome và tệp; Sonarpad cũng dừng quá trình thay vì lưu một sách nói bị thiếu đoạn.
• Sách nói Edge giờ sẽ thử lại không giới hạn cố định đối với các lỗi tạm thời về mạng, WebSocket, hết thời gian chờ, giới hạn dịch vụ và âm thanh không hợp lệ, cho đến khi thành công hoặc người dùng hủy, kể cả khi dùng giọng hỗn hợp và chia theo thời lượng. SAPI4 và SAPI5 vẫn dùng cơ chế thử lại thích ứng nhưng hữu hạn; nếu một đoạn tiếp tục thất bại, Sonarpad sẽ dừng mà không lưu sách nói không đầy đủ.

Điều hướng thư viện số
• Kết quả của LibriVox, Internet Archive và Project Gutenberg giờ dùng điều hướng theo trang giống YouTube: “Quay lại kết quả trước” nằm ở đầu danh sách và “Chuyển đến kết quả tiếp theo” nằm ở cuối.
• Đã sửa việc chuyển tiêu điểm trong LibriVox: khi mở sách hoặc chương, tiêu điểm NVDA không còn chuyển về trình soạn thảo chính trước khi danh sách tiếp theo hoặc trình phát được mở.
• Đã thêm cơ chế bảo vệ tiêu điểm trong khi tìm kiếm và tải sách LibriVox: cửa sổ tải đã bản địa hóa luôn ở phía trước trong suốt yêu cầu, ngăn tiêu điểm NVDA chuyển sang Command Prompt, Windows Terminal hoặc ứng dụng khác.

Tải danh sách phát YouTube
• Đã thêm lệnh chọn nhiều mục có khả năng truy cập cho danh sách phát YouTube, cho phép chọn video cần tải mà không thay đổi lệnh “Lưu phương tiện” hiện có của mục đang phát.
• Các mục đã chọn được tải lần lượt bằng định dạng và chất lượng đã chọn khi mở danh sách phát, được đặt tên có số thứ tự giữ nguyên trật tự ban đầu và được lưu trong một thư mục riêng bên trong thư mục Phương tiện đã cấu hình.
• Cửa sổ có các lệnh “Chọn tất cả” và “Bỏ chọn tất cả”, thông báo số mục đã chọn, cho phép hủy mà vẫn giữ các tệp đã hoàn tất và báo rõ các mục không thể tải xuống.
• Các mục trong danh sách phát giờ là hộp kiểm gốc của Windows: trình đọc màn hình tự động thông báo tiêu đề, loại điều khiển và trạng thái đã chọn hoặc chưa chọn, không thêm từ vào tiêu đề hiển thị và không dùng thông báo giọng nói cưỡng bức.

Phiên bản 0.8.3 – 2026-07-23

Chế độ tối
• Đã thêm chế độ tối, có thể bật trong menu Xem và được lưu trong tùy chọn của người dùng.
• Giao diện tối được áp dụng cho trình soạn thảo, menu, cửa sổ phụ và các điều khiển chính; màu chữ được điều chỉnh để duy trì khả năng đọc và trợ năng.

Ngôn ngữ tiếng Đức
• Đã thêm tiếng Đức làm ngôn ngữ giao diện hoàn chỉnh, có thể chọn trong Tùy chọn.
• Tin tức và RSS, kiểm tra chính tả, lịch cùng toàn bộ trích dẫn, quyên góp, hướng dẫn và nhật ký thay đổi đều có đầy đủ bằng tiếng Đức.

Tiếng Bồ Đào Nha Brazil và Google Tin tức
• Đã thêm tiếng Bồ Đào Nha Brazil như một ngôn ngữ giao diện đầy đủ, tách biệt với tiếng Bồ Đào Nha tại Bồ Đào Nha và có thể chọn trong Tùy chọn.
• Toàn bộ giao diện, lịch và mọi câu trích dẫn, kiểm tra chính tả, thông tin quyên góp, hướng dẫn và nhật ký thay đổi đều có bản tiếng Bồ Đào Nha Brazil.
• Google Tin tức hiện hỗ trợ bản địa hóa Brazil, các danh mục Brazil và các nguồn RSS Brazil mặc định riêng biệt.
• Khi nguồn cấp cung cấp, các nguồn liên quan của cùng một tin được hiển thị dưới dạng mục con có thể truy cập trong cây.

LibriVox
• Đã tối ưu hóa tìm kiếm LibriVox để tránh gửi quá nhiều yêu cầu đến dịch vụ và làm treo giao diện. Việc quét danh mục trên diện rộng đã được loại bỏ, số lần thử được giảm và thời gian chờ ngắn hơn được áp dụng.

Tổng hợp giọng nói
• Các chuỗi gồm ba dấu chấm trở lên giờ được chuẩn hóa trước khi đọc, tránh việc một số giọng phát âm “chấm chấm” hoặc tạo ra các đoạn chỉ gồm dấu câu.

Bài viết liên quan trên Google Tin tức
• Với mỗi tin tức, các bài viết liên quan sẽ được hiển thị khi có, tức là những bài viết khác nói về cùng một tin. Để đọc chúng, chỉ cần mở rộng bài viết chính khi Sonarpad thông báo rằng có bài viết liên quan. Nếu không muốn mở rộng phần này, chỉ cần nhấn Enter trên bài viết chính và đọc tin như vẫn làm trước đây.
• Các bài viết liên quan giờ sử dụng cùng hệ thống đã đọc/chưa đọc như bài viết chính, bao gồm thông báo hỗ trợ tiếp cận, ngày giờ, lưu trạng thái và giữ nguyên trạng thái sau khi cập nhật nguồn hoặc khởi động lại Sonarpad.

Thông báo trong các phần sách nói
• Đã thêm hộp kết hợp “Thông báo ở đầu mỗi phần” vào Tùy chọn âm thanh. Với sách nói được chia thành nhiều tệp, mỗi phần có thể bắt đầu mà không có thông báo, bằng tên sách, tên sách và số phần, tên tệp hoặc tên tệp và số phần.

Phiên bản 0.8.2 – 2026-07-17

Thư viện số và sách nói
• Đã thêm Project Gutenberg, cho phép tìm kiếm theo tiêu đề hoặc tác giả và chọn ngôn ngữ.
• Sách EPUB từ Project Gutenberg được tải xuống thư mục Documents\Sonarpad\Documents; khi hoàn tất, Sonarpad sẽ hỏi có muốn mở sách ngay trong trình soạn thảo hay không.
• Đã thêm Internet Archive để tìm kiếm và nghe các bộ sưu tập âm thanh, bao gồm chương trình phát thanh cũ, bài phát biểu và nhạc trực tiếp.
• Đã thêm LibriVox để tìm sách nói theo tiêu đề hoặc tác giả và phát trực tiếp từng chương bằng cùng trình phát được dùng cho podcast.
• Ba chức năng mới có trong menu Công cụ và, khi bật nhóm menu, trong phần Đọc.

Phiên âm thanh dài
• Đã sửa lỗi phiên âm các tệp âm thanh dài: âm thanh giờ được tự động chia thành các phần 15 phút, phiên âm lần lượt rồi ghép lại, tránh các lỗi có thể xảy ra với bản ghi dài.

YouTube
• Các thao tác hữu ích nhất trước đây chỉ có thể truy cập sau khi mở video YouTube và vào menu Phát giờ cũng có sẵn trực tiếp trong menu ngữ cảnh của chính video đó, chẳng hạn như “Chuyển âm thanh hiện tại thành văn bản”, “Tạo thuyết minh hình ảnh bằng AI” và “Lưu media”, giúp sử dụng thuận tiện hơn.
• Đã thêm lệnh “Sao chép liên kết”, cũng có thể dùng bằng Ctrl+C, để sao chép URL của video, danh sách phát hoặc kênh YouTube đang chọn vào bảng tạm.

Phiên bản 0.8.1 – 2026-07-16

Tổng hợp giọng nói Google
• Đã sửa lỗi khởi động Google TTS trên một số hệ thống Windows, nơi các kết nối được máy chủ trình duyệt nội bộ chấp nhận kế thừa chế độ socket không chặn, gây lỗi 10035 và khiến các giọng đã tải xuống không thể phát âm.
• Sonarpad giờ chờ bộ máy WASM của Chrome hoặc Edge tải xong hoàn toàn trước khi nghe thử giọng hoặc đọc bằng F5, tránh lỗi “Chrome WASM TTS engine was not loaded”.
• Trình duyệt ẩn tắt tính năng dịch trang và khả năng truy cập của tiến trình kết xuất để tránh thông báo như “Dịch trang” và không gây nhiễu các lệnh đọc.
• Bảng “Giọng nói trong trình soạn thảo” giờ hiển thị nút “Quản lý giọng nói Google...” khi chọn bộ máy Google và cập nhật ngay danh sách giọng đã cài đặt sau khi đóng trình quản lý.
• Cảnh báo về gói phụ thuộc khi xóa gói giọng Google hiện đã được dịch sang tất cả ngôn ngữ giao diện.

Trải nghiệm cập nhật
• Sau khi cập nhật tự động, cửa sổ hoàn tất kèm nhật ký thay đổi sẽ mở sau khi việc khôi phục tiêu điểm ban đầu kết thúc và luôn ở phía trước, thay vì chỉ xuất hiện sau khi nhấn Tab.

Tài liệu PDF
• Đã sửa các tệp PDF có văn bản nhúng chứa ký tự NUL khiến nội dung bị cắt tại ký tự đầu tiên khi tải vào trình soạn thảo.
• Khi pdf-extract trả về ký tự NUL nhúng, Sonarpad sẽ thử lại bằng PDFium; mọi ký tự NUL còn lại được loại bỏ trước khi gửi văn bản tới các điều khiển Windows, nhờ đó phần còn lại của tài liệu được giữ nguyên.

Khả năng truy cập của menu
• Đã loại bỏ việc tính ký tự gợi nhớ trong lúc chạy: phím truy cập giờ được ghi rõ trong cả 15 bản dịch giao diện và luôn giữ nguyên giữa các lần khởi động.
• Đã kiểm tra mọi mục ổn định trong menu chính và menu con, bao gồm Phát, lựa chọn phông chữ, Lưu hình ảnh và Hiển thị mục lục EPUB; các ký tự gợi nhớ bị thiếu hoặc trùng giữa các mục cùng cấp được sửa trực tiếp trong bản dịch.
• Các kiểm thử tự động giờ chỉ xác thực bản dịch và sẽ thất bại nếu ký tự gợi nhớ bị thiếu, không hợp lệ hoặc trùng; chúng không còn thay đổi nhãn menu trong lúc chạy.
• Với menu đặc biệt dài mà nội dung dịch không cung cấp đủ ký tự khác nhau, một phím truy cập dạng số rõ ràng sẽ được hiển thị theo định dạng Windows chuẩn “(&1)”.

Phiên bản 0.8.0 – 2026-07-15

Từ điển trực tuyến
• Đã thêm tiếng Đức vào từ điển trực tuyến Wiktionary.
• Định nghĩa và từ đồng nghĩa tiếng Đức giờ được nhận diện đúng theo cấu trúc riêng của Wiktionary tiếng Đức.

Độ tin cậy của sách nói SAPI5
• Việc tạo sách nói SAPI5 vẫn sử dụng tối đa 12 worker song song khi giọng đã chọn tạo kết quả đáng tin cậy.
• Mỗi phần được kiểm tra theo kích thước tệp, thời lượng ước tính và phép so sánh thận trọng với văn bản được giao.
• Các phần bị thiếu hoặc đáng ngờ sẽ tự động được tạo lại với mức song song giảm dần: 12, 8, 6, 4, 2 và cuối cùng là 1 worker. Chỉ các phần có vấn đề mới được lặp lại.
• Giới hạn đáng tin cậy được ghi nhớ riêng cho từng giọng SAPI5, không làm chậm các giọng hoạt động đúng với 12 worker.
• Kiểm tra cuối ngăn Sonarpad âm thầm chấp nhận tệp MP3 ngắn hơn nhiều so với các phần đã tạo.
• Chi tiết được ghi vào `sapi5_audiobook_diagnostic.log`.
• Mỗi đơn vị tổng hợp SAPI5 giờ chạy trong một tiến trình Sonarpad riêng và ẩn. Nếu giọng của bên thứ ba bị lỗi, chỉ worker đó đóng lại còn ứng dụng chính vẫn mở.
• Ngay trong lần tạo sách nói hiện tại, các phần chưa hoàn tất được thử lại ngay với mức song song thấp hơn kế tiếp; các phần đã được xác thực vẫn được giữ lại.
• Khôi phục ở lần khởi động tiếp theo chỉ còn là lớp bảo vệ bổ sung khi ứng dụng chính hoặc máy tính bị gián đoạn.

Tiến trình sách nói SAPI4
• Số tiến trình SAPI4 do người dùng chọn giờ được tôn trọng tới giới hạn kỹ thuật 64; giới hạn ẩn 16 trước đây đã bị loại bỏ.
• Số lượng thực tế chỉ giảm khi sách nói có ít đơn vị công việc hơn số đã yêu cầu.
• Nếu một hoặc nhiều tiến trình cầu nối SAPI4 thất bại, các phần đã hoàn tất được giữ lại và chỉ các đơn vị lỗi được tự động thử lại với mức song song giảm dần.
• Sonarpad giờ kiểm tra mã thoát của cầu nối SAPI4 và từ chối các phần âm thanh rỗng hoặc không hợp lệ.

Cấu hình proxy
• Đã thêm trường riêng cho cổng proxy trong phần cài đặt mạng.
• Cổng có thể được nhập độc lập với địa chỉ proxy, được kiểm tra trong khoảng từ 1 đến 65535 và thay thế đúng cổng đã có trong URL.

Tìm radio theo ngôn ngữ và quốc gia
• Bộ lọc Ngôn ngữ và Quốc gia giờ được cập nhật bằng tất cả các mục có trong danh mục Radio Browser thay vì bị giới hạn trong một danh sách cố định.
• Tên ngôn ngữ giờ được nhận diện ngay cả khi Radio Browser cung cấp bằng hệ chữ khác, tên bản địa, dạng viết tắt hoặc tổ hợp nhiều ngôn ngữ, rồi được hiển thị bằng ngôn ngữ giao diện hiện tại. Các giá trị không phải ngôn ngữ thực, chẳng hạn số, thể loại nhạc, quốc gia hoặc nhãn chung, sẽ bị lọc bỏ.
• Danh mục được cập nhật trong nền và vẫn có danh sách dự phòng khi không thể kết nối với Radio Browser.
• Các mục ngôn ngữ Radio Browser trở nên giống hệt nhau sau khi dịch giờ được gộp thành một mục duy nhất trong hộp danh sách, tránh các bước im lặng với trình đọc màn hình.

Cải tiến quan trọng: đồng bộ giữa giọng đọc và con trỏ
• Khả năng đồng bộ giữa giọng đọc và việc di chuyển con trỏ đã được cải thiện đáng kể cho tất cả các bộ máy giọng nói được hỗ trợ.
• Khi bật tùy chọn “Di chuyển con trỏ trong khi đọc”, Sonarpad sử dụng một hệ thống tiến trình chung cho Microsoft Edge Neural, Google TTS, SAPI4, SAPI5 và OneCore.
• Con trỏ bám chính xác hơn vào phần văn bản đang thực sự được đọc, với cách chia câu và đoạn câu nhất quán hơn.
• Đã giảm rõ rệt tình trạng con trỏ đi trước, chậm, nhảy bất thường và sự khác biệt giữa các bộ máy giọng nói.
• Vị trí chính xác được giữ tốt hơn sau khi tạm dừng, tiếp tục, tìm kiếm trong tài liệu hoặc đổi bộ máy giọng nói.

Ghi podcast thành các tệp riêng
• Đã thêm tùy chọn “Lưu micrô và âm thanh hệ thống hoặc ứng dụng thành các tệp riêng”.
• Khi ghi đồng thời micrô và một nguồn khác, Sonarpad có thể tạo một tệp chỉ chứa micrô và một tệp thứ hai chứa âm thanh hệ thống, một ứng dụng hoặc các ứng dụng đã chọn.
• Chế độ tách nguồn hỗ trợ cả MP3 và WAV.
• Khi tùy chọn bị tắt, Sonarpad vẫn tạo một tệp trộn duy nhất như trước.
• Các tệp riêng giúp điều chỉnh âm lượng, loại bỏ tiếng ồn và chỉnh sửa podcast, phỏng vấn và hướng dẫn dễ dàng hơn.

Lên lịch ghi radio
• Giờ đây có thể lên lịch ghi radio trước.
• Có thể chọn đài, ngày, giờ và phút bắt đầu cùng thời lượng.
• Hỗ trợ thời lượng tùy chỉnh từ 1 đến 1.440 phút.
• Bản ghi có thể chạy một lần, hằng ngày hoặc hằng tuần.
• Cửa sổ hiển thị rõ hơn các bản ghi đang chạy và đã lên lịch, ngày giờ dự kiến, thời lượng và thời gian còn lại.
• Có thể dùng Windows Task Scheduler để tự động bắt đầu ghi ngay cả khi Sonarpad chưa mở.

Lịch
• Đã thêm lịch đầy đủ, có thể sử dụng hoàn toàn bằng bàn phím.
• Có thể xem ngày trước và ngày sau, nhanh chóng trở về hôm nay và kiểm tra ngày lễ hoặc ngày kỷ niệm.
• Đã thêm vị thánh trong ngày và câu trích dẫn trong ngày, có thể đọc, nghe hoặc sao chép.
• Có thể tạo, sửa, xóa, hoãn và đánh dấu lời nhắc là hoàn tất.
• Thông báo có thể xuất hiện đúng giờ hoặc sớm hơn và hoạt động qua lịch Windows ngay cả khi Sonarpad đã đóng.

Thời tiết
• Đã thêm mục dự báo thời tiết.
• Có thể tìm thành phố và nhanh chóng mở lại các địa điểm đã xem gần đây.
• Có thông tin thời tiết hiện tại, nhiệt độ, mức thấp và cao, độ ẩm, khả năng mưa và dự báo những ngày tiếp theo.
• Có thể chọn độ C, độ F hoặc tự động.

Phim đang chiếu
• Đã thêm mục xem các phim đang chiếu tại rạp và các phim sắp phát hành.
• Có tìm kiếm theo tên, nội dung, ngày phát hành và phát đoạn giới thiệu.

Tổng hợp giọng nói Google
• Đã tích hợp Google TTS để đọc tài liệu và tạo sách nói.
• Đã thêm trình quản lý giọng để xem, lọc theo ngôn ngữ, tải xuống và xóa các giọng không còn cần thiết.
• Có thể điều chỉnh tốc độ, âm lượng và cao độ.
• Cao độ của giọng Google Natural được áp dụng trực tiếp bởi bộ máy để cho kết quả tự nhiên và ổn định hơn.
• Đã cải thiện độ phản hồi và độ tin cậy của Google TTS, với giới hạn thời gian tổng hợp thích ứng theo tốc độ giọng.
• Đã giảm thời gian chờ không cần thiết và cải thiện xử lý lỗi, gián đoạn.

Mục lục EPUB
• Sonarpad giờ nhận diện mục lục được nhúng trong sách EPUB.
• Chương trình thông báo khi có mục lục và có thể mở từ menu Xem.
• Chương và mục con được hiển thị theo cấu trúc phân cấp.
• Nhấn Enter để chuyển ngay đến vị trí đã chọn.

Tin tức và nguồn RSS
• Mục Tin tức được mở rộng với các công cụ tìm kiếm và sắp xếp mới.
• Đã thêm lựa chọn ngôn ngữ tin tức.
• Có thể tìm trong nguồn RSS và đọc tin của thành phố mình.
• Có thể duyệt, thêm vào bộ sưu tập cá nhân và gửi nguồn RSS cho cộng đồng Sonarpad.

Ghi podcast
• Có thể ghi chỉ micrô, toàn bộ âm thanh hệ thống, một ứng dụng, nhiều ứng dụng đã chọn hoặc micrô và ứng dụng cùng lúc.
• Có thể chọn thiết bị micrô và nguồn âm thanh, điều chỉnh âm lượng riêng và theo dõi mức âm lượng theo thời gian thực.
• Đã thêm tạm dừng và tiếp tục, đầu ra MP3 hoặc WAV, chọn bitrate MP3 và thư mục đích.
• Có thể giữ máy tính hoạt động trong khi ghi.

Radio
• Mục Radio đã được tổ chức lại đáng kể.
• Có thể tìm đài theo tên hoặc văn bản tự do, ngôn ngữ, quốc gia, thành phố, thể loại nhạc hoặc danh mục.
• Đã cải thiện quản lý yêu thích và thêm cách xóa nhanh toàn bộ bộ lọc.
• Có thể gửi đài cho cộng đồng Sonarpad.
• Đã thêm ghi trực tiếp, chế độ “Ghi và phát”, danh sách bản ghi cùng khả năng quản lý và xóa.
• Bản ghi radio được lưu trong thư mục riêng bên trong thư mục ghi âm chính.

Phát đa phương tiện
• Độ ổn định của trình phát đa phương tiện đã được cải thiện đáng kể.
• Đã sửa lỗi có thể làm mpv bị treo và cải thiện giao tiếp với trình phát.
• Cải thiện việc mở các loại tệp đa phương tiện khác nhau.
• Sonarpad giờ ghi nhớ mức âm lượng đã dùng.
• Cải thiện xử lý luồng và bản ghi.
• Sửa việc mở tệp từ Windows bằng nhấp đúp hoặc “Mở bằng”.

Tài liệu PDF
• Đã thêm khả năng nhận diện các trường biểu mẫu trong PDF.
• Sonarpad có thể tìm trường có thể điền, trình bày chúng dưới dạng văn bản dễ tiếp cận, cho phép sửa và lưu dữ liệu vào PDF.
• Đã sửa cách tính vị trí con trỏ khi đọc, đặc biệt với ký tự nhiều byte và cấu trúc phức tạp.

Khả năng tiếp cận và bàn phím
• Cải thiện các lệnh chỉnh sửa thông thường trong toàn bộ chương trình.
• Sao chép, cắt, dán, chọn tất cả, hoàn tác và làm lại được gửi đúng đến trường đang có tiêu điểm, kể cả cửa sổ phụ và hộp thoại.
• Đã sửa lỗi cập nhật màn hình chữ nổi.
• Cải thiện quản lý tiêu điểm và sửa lựa chọn ngôn ngữ trong Wikipedia.
• Đã thêm tùy chọn nhóm các chức năng trong menu Công cụ theo danh mục.
• Đã thêm hành động có thể cấu hình để nhanh chóng mở Lịch, Thời tiết và Phim đang chiếu.

Sách nói
• Cải thiện việc tạo sách nói khi hộp thoại hoặc cửa sổ phương thức đang mở.
• Quản lý tiến trình đáng tin cậy hơn và bỏ qua các cập nhật âm thanh đã cũ.
• Google TTS cũng có thể dùng để tạo sách nói với điều khiển tốc độ, âm lượng và cao độ.

Trí tuệ nhân tạo
• Đã cập nhật mô hình Gemini mặc định thành `gemini-3.5-flash`.

Sửa lỗi chung
• Sửa một số lỗi treo khi phát bằng mpv.
• Sửa việc mở một số tệp âm thanh và video.
• Cải thiện xử lý lệnh gửi đến trình phát.
• Sửa việc khôi phục con trỏ trong khi đọc.
• Cải thiện độ ổn định khi tạo sách nói.
• Cải thiện tổng thể việc xử lý đa phương tiện, RSS, radio và EPUB.

Phiên bản 0.7.1 – 2026-05-13

Tính năng mới và cải tiến
• Đã tạo trang web chính thức sonarpad.com, một điểm tham khảo mới để theo dõi những tin tức mới nhất, tải xuống phiên bản mới nhất của chương trình, đọc bình luận của khách truy cập và, trong tương lai, nghe tất cả podcast của Sonarpad. Mục “Truy cập sonarpad.com” cũng đã được thêm vào menu Trợ giúp, để mở nhanh trang web chính thức.
• Đã sửa lỗi khiến các tệp có dấu hoặc ký tự đặc biệt gây lỗi khi bắt đầu phiên âm bằng giọng nói.
• Từ bây giờ, trong menu Xem, các mục như Tự động xuống dòng và Hiển thị video trong khi phát sẽ luôn hiển thị đúng trạng thái, bật hoặc tắt.
• Cải thiện tìm kiếm YouTube, cho phép quay lại trang hoặc màn hình trước bằng phím Esc.
• Thêm kiểm tra sơ bộ để xác minh video có thể phát được hay không. Việc phát cũng được cải thiện: Sonarpad giờ có thể phát cả video hoặc danh sách phát được đánh dấu là mix, vốn trước đây không phát được.
• Cải thiện quản lý dấu trang tự động. Trước đây, nếu tùy chọn Dấu trang tự động được bật rồi tắt, các dấu trang đó vẫn còn; giờ chương trình sẽ bỏ qua chúng đúng cách cho đến khi tùy chọn được bật lại. Ngoài ra, khi phát đến cuối tệp media, dấu trang sẽ tự động bị xóa.
• Cải thiện quản lý thẻ khi hộp thoại đang bật. Sonarpad giờ xử lý đúng cả hai chức năng, cho phép chèn thẻ ngay cả khi tùy chọn hộp thoại đang bật.
• Cải thiện cài đặt giọng nói bằng cách tách rõ từng công cụ, giúp việc điều chỉnh chính xác hơn. Hồ sơ giọng nói giờ lưu đúng cài đặt cho từng công cụ riêng lẻ: Edge, Sapi5 và Sapi4.
• Thêm thẻ để chèn khoảng dừng, trực tiếp từ tùy chọn hoặc từ bảng giọng nói bằng cách nhấn Tab từ trình soạn thảo. Các lựa chọn gồm: 250 ms, 500 ms, 1 giây, 2 giây hoặc thời lượng tùy chỉnh.
• Sửa hành vi khi phát video YouTube và bắt đầu phiên âm. Giờ khi quay lại bằng Alt+Tab, tiêu điểm sẽ nằm đúng trên nút Hủy của phiên âm đang chạy.
• Từ nay, bản phiên âm sẽ được tự động lưu khi quá trình hoàn tất.
• Cải thiện nhập từ Wikipedia. Có thể chọn chỉ đọc một phần rồi từ bài viết nhấn Esc để quay lại tìm kiếm, hoặc nhập toàn bộ bài viết. Cũng có thể chọn ngôn ngữ Wikipedia cần tra cứu.
• Thêm mục radio từ khắp thế giới, nơi có thể tìm radio theo quốc gia, ngôn ngữ và thể loại. Cũng có thể thêm radio địa phương vào cơ sở dữ liệu Sonarpad, để người dùng khác cũng có thể nghe. Radio cũng có thể được thêm vào mục yêu thích.
• Thêm mục tuyến đường để tính đường đi bằng cách chọn phương tiện: đi bộ, xe đạp, ô tô hoặc xe lăn. Có thể chọn tuyến ngắn nhất hoặc nhanh nhất và có hiển thị các đô thị đi qua hay không. Sau khi nhập tuyến đường, cũng có thể lưu bản đồ trực quan từ menu Tệp, Lưu hình ảnh.
• Thêm mục In trong menu Tệp. Sonarpad sẽ in tệp TXT bằng chính chương trình, và dùng chương trình liên kết cho các tệp khác như DOCX, PDF và tương tự, để giữ bố cục gốc tốt nhất có thể.
• Tích hợp vào Sonarpad dịch vụ dịch cho từng tài liệu, truy cập từ menu ngữ cảnh của trình soạn thảo. Người dùng có thể dùng miễn phí DeepL và Google Translate mà không cần nhập khóa API; nếu nhập khóa API Gemini, có thể dịch bằng Gemini.
• Trong menu dịch, người dùng có thể chọn ngôn ngữ đích. Menu sẽ tự sắp xếp lại: nếu người dùng chọn tiếng Anh trước, rồi tiếng Pháp, rồi tiếng Ý, ba tùy chọn này sẽ xuất hiện ở đầu menu ngôn ngữ.
• Nếu người dùng nhập khóa API Gemini của mình, họ cũng có thể dùng chức năng Tóm tắt văn bản, luôn có trong menu ngữ cảnh, để tóm tắt bất kỳ bài viết nào.
• Thêm vào menu Phát, xuất hiện khi đang phát tệp media, một menu để chia media hiện tại. Chức năng này hoạt động với MP3, MP4 và các định dạng khác, chia theo số phần hoặc theo thời lượng của mỗi phần.

Phiên bản 0.7.0 – 2026-04-25

Bản mới
• Đã thêm hỗ trợ trình phát mpv cho phát trực tuyến. Video từ YouTube và các trang được hỗ trợ giờ phát ngay lập tức; nếu người dùng muốn lưu lại, chúng sẽ được tải xuống như trước. Khi phiên âm nội dung streaming, nội dung sẽ được tải xuống trước rồi mới xử lý. Trình phát mpv cũng được dùng để mở video cục bộ và xử lý phụ đề, giúp cải thiện khả năng tương thích với nhiều định dạng.
• Đã cải thiện tính năng ghi podcast từ âm thanh hệ thống: giờ đây bạn có thể chọn ghi toàn bộ âm thanh hệ thống, một ứng dụng hoặc nhiều ứng dụng cùng lúc. Tùy chọn này được tích hợp vào chế độ ghi bình thường, vì vậy vẫn có thể bật hoặc tắt micro riêng biệt.
• Đã thêm ngôn ngữ Hindi. Giao diện đã được dịch, bổ sung RSS, nhật ký thay đổi và hướng dẫn Sonarpad.
• Đã thêm tùy chọn trong tab Trình soạn thảo để luôn đưa con trỏ về đầu dòng khi dùng phím mũi tên lên và xuống.
• Đã thêm tùy chọn trong menu "Chuyển đổi âm thanh" để chuyển đổi âm thanh sang M4B.

Bản sửa lỗi
• Trong phần bình luận YouTube mở từ "Phat am thanh tu streaming...", Sonarpad giờ chỉ tải trước 50 bình luận gốc đầu tiên, luôn kèm toàn bộ phản hồi của các bình luận đó, và thêm ở cuối một mục để tải tất cả bình luận khi cần.
• Dấu trang giờ được hiển thị và xử lý theo vị trí của chúng trong cả tài liệu văn bản lẫn tệp đa phương tiện, thay vì theo thứ tự tạo. Nếu đã có dấu trang ở cùng vị trí, nó sẽ không được thêm lại nữa.
• Đã thêm một tùy chọn trong menu Dấu trang, khi được bật, cho phép quản lý dấu trang tự động. Khi phát một tệp cục bộ hoặc tệp phát trực tuyến rồi đóng lại, Sonarpad sẽ tự động đặt dấu trang dựa trên vị trí đã phát tới và khi mở lại tệp, chương trình sẽ tiếp tục từ vị trí đó. Điều tương tự cũng áp dụng cho các tệp văn bản: nếu mở một văn bản và di chuyển con trỏ, Sonarpad sẽ ghi nhớ vị trí đó khi đóng tệp; nếu bắt đầu đọc, câu cuối cùng đã đọc sẽ được lưu lại và việc đọc sẽ tiếp tục chính xác từ điểm đó.
• Đã thêm một mục trong menu Xem để hiển thị phần kết xuất video cho các tệp cục bộ hoặc tệp phát trực tuyến. Nội dung video được hiển thị trong một cửa sổ phóng to, trong đó tất cả các điều khiển đều được ẩn, trừ khi nhấn phím Alt hoặc di chuyển chuột lên phía trên của cửa sổ. Bằng cách này, người dùng khiếm thị một phần sẽ có nội dung lớn hơn và dễ sử dụng hơn.

Phiên bản 0.6.9 – 2026-04-08

Bản sửa lỗi
• F5 trước đây luôn bắt đầu đọc từ đầu tài liệu. Giờ lỗi này đã được sửa và việc đọc bắt đầu từ vị trí con trỏ hiện tại, đồng thời vẫn giữ `Shift+F5` và `Ctrl+F5` để chuyển đến câu trước hoặc câu tiếp theo.
• Sau khi dùng Đi đến dòng, nhấn Esc có thể làm mất focus khỏi Sonarpad. Giờ focus sẽ quay lại trình soạn thảo đúng cách.
• Tùy chọn `Tự động xuống dòng` nay được áp dụng ngay cả với tài liệu đang mở, không còn phải mở lại tệp mới thấy thay đổi.

Phiên bản 0.6.8 – 2026-04-07

Có gì mới
• Đã thêm một mục mới trong menu Phát để chép lời bất kỳ tệp âm thanh hoặc video nào bằng Whisper. Trong Tùy chọn có một phần mới tên là “AI và Chuyển lời”, nơi bạn có thể chọn mô hình, bật hỗ trợ CUDA tùy chọn cho card đồ họa NVIDIA, giữ nguyên ngôn ngữ gốc và bật hoặc tắt dấu thời gian.
• Đã thêm vào menu Phát hành động mới `Chuyển đổi thư mục hiện tại`, cho phép chuyển đổi tất cả các tệp âm thanh được hỗ trợ trong thư mục của media đang mở và gộp chúng thành một tài liệu duy nhất, với cửa sổ tiến trình riêng, thông tin tệp hiện tại và khả năng hủy. Cũng có thể gọi bằng phím tắt `Alt+Shift+C`.
• Đã thêm khả năng dùng đọc chính tả bằng giọng nói ngoại tuyến, với cách hoạt động giống như chép lời âm thanh. Mặc định, nhấn `Ctrl+Shift+Space` để bắt đầu đọc chính tả và nhấn lại đúng phím tắt đó để kết thúc; có thể tùy chỉnh phím tắt trong phần Tùy chọn. Từ lần kích hoạt thứ hai trở đi, việc đọc chính tả sẽ nhanh hơn vì bộ máy vẫn sẵn sàng trong bộ nhớ; trên các PC có dưới 4 GB RAM, việc nạp sẵn và tái sử dụng này sẽ tự động bị tắt.
• Đã thêm một tùy chọn mới trong phần trình soạn thảo, mặc định tắt, cho phép `Esc` đóng cửa sổ trình soạn thảo.
• Tìm kiếm podcast giờ mặc định dùng `iTunes + Spreaker`, với bộ lọc loại bỏ kết quả trùng lặp khi cùng một podcast xuất hiện trên cả hai nền tảng.
• Đã cải thiện tìm kiếm và duyệt podcast Apple: tìm kiếm podcast, duyệt theo danh mục và top podcast theo danh mục giờ dùng quốc gia thư mục podcast đã chọn. Trong Tùy chọn > RSS / Podcast, có thể để `Tự động` để dùng quốc gia hệ thống hoặc tự chọn một quốc gia khác.
• Đã tăng giới hạn kết quả cho các danh mục podcast Apple. Khi mở lần đầu, Sonarpad vẫn tải 50 kết quả đầu tiên như trước; nếu bạn chọn `Tải thêm kết quả`, Sonarpad sẽ tải tối đa 200 kết quả tổng cộng (giới hạn của Apple) và cho phép duyệt các trang tiếp theo trong khi vẫn giữ trải nghiệm mượt mà.
• Sonarpad hiện cũng đã có bản cho Mac, dù hiện chỉ hỗ trợ một phần chức năng. Liên kết dự án: https://github.com/Ambro86/Sonarpad-Mac

Cải tiến
• Đã thêm hơn 50 quốc gia có thể chọn cho thư mục podcast, giúp người dùng chọn được nhiều danh mục quốc gia hơn.
• "Phat am thanh tu streaming..." gio cung cho phep tim kiem tren YouTube bang bat ky chuoi van ban nao, hoac dan lien ket cua mot kenh hoac playlist YouTube de hien thi cac ket qua cua no.
• Đã cải thiện cách hiển thị kết quả trong "Phat am thanh tu streaming...": các mục YouTube giờ bao gồm tiêu đề, thời lượng, kênh và lượt xem theo định dạng rõ ràng hơn.
• "Phat am thanh tu streaming..." giờ cũng hỗ trợ bình luận YouTube: có thể mở từ menu ngữ cảnh, đọc các câu trả lời và mở rộng các luồng bình luận bằng phím Mũi tên phải.
• Đã thêm mục yêu thích YouTube cho kênh và danh sách phát trong "Phat am thanh tu streaming...": có thể thêm từ kết quả bằng menu ngữ cảnh, mở trực tiếp từ danh sách Yêu thích truy cập bằng Tab ngay sau trường URL/truy vấn YouTube và xóa sau đó cũng từ chính danh sách đó bằng menu ngữ cảnh. Trong kết quả tìm kiếm YouTube, menu ngữ cảnh chỉ khả dụng cho kênh và danh sách phát.
• "Phat am thanh tu streaming..." giờ có thể yêu cầu thông tin đăng nhập khi một trang cần đăng nhập. Người dùng có thể nhập, lưu cho trang đó và quản lý các thông tin đã lưu sau này trong Tùy chọn > Âm thanh.
• Đã cải thiện focus khi dùng "Phat am thanh tu streaming...", để cửa sổ tiến trình ổn định hơn trong lúc tải xuống và chuyển đổi.
• Đã thêm hai thao tác đọc mới trong menu Giọng nói: `Câu trước` và `Câu tiếp theo`, với phím tắt có thể cấu hình để nhảy trong khi đọc văn bản.
• Phím tắt mặc định của `Chạy tệp bằng trình thông dịch` giờ là `Ctrl+Shift+F5`, để `Shift+F5` có thể được dùng mặc định cho `Câu trước`.
• Đã thêm quản lý hồ sơ giọng nói trong Tùy chọn > Giọng nói: có thể thêm, đổi tên và xóa hồ sơ.
• Đã mở rộng trong Tùy chọn > Âm thanh các lựa chọn cho khoảng tua lùi khi phát, với các giá trị mới từ 1 giây đến 2 giờ.
• Đã thêm bản dịch tiếng Nga nhờ Dmitriy.
• Đã thêm trong Tùy chọn > Âm thanh một lựa chọn mới cho định dạng tên phần của sách nói: `Tiêu đề + số`, `Chỉ số` hoặc `Số + tiêu đề`.
• Đã thêm hành động trong menu ngữ cảnh bài RSS để thêm bài viết vào mục yêu thích.
• Nguồn RSS "Yêu thích" có thể bị xóa và sẽ được tạo lại tự động khi thêm bài viết mới vào mục yêu thích.
• Đã thêm phím tắt RSS để di chuyển nguồn lên/xuống: `Ctrl+Shift+Mũi tên lên` và `Ctrl+Shift+Mũi tên xuống`.
• Đã cải thiện cửa sổ RSS với phần xem trước bài viết tích hợp, giúp có thể xem ngay nội dung tại đó và chuyển nhanh tới bằng phím Tab trước khi mở toàn bộ bài viết trong trình soạn thảo.
• Đã thêm trong RSS một mục rõ ràng “Tải thêm tin tức” ở cuối nguồn khi còn bài khác; nhấn Enter sẽ tải khối tiếp theo và đưa focus tới bài viết mới đầu tiên.
• Trong từ điển giọng nói, khi thêm hoặc sửa một mục thay thế, giờ có thêm ô «Phân biệt chữ hoa/thường» để quyết định mỗi phép thay thế có phân biệt hay bỏ qua chữ hoa chữ thường.
Sửa lỗi
• "Phat am thanh tu streaming..." giờ tôn trọng giới hạn bộ nhớ đệm podcast đã đặt trong Tùy chọn, và giới hạn này cũng được áp dụng cho việc phát audio description.
• Đã sửa chức năng nhập từ Wikipedia: trên một số trang, các đoạn trích dẫn trong bài không được nhập đúng.
• Đã cải thiện bộ phân tích trang web: trên một số trang WordPress, các mục danh sách và một số tiêu đề phần không được đưa vào.
• Khi dùng “Đi đến dòng”, ô nhập giờ sẽ được điền sẵn bằng dòng hiện tại.
• Đã sửa xuất OPML cho podcast và RSS, vì vậy các tệp xuất ra giờ đã được iTunes chấp nhận.
• Đã sửa phần chép lời tệp phương tiện: giờ khi đóng tài liệu được tạo bằng Alt+F4, Sonarpad sẽ hỏi có muốn lưu hay không và đề xuất đúng tên tệp dựa trên tên tệp đã được chép lời thay vì dòng đầu tiên của văn bản.
• Đã thêm thông báo xác nhận được bản địa hóa cho việc nhập và xuất OPML podcast và nguồn RSS đúng cách.
• Đã sửa lỗi trong "Phat am thanh tu streaming..." khiến chương trình có thể trông như bị treo khi nhập chuỗi tìm kiếm và chọn một kênh YouTube từ kết quả, thay vì mở danh sách video của kênh đó.
• Đã sửa lỗi khiến danh sách tệp đang mở hiển thị trong menu Trợ giúp thay vì menu Cửa sổ.
• Đã sửa một trường hợp biên khi phát trực tuyến: phát âm thanh có thể bắt đầu nhưng cửa sổ “Đang tải streaming” vẫn mở khi tệp đã tải xuống đã đúng định dạng đích.
• Đã sửa hành vi chuyển đổi với streaming MP3: khi luồng đã là MP3 và người dùng chọn bitrate MP3 cụ thể (ví dụ 128 kbps), Sonarpad giờ sẽ mã hóa lại theo bitrate đã chọn thay vì bỏ qua bước chuyển đổi.
• Đã sửa phím tắt `Alt+Shift+L`: giờ đây phím này mở đúng danh sách chương trong khi phát.
• Đã sửa phím tắt `Alt+Shift+T`: giờ đây phím này khởi động đúng chức năng “Chép lời âm thanh hiện tại” thay vì mở menu Công cụ.
• Nếu đang có âm thanh được phát, khi bắt đầu chép lời Sonarpad giờ sẽ tự động tạm dừng âm thanh đó trước khi bắt đầu.
• Đã sửa lỗi khiến khi nhập một bài viết từ Wikipedia, quá trình nhập có thể thành công nhưng phần văn bản bài viết lại không hiển thị trên màn hình.
• Đã bổ sung hỗ trợ chương podcast nhúng trong tệp media cục bộ (ví dụ metadata chương của MP3): khi feed/URL không cung cấp chương, Sonarpad sẽ nạp chương từ tệp đã tải ở chế độ nền, giúp phát bắt đầu ngay và áp dụng chương ngay khi sẵn sàng.
• Đã sửa việc nạp chương cho các tập podcast đã tải xuống rồi mở như tệp media cục bộ thông thường: các chương nhúng giờ cũng khả dụng trong trường hợp này, không chỉ khi bắt đầu phát từ cửa sổ Podcast.
• Đã sửa bước hoàn tất cuối cùng của sách nói MP3 với SAPI4 và SAPI5: tệp đầu ra cuối cùng giờ được hoàn tất đúng cách, tránh các tệp không đầy đủ hoặc kém ổn định sau các lần xuất dài.
• Đã thêm thanh tiến trình rõ ràng cho giai đoạn hoàn tất trong mọi chế độ tạo sách nói: sau giai đoạn tạo, Sonarpad giờ thông báo và hiển thị riêng giai đoạn hoàn tất với tiến trình nhìn thấy được.
• Đã sửa lỗi giọng hội thoại: các tham số tốc độ/cao độ/âm lượng của giọng hội thoại thứ nhất và thứ hai giờ được áp dụng đúng trong quá trình tổng hợp giọng nói.
• Đã cải thiện nhận diện mã hóa cho tệp `.txt` tiếng Nhật: thêm fallback Shift_JIS/CP932 an toàn cho các trường hợp mojibake, đồng thời giữ nguyên hành vi hiện có với UTF/diacritics/tiếng Trung.
• Tái cấu trúc an toàn nội bộ: chuyển sang triển khai safe ở những nơi có thể và giảm mạnh số dòng mã unsafe.

Phiên bản 0.6.7 – 2026-03-02
Cải tiến
• Ora il programma riesce a gestire Sostituisci tutto in modo massivo su file grandi con un gran numero di sostituzioni.
• Đã cập nhật bản dịch tiếng Ba Lan nhờ DJ Graco.
• Đã thêm bản dịch tiếng Litva.
• Đã thêm bản dịch tiếng Trung.
• Từ bây giờ, các bản dựng beta thường xuyên sẽ được phát hành trong mục Releases của dự án, để người dùng có thể thử nghiệm các thay đổi mới trước bản phát hành ổn định tiếp theo.
• Đã thêm phím tắt `Ctrl+.` để chèn ký tự dấu ba chấm (…).
• Đã cải thiện hỗ trợ chương podcast: điều hướng chương hiện ổn định hơn, kể cả với các tập phát trực tiếp/streaming không có chương nhúng trong tệp MP3, bằng cách dùng metadata chương từ feed/URL làm fallback khi có sẵn. Đã thêm phím tắt `Ctrl+Alt+PageUp` (chương trước) và `Ctrl+Alt+PageDown` (chương tiếp theo).
• Đã tổ chức lại thư mục đầu ra về `Documents\\Sonarpad`: tệp giờ được lưu vào các thư mục con riêng `audiobooks`, `documents`, `recordings` và `media`, kèm tự động chuyển dữ liệu từ đường dẫn cũ.
• Đã cải thiện hỗ trợ cho tệp văn bản rất lớn (kể cả 60 MB): mở tệp và điều hướng theo từng dòng mượt hơn, đặc biệt khi dùng trình đọc màn hình.
• Đã cập nhật hướng dẫn cho tất cả ngôn ngữ và làm mới tài nguyên bản địa hóa trên toàn bộ ứng dụng, bao gồm nội dung quyên góp và bản dịch trình cài đặt NSIS (thêm chuỗi cài đặt mới cho tiếng Trung giản thể và tiếng Litva, đồng thời hoàn thiện bản dịch tiếng Ukraina của setup).
• Da bo sung ho tro proxy mang toan cuc (HTTP/HTTPS va SOCKS5/SOCKS5H) cho cac tinh nang truc tuyen, kem kiem tra khi luu Tuy chon: proxy khong hop le se duoc canh bao va xoa tu dong.
• Da them tinh nang moi trong Cong cu: "Phat am thanh tu streaming...", cho phep dan URL (YouTube hoac lien ket media truc tiep), chon dinh dang dau ra va ho so chat luong/bitrate (bao gom chat luong/bitrate goc cho MP3 va MP4) va phat ngay trong trinh phat cua Sonarpad.
• Da them ho tro phim da phuong tien Play/Pause cua he thong (tai nghe/ban phim): nay co the dieu khien ca phat media va tam dung/tiep tuc doc van ban (uu tien trinh phat media khi ca hai dang hoat dong).
• Da them muc moi trong Tep > Tep gan day: "Xoa tep gan day" de xoa nhanh danh sach tai lieu vua mo.
• Đã mở rộng tùy chọn bitrate trong Chuyển đổi âm thanh và cài đặt ghi podcast: thêm mức thấp hơn (64/96 kbps) và nâng MP3 lên tối đa 320 kbps, đồng bộ cả kiểm tra hợp lệ và xử lý bộ mã hóa.
• Đã mở rộng tùy chọn chia sách nói theo thời lượng lên đến 60 phút.
• Đã cải thiện chia sách nói theo số phần: người dùng có thể nhập thủ công số phần, với kiểm tra hợp lệ từ 1 đến 100.
• Đã thêm chế độ mới Xem > Chỉ đọc để ngăn chỉnh sửa nhầm văn bản, đồng thời vẫn giữ khả năng đọc và điều hướng đầy đủ tài liệu.
• Đã thêm thanh tiến trình có thể truy cập trong quá trình cập nhật chương trình, giúp trình đọc màn hình theo dõi tiến độ tải xuống theo thời gian thực.
• Đã thêm thanh trạng thái mới dạng yên lặng ở cửa sổ chính với số ký tự, số từ và vị trí dòng/cột (ví dụ: "Ký tự (kể cả khoảng trắng): 11. | Từ: 2. | Ln 1, Col 12"), không làm ảnh hưởng tiêu điểm của NVDA.
• Đã thêm tùy chọn mới trong menu Xem cho tự động xuống dòng, giúp bật/tắt nhanh chế độ xuống dòng mà không cần mở Tùy chọn.
• Đã thêm trong Chỉnh sửa > Văn bản các thao tác tăng/giảm thụt lề, với phím tắt Ctrl+Shift+. (thụt vào) và Ctrl+Shift+, (thụt ra), vì khi bật “Hiển thị giọng nói trong trình soạn thảo” thì phím Tab được dành cho việc điều hướng bảng giọng nói.
• Đã thêm hiển thị ngày/giờ theo ngôn ngữ cho bài RSS và tập podcast, với định dạng tự điều chỉnh theo ngôn ngữ giao diện.
• Đã thêm thao tác mới trong menu ngữ cảnh RSS để chia sẻ bài đã chọn qua email.
• Đã thêm tùy chọn xác nhận xóa chi tiết trong Tùy chọn > RSS và podcast: với RSS (nguồn/bài/cả hai/không) và với podcast (podcast/tập/cả hai/không).
• Đã thêm sao chép nhanh RSS có thể cấu hình bằng Ctrl+C (Tùy chọn > RSS và podcast): sao chép tiêu đề, URL, nội dung bài viết hoặc tất cả.
• Đã hợp nhất luồng RSS: “Thêm nguồn” giờ chấp nhận cả URL feed và từ khóa (tự động tạo feed Google News), không cần chức năng tìm kiếm riêng.
• Khi nhấn Ctrl+A, chương trình giờ sẽ thông báo hoàn tất thao tác để phản hồi rõ ràng hơn cho trình đọc màn hình.
• Đã thêm Shift+F3 cho "Tìm trước đó" trong menu Chỉnh sửa, bổ sung cho F3 "Tìm tiếp theo".
• Đã cải thiện thông báo thay thế với dạng số ít/số nhiều chính xác (ví dụ: “1 mục đã thay thế” và “2 mục đã thay thế”).
• Đã thêm trong cửa sổ từ điển tùy chọn chọn ngôn ngữ tra cứu, mặc định là Auto (ngôn ngữ giao diện) và có thể chọn thủ công.
• Đã thêm tab Phím tắt mới trong Tùy chọn để tùy chỉnh tổ hợp phím, kèm phát hiện xung đột và cảnh báo khi một phím tắt đã được gán cho hành động khác.
• Đã thêm hỗ trợ ban đầu cho tham số dòng lệnh: `-h`/`--help` hiển thị trợ giúp nhanh và `--version` hiển thị phiên bản chương trình.
• Đã làm rõ hơn cách chỉnh tay tốc độ và cao độ: các ô chỉnh tay giờ dùng thang lấy 100 làm mốc, trong đó 100 tương ứng giá trị bình thường.
• Đã cải thiện chọn giọng Microsoft trong cả Tùy chọn > Giọng nói và bảng giọng nói của trình soạn thảo: thêm combobox ngôn ngữ đã bản địa hóa để lọc giọng theo ngôn ngữ, đồng thời vẫn giữ chế độ “chỉ giọng đa ngôn ngữ” là một danh sách duy nhất không chia theo ngôn ngữ (ẩn combobox ngôn ngữ khi chế độ này bật).
• Đã thêm cấu hình giọng cho hội thoại trong Tùy chọn > Giọng nói với điều hướng đầy đủ bằng Tab, dùng cùng mô hình giọng của giao diện chính (engine, bộ lọc ngôn ngữ Edge, giọng và tốc độ/cao độ/âm lượng có nhãn); thêm giọng hội thoại thứ hai tùy chọn với cùng nhóm điều khiển (engine, bộ lọc ngôn ngữ Edge, giọng, tốc độ/cao độ/âm lượng) để luân phiên hội thoại; quy tắc hội thoại được lưu trong cấu hình `.ini`, không sửa đổi văn bản tài liệu.
• Đã cải thiện nhãn Hoàn tác: mục Chỉnh sửa > Hoàn tác giờ hiển thị hành động sẽ được hoàn tác (ví dụ chỉnh sửa văn bản, thêm/bỏ comment dòng hoặc chèn thẻ giọng nói), đồng thời vẫn bị vô hiệu khi không có gì để hoàn tác.
Sửa lỗi
• Đã sửa hỗ trợ mở tệp RTF: tệp `.rtf` giờ được trích xuất và hiển thị thành văn bản dễ đọc, không còn hiển thị mã RTF thô (ví dụ `{\\rtf1...}`).
• Đã sửa mở tệp văn bản tiếng Trung mã hóa GB18030/GBK: Sonarpad giờ phát hiện và giải mã đúng, tránh hiện tượng chữ lỗi (mojibake).
• Đã cải thiện tạo sách nói M4B với metadata và marker chương; đã sửa lỗi "chipmunk" (giọng quá cao/quá nhanh) trong tệp M4B tạo ra.
• Đã sửa giao diện bitrate trong cửa sổ lưu sách nói: đã bỏ các nhãn hardcoded bằng tiếng Ý và thêm tùy chọn 64 kbps vào danh sách bitrate có thể chọn.
• Đã sửa "Lưu tất cả" (Ctrl+Shift+S): giờ đây tất cả tài liệu đang mở đã chỉnh sửa đều được phát hiện ổn định (kể cả tab mới/chưa lưu), và Lưu tất cả sẽ lưu đúng từng tài liệu, mở "Lưu thành" khi cần.
• Đã sửa thứ tự bài RSS từ Google News: khi có ngày xuất bản, bài viết giờ được hiển thị từ mới nhất đến cũ nhất.
• Đã sửa gán nhãn cho NVDA trong cửa sổ từ điển: ô tìm kiếm và combobox ngôn ngữ giờ đọc đúng nhãn.
• Đã sửa điều hướng bàn phím trong cửa sổ Thuộc tính RSS/Podcast: Tab/Shift+Tab giờ đi tới nút OK, Enter kích hoạt OK, Esc đóng an toàn và tiêu điểm quay lại đúng danh sách RSS/Podcast.
• Đã sửa lịch sử hoàn tác trong RSS/Podcast: Ctrl+Z giờ hỗ trợ hoàn tác nhiều cấp cho thao tác xóa (bài/tập và nguồn), không chỉ thao tác gần nhất.
• Đã cải thiện thông báo khi xóa trong RSS/Podcast với thông điệp rõ ràng (đã xóa RSS, đã xóa bài RSS, đã xóa tập podcast).
• Đã cải thiện xử lý tiêu điểm sau khi xóa/hoàn tác trong RSS/Podcast: với RSS, mục nguồn đầu tiên được chọn lại ổn định khi cần, đồng thời giảm lặp thông báo của trình đọc màn hình trong quá trình chọn lại có độ trễ.

Phiên bản 0.6.6 – 2026-02-13
Cải tiến
• Đã thêm "Định dạng tự động cho TTS" trong menu Chỉnh sửa để chuẩn bị nhanh văn bản cho đọc giọng nói (xóa markdown/dấu ngoặc kép và ghép lại các dòng bị ngắt).
• Đã cải thiện chèn thẻ giọng nói: khi có văn bản được chọn, thẻ giờ được áp dụng đúng cho cả một dòng đơn và vùng chọn nhiều dòng.
• Đã thêm tùy chọn trong cài đặt Âm thanh để chọn thư mục mặc định lưu sách nói (mặc định: Documents\\Sonarpad Audiobooks).
• Trong hộp thoại lưu sách nói, khi bật chế độ chia phần, đã thêm tùy chọn mới (bật mặc định) để tạo thư mục con riêng cho các phần được tạo ra.
• Xuất sách nói giờ lưu MP3 stereo với bitrate do người dùng chọn cho giọng Edge, SAPI5 và SAPI4.
• Đã thêm hỗ trợ giọng SAPI5 32-bit qua bridge, để dùng cả các giọng chỉ có trong engine 32-bit.
• Đã tổ chức lại các tính năng giọng nói vào menu riêng "Giọng nói và âm thanh" và thêm/làm rõ mục "Chuyển đổi âm thanh", dùng để chuyển đổi mọi tệp đa phương tiện được hỗ trợ sang MP3, AAC, OGG, Opus, FLAC, WAV và AIFF.
• Đã thêm khả năng xóa từng bài RSS và từng tập podcast riêng lẻ (phím Delete + menu ngữ cảnh có xác nhận), không cần xóa toàn bộ nguồn RSS/podcast, kèm hoàn tác lần xóa gần nhất (bài/tập đơn lẻ hoặc toàn bộ nguồn RSS/podcast).
• Đã thêm chức năng xuất nguồn RSS sang OPML trong cửa sổ RSS, giúp lưu và nhập lại các nguồn hiện tại một cách dễ dàng.
• Đã thêm tính năng "Tìm RSS theo từ khóa" trong cửa sổ RSS: khi nhập từ khóa, Sonarpad sẽ tự động tạo URL RSS Google News và mở hộp thoại thêm nguồn với thông tin đã điền sẵn, giúp tạo feed theo chủ đề chỉ trong một bước.
• Đã thêm bản dịch tiếng Serbia nhờ Mila Kuran.
• Đã thêm bản dịch tiếng Ukraina nhờ Ivan Shtefuriak.
• Đã thêm mở nhiều tệp media cùng lúc: khi mở nhiều tệp sẽ tạo hàng đợi phát thay vì thay thế tệp hiện tại.
• Đã thêm phím tắt tua biến thiên khi phát: với mức cơ bản 1 phút, Trái/Phải tua 60 giây, Shift+Trái/Phải tua 20 giây, và Ctrl+Trái/Phải tua 3 phút.
• Đã thêm phím tắt chuyển bài trước/sau trong trình phát: Ctrl+PageUp và Ctrl+PageDown.
• Đã thêm mục "Đặt lại âm lượng" và gom các thao tác đặt lại vào submenu riêng "Đặt lại" trong menu Phát lại, cùng với "Đặt lại tốc độ" và "Đặt lại cao độ".
• Cải tiến trình cài đặt: setup.exe giờ cho phép chọn giữa liên kết tất cả kiểu tệp được hỗ trợ hoặc tự chọn từng phần mở rộng; MSI cũng hỗ trợ chọn theo từng phần mở rộng trong cây tính năng (mặc định giữ nguyên: bật tất cả).
• Đã thêm menu mới "Cửa sổ" với mục "Tài liệu đang mở..." để chuyển nhanh đến bất kỳ tệp nào đang mở.
• Đã cập nhật mục Xem > Phông chữ: thay bộ chọn đầy đủ bằng submenu nhanh với các phông phổ biến (Arial, Calibri, Consolas, Segoe UI, Tahoma, Verdana, Times New Roman, Georgia), đồng thời giữ nguyên cỡ chữ hiện tại.
• Đã cải thiện cách đọc RSS và podcast với hai kiểu thông báo tách biệt: nút nguồn sẽ báo "mục mới" khi feed/podcast có nội dung mới, còn từng bài RSS và từng tập podcast sẽ báo "chưa đọc"/"chưa phát"; có thể tắt hành vi này trong Tùy chọn.
Sửa lỗi
• Đã sửa trích xuất văn bản EPUB cho sách có chứa chú thích HTML inline (<!-- ... -->): văn bản chương giờ được phân tích đúng thay vì bị bỏ qua một phần hoặc toàn bộ.
• Đã sửa từ điển Wiktionary tiếng Tây Ban Nha và cơ chế cache từ điển: các từ như "agua" giờ được tìm đúng, và các mục cache cũ kiểu "Không tìm thấy từ" sẽ không còn được tái sử dụng.
• Đã sửa mã hóa khi nhập bài RSS cho một số nguồn tiếng Tây Ban Nha (ví dụ El Mundo): dấu tiếng Tây Ban Nha và ký tự "ñ" giờ được giữ đúng trong trình soạn thảo tạm.
• Đã sửa giải mã ANSI cho các tệp Trung Âu (ví dụ tiếng Séc/tiếng Ba Lan): Sonarpad giờ phân biệt UTF-8 và ANSI tốt hơn và chọn đúng bảng mã (bao gồm Windows-1250), tránh lỗi vỡ dấu.
• Đã sửa lỗi lưu nguồn RSS có tham số trong URL (ví dụ `rss.aspx?c=...`): các feed này giờ được lưu và khôi phục đúng sau khi khởi động lại Sonarpad.
• Đã sửa lỗi mở các tệp con trỏ Google Drive (`.gdoc`, `.gsheet`, `.gslides`) từ menu ngữ cảnh Explorer: khi đọc trực tiếp bị lỗi “Incorrect function (os error 1)”, Sonarpad giờ dùng fallback shell-open để tài liệu vẫn mở đúng.
• Đã sửa đọc tệp Excel legacy `.xls` (Excel 2010): các tệp nhị phân cũ giờ được nhận diện/giải mã đúng thay vì hiển thị văn bản lỗi (ví dụ `ÐÏ_à¡±...`).
• Đã sửa luồng thông báo lỗi chính tả: lỗi sẽ được đọc lại khi bạn rà soát văn bản sau đó, và cùng một lỗi sẽ được báo lại nếu bị xóa rồi gõ lại.
• Đã sửa các thao tác văn bản theo dòng (ví dụ Ctrl+Q / Ctrl+Shift+Q, sắp xếp/đảo/duy nhất/gộp dòng): khi chọn một dòng bằng Shift+Mũi tên xuống, các dòng liền kề không còn bị dính hoặc bị cắt.
• Đã sửa xử lý chọn nhiều dòng cho các thao tác theo dòng (Ctrl+Q / Ctrl+Shift+Q và các công cụ liên quan): khi RichEdit trả về dấu xuống dòng dạng CR-only, Sonarpad giờ chuẩn hóa đúng để xử lý đủ tất cả dòng đã chọn mà không cắt mất ký tự đầu dòng.
• Đã mở rộng chuẩn hóa đầu vào TTS cho các ký hiệu hiển thị của khoảng trắng/tab/xuống dòng (␠/U+2420, ␣/U+2423, ␉/U+2409, ␊/U+240A, ␍/U+240D, ␤/U+2424), vốn có thể gây lặp đoạn với giọng đa ngôn ngữ.
• Đã tinh chỉnh bước làm sạch văn bản cho Edge TTS bằng một pipeline kiểm tra duy nhất: chuẩn hóa khoảng trắng lạ/vô hình, rút gọn các chuỗi dấu câu dài (như "...", "!!!", "???"), và bỏ qua các đoạn chỉ gồm dấu câu để tránh lặp vòng khi phát.
• Đã sửa thông báo thời gian phát (Ctrl+I) cho luồng MP3/podcast: thời gian hiện tại giờ được giới hạn theo tổng thời lượng của track, và phát sẽ tự dừng nếu vị trí vượt quá điểm kết thúc.
• Đã cải thiện phạm vi bản địa hóa của trình cài đặt: setup.exe giờ bao gồm thêm tiếng Séc, Ba Lan, Pháp và Serbia, trong khi MSI được giữ thành một gói en-US duy nhất để tránh gây rối trong bản phát hành.
• Đã sửa dọn dẹp khi gỡ cài đặt các mục menu ngữ cảnh: mục "Mở bằng Sonarpad" giờ được xóa ổn định, kể cả trong các kịch bản registry cũ.
• Đã sửa độ ổn định của tạm dừng/tiếp tục với SAPI5: tạm dừng bằng F4 giờ hoạt động đúng và khi tiếp tục sẽ quay lại đúng vị trí mong đợi thay vì phát lại từ đầu.
• Đã sửa luồng tạm dừng + tua + tiếp tục khi phát media: sau khi tạm dừng và tua bằng Trái/Phải, nhấn Space giờ sẽ tiếp tục ổn định tại vị trí hiện tại thay vì dừng hẳn hoặc phát lại từ đầu.

Phiên bản 0.6.5 – 2026-02-07
Cải tiến
• Bản dịch tiếng Tây Ban Nha được cải thiện nhờ Arturo Fernandez Rivas.
• Đã thêm tùy chọn tách sách nói EPUB theo chương.
• Nhập RSS giờ dùng tab tạm riêng (tiêu đề đã bản địa hóa); Lưu dưới dạng sẽ chuyển thành tài liệu bình thường.
• Thông báo từ trình đọc màn hình giờ cũng được gửi tới JAWS khi có sẵn.
Sửa lỗi
• Đọc từ vị trí con trỏ (F5) giờ bắt đầu chính xác tại con trỏ. Trước đây có thể bắt đầu vài dòng phía trên vì offset con trỏ không khớp với vị trí CRLF/UTF-16.
• Đã sửa lỗi vẽ lại: khi gõ đè lên vùng chọn, phần văn bản phía trước có thể biến mất cho tới khi di chuyển vùng chọn.
• Sửa parser chương EPUB: trang bìa hoặc chỉ có hình ảnh không còn bị đọc CSS (ví dụ "padding") hay tiêu đề "Sconosciuto".
• Đã sửa lỗi chia audiobook từ EPUB theo thời gian: Edge TTS có thể lỗi khi gặp đoạn rỗng hoặc quá dài ("Edge audio not sent").
• Bài viết RSS giờ giải mã các thực thể HTML (ví dụ &quot;, &amp;, &lt;, &gt;).
• Lưu/Lưu dưới tên giờ đây đề xuất tên tệp hiện có khi lưu các định dạng không nên ghi đè (ví dụ: EPUB), thay vì dòng đầu tiên.
• Đã sửa lỗi khiến podcast có tập mới không được thông báo là chưa phát, đồng thời đổi "Chưa nghe" thành "Chưa phát" cho chuyên nghiệp hơn.

Phiên bản 0.6.4 – 2026-02-05
Cải tiến
• Chương trình đã được đổi tên thành Sonarpad để nhấn mạnh âm thanh và audio, là điểm then chốt của chương trình.
• Thêm lựa chọn track âm thanh trong menu Phát lại cho các tệp đa phương tiện có nhiều track âm thanh (ví dụ: MKV với nhiều ngôn ngữ).
• Podcast giờ đây hiển thị rõ ràng những tập chưa nghe với tiền tố "Chưa nghe" trước tên.
• Hệ thống thẻ mới để đổi giọng trong văn bản. Ví dụ:
  - Giọng Microsoft (Edge): <voice edge it-IT-IsabellaNeural>Xin chào</voice>
  - Giọng SAPI5: <voice sapi5 Microsoft Helena Desktop>Xin chào</voice>
  - Giọng SAPI4: <voice sapi4 #1>Xin chào</voice>
• Bổ sung danh mục podcast.
• Thêm tùy chọn trong menu ngữ cảnh để tạo sách nói từ phần chọn.
Sửa lỗi
• Khắc phục lỗi khiến sách nói SAPI4 có thể được tạo ra khác với mong đợi.
• Cửa sổ Tìm trong tệp: nhấn Enter trên một kết quả giờ mở đúng vị trí đoạn trích và Esc quay lại kết quả.
• Cửa sổ Tùy chọn: chỉnh lại bố cục hiển thị ở các tab Chung, Giọng nói, Trình soạn thảo và Âm thanh để tránh thiếu hoặc bị cắt điều khiển.
• Đã sửa lỗi dấu trang khi thay đổi tốc độ phát.
• Đã sửa lỗi Podcast Index và danh mục không hiển thị đúng.
• Đã sửa lỗi dấu nháy đơn làm ngắt đọc: không còn chế độ đọc riêng cho hội thoại, dùng thẻ giọng nói.

Phiên bản 0.6.3 – 2026-01-30
Cải tiến
• Cải thiện phát hiện micrô.
• Thêm phát lại tức thì cho tất cả các định dạng.
Sửa lỗi
• Sửa lỗi sập trong cửa sổ danh mục podcast.

Phiên bản 0.6.2 – 2026-01-30
Tính năng mới
• Thêm hỗ trợ chạy tệp (Shift+F5). Người dùng có thể chọn trình thông dịch (ví dụ: python) trong Tùy chọn, tìm kiếm trên máy tính, và nhấn Shift+F5 để chạy tập lệnh hiện tại. Các tệp HTML mở trong trình duyệt.
• Thêm hỗ trợ cho các tệp con trỏ Google Docs (.gdoc, .gsheet, .gslides), tự động mở trong trình duyệt mặc định.
• Thêm hỗ trợ định dạng sách nói M4B (Apple/AAC).
• Thêm tùy chọn "Hiển thị tập" trong menu ngữ cảnh kết quả tìm kiếm podcast để duyệt và phát các tập mà không cần đăng ký.
• Thêm tính năng "Đi đến dòng" (menu Chỉnh sửa hoặc Ctrl+J) để nhảy nhanh đến số dòng cụ thể.
• Thêm tùy chọn menu ngữ cảnh để sắp xếp nguồn cấp RSS và podcast (theo bảng chữ cái hoặc theo ngày).
• Thêm nguồn cấp RSS mặc định bằng tiếng Việt.
• Thêm hộp kiểm tra micrô trong hộp thoại ghi âm để kiểm tra mức độ trước khi bắt đầu.
• Thêm "Hiển thị mô tả" cho các tập podcast trong menu ngữ cảnh.
• Thêm hỗ trợ cho các định dạng âm thanh/video mở rộng qua FFmpeg: mkv, avi, mov, m4v, webm, mpg, ts, wmv, flv, vob, 3gp, flac, ogg, wma, aiff.
• Thêm đọc phụ đề đồng bộ (srt, vtt, ass, sub, sbv, lrc, smi) với NVDA hoặc giọng đã chọn. Chương trình tìm kiếm tệp phụ đề có cùng tên với tệp phương tiện. Thêm tùy chọn "Nhập phụ đề" và "Xóa phụ đề" trong menu Phát lại cho các tệp có tên khác nhau.
• Thêm liên kết tệp cho tất cả các định dạng âm thanh/video mới được hỗ trợ trong menu ngữ cảnh "Mở bằng Sonarpad".
• Thêm cài đặt để điều chỉnh cao độ của bất kỳ tệp nào.
• Thêm tùy chọn trong Cài đặt Chung để bật hoặc tắt báo cáo lỗi ẩn danh. Thêm mục trong menu Trợ giúp để tạo tệp ZIP chẩn đoán.
• Thêm tùy chọn sử dụng giọng khác cho đối thoại, cả cho đọc trực tiếp và tạo sách nói.
• Thêm trình duyệt danh mục podcast để khám phá podcast theo danh mục (kinh doanh, nghệ thuật, thể thao, v.v.).
Cải tiến
• Mở tệp âm thanh/video từ Explorer giờ mở trực tiếp giao diện trình phát thay vì trình soạn thảo văn bản.
• Loại bỏ yêu cầu OCR cho PDF không thể truy cập; OCR giờ được thực hiện tự động để cải thiện tốc độ và trải nghiệm người dùng.
• Cải thiện Terminal Trợ năng: đọc NVDA giờ nhớ dòng cuối cùng đã đọc để liên tục tốt hơn.
• SAPI 4: Tạo sách nói giờ hoàn toàn song song và gần như tức thì. Thêm yêu cầu để chọn số quy trình đồng thời.
• SAPI 4: Loại bỏ nút cổ chai WAV-MP3 bằng cách chuyển đổi các đoạn song song trong quá trình tổng hợp.
• SAPI 4: Cải thiện xử lý lỗi và dọn dẹp tự động các tệp tạm thời.
• Hộp thoại Tìm: Đổi tên "Regex" thành "Biểu thức chính quy" để rõ ràng hơn và thêm các bản dịch còn thiếu cho các tùy chọn tìm kiếm.
• Sách nói M4B: Xử lý đầu ra tốt hơn; chia theo phần/đánh dấu giờ tạo ra một tệp M4B duy nhất với siêu dữ liệu chương bao gồm tiêu đề và tác giả.
• Trình phát: Sửa độ chính xác của dấu trang và thông báo thời gian khi tốc độ phát không phải 1.0x.
• Khôi phục điều hướng Ctrl+Tab và Ctrl+Shift+Tab trong Tùy chọn.
• Thêm tùy chọn trong menu Phát lại để đặt lại ngay tốc độ về Bình thường (1.0x).
• Cập nhật tất cả các phụ thuộc lên phiên bản mới nhất để có hiệu suất và độ ổn định tốt hơn.
• Tích hợp FFmpeg với tải DLL động để đảm bảo khả năng tương thích mà không chặn khởi động.
• Cập nhật bộ lọc tải xuống podcast để bao gồm các định dạng âm thanh/video mới.
• Ngăn Ctrl+S lưu các tệp âm thanh/video để tránh hỏng.
• Cải thiện nhập bản ghi YouTube làm cho nó mạnh mẽ và linh hoạt hơn.
• Cải thiện độ bền của việc chia sách nói thành các phần, đảm bảo không mất văn bản nào.
• Trình cài đặt giờ hoàn toàn đa ngôn ngữ, hỗ trợ tiếng Ý, Anh, Tây Ban Nha, Bồ Đào Nha, Thụy Điển và Việt Nam dựa trên ngôn ngữ hệ thống của người dùng. Tiếng Anh là mặc định cho các hệ thống không được hỗ trợ.
• Danh mục podcast: nhấn Enter trên một danh mục giờ xác nhận lựa chọn (tương đương nút OK).
• Cải thiện hệ thống phát hiện treo để tránh dương tính giả khi có hộp thoại modal mở (thông báo lỗi, "không tìm thấy văn bản").
Sửa lỗi
• Sửa lỗi changelog không mở khi khởi động.
• Sửa lỗi yêu cầu OCR không xuất hiện cho PDF không thể truy cập được mở từ Explorer.
• Sửa lỗi khởi động có thể gây mất tiêu điểm hoặc đóng cửa sổ ngay sau khi mở.
• Sửa lỗi nghiêm trọng trong tìm kiếm regex ngăn tìm văn bản, bao gồm các vấn đề với "Tìm kiếm vòng" và tùy chọn "Dấu chấm tương đương dòng mới" với kết thúc dòng Windows.
Bản địa hóa
• Thêm bản dịch tiếng Ba Lan.
• Thêm bản dịch tiếng Pháp.
• Thêm bản dịch tiếng Séc (cảm ơn Radek Žalud và Jiri Holzinger).

Phiên bản 0.6.1 – 2026-01-20

Sửa lỗi

• Đã sửa lỗi khi bật “Hiển thị giọng nói trong trình soạn thảo” và phát podcast thì quá trình phát bị dừng.

• Đã sửa lỗi khiến một số podcast không thể thêm bằng URL do địa chỉ bị cắt ngắn.

• Đã sửa lỗi không thể thêm các URL thông thường trong chức năng RSS feed.

• Đã sửa lỗi khiến ngôn ngữ Wikipedia hiển thị ở nhiều tab cài đặt khác nhau.

• Đã loại bỏ việc tạo một số tệp debug vốn vẫn được tạo ngay cả ở chế độ release.

Cải tiến

• Cải thiện hỗ trợ cho giọng nói Microsoft, hiện được phát bằng phương thức chuyên biệt với user agent khác.

• Đã thêm hỗ trợ cho tệp MP4.

Phiên bản 0.6.0 – 2026-01-20
Tính năng mới
• Thêm trình kiểm tra chính tả. Từ menu chuột phải, người dùng có thể kiểm tra xem từ hiện tại có đúng không và nếu không, sẽ nhận được các gợi ý sửa lỗi.
• Thêm tính năng nhập và xuất podcast thông qua tệp OPML.
• Thêm hỗ trợ tìm kiếm trên Podcast Index cùng với iTunes. Người dùng có thể nhập API key và secret miễn phí (tạo chỉ bằng địa chỉ email).
• Thêm hỗ trợ cho các giọng đọc SAPI4, áp dụng cho cả việc đọc thời gian thực và tạo sách nói.
• Thêm tính năng tự động chuyển sang OCR cho các tệp PDF không hỗ trợ tiếp cận: khi không tìm thấy văn bản có thể trích xuất, tài liệu sẽ được nhận dạng qua OCR.
• Thêm hỗ trợ từ điển bằng Wiktionary. Nhấn phím Applications sẽ hiển thị các định nghĩa, và khi có sẵn, sẽ hiện cả từ đồng nghĩa cùng bản dịch sang các ngôn ngữ khác.
• Thêm tính năng nhập bài viết Wikipedia với khả năng tìm kiếm, chọn kết quả và nhập trực tiếp vào trình soạn thảo.
• Thêm phím tắt Shift+Enter trong mô-đun RSS để mở trực tiếp bài viết trên trang web gốc.
Cải tiến
• Việc lựa chọn Micro giờ đây luôn được ứng dụng tuân thủ chính xác.
• Trong cửa sổ podcast, nhấn Enter vào một tập tin giờ đây sẽ thông báo ngay lập tức "đang tải" qua NVDA để xác nhận thao tác.
• Trong kết quả tìm kiếm podcast, nhấn Enter giờ đây sẽ đăng ký theo dõi podcast đã chọn.
• Sửa và cải thiện các nhãn cho phím tắt Ctrl+Shift+O và Podcast Ctrl+Shift+P.
• Tốc độ phát và âm lượng giờ đây được lưu trong cài đặt và duy trì cho tất cả các tệp âm thanh.
• Thêm một thư mục bộ nhớ đệm (cache) riêng cho các tập podcast. Người dùng có thể giữ lại các tập phim qua mục "Giữ podcast" trong menu Phát lại. Bộ nhớ đệm sẽ tự động được dọn dẹp khi vượt quá kích thước do người dùng thiết lập (Tùy chọn → Âm thanh).
• Cải thiện đáng kể việc tải bài viết RSS bằng cách sử dụng giả lập libcurl với cấu hình Chrome và iPhone, đảm bảo tương thích với khoảng 99% các trang web.
• Thêm trạng thái đã đọc / chưa đọc cho các bài viết RSS, với chỉ báo rõ ràng trong danh sách RSS.
• Tính năng Thay thế tất cả giờ đây sẽ báo cáo số lượng thay thế đã thực hiện.
• Thêm nút Xóa Podcast khi điều hướng thư viện podcast bằng phím Tab.
Sửa lỗi
• Loại bỏ mục "bản cập nhật đang chờ" thừa trong menu Trợ giúp (việc cập nhật đã được xử lý tự động).
• Sửa lỗi nhấn Ctrl+S trên tệp MP đang mở gây lưu đè và làm hỏng tệp.
• Sửa lỗi giao diện khiến "Sách nói hàng loạt" hiển thị thành "(B)… Ctrl+Shift+B" (loại bỏ nhãn thừa).
• Sửa lỗi ngoặc kép thông minh: khi được bật, các dấu ngoặc kép thông thường giờ đây sẽ được thay thế chính xác bằng ngoặc kép thông minh.
• Sửa lỗi sử dụng "Đi tới dấu trang" làm đặt lại tốc độ phát về 1.0.
• Sửa lỗi các tập podcast đã tải về lại bị tải lại thay vì sử dụng bản lưu trong bộ nhớ đệm.
Phím tắt
• F1 giờ đây mở hướng dẫn Trợ giúp.
• F2 giờ đây kiểm tra các bản cập nhật.
• F7 / F8 giờ đây nhảy đến lỗi chính tả trước đó hoặc tiếp theo.
• F9 / F10 giờ đây chuyển đổi nhanh giữa các giọng đọc yêu thích.
Cải tiến cho nhà phát triển
• Các lỗi không còn bị bỏ qua một cách im lặng: tất cả các mẫu `let _ =` đã bị loại bỏ, và các lỗi hiện được xử lý rõ ràng (truyền đi, ghi nhật ký hoặc xử lý bằng các phương án dự phòng phù hợp).
• Dự án giờ đây sẽ không thể biên dịch nếu có cảnh báo (warnings): cả `cargo check` và `cargo clippy` phải vượt qua một cách sạch sẽ.
• Các triển khai tùy chỉnh như strlen / wcslen đã bị loại bỏ. Độ dài chuỗi và bộ đệm UTF-16 giờ đây được lấy trực tiếp từ dữ liệu do Rust quản lý thay vì quét bộ nhớ.
• Việc xử lý DLL đã được làm sạch và hợp nhất xung quanh `libloading`, tránh các logic trình nạp tùy chỉnh và phân tích cú pháp PE.
• Các trình hỗ trợ phân tích cú pháp byte tự viết đã bị loại bỏ; tất cả việc phân tích byte hiện sử dụng `from_le_bytes` / `from_be_bytes` tiêu chuẩn trên các lát cắt (slices) đã được kiểm tra.
Những thay đổi này giúp giảm việc sử dụng mã không an toàn (unsafe) không cần thiết, loại bỏ các hành vi không xác định tiềm ẩn và làm cho mã nguồn trở nên chuẩn mực, mạnh mẽ và dễ bảo trì hơn.

Phiên bản 0.5.9 - 2026-01-13
Tính năng mới
• Thêm tính năng sắp xếp lại RSS từ menu chuột phải (lên/xuống/đến vị trí) với kiểm tra vị trí hợp lệ.
• Thêm menu ngữ cảnh cho bài viết với các tùy chọn mở trang web gốc và chia sẻ qua WhatsApp, Facebook và X.
• Thêm phím tắt Esc để quay lại danh sách RSS từ các bài viết đã nhập.
• Thêm chế độ podcast: tìm kiếm, đăng ký, lắng nghe; sắp xếp lại các đăng ký; phím Esc dừng phát và quay lại danh sách; phím Enter trên một tập phim để bắt đầu phát.
• Thêm điều khiển tốc độ phát cho podcast và tệp MP3.
• Thêm Ctrl+T để đi tới một mốc thời gian cụ thể.
• Thêm nút nghe thử giọng đọc sau hộp chọn âm lượng.
• Thêm tính năng tìm kiếm và thay thế bằng biểu thức chính quy (Regex) theo phong cách Notepad++.
• Thêm tính năng nhập RSS từ tệp OPML và TXT.
• Thêm tùy chọn để bật "Mở bằng Sonarpad" trong File Explorer, bao gồm cả các bản portable.
Cải tiến
• Cải thiện việc chọn tốc độ/cao độ/âm lượng giọng đọc, tuân thủ các giới hạn tối đa của TTS.
• Nhiều cải tiến RSS để tải xuống tất cả bài viết mà không làm di chuyển tiêu điểm NVDA trong quá trình cập nhật.
• Cải thiện việc phát âm thanh với menu chuyên dụng, thông báo thời gian bằng Ctrl+I và âm lượng lên tới 300%.
• Thêm các phím tắt còn thiếu cho một số chức năng.
• Tổ chức lại menu Chỉnh sửa với menu con dọn dẹp văn bản.
• Tổ chức lại Tùy chọn thành các tab, với điều hướng bằng Ctrl+Tab và Ctrl+Shift+Tab.
• Trình đọc RSS hiện tải toàn bộ nội dung bài viết, khớp với chế độ xem trên trình duyệt.
Sửa lỗi
• Sửa lỗi dọn dẹp Markdown làm xóa mất các số ở đầu dòng.
• Sửa lỗi AltGr+Z kích hoạt lệnh hoàn tác.
• Sửa lỗi hủy ghi âm sách nói để quá trình dừng lại nhanh chóng.
Bản địa hóa
• Thêm bản dịch tiếng Việt (cảm ơn Anh Đức Nguyễn).

Phiên bản 0.5.8 - 2026-01-10
Tính năng mới
• Thêm điều khiển âm lượng cho micro và âm thanh hệ thống khi ghi âm podcast.
• Thêm tính năng mới để nhập bài viết từ các trang web hoặc nguồn cấp dữ liệu RSS, bao gồm các nguồn quan trọng nhất cho mỗi ngôn ngữ.
• Thêm chức năng xóa tất cả dấu trang cho tệp hiện tại.
• Thêm chức năng xóa các dòng trùng lặp và các dòng trùng lặp liên tiếp.
• Thêm chức năng đóng tất cả các tab hoặc cửa sổ ngoại trừ cái hiện tại.
• Thêm mục Quyên góp trong menu Trợ giúp cho tất cả các ngôn ngữ.
Cải tiến
• Cải thiện terminal hỗ trợ tiếp cận để ngăn chặn một số lỗi treo máy.
• Cải thiện và sửa lỗi các phím truy cập và phím tắt trong toàn bộ ứng dụng.
• Sửa lỗi đóng cửa sổ phát âm thanh nhưng âm thanh không dừng.
• Thêm hộp thoại xác nhận cho các hành động quan trọng (ví dụ: xóa dòng trùng lặp, xóa dấu gạch nối cuối dòng, xóa tất cả dấu trang). Không có hộp thoại nào hiển thị khi hành động đó không thể thực hiện.
• Thêm khả năng xóa các nguồn RSS/trang web khỏi thư viện bằng cách chọn chúng và nhấn phím Delete.
• Thêm menu chuột phải trong cửa sổ RSS để chỉnh sửa hoặc xóa các nguồn RSS/trang web.
• Loại bỏ cài đặt di chuyển cài đặt sang thư mục hiện tại; ứng dụng hiện tự động xử lý việc này dựa trên vị trí (nếu thư mục chứa file exe tên là "sonarpad portable" hoặc nằm trên ổ đĩa di động, cài đặt sẽ vào thư mục `config` của exe, nếu không sẽ vào `%APPDATA%\Sonarpad`).

Phiên bản 0.5.7 - 2026-01-05
Tính năng mới
• Thêm tính năng Sách nói hàng loạt để chuyển đổi nhiều tệp/thư mục cùng lúc.
• Thêm hỗ trợ cho các tệp Markdown (.md).
• Thêm lựa chọn bảng mã khi mở các tệp văn bản.
• Thêm tùy chọn trong terminal hỗ trợ tiếp cận để thông báo khi có dòng mới bằng NVDA.
Cải tiến
• Ghi âm sách nói giờ đây lưu trực tiếp sang MP3 khi được chọn.
• Người dùng giờ đây có thể chọn vị trí dấu sao (*) báo hiệu chưa lưu trên tiêu đề cửa sổ.
• Cải thiện độ ổn định của hệ thống cập nhật.
• Thêm mục "Xóa dấu gạch nối" trong menu Chỉnh sửa để sửa lỗi ngắt dòng OCR.

Phiên bản 0.5.6 - 2026-01-04
Sửa lỗi
  Cải thiện Tìm trong các tệp để nhấn Enter sẽ mở tệp chính xác tại đoạn văn bản đã chọn.
Cải tiến
  Thêm hỗ trợ PPT/PPTX (mở dưới dạng văn bản).
  Mở các định dạng không phải văn bản giờ đây sẽ lưu thành .txt để tránh lỗi định dạng (PDF/DOC/DOCX/EPUB/HTML/PPT/PPTX).
  Thêm ghi âm podcast từ micro và âm thanh hệ thống (Menu Tệp, Ctrl+Shift+R).

Phiên bản 0.5.5 – 2026-01-03
Tính năng mới
• Thêm terminal hỗ trợ tiếp cận được tối ưu hóa cho đầu ra lớn và trình đọc màn hình (Ctrl+Shift+P).
• Thêm cài đặt để lưu cài đặt người dùng trong thư mục hiện tại (chế độ portable).
Sửa lỗi
• Cải thiện đoạn trích dẫn Tìm trong các tệp để phần xem trước luôn khớp với kết quả tìm thấy.

Phiên bản 0.5.4 – 2026-01-03
Cải tiến
• Sửa lỗi Chuẩn hóa khoảng trắng (Ctrl+Shift+Enter).
• Thêm hỗ trợ HTML/HTM (mở dưới dạng văn bản).

Phiên bản 0.5.3 – 2026-01-02
Tính năng mới
• Thêm tính năng Tìm trong các tệp.
• Thêm các công cụ văn bản mới: Chuẩn hóa khoảng trắng, Ngắt dòng cứng và Loại bỏ Markdown.
• Thêm Thống kê văn bản (Alt+Y).
• Thêm các lệnh danh sách mới trong menu Chỉnh sửa:
• Sắp xếp các mục (Alt+Shift+O)
• Giữ lại các mục duy nhất (Alt+Shift+K)
• Đảo ngược các mục (Alt+Shift+Z)
• Thêm Trích dẫn / Bỏ trích dẫn các dòng (Ctrl+Q / Ctrl+Shift+Q).
Bản địa hóa
• Thêm bản dịch tiếng Tây Ban Nha.
• Thêm bản dịch tiếng Bồ Đào Nha.
Cải tiến
• Khi mở tệp EPUB, lệnh Lưu giờ đây tự động chuyển thành Lưu mới thành và xuất nội dung dưới dạng tệp .txt để tránh làm hỏng EPUB.

## 0.5.2 - 2026-01-01
- Thêm nhật ký thay đổi.
- Thêm các tùy chọn mở bằng Sonarpad và liên kết tệp trong khi cài đặt.
- Cải thiện bản địa hóa thông báo (lỗi, hộp thoại, xuất sách nói).
- Thêm lựa chọn phần khi dùng "Chia nhỏ sách nói dựa trên văn bản", với tùy chọn "Bắt buộc dấu đánh dấu ở đầu dòng".
- Thêm tính năng nhập phụ đề YouTube với lựa chọn ngôn ngữ, mốc thời gian và cải thiện xử lý tiêu điểm.

## 0.5.1 - 2025-12-31
- Cập nhật tự động có xác nhận, cải thiện thông báo và xử lý lỗi.
- Cải tiến xuất sách nói (chia nhỏ theo văn bản, SAPI5/Media Foundation, điều khiển nâng cao).
- Cải tiến TTS (tạm dừng/tiếp tục, từ điển thay thế, danh sách yêu thích).
- Menu Hiển thị và các bảng giọng đọc/yêu thích, màu chữ và cỡ chữ.
- Ngôn ngữ mặc định theo hệ thống và cải thiện bản địa hóa.
- Đóng gói cho Windows (MSI/NSIS).

## 0.5.0 - 2025-12-27
- Tái cấu trúc theo mô-đun (trình soạn thảo, xử lý tệp, menu, tìm kiếm).
- Quy trình đóng gói trên Windows và cập nhật README/giấy phép.
- Sửa lỗi điều hướng phím TAB trong cửa sổ Trợ giúp.

## 0.5 - 2025-12-27
- Nâng cấp phiên bản sơ bộ.

## 0.1.0 - 2025-12-25
- Phiên bản phát hành đầu tiên: Cấu trúc dự án và tệp README.

10. Fixed segment reanalysis timing when mapping an independently analyzed mini-film back to the original movie. Sonarpad now applies the same small chunk-duration reconciliation used by the normal full analysis to descriptions, visual-evidence timestamps, and protected dialogue intervals, preventing progressive sub-second drift near the end of a chunk from moving narration onto speech.

