# Dziennik zmian

Version 0.9.39 – 2026-12-29

1. Jeśli YouTube prosi o zalogowanie, zaloguj się w Firefoksie. Następnie w sekcji Opcje → Audio zaznacz „Używaj ciasteczek Firefoksa w YouTube (eksperymentalne)”. Dzięki temu yt-dlp może używać plików cookie przeglądarki do odtwarzania i pobierania materiałów oraz pobierania transkrypcji. Opcja jest domyślnie wyłączona. Sonarpad pamięta wybór po ponownym uruchomieniu.
2. Gdy do obsługi YouTube potrzebny jest yt-dlp, Sonarpad automatycznie korzysta z Deno lub Node.js do weryfikacji JavaScript. Jeśli nie znajdzie zgodnej wersji, pobiera Deno i sprawdza integralność pliku.
3. Gdy odtwarzacz zgłosi błąd ładowania, Sonarpad nie czeka już 60 sekund przed ponowną próbą lub wyświetleniem błędu. Limit czasu dla wolno ładujących się filmów pozostaje bez zmian.

Version 0.9.38 – 2026-12-29

1. SonarTube korzysta teraz z wbudowanego katalogu podczas przeglądania kanałów z adresem @nazwa, playlist i miksów YouTube. Filmy na kanale można sortować według popularności lub daty. Duplikaty nie zajmują już miejsca na kolejnych stronach.
2. Gdy próbujesz zapisać usunięty film w DailyEmotion, Sonarpad informuje o tym przed wyborem formatu i folderu docelowego. Wcześniej podczas pobierania pojawiał się komunikat o błędzie technicznym.
3. Naprawiono błąd, który po wybraniu języka mógł uniemożliwić zaimportowanie transkrypcji z YouTube.
4. W SonarTube i SonarMusic można odtwarzać całe playlisty po kolei, a w SonarMusic również albumy. Aby rozpocząć od wybranego utworu, naciśnij klawisz menu kontekstowego i wybierz „Odtwórz od tego miejsca”. Ctrl+Page Down i Ctrl+Page Up zmieniają utwór. Esc zatrzymuje odtwarzanie i przywraca listę.
5. W SonarTube polecenie „Zobacz komentarze” otwiera teraz komentarze i odpowiedzi, nawet gdy format filmu jest niedostępny. To samo polecenie znajdziesz w menu kontekstowym utworów w SonarMusic.
6. W menu Widok → Czcionka czytniki ekranu mogą teraz informować, która czcionka jest wybrana, podczas przeglądania listy strzałkami.
7. Po włączeniu radia czytnik ekranu odczytuje nazwę stacji, a następnie tytuł aktualnie odtwarzanego utworu lub audycji, jeśli stacja go udostępnia.

### Audiodeskrypcja z wykorzystaniem sztucznej inteligencji

Tworząc audiodeskrypcję w Sonarpad AI, możesz teraz zamiast Gemini wybrać Qwen 3.8 Omni Flash. Wystarczy dotychczasowy kod osobisty i środki dostępne na koncie.

Od 1 stycznia 2027 roku Google podwoi stawki za Gemini 3.8 Flash. Tego dnia koszt tworzenia audiodeskrypcji za pomocą tego modelu zostanie automatycznie dostosowany do nowych stawek.

Stawki za Qwen pozostaną bez zmian, dzięki czemu będzie to tańsza alternatywa.

**Qwen może stosować bardziej restrykcyjne filtry treści niż Gemini.** Do audiodeskrypcji filmów zawierających dosłowne sceny seksualne, szczególnie brutalne sceny przemocy lub inne wrażliwe treści zalecamy Gemini.

W naszych testach Qwen szczególnie dobrze sprawdził się w audiodeskrypcji filmów. Wyróżniał się dbałością o szczegóły, naturalnym językiem i precyzyjnym doborem momentu, w którym opisywał scenę. Nie zdradzał też z wyprzedzeniem biegu wydarzeń, co musieliśmy skorygować w Gemini.

Środki już wpłacone na konto zachowają pełną wartość w euro.

Version 0.9.37 – 2026-12-13

1. Podczas zapisywania pliku Markdown w formacie HTML za pomocą polecenia „Zapisz jako” nagłówki, pogrubienie, kursywa, listy i odnośniki są teraz zamieniane na odpowiednie elementy HTML.
2. W DailyEmotion podczas odtwarzania filmu możesz wybrać polecenie „Utwórz audiodeskrypcję z pomocą AI” z menu „Odtwarzanie”. Znajdziesz je również w menu kontekstowym filmu w wynikach wyszukiwania, wśród ostatnio oglądanych filmów oraz w ulubionych. Z tego samego menu możesz też zapisać film lub utworzyć transkrypcję ścieżki dźwiękowej.
3. Poprawiono i zaktualizowano SonarTube i SonarMusic, przywracając odtwarzanie oraz pobieranie plików audio i wideo.
4. W ustawieniach Whisper możesz włączyć opcję „Transkrypcja wielojęzyczna”, aby wykrywać zmiany języka w jednym nagraniu. Sonarpad zapamiętuje ten wybór.
5. W ustawieniach Whisper możesz wybrać język dyktowania. SonarPad pamięta ten wybór po ponownym uruchomieniu i zachowuje go podczas transkrypcji pliku audio lub wideo w innym języku.
6. Teraz możesz wybrać głos firmy Microsoft w ustawieniach i podczas tworzenia audiodeskrypcji, nawet jeśli aktualizacja katalogu online się nie powiedzie. Synteza mowy nadal wymaga połączenia z internetem.
7. Podczas tworzenia audiodeskrypcji możesz skopiować film w Eksploratorze plików za pomocą Ctrl+C i wkleić go w polu wideo za pomocą Ctrl+V. SonarPad automatycznie uzupełnia ścieżkę pliku wyjściowego i zachowuje wcześniej wybraną lokalizację.

Version 0.9.36 – 2026-12-03

1. Jeśli zmiana ścieżki dźwiękowej YouTube w SonarTube nie powiedzie się za pierwszym razem, SonarPad automatycznie wypróbuje inne łącze do tej samej ścieżki. Ułatwia to na przykład przełączanie między oryginalnym angielskim dźwiękiem a angielską audiodeskrypcją.
2. W menu Plik można podzielić otwarty dokument na ponumerowane pliki .txt. Wybierz od 2 do 10 części lub liczbę znaków na część. W obu trybach można też wpisać własną wartość.
3. Po otwarciu lokalnego pliku audio lub wideo można go podzielić z menu odtwarzania. Wybierz od 2 do 10 części lub wpisz własną liczbę. Po zakończeniu naciśnij OK, aby wrócić do pierwotnego pliku.
4. Podczas tworzenia audiodeskrypcji SonarPad zapamiętuje opcjonalne instrukcje dla Gemini, dopóki ich nie zmienisz lub nie usuniesz, nawet jeśli zamkniesz okno przed rozpoczęciem tworzenia.
5. Wyszukiwanie podróży znane z SonarPad Mobile jest teraz dostępne także w systemie Windows. Możesz wyszukać połączenia kolejowe, lotnicze, autobusowe i promowe, wybrać dogodny kurs i kupić bilet w serwisie Omio. SonarPad nie pobiera prowizji od zakupów ani nie wykorzystuje wyszukiwań do śledzenia Twojej aktywności.
6. W menu Narzędzia można wyszukiwać koncerty, seanse filmowe, wydarzenia sportowe i inne imprezy. Filtruj według kraju, miasta, kategorii lub daty i otwórz wydarzenie, aby sprawdzić dostępne bilety.
7. W DailyEmotion możesz wyszukiwać filmy i kanały, odtwarzać filmy i dodawać je do ulubionych, tak jak w SonarTube. Nazwa to zamierzona przez autora gra słów.
8. Podczas łączenia zgodnych filmów MP4 SonarPad zachowuje oryginalną jakość obrazu i koduje dźwięk ponownie tylko wtedy, gdy wymaga tego wybrana przepływność. Zgodne pliki MP3 i WAV również można łączyć bez ponownego kodowania. Jeśli bezpośrednie łączenie się nie uda, SonarPad ponawia próbę z kodowaniem.
9. Podczas konwersji plików możesz zachować oryginalną jakość wideo lub wybrać 1080p, 720p, 480p albo 360p, aby zmniejszyć rozmiar pliku, również przy zachowaniu formatu MP4.
10. W sekcji Kino można teraz odtwarzać zwiastuny z YouTube z osobnymi ścieżkami dźwięku i obrazu. Jeśli zwiastun jest niedostępny w Twoim kraju lub nie ma formatu, który można odtworzyć, SonarPad podaje przyczynę.

Version 0.9.35 – 2026-11-30

1. Naprawiono błąd, który mógł przerwać pod koniec eksport długiego audiobooka z głosem SAPI do jednego pliku MP3.
2. Wyniki wyszukiwania w SonarTube pokazują teraz, kiedy opublikowano film, na przykład „4 godziny temu”, jeśli YouTube udostępnia tę informację. Obok liczby wyświetleń możesz też odczytać czas trwania filmu podany słownie, na przykład „5 minut i 35 sekund”.
3. Zapisz jako → HTML, PDF, Markdown, TXT. Konwersja HTML na Markdown zachowuje nagłówki, odnośniki, listy i wyróżnienia. Ctrl+S zapisuje kolejne zmiany w wybranym formacie.
4. Podczas oglądania filmu naciśnij F lub wybierz „Odtwarzanie → Wideo na pełnym ekranie”, aby przejść do trybu pełnoekranowego. Naciśnij Esc, aby przywrócić poprzedni rozmiar okna bez przerywania odtwarzania. Ta pozycja menu jest widoczna tylko wtedy, gdy włączona jest opcja „Widok → Pokaż wideo podczas odtwarzania”.
5. Podczas nagrywania podcastu możesz zmienić proponowany tytuł w polu przed lokalizacją zapisu. Możesz dodać sygnał początkowy, końcowy i zapętloną muzykę w tle. Początkowa głośność muzyki wynosi 20% i można ją zmienić. Aby słyszeć muzykę podczas nagrywania, zaznacz domyślnie wyłączone pole odsłuchu. Używaj słuchawek, aby mikrofon nie nagrywał muzyki po raz drugi. Odsłuch jest wstrzymywany i wznawiany wraz z nagrywaniem.
6. Podczas tworzenia audiodeskrypcji możesz podać Gemini własne wskazówki, np. „Opisz przede wszystkim stroje” lub „Skup się na spojrzeniach, jakie wymieniają postacie”. W przypadku meczu spróbuj „Opisuj głównie akcje na boisku”. Możesz też poprosić o prostszy język lub mniej formalny ton. Pozostaw pole puste, aby utworzyć audiodeskrypcję tak jak dotychczas.

Version 0.9.34 – 2026-11-25

1. W SonarTube otwórz kanał i naciśnij Enter na pierwszej pozycji „Filtruj treści”. Możesz wybierać filmy, playlisty, Shorts, kursy i podcasty, nawet jeśli kanał nie ma karty z filmami.
2. Do transkrypcji nagrań można teraz wybrać jeden z 73 języków, w tym hebrajski. Nazwy języków są wyświetlane w języku interfejsu.
3. Przy każdym uruchomieniu transkrypcji Sonarpad pyta o język nagrania. Możesz więc zmieniać język bez otwierania opcji.

Version 0.9.33 – 2026-11-24

1. Naprawiono błąd powodujący wyświetlanie nieczytelnych znaków w niektórych plikach .doc programu Word. Tekst i liczby w tabelach są teraz odczytywane w kolejności komórek.
2. Przy prostym przycinaniu dźwięku plik jest teraz zapisywany bez ponownego kodowania, jeśli zachowasz obsługiwany format źródłowy. Jeśli kopiowanie się nie powiedzie, Sonarpad automatycznie ponowi próbę z kodowaniem. Aby uzyskać precyzyjne cięcie, zaznacz pole ponownego kodowania.
3. Jeśli błąd nagłówka uniemożliwi przygotowanie fragmentów wideo zarówno z dźwiękiem, jak i bez niego, Sonarpad automatycznie ponowi próbę utworzenia audiodeskrypcji, używając do analizy tymczasowej kopii MP4. Oryginalny plik pozostanie bez zmian.
4. Poprawiono odświeżanie monitora brajlowskiego po rozpoczęciu pisania tuż po otwarciu programu Sonarpad. Edytor przekazuje czytnikowi ekranu położenie kursora już po wpisaniu pierwszego znaku.

Version 0.9.32 – 2026-11-19

1. Usprawniono wczytywanie źródeł RSS utworzonych za pomocą słów kluczowych. Jeśli pobieranie z Wiadomości Google trwa dłużej niż 4 sekundy, Sonarpad automatycznie próbuje pobrać artykuły w inny sposób.
2. Jeśli film ma kilka ścieżek dźwiękowych, w SonarTube i SonarMusic możesz zmienić ścieżkę podczas oglądania za pomocą menu odtwarzania.

Version 0.9.31 – 2026-11-19

1. Jeśli Gemini zablokuje fragment podczas tworzenia audiodeskrypcji, Sonarpad ponawia próbę w jednominutowych odcinkach. Jeśli któraś minuta nadal jest zablokowana, Sonarpad zachowuje w niej oryginalny dźwięk i kontynuuje pracę nad resztą filmu.

2. Po wybraniu języka tureckiego w artykułach RSS najważniejsze wiadomości, kategorie i nowe wyszukiwania według słów kluczowych korzystają z tureckiego wydania Wiadomości Google. Przy otwieraniu źródła nie jest już wysyłane podwójne żądanie.

Version 0.9.30 – 2026-11-19

1. Ulubione: dodano „Sortuj alfabetycznie” do menu kontekstowego SonarTube, SonarMusic i radia, także bezpośrednio w subskrypcjach podcastów. Kolejność jest zapisywana, a czytnik ekranu ogłasza zakończenie.

2. Gdy TMDB rozpozna film lub serial animowany, Sonarpad automatycznie wyszukuje tytuł w AniList. Ilustracje postaci pomagają Gemini rozpoznać, kto pojawia się w scenie. Jeśli nie uda się wiarygodnie dopasować tytułu lub brakuje ilustracji, tworzenie audiodeskrypcji przebiega jak zwykle.

3. Pełne tłumaczenie programu Sonarpad dla Windows na turecki obejmuje interfejs, opcje, kalendarz z 365 dniami wspomnień i 128 cytatami, audiodeskrypcję, wybór języka, pomoc, darowizny oraz dziennik zmian.

4. Sonarpad otwiera teraz również książki EPUB, w których ścieżka wewnętrzna do pliku container.xml różni się wielkością liter. Wcześniej przy otwieraniu takiej książki pojawiał się komunikat o braku pliku w archiwum.

Version 0.9.29 – 2026-11-16

1. Audiodeskrypcja z obsadą i zdjęciami z TMDB: wpisz tytuł filmu lub serialu oraz opcjonalny rok, a następnie wybierz produkcję, sezon i odcinek. Gemini otrzymuje nazwiska, imiona postaci i zdjęcia aktorów jako wskazówki, nie jako potwierdzone tożsamości. Katalogi zapisują odnośniki do zdjęć do ponownego użycia. W przypadku treści animowanych audiodeskrypcja nie może korzystać z tej usługi, ponieważ dostarcza ona zdjęcia aktorów głosowych, które nie pomogłyby w rozpoznawaniu postaci z kreskówek. Wdrożenie tego systemu nie gwarantuje stuprocentowego rozpoznawania postaci, ponieważ TMDB czasami nie udostępnia zdjęć wszystkich postaci z obsady. Znacznie zwiększa jednak niezawodność rozpoznawania.

2. **Nowość: głosy Gemini w całym Sonarpad!** Naturalne i ekspresyjne głosy, zbliżone do ludzkiego głosu, do tworzenia audiobooków i audiodeskrypcji, czytania wiadomości, książek i dokumentów oraz korzystania z syntezy mowy w funkcjach programu. Wybierz Sonarpad AI ze swoim kodem dostępu lub osobisty klucz API Gemini.

Version 0.9.28 – 2026-11-13

1. Edytor: Ctrl+X i Edycja > Wytnij krótko ogłaszają „Wycięto” przez NVDA lub JAWS, gdy zaznaczony tekst został rzeczywiście usunięty.

2. Wyszukiwanie stacji radiowych: dodano rock alternatywny, ścieżki dźwiękowe i muzykę z gier. Można też wpisać własny gatunek, który zostanie zapamiętany.

3. Tłumaczenie tekstu: usunięto niedziałającą integrację z DeepL. Tłumaczenie korzysta teraz wyłącznie z Google Translate, tak jak na iPhonie.

4. Synchronizacja w chmurze: dodano ulubione SonarMusic między Windows, Mac i urządzeniami mobilnymi, w tym utwory, albumy, wykonawców i playlisty. Istniejące listy są łączone, a świadome usunięcia synchronizowane.

5. Podcasty: automatyczne zakładki i pozycja odtwarzania są synchronizowane między Windows, Mac i urządzeniami mobilnymi, także przy odtwarzaniu odcinków z pamięci podręcznej Windows. Starsze pozycje nie nadpisują nowszych; zakończenie odtwarzania i usunięcie zakładki również są synchronizowane.

Version 0.9.27 – 2026-11-11

1. SonarTube i SonarMusic: naprawiono błąd uniemożliwiający wznowienie odtwarzania po dłuższej pauzie. Dźwięk i wideo są wznawiane od zapisanej pozycji.

2. Wyszukiwanie miejsc i firm: przyciski „Nowe wyszukiwanie” i „Otwórz wszystko”, które wcześniej pozostawały po włosku, zostały przetłumaczone na wszystkie obsługiwane języki.

3. YouTube: gdy film wymaga zalogowania, pojawia się czytelny komunikat zamiast ogólnego błędu „yt-dlp failed”. Unikane są też zbędne ponowne próby.

4. Słownik wymowy: dodano ochronę przed utratą danych podczas aktualizacji i zapisywania z innych okien oraz kopię zapasową ustawień umożliwiającą ich odzyskanie w razie uszkodzenia pliku.

5. Trasy: naciśnięcie Esc w wybranej trasie wraca do listy alternatyw, zachowując poprzedni wybór bez ponawiania wyszukiwania.

Version 0.9.26 – 2026-11-07

1. Dodano wyszukiwanie miejsc i firm we wszystkich językach, z wynikami międzynarodowymi, opisami, ocenami, liczbą opinii, godzinami otwarcia i stronami internetowymi, gdy są dostępne. We włoskim interfejsie zastępuje ono Białe i Żółte Strony, zachowując ich wyniki oraz wyszukiwanie nazwisk i numerów telefonu. W pozostałych językach dostępne jest tylko wyszukiwanie miejsc i firm.

2. Ulepszono wyszukiwanie tras, zapewniając dokładniejsze wyniki, i dodano trasy komunikacji publicznej.

3. Audiodeskrypcja AI: dodano opcję „Zezwalaj na audiodeskrypcję podczas dialogów i komentarza”, domyślnie wyłączoną. Jest szczególnie przydatna podczas meczów piłki nożnej, wrestlingu i innych wydarzeń sportowych, w których ciągły komentarz pozostawiał niewiele miejsca lub wcale nie pozostawiał miejsca na opisy Sonarpad, a także w teledyskach. Po jej włączeniu opisy mogą być odtwarzane podczas mowy lub śpiewu, bez nakładania się na siebie. Wybór jest zapisywany w projekcie na potrzeby późniejszych zmian i ponownego generowania. Gdy opcja jest wyłączona, dotychczasowa ochrona dialogów pozostaje bez zmian.

Version 0.9.25 – 2026-11-06

1. Dodano synchronizację w chmurze między Windows, Mac i urządzeniami mobilnymi: ulubione radia i TV, własne źródła i foldery wiadomości, podcasty oraz ulubione SonarTube. Łączenie kodem tymczasowym. Ulubione artykuły są zachowywane tam, gdzie są obsługiwane. Synchronizacja ręczna uwzględnia usunięcia i dzienniki diagnostyczne. Synchronizowane są również zgodne preferencje modułów: typ wyszukiwania, miasto pogody i tryb przycinania. Oddzielne ustawienia dla kolekcji i preferencji, z limitem 32 KB dla preferencji. Uproszczona konfiguracja: przy pierwszym użyciu wybiera się rozpoczęcie lub wpisanie kodu; powiązane urządzenia pokazują działania synchronizacji. Opcje są oddzielone. Naprawiono błąd wewnętrznej pozycji Ulubione artykuły, która pozostaje lokalna i nie jest źródłem RSS. Automatyczna synchronizacja w tle przy uruchomieniu i podczas używania grupuje zmiany. Okno chmury pokazuje stan i ostatnią synchronizację. Gdy serwer nie odpowiada, aplikacja działa bez automatycznych alertów; błędy są zapisywane, a próby ponawiane z rosnącymi przerwami. Preferencje przenoszą również aktywację Sonarpad bez ponownego wpisywania kodu.

2. SonarTube to nowa nazwa odtwarzania dźwięku ze strumieni, z zachowaniem dotychczasowych funkcji. Wyszukiwanie YouTube oferuje Wszystko, Filmy, Playlisty, Kanały, Kursy lub Podcasty. Wybór jest zapamiętywany i nie wpływa na bezpośrednie linki.

3. Pobieranie strumieni: naprawiono zatrzymywanie się przed ukończeniem przez włączenie limitów czasu połączeń sieciowych i ponownego łączenia. Błędy odczytu są teraz zgłaszane, zamiast uznawać niekompletny plik za poprawnie pobrany.

4. SonarTube i SonarMusic: poprawiono funkcję Przejdź do zakładki. Filmy i utwory są ponownie otwierane z takim samym wyborem jakości strumienia i automatycznymi metodami awaryjnymi jak podczas zwykłego odtwarzania, a odtwarzanie jest wznawiane od zapisanej pozycji. Ulepszono też obsługę starszych zakładek, jeśli można odzyskać oryginalny link.

5. Zwykłe i zaawansowane przycinanie: dodano listę pozwalającą zapisać cały edytowany plik lub jedną część bez usuwania pozostałych.

6. Audiodeskrypcja AI: dodano końcowe kodowanie awaryjne H.264/AAC, gdy Gemini odrzuca film, a przygotowanie MP4 również zawodzi z powodu niezgodnego kodeka, np. DIV3 w starszych plikach AVI. Najpierw wykonywane są dotychczasowe próby; oryginał pozostaje bez zmian.

Version 0.9.24 – 2026-10-31

1. Odtwarzanie strumieniowe z YouTube: naprawiono otwieranie filmów bez dźwięku, gdy bezpośredni strumień kończył się bez danych audio możliwych do odtworzenia. Sonarpad wykrywa teraz ten błąd i automatycznie ponawia próbę przez yt-dlp/HLS.
2. Pliki PDF chronione hasłem: Sonarpad prosi teraz o hasło w dostępnym polu i otwiera dokument po jego sprawdzeniu.
3. Dodano opcję „Zapisz PDF bez hasła” w menu Plik: po otwarciu dokumentu poprawnym hasłem można zapisać niezabezpieczoną kopię z zachowaniem układu i zawartości, bez zmieniania oryginału. Czytnik ekranu informuje o tej możliwości po otwarciu dokumentu.

Version 0.9.23 – 2026-10-30

1. Audiodeskrypcja filmów z YouTube: naprawiono błąd pobierania strumienia pojawiający się pod koniec, gdy dźwięk i obraz zostały pobrane oddzielnie, ale nie zostały połączone. Sonarpad łączy teraz kompletne ścieżki za pomocą wbudowanych bibliotek, bez ponownego kodowania.

2. Audiodeskrypcja filmów z YouTube: pobrane pliki otrzymują teraz tytuł filmu. Jeśli brakuje go w kontekście odtwarzania, Sonarpad pobiera go przed zapisaniem; identyfikator filmu jest używany tylko wtedy, gdy tytuł jest niedostępny.

3. Wybór głosów: odświeżanie list nie zastępuje już niezapisanego wyboru wcześniej zapisanym głosem. Głos główny i oba głosy dialogów zachowują swoje ustawienia; świadome wybranie profilu głosowego nadal stosuje jego ustawienia.

4. Audiodeskrypcje AI: czytelniejsze okno postępu, także przy wznawianiu przerwanej pracy. Procent, segment i stan znajdują się w osobnych wierszach pola tekstowego obsługiwanego strzałkami. Tab przełącza między polem a Anuluj; zachowano natywny pasek postępu dla NVDA.

5. Audiodeskrypcje AI: Anuluj i zamknięcie okna podczas pracy wymagają teraz potwierdzenia Tak/Nie. Praca zostaje przerwana dopiero po wyraźnym potwierdzeniu użytkownika.

Version 0.9.22 – 2026-10-29

1. Audiodeskrypcja: dodano końcową próbę odzyskania opisów odrzuconych na podstawie wstępnego oszacowania czasu. Sonarpad sprawdza rzeczywisty czas syntezy i w razie potrzeby próbuje ponownie z prędkością większą o 10% lub maksymalnie 15%, bez przesuwania istniejących opisów i nakładania się na dialogi. Odzyskane opisy oraz ich indywidualna prędkość są zapisywane w projekcie.

2. Głosy Google: naprawiono błąd uruchamiania, gdy Chrome tymczasowo blokuje plik. Sonarpad automatycznie ponawia próbę, a jeśli blokada nie ustępuje, próbuje użyć Microsoft Edge z zachowaniem tego samego głosu Google. Normalne działanie pozostaje bez zmian.

3. Pobieranie playlist YouTube: dodano automatyczne ponawianie próby z alternatywnym profilem yt-dlp, gdy pobranie elementu nie powiedzie się z powodu tymczasowych błędów serwera, takich jak HTTP 503. Poprawiono też dostępne pole postępu: procent jest aktualizowany bez konieczności opuszczania pola i powracania do niego klawiszem Tab.

Version 0.9.21 – 2026-10-27

1. Odtwarzanie strumieniowe i SonarMusic: naprawiono zawieszanie interfejsu podczas wczytywania filmów YouTube, dodano okno oczekiwania i przetłumaczone komunikaty błędów. Jeśli serwer zwróci HTTP 500, automatycznie sprawdzane jest alternatywne źródło HLS bez zmiany zwykłego odtwarzania; błąd pojawia się tylko wtedy, gdy ta próba również się nie powiedzie. Ulepszono diagnostykę błędów wczytywania.
2. SonarMusic: poprawiono polecenia menu kontekstowego wyświetlane po włosku mimo wybrania innego języka. Zapisywanie multimediów, transkrypcja i tworzenie audiodeskrypcji używają teraz wybranego języka.

3. Globalny menedżer zakładek w menu Wstaw: wszystkie pliki, wyszukiwanie, sortowanie i filtry wieku lub brakujących plików, otwieranie zapisanej pozycji, potwierdzone usuwanie wielu pozycji i kopie zapasowe. Osobne daty otwarcia i aktualizacji, zgodność ze starym bookmarks.json, dostępność NVDA/JAWS.

4. YouTube: po dłuższej pauzie Sonarpad odświeża adres filmu i próbuje wznowić odtwarzanie od poprzedniej pozycji. Monitorowanie postępu odtwarzania umożliwia ograniczoną liczbę prób przywrócenia zatrzymanego strumienia. Strony wyników wyszukiwania są przechowywane w pamięci podręcznej, aby po powrocie z odtwarzacza zachować kolejność, zaznaczenie i fokus. Wyniki zachowują oryginalną kolejność zwróconą przez dostawcę, więc kanały mogą ponownie pojawiać się na początku listy. Rozszerzono odzyskiwanie po błędach HTTP 403/500 i przy czasowo niedostępnych formatach; ograniczenia treści prywatnych i chronionych DRM nie są obchodzone.
5. Pobieranie wideo: dodano opcję Automatycznie (oryginalny format), która pozwala yt-dlp wybrać format bez wymuszania WebM, MP4 ani określonej ścieżki; WebM nadal oznacza rzeczywisty format WebM. Zapisany plik zachowuje właściwe rozszerzenie. SonarMusic: kopiowanie linków do utworów, albumów, wykonawców i playlist przez Ctrl+C lub menu kontekstowe, także w ulubionych.
6. Nagrywanie podcastów: obok „Zatrzymaj i zapisz” dodano przycisk „Anuluj i odrzuć”. Po potwierdzeniu zatrzymuje bieżące nagranie, także wstrzymane, i usuwa pliki tymczasowe bez zapisywania pliku audio. Dotychczasowa funkcja „Zatrzymaj i zapisz” pozostaje bez zmian.
7. Eksport dźwięku i audiodeskrypcji: naprawiono błąd tworzenia MP3 przy zmianie częstotliwości próbkowania. Ulepszono resampling i obsługę końcowych próbek, także w innych formatach, oraz zgodność z częstotliwościami obsługiwanymi przez kodery.

Version 0.9.20 – 2026-10-25

1. Pogoda: ulepszono opisy lokalizacji w wynikach wyszukiwania i na liście ostatnich miast. Gdy dane są dostępne, pokazywane są również powiat lub okręg, region i kraj, co pozwala odróżnić miejscowości o tej samej nazwie. Usunięto powtarzające się nazwy, zachowując zgodność z wcześniej zapisanymi miastami.
2. Zaktualizowano instrukcje obsługi: szczegółowe opisy przycinania plików multimedialnych i SonarMusic, w tym skróty klawiaturowe, nawigację z czytnikiem ekranu, zaawansowaną edycję, wyszukiwanie i ulubione.
3. Przycinanie multimediów: opcjonalne skróty jak w GoldWave z nawiasami kwadratowymi i Delete, projekty .sonarcut do kontynuowania bez ponownej kompresji oraz kopie zapasowe przed zastąpieniem wyeksportowanego pliku.
4. Wycinanie multimediów: dodano możliwość nadpisania oryginalnego pliku po potwierdzeniu, z bezpiecznym eksportem do pliku tymczasowego, automatyczną kopią zapasową i aktualizacją osi czasu.
5. Wycinanie multimediów: dodano Wyczyść znaczniki (Alt+0), aby ponownie ustawić błędne zaznaczenie bez zmiany pozycji odtwarzania i wcześniejszych cięć.
6. Wycinanie multimediów: preferencje klawiszy GoldWave i nadpisywania oryginalnego pliku są zapamiętywane po ponownym uruchomieniu; zachowano potwierdzenie i kopie zapasowe.
7. YouTube i SonarMusic: czytelniejsze opisy wyników pozwalają rozpoznać kanały, listy odtwarzania, albumy i wykonawców. Liczba wyświetleń jest ponownie pokazywana, gdy jest dostępna, a czas trwania podawany w godzinach, minutach i sekundach, bez powtarzania metadanych.
8. Odtwarzanie strumieniowego audio: poprawiono liczbę subskrybentów kanałów w nowych wynikach YouTube, odróżniając ją od identyfikatora. Sprawdzono też dostępne informacje o subskrybentach wykonawców w SonarMusic.
9. Zapisz multimedia: przywrócono pobieranie WEBM przez yt-dlp w najlepszej dostępnej jakości. Oddzielne ścieżki audio i wideo są łączone bez ponownego kodowania przez dołączone biblioteki FFmpeg, bez zewnętrznego ffmpeg.exe.

Version 0.9.19 – 2026-10-24

1. Audiodeskrypcja: podział po długich fragmentach bez miejsca na narrację używa teraz tej samej minimalnej przerwy co opisy i uwzględnia również krótkie przerwy.

Version 0.9.18 – 2026-10-24

1. Dodano Przytnij plik multimedialny w Narzędzia → Multimedia: prowadzone i zaawansowane cięcie dźwięku i wideo, odsłuch cięcia, dokładna regulacja granic i przywracanie usuniętych części. Odtwarzanie pomija zastosowane cięcia. Dostępny jest obrót wideo i dodatkowa ścieżka dźwiękowa z regulacją głośności i zapętlaniem. Zapis z rzeczywistym postępem i anulowaniem korzysta z dołączonych bibliotek FFmpeg bez zewnętrznych programów; wskazówki głosowe i dostępne elementy sterujące.
2. Dodano obszar poleceń w przycinaniu plików multimedialnych, umożliwiający używanie poleceń klawiaturowych bez Alt i Ctrl. F1 odczytuje listę dostępnych klawiszy.
3. Dodano Konwertuj folder w Narzędzia → Multimedia (Alt+Shift+Q), z kontrolkami wersji Mac: zbiorcza konwersja audio i wideo, jakość oraz obraz do tworzenia wideo z dźwięku. Rzeczywisty postęp, anulowanie, podsumowanie błędów i ochrona istniejących plików. Używane są wyłącznie dołączone biblioteki FFmpeg.
4. Dodano Połącz pliki multimedialne w Narzędzia → Multimedia (Alt+Shift+Y): łączenie plików audio lub wideo w wybranej kolejności, przyciski dodawania, usuwania i zmiany kolejności, wybór formatu wyjściowego, rzeczywisty postęp i anulowanie. Filmy można też połączyć w jeden plik audio.
5. Przycinanie multimediów: opcja „Wstaw multimedia przed wybraną częścią…” dodaje dźwięk lub wideo jako nową część, zachowując dotychczasowe cięcia. Odtwarzanie i eksport uwzględniają nową kolejność. Wstawione części można dzielić, usuwać i przywracać; fragmenty tylko dźwiękowe mają w filmie czarne tło.
6. Ulepszono odtwarzanie książek DAISY: kolejny rozdział rozpoczyna się automatycznie, a przewijanie strzałkami w przód i w tył działa również przez granice rozdziałów. Podrozdziały nie są powtarzane, a komunikat o zakończeniu czytania jest wypowiadany dopiero na końcu książki.
7. Dodano język indonezyjski (Bahasa Indonesia), w tym interfejs, podręcznik i tłumaczenia nowych narzędzi multimedialnych. Dziękujemy Muhammadowi za wkład w tłumaczenie.

8. Dodano SonarMusic w Multimediach: wyszukiwanie utworów, albumów, wykonawców, playlist i teledysków, sugestie po wpisaniu tekstu, nawigacja i stronicowanie wyników. Utwory można odtwarzać, zapisywać, transkrybować i tworzyć audiodeskrypcję AI istniejącymi narzędziami multimedialnymi.
9. Przyspieszono wyszukiwanie i otwieranie filmów w YouTube.
10. Ulepszono audiodeskrypcję: po włączeniu odczytywania tekstu na ekranie odczytywane są również napisy końcowe, które Gemini potrafi rozpoznać.
11. Poprawiono synchronizację audiodeskrypcji: usunięto problem, przez który po dłuższych fragmentach bez miejsca na narrację Gemini mógł nadal opisywać wcześniejsze sceny zamiast bieżącej.
12. Audiodeskrypcja: jeśli zdanie nie mieści się w dostępnej przerwie, Sonarpad próbuje wygenerować je ponownie z prędkością syntezy zwiększoną o 10% lub, w razie potrzeby, o 15%, sprawdzając rzeczywisty czas trwania. Prędkość jest zapisywana tylko dla tego opisu i zachowywana przy edycji, odsłuchu i kolejnych eksportach; pozostałe zdania pozostają bez zmian.

13. Audiodeskrypcja: minimalna wymagana przerwa została skrócona do 1,5 sekundy. Sonarpad może dzięki temu tworzyć więcej opisów, również w krótkich przerwach, które wcześniej pozostawały niewykorzystane.
14. Odtwarzanie plików z tego samego folderu: Poprzedni utwór i Następny utwór, także Ctrl+PageUp i Ctrl+PageDown, przechodzą teraz między plikami audio i wideo według nazw. Nowe pole wyboru w Opcje → Audio, domyślnie wyłączone, pozwala automatycznie odtworzyć następny plik multimedialny po zakończeniu bieżącego. Ustawienie jest zapamiętywane; ręczne przełączanie działa również przy wyłączonej opcji.

Version 0.9.17 – 2026-10-15

1. Dodano kontrolę Microsoft Visual C++ Redistributable x64 przy uruchamianiu, z dostępnym oknem i oficjalnym łączem, gdy składnika brakuje lub jest niesprawny. Uruchomienie nie zależy już od tych bibliotek DLL, więc komunikat działa również bez składnika.
2. Naprawiono możliwe zawieszenie odtwarzania podczas przewijania do przodu lub do tyłu: Sonarpad poprawnie obsługuje teraz wiele wiadomości mpv odebranych jednocześnie i przestaje czekać po zamknięciu kanału komunikacji.
3. Poprawiono wczytywanie języków i głosów w ustawieniach głosu audiodeskrypcji, również przy wznawianiu: przełączenie na Microsoft wczytuje brakujące głosy, a wyniki innych silników nie nadpisują bieżącego wyboru. W razie błędu pojawia się komunikat i przycisk Wczytaj głosy ponownie.
4. Dodano wysyłanie diagnostyki autorowi e-mailem z opcjonalnym imieniem, opisem problemu i załącznikiem ZIP. Nadal można zapisać ją ręcznie i ponowić próbę po błędzie; dane uwierzytelniające są usuwane. Opcjonalny adres e-mail umożliwia twórcy bezpośrednią odpowiedź na zgłoszenie.

Wersja 0.9.16 – 2026-10-14

1. Poprawiono okno tworzenia audiodeskrypcji przez AI: procent podczas pracy jednoznacznie oznacza postęp audiodeskrypcji, a nie głośność filmu lub przepływność. Zaktualizowano etykiety we wszystkich 17 językach.

2. Konwertuj audio zmienia nazwę na Konwertuj multimedia i trafia z menu Głos do Narzędzia → Multimedia, zachowując Ctrl+Shift+A. Obsługuje konwersję audio, wyodrębnianie dźwięku z wideo, MP4/AVI/MOV, film z dźwięku i obrazu oraz WAV 16/24/32 bity i 32-bitowy float. Korzysta wyłącznie z dołączonych bibliotek FFmpeg, bez ffmpeg.exe.

3. Poprawiono konwersję OGG oraz czasowanie i przeplatanie ścieżek AVI. Pliki tymczasowe chronią istniejący plik docelowy przy błędzie lub anulowaniu. Sprawdzono 60 konwersji rzeczywistych fragmentów trwających około 30 sekund.

4. Tworzenie audiodeskrypcji przez AI jest dostępne także dla zgodnych strumieni wideo otwartych przez odtwarzanie audio ze strumienia, bez konieczności wyświetlania obrazu.

5. Poprawiono wybór formatów pobieranych do audiodeskrypcji, także bez informacji o kodeku. Usunięto preferencję 720p, która mogła wybierać strumień znacznie wolniejszy niż Zapisz multimedia. Dzienniki zawierają prędkość, rozmiar, format, czas i postęp pobierania.

6. Usprawniono wznawianie przerwanych audiodeskrypcji, również ze starszych zapisów i segmentów zgodności. Zmiana formatu zachowuje ukończone segmenty, gdy ich granice czasowe pasują; w przeciwnym razie zatrzymuje pracę bez utraty zapisanego postępu. Bezpieczniejsze zapisywanie i zachowanie czasów scen.

7. Pamięć podręczna bridge audiodeskrypcji zmieniona z v10 na v11: przy pierwszym użyciu po aktualizacji składnik zostanie pobrany ponownie. Bridge należy ponownie skompilować i opublikować z tą wersją.
8. Ulepszono i rozszerzono katalog stacji radiowych, dzięki czemu jest bogatszy i bardziej kompletny.


---

Wersja 0.9.15 – 2026-10-14

1. Audiodeskrypcja: dodano opcję zezwalającą na opisy podczas niewerbalnych wokalizacji.

2. Poprawiono nawigację klawiaturą w Opcje → Audio: Tab przechodzi między kontrolkami, a Esc prawidłowo zamyka okno, również podczas korzystania z wyłącznika czasowego.

3. Dodano regulację głośności filmu podczas tworzenia audiodeskrypcji i edycji jej projektu, z automatycznym odsłuchem filmu i wybranego głosu przy takim samym automatycznym ściszaniu dźwięku filmu (ducking) jak w końcowym eksporcie.

4. Dodano wybór wysokości głosu w ustawieniach głosu audiodeskrypcji. Wybrana wysokość jest zapamiętywana i zapisywana w projektach.

---

Wersja 0.9.14 – 2026-10-12

Głosy Edge, audiobooki i audiodeskrypcja
1. Bardziej niezawodne głosy Edge. Sonarpad korzysta teraz z nowszego połączenia głosowego Microsoft Edge podczas czytania i tworzenia audiobooków. Jeśli jest niedostępne, może automatycznie spróbować poprzedniego połączenia. Wybrany głos pozostaje bez zmian.

2. Mniej przerw. Gdy Microsoft odrzuci żądanie lub połączenie zostanie zerwane, Sonarpad sam ponawia próbę i w razie potrzeby chwilę czeka. Nie kończy zadania po kilku nieudanych próbach, a użytkownik może zawsze wybrać Anuluj.

3. Bez urwanych zdań. Jeśli część dźwięku nie dotrze w całości, Sonarpad odrzuci ją i wygeneruje ponownie tylko ten fragment. Ukończone części pozostają zachowane. Audiobooki i audiodeskrypcje nadal obsługują do 8 równoczesnych żądań.

4. Czytelniejsza diagnostyka. W dzienniku widać, które połączenie Edge rzeczywiście dostarczyło dźwięk, dzięki czemu łatwiej znaleźć przyczynę problemu.

5. Przejrzystszy postęp. Podczas zapisywania i eksportowania audiodeskrypcji procent jest wpisywany do dziennika tylko wtedy, gdy się zmieni. Powtarzające się wpisy już go nie zaśmiecają, a pasek postępu działa normalnie.

---

Wersja 0.9.13 – 2026-10-11

Dźwięk i czytanie
1. W Opcje → Audio dodano globalny wyłącznik czasowy, domyślnie wyłączony, z wyborem od 10 do 120 minut co 10 minut, tak jak w wersji mobilnej. Działa zarówno podczas czytania dokumentów, jak i odtwarzania audio i wideo, w tym obsługiwanych strumieni. Po upływie ustawionego czasu zatrzymuje czytanie lub odtwarzanie za pomocą zwykłych poleceń zatrzymania. Można go skonfigurować wyłącznie w opcjach audio; do menu odtwarzania nie dodano nowych poleceń.

Dokumenty PDF
2. Poprawiono eksport PDF ze znakami diakrytycznymi i Unicode (np. ą, ć, è). Sonarpad osadza teraz w pliku PDF czcionkę Unicode TrueType zainstalowaną w systemie Windows, zapobiegając pojawianiu się błędnych znaków, takich jak „Ã¨”, po ponownym otwarciu. Układ, nagłówek i numery stron pozostają bez zmian.



Audiodeskrypcja AI – stabilność i odzyskiwanie
3. `generation_in_progress` jest teraz zwykłym stanem oczekiwania. Klient zachowuje ten sam klucz idempotencji i ponawia przejściowe błędy sieci lub serwera bez uruchamiania drugiego płatnego generowania.
4. Przy usuwaniu przesłanego pliku błąd `401 invalid_session` pozwala jednokrotnie odnowić sesję.
5. Anulowanie kończy proces Python bez mylącego błędu zamkniętego kanału. Istniejące punkty kontrolne i wznawianie audiodeskrypcji pozostają bez zmian.
6. FFmpeg korzysta z awaryjnego odzyskiwania tylko po powtarzających się błędach uszkodzonych pakietów audio; zwykłe pliki są obsługiwane bez zmian.

7. Zmieniono nazwę pamięci podręcznej modułu audiodeskrypcji na `audio_description_bridge_v9.exe`. Po aktualizacji Sonarpada moduł zostanie ponownie pobrany przy pierwszym użyciu, a starsze wersje pamięci podręcznej zostaną w miarę możliwości usunięte. Proces Gemini/Pyannote pozostaje bez zmian. Przed publikacją należy ponownie zbudować moduł Python i zastąpić plik `audio_description_bridge.exe` w wydaniu Sonarpad-Tools 0.7 na GitHubie.

Odtwarzacz, YouTube i transmisje
8. Naprawiono Przejdź do czasu (Ctrl+T) dla filmów YouTube odtwarzanych przez MPV. Dotychczasowe okno umożliwia teraz przewijanie przez MPV, a menu aktywuje przewijanie w obsługiwanych filmach internetowych. Ograniczenia telewizji na żywo i bezpośrednich strumieni BASS pozostają bez zmian.

9. Przejdź do czasu (Ctrl+T) i przewijanie działają teraz także w treściach na żądanie: RaiPlay, audiodeskrypcjach Rai i Sonarpad, La7 Play oraz YouTube. MPV rozpoznaje aktywny odtwarzacz także po zmianie adresu URL przez dostawcę. Kanały TV i transmisje na żywo nadal nie pozwalają na przewijanie. Proces tworzenia audiodeskrypcji pozostaje bez zmian.

10. Poprawiono Przejdź do czasu (Ctrl+T) dla lokalnych plików wideo AVI, MP4, MKV i innych odtwarzanych przez MPV. Sonarpad wiąże aktywny plik z właściwą kartą niezależnie od wielkości liter i ukośników w ścieżce Windows. BASS i odtwarzanie pozostają bez zmian; kanały TV i transmisje na żywo są nadal wyłączone.

11. Ulepszono awaryjne odzyskiwanie dźwięku FFmpeg przy audiodeskrypcji uszkodzonych filmów. Zliczane są też błędne pakiety przeplatane poprawnymi, aby przerwać zapętlone dekodowanie. Dopiero wtedy odzyskiwanie korzysta z bibliotek FFmpeg już dołączonych do Sonarpad (avformat, avcodec i swresample), z ograniczonym pomijaniem krótkich uszkodzonych fragmentów. Niepełne WAV są odrzucane; zewnętrzny ffmpeg.exe nie jest potrzebny. Zwykły proces Gemini/Pyannote pozostaje bez zmian.

Odczyt PDF i japoński OCR
12. Ulepszono import podręczników japońsko-angielskich. Skanowane pliki PDF korzystają z istniejącego OCR systemu Windows, a przy zainstalowanej obsłudze japońskiego (ja-JP) rozpoznawane są też hiragana, katakana i kanji. Wyniki są łączone według położenia na stronie, z zachowaniem wierszy i wyraźnych kolumn. W PDF z japońskim tekstem Unicode zachowano podziały wierszy i oznaczenia stron. Bez chmury i zewnętrznych programów.

13. Instalacja japońskiego OCR jest teraz opcjonalna: przy otwieraniu skanowanych PDF nie pojawia się już pytanie. W razie potrzeby można użyć Narzędzia > Czytanie i treść. Przed instalacją oficjalnego składnika Windows wymagane jest potwierdzenie. Dotychczasowy OCR i audiodeskrypcje pozostają bez zmian.

15. Opcjonalna instalacja japońskiego OCR wyświetla teraz dostępne okno postępu w Sonarpad. Procenty są pokazywane tylko wtedy, gdy podaje je Windows, bez sztucznego postępu podczas oczekiwania. Po zakończeniu podawany jest wynik i ewentualna konieczność restartu. Przy zwykłym otwieraniu PDF nie ma komunikatów o instalacji. Okno ma teraz przycisk Anuluj i korzysta z instalacji Windows PowerShell.

16. Podczas ponownego eksportu MP3 z projektu audiodeskrypcji pojawia się teraz osobne, dostępne okno postępu z przyciskiem Anuluj. NVDA i JAWS nie przechodzą już przez wyłączone elementy edycji projektu.

Wersja 0.9.12 – 2026-10-02

Nagrywanie podcastów
1. Dodano konserwatywny, adaptacyjny mechanizm przeciwko jitterowi podczas nagrywania mikrofonu. Na normalnych systemach Sonarpad pozostawia dotychczasową synchronizację bez zmian; tylko gdy sesja wykazuje trwały mikro-jitter znaczników czasu WASAPI mniejszy niż około 1 ms, program przestaje rozciągać lub ściskać każdą drobną różnicę pakietu i zachowuje ciągłość pakietów mikrofonu. Większe odchylenia, rzeczywiste przerwy WASAPI i błędy znaczników czasu nadal korzystają z istniejącej korekty. Diagnostyka pokazuje teraz, czy mechanizm został aktywowany i ile małych odchyleń zignorowano.

Audiodeskrypcja z AI
1. Dodano konserwatywny fallback dla poprawnych nagrań, w których strumień wideo zaczyna się od małego, powtarzającego się przesunięcia czasowego mogącego powodować błąd „invalid Gemini chunk timeline”. Sonarpad nadal najpierw próbuje normalnej osi czasu i istniejącego mechanizmu korekcji driftu; dopiero gdy oba zawiodą, a fragmenty mają mały, spójny i powtarzający się start-time, normalizuje ten narzut tylko w dotkniętych fragmentach. Niespójne lub duże przesunięcia są nadal odrzucane, więc filmy, które już działają, przechodzą przez niezmienioną normalną pipeline. Diagnostyka pokazuje teraz także czas trwania i start-time fragmentów, gdy oś czasu nadal jest nieprawidłowa.

2. Naprawiono kolejny przypadek `invalid Gemini chunk timeline` występujący w niektórych nagraniach TV/transmisji na żywo. Gdy FFmpeg tworzy dokładnie oczekiwaną liczbę fragmentów analizy, ale niewielka część kontenerów zgłasza nieprawdopodobne czasy trwania, Sonarpad zachowuje rzeczywiste czasy normalnych fragmentów, zastępuje tylko wyraźne wartości odstające metadanych znanym harmonogramem segmentacji i stosuje najwyżej 6% końcowe wyrównanie. Ten fallback uruchamia się dopiero po niepowodzeniu istniejących ścieżek osi czasu; zwykłe filmy pozostają bez zmian, a nagrania z rozległymi lub niespójnymi błędami czasu nadal są odrzucane.

Odtwarzacz, YouTube i streaming
1. Naprawiono izolację fokusu podczas odtwarzania multimediów. Gdy aktywna jest karta odtwarzacza BASS lub zarządzanego MPV, Tab/Shift+Tab nie mogą już przechodzić do ukrytych kontrolek edytora lub panelu głosów, a skróty odtwarzacza, takie jak Spacja, pozostają przypisane do odtwarzania zamiast uruchamiać niezwiązane, wyłączone kontrolki, takie jak Streaming. Opóźnione żądania przywrócenia fokusu do edytora są również ignorowane, gdy bieżąca karta jest odtwarzaczem, bez zmiany normalnych kart edytora ani okien modalnych.

2. Naprawiono powrót do YouTube/MPV po podglądzie audiodeskrypcji AI. Po zamknięciu podglądu, jeśli bieżąca karta nadal reprezentuje ten sam film YouTube, Sonarpad wykonuje jeden opóźniony test odzyskiwania i ponownie uruchamia MPV tylko wtedy, gdy ani MPV, ani BASS nie są już aktywne. Usuwa to tymczasowy stan „karta odtwarzacza bez odtwarzacza”, unikając zduplikowanych procesów i pętli restartu.

3. Ulepszono bezpośrednie linki YouTube wklejane do „Odtwórz multimedia ze strumienia”. Jeśli tytuł nie jest już znany z wyszukiwania YouTube, Sonarpad pobiera teraz prawdziwy tytuł filmu za pomocą yt-dlp i używa go w odtwarzaczu oraz na karcie, zamiast pozostawiać adres `watch?v=...`, gdy tylko jest to możliwe.

4. Naprawiono nazwy plików przy pobieraniu z bezpośredniego odtwarzania YouTube/streamingu. Przed Zapisz jako Sonarpad ponownie próbuje pobrać brakujący tytuł YouTube i zwykle proponuje prawdziwy tytuł filmu. Jeśli tytułu nadal nie można uzyskać, YouTube używa teraz `youtube_<video-id>` zamiast ogólnego `stream_media`; `stream_media` pozostaje tylko jako fallback dla strumieni innych niż YouTube.

5. Naprawiono nieskończoną pętlę klawisza Esc dla bezpośrednich linków YouTube zawierających parametry Mix/listy odtwarzania. Jeśli yt-dlp przechodzi z takiego adresu URL do pojedynczego filmu bez otwierania rzeczywistego poziomu kolekcji lub wyszukiwania, zatrzymanie odtwarzania wraca teraz do edytora zamiast ponownie otwierać ten sam strumień. Rzeczywiste poziomy wyszukiwania, playlist i zagnieżdżonych kolekcji są nadal przywracane jak wcześniej.

6. Naprawiono bezpośrednie linki do filmów YouTube zawierające również parametry Mix/listy odtwarzania. Gdy wklejony adres wyraźnie zawiera `watch?v=<video-id>`, Sonarpad nadaje teraz pierwszeństwo temu identyfikatorowi filmu przed dodatkowymi parametrami `list=` i `index=`, dzięki czemu identyfikator bazowy YouTube Mix nie może już zastąpić żądanego filmu. Prawdziwe adresy `/playlist?list=...` nadal otwierają się jako kolekcje.


Wersja 0.9.11 – 2026-09-22

Zapisywanie plików
1. Poprawiono Zapisz jako: gdy dokument otwarty wcześniej z dysku jest zapisywany pod nową nazwą, okno zapisu otwiera się teraz w tym samym folderze co plik oryginalny, zamiast w skonfigurowanym folderze domyślnym lub w OneDrive. Nowe dokumenty nadal korzystają ze skonfigurowanego folderu zapisu.

Głosy Google
1. Dodano bezpieczny mechanizm awaryjny przy uruchamianiu głosów Google: jeśli Chrome zamknie się, zanim środowisko Google TTS będzie gotowe, Sonarpad automatycznie ponowi próbę z użyciem Microsoft Edge, jeśli jest dostępny. Na komputerach, na których głosy Google już działają, dotychczasowa ścieżka z Chrome pozostaje bez zmian.

2. Ulepszono diagnostykę rzadkich błędów uruchamiania przeglądarki używanej przez głosy Google: stdout i stderr Chrome lub Edge są zapisywane w diagnostyce Sonarpad tylko wtedy, gdy przeglądarka zamknie się przed gotowością środowiska Google TTS. Pomyślne uruchomienia nie dodają wyjścia przeglądarki do diagnostyki.

Wersja 0.9.10 – 2026-09-16

Audiodeskrypcje
1. Ulepszono audiodeskrypcje, zastępując znak `_` (podkreślenie) spacją, aby synteza mowy nie odczytywała tego znaku w audiodeskrypcjach.

Wersja 0.9.9 – 2026-09-15

Audiodeskrypcja AI
1. Dodano odizolowany mechanizm awaryjny dla filmów źródłowych bez ścieżki audio, bez zmiany już działającego potoku. Sonarpad nadal najpierw wykonuje zwykły eksport; tylko gdy FFmpeg zgłosi brak strumienia audio, a Sonarpad potwierdzi, że źródło rzeczywiście nie zawiera żadnej ścieżki audio, tworzona jest cicha ścieżka o tej samej długości i na nią miksowane są wygenerowane opisy. Przy eksporcie na oryginalny film ponownie używany jest istniejący mechanizm multipleksowania wideo+audio. Filmy zawierające audio nadal przechodzą dokładnie zwykłą ścieżką.

2. Rozszerzono ściśle odizolowany tryb awaryjny dla przypadku braku użytecznych opisów, bez zmiany normalnego potoku audiodeskrypcji. Sonarpad nadal najpierw uruchamia istniejącą analizę; dopiero gdy kończy się ona bez użytecznych opisów, proponuje drugi przebieg w trybie Krótkim, korzystający z tego samego potoku i zachowujący wszystkie ograniczenia ciszy oraz zakaz nakładania na dialogi. Jeśli również ten drugi przebieg nie zdoła umieścić opisu, Sonarpad prosi teraz o wyraźną zgodę na ostatni tryb awaryjny. Dopiero po wybraniu Tak ponownie wykorzystuje krótkie opisy wygenerowane już przez Gemini i zapisane w punkcie kontrolnym drugiego przebiegu, miksując je w ich czasach wizualnych z duckingiem i zezwalając na krótkie nakładanie na dialogi. Pyannote, most Gemini, normalne reguły wyrównania, planowanie TTS i pierwsze dwa przebiegi analizy pozostają niezmienione. Po odmowie lub przy braku opisów do ponownego użycia Sonarpad kończy operację poprawnie z lokalizowanym komunikatem.

3. Udoskonalono odizolowany tryb awaryjny na wypadek braku użytecznych opisów, bez zmiany normalnego procesu audiodeskrypcji. Jeśli użytkownik od początku wybrał tryb Krótki i analiza kończy się bez użytecznych opisów, Sonarpad pomija teraz zbędną drugą analizę Gemini i, gdy istnieją wygenerowane opisy możliwe do ponownego użycia, od razu proponuje końcowy fallback z nakładaniem na dialog. Jeśli początkowy poziom to Standardowy lub Szczegółowy, próba w trybie Krótkim pozostaje nawet przy bardzo krótkich pauzach: służy wtedy również do wygenerowania krótszego opisu dla ewentualnego końcowego fallbacku, ograniczając czas, przez jaki narracja nakłada się na dialog. Pyannote, most Gemini oraz normalne reguły ciszy i wyrównania pozostają bez zmian.

Nagrywanie podcastów
1. Dodano konserwatywny mechanizm awaryjny dla błędnych pozycji urządzenia zgłaszanych przez niektóre sterowniki mikrofonów WASAPI, bez zmiany nagrywania na systemach, na których już działa ono poprawnie. Mechanizm uruchamia się wyłącznie po trwałych rozbieżnościach: 24 kolejnych lub co najmniej 80% w 64 poprawnych pakietach. Prawdziwe flagi WASAPI `DATA_DISCONTINUITY` i błędy znaczników czasu nadal mają pierwszeństwo, a przechwytywanie dźwięku systemowego pozostaje bez zmian.

YouTube i streaming
1. Naprawiono nieudane pobieranie z YouTube uruchamiane z menu kontekstowego wyników. Znane błędy yt-dlp dotyczące filmów tylko dla członków kanału są teraz zamieniane na zlokalizowany komunikat Sonarpad zamiast wyświetlania surowego angielskiego tekstu. Po zamknięciu błędu Sonarpad przywraca fokus dopiero po rzeczywistym zakończeniu natywnej pętli menu kontekstowego/modalnego, niezawodnie wracając do listy wyników z aktywną klawiaturą. Normalna ścieżka udanych pobrań pozostaje bez zmian.

2. Filtr zapobiegawczy został zrównany z SonarTube na urządzeniach mobilnych: w wynikach wyszukiwania oraz podczas przeglądania kanałów/list odtwarzania ukrywane są filmy, dla których YouTube/yt-dlp nie zwraca danych o liczbie wyświetleń. Kanały i playlisty pozostają widoczne, a prawdziwe filmy z 0 wyświetleń są zachowywane. Zlokalizowana obsługa błędu treści tylko dla członków pozostaje drugim zabezpieczeniem. Pobieranie wielu elementów playlisty pozostaje bez zmian.

Wersja 0.9.8 – 2026-09-12

Audiodeskrypcja AI
1. Dodano ostrożny mechanizm odzyskiwania eksportu wielokanałowego bez zmiany pipeline dla plików, które już działają. Sonarpad nadal najpierw używa oryginalnego układu kanałów i tylko w razie potrzeby uzupełnia niepełną ostatnią ramkę PCM. Jeśli mimo to pośredni wielokanałowy WAV nie może zostać zakończony, ponieważ liczba próbek nie jest wielokrotnością liczby kanałów, Sonarpad automatycznie ponawia tylko ten eksport w stereo. Poprawnie działające eksporty mono, stereo i wielokanałowe pozostają bez zmian.

Ciemny motyw i dostępność
1. Naprawiono problem, przez który ciemny motyw zakłócał natywne okna dialogowe Windows i komunikaty potwierdzenia. Sonarpad nie stosuje już własnego subclassingu ciemnego motywu do systemowych drzew dialogów `#32770`, dzięki czemu okna Otwórz/Zapisz, eksport diagnostyki i MessageBox pozostają obsługiwane przez Windows i prawidłowo otrzymują fokus klawiatury/NVDA. Naprawiono również czas życia domyślnego rozszerzenia ZIP w oknie zapisu diagnostyki.

Wersja 0.9.7 – 2026-09-11

Audiodeskrypcja AI
1. Dodano opcjonalną możliwość tworzenia audiodeskrypcji w oryginalnym pliku wideo. Po jej włączeniu Sonarpad preferuje teraz MP4: kopiuje oryginalny strumień wideo bez ponownego kodowania i dodaje zmiksowaną ścieżkę audiodeskrypcji. Jeśli podczas tworzenia MP4 FFmpeg zgłosi niezgodność kontenera lub zapisu pakietów, Sonarpad automatycznie ponawia ten sam eksport jako MKV, nadal bez ponownego kodowania wideo. MKV można też wybrać bezpośrednio. W tym trybie rozszerzone pauzy są ignorowane, aby zachować synchronizację dźwięku i obrazu.

2. Ulepszono ponowną analizę segmentów w zapisanych projektach audiodeskrypcji. Okno korzysta teraz z dostępu do AI skonfigurowanego wcześniej w głównym oknie Tworzenie audiodeskrypcji, więc nie powiela klucza API, salda Sonarpad AI ani wyboru modelu. Ponownie analizowany segment zachowuje teraz całą grupę opisów projektu należących do tego fragmentu analizy zamiast tylko pierwszego lub najbliższego opisu; wszystkie opisy w grupie są oznaczane jako ponownie przeanalizowane, a „Zastosuj segment i ponownie wyeksportuj MP3” stosuje całą grupę jednocześnie. Podglądy rozszerzonych pauz są teraz syntetyzowane bezpośrednio zamiast wyszukiwania pozycji w wyeksportowanym MP3, co zapobiega rozpoczynaniu podglądu od dźwięku filmu lub ucinaniu opisu.

3. Rozszerzono ostrożny mechanizm awaryjny multimediów Gemini bez zmiany już działającej ścieżki. HTTP 400 `INVALID_ARGUMENT` nadal uruchamia mniejsze fragmenty MKV (około 15 MB), a następnie zgodne fragmenty MP4. Jeśli Gemini przyjmie wysłany fragment, ale jego przetwarzanie zakończy się stanem `FAILED`, Sonarpad ponownie wysyła dokładnie ten sam fragment jeden raz i dopiero potem przechodzi do MP4; ponowienia dla serwerowego Code 13 są ograniczone do trzech, aby uniknąć nieskończonego oczekiwania. Błędy sieci, limitu, uwierzytelniania i syntezy nie uruchamiają tej ścieżki.

4. Poprawiono zapisywanie danych dostępu AI podczas przełączania trybu. Osobisty klucz API Gemini i kod dostępu Sonarpad AI są teraz zapisywane niezależnie: przełączanie między osobistym kluczem API a Sonarpad AI nie usuwa już nieaktywnego poświadczenia. Klucz Gemini jest także zapisywany po opuszczeniu jego pola.

5. Dodano prawdziwy przycisk Anuluj dla „Ponownie przeanalizuj segment” oraz „Zastosuj segment i ponownie wyeksportuj MP3”. Pasek postępu pozostaje aktywny, a Anuluj przerywa teraz przygotowanie segmentu przez FFmpeg, proces roboczy AI, weryfikację TTS i końcowy eksport, gdy tylko bieżący etap może zostać bezpiecznie zatrzymany. Zastosowanie ponownie przeanalizowanego segmentu jest teraz transakcyjne: istniejący projekt i plik wynikowy są zastępowane dopiero po pomyślnym ponownym eksporcie; po anulowaniu poprzednie pliki pozostają bez zmian, a propozycja ponownej analizy jest nadal dostępna do kolejnej próby.

6. Naprawiono ponowną analizę segmentów dla opisów znajdujących się poza pierwszym fragmentem Gemini. Izolowany fragment jest teraz wysyłany do istniejącego workera z lokalną osią czasu zaczynającą się od 0, a następnie mapowany z powrotem na bezwzględną pozycję w projekcie, co zapobiega błędowi `Invalid prepared chunk timeline at chunk 1` bez zmiany standardowego potoku audiodeskrypcji.

7. Ponowna analiza segmentów w zapisanych projektach korzysta teraz z tych samych kontroli bezpieczeństwa co pełne tworzenie audiodeskrypcji. Wybrany fragment przechodzi tę samą ekstrakcję dźwięku mono 16 kHz i analizę dialogów/ciszy Pyannote, te same reguły czasowe i mechanizmy awaryjne Gemini, tę samą rzeczywistą syntezę TTS głosem projektu oraz ten sam końcowy harmonogram bezpiecznego umieszczania i wydłużonych pauz. Przy zastosowaniu segmentu Sonarpad zachowuje nowe, zweryfikowane czasy bezwzględne i odświeża ochronę Pyannote dla tego fragmentu; usunięto wcześniejsze specjalne obejście podglądu dla zbyt długiego tekstu.

8. Poprawiono strukturalną wymianę segmentu po pełnej ponownej analizie. Sonarpad nie wymaga już, aby nowo zweryfikowany segment zawierał dokładnie tyle samo opisów co zapisany projekt: stare opisy danego fragmentu są zastępowane całym bezpiecznym wynikiem pełnego potoku, więc segment z 10 opisami może poprawnie zmienić się w 9 (lub 11). Edytor projektu od razu pokazuje nową liczbę i czasy do odsłuchu, a zapisany projekt i plik multimedialny pozostają bez zmian do pomyślnego zakończenia zastosowania segmentu i ponownego eksportu MP3.

9. Przebudowano ponowną analizę segmentu tak, aby wybrany fizyczny fragment był traktowany jak prawdziwy, samodzielny mini-film. Sonarpad przekazuje teraz ten mini-film bezpośrednio do dokładnie tej samej funkcji `create_audio_description`, której używa zwykłe pełne tworzenie, dzięki czemu obraz i ścieżka dźwiękowa mają tę samą lokalną oś czasu, a standardowe kontrole Pyannote, Gemini, rzeczywistego TTS, harmonogramowania i bezpieczeństwa działają bez osobnej implementacji ponownej analizy. Dopiero po zakończeniu normalnego procesu wynikowe czasy lokalne są przesuwane z powrotem na pierwotną pozycję w filmie.

Edycja tekstu
1. Ulepszono funkcję „Połącz zawinięte wiersze” w Edycja > Tekst. Bez zaznaczenia przetwarza cały dokument, a z zaznaczeniem tylko wybrane wiersze. Teraz odtwarza pełne akapity, łącząc kolejne wiersze także wtedy, gdy zdanie kończy się znakiem interpunkcyjnym; puste wiersze pozostają separatorami akapitów, a listy numerowane i punktowane są zachowywane.

Wersja 0.9.6 – 2026-09-09

1. Naprawiono zawieszanie się niektórych głosów SAPI4 przy włączonym śledzeniu kursora. Mostek czeka teraz na rzeczywiste zakończenie syntezy, zachowując śledzenie kursora.

2. Poprawiono synchronizację mikrofonu i dźwięku systemowego oraz usunięto trzaski powodowane zaokrąglaniem znaczników czasu podczas nagrywania podcastów. Poprawki dotyczą także oddzielnego zapisywania źródeł.

3. Synteza audiodeskrypcji SAPI5 działa teraz w osobnych procesach. Po błędzie jest ponawiana z mniejszą równoległością, zachowuje udane opisy i zapamiętuje działający limit dla głosu.

Wersja 0.9.5 – 2026-09-07

Audiodeskrypcja z AI
1. Zwiększono odporność na sytuację, gdy Gemini tymczasowo zwraca `MALFORMED_RESPONSE` bez użytecznej treści. Sonarpad ponawia teraz dokładnie ten sam fragment do trzech razy, z krótką przerwą między próbami, zamiast natychmiast przerywać całą audiodeskrypcję. Zwykłe odpowiedzi Gemini, blokady bezpieczeństwa, błędy limitu tokenów oraz dotychczasowe działanie punktów kontrolnych pozostają bez zmian.

2. Naprawiono kolejny rzadki przypadek błędu `invalid Gemini chunk timeline` w niektórych filmach, gdy fragmenty przygotowane przez FFmpeg zgłaszają niewielkie skumulowane odchylenie czasu trwania. Sonarpad pozostawia dotychczasową ścieżkę bez zmian, gdy oś czasu jest prawidłowa, i stosuje ostrożne wyrównanie tylko wtedy, gdy normalna oś czasu zakończyłaby się błędem, a łączna różnica jest mała; duże lub podejrzane rozbieżności nadal powodują błąd.

3. Dodano opcjonalną usługę Sonarpad AI do audiodeskrypcji z AI. Użytkownicy mogą nadal korzystać z własnego klucza API Gemini albo wybrać usługę Sonarpad i wpisać osobisty kod Sonarpad. Kod jest chroniony przez Windows DPAPI. W trybie usługi przygotowane fragmenty wideo są wysyłane bezpośrednio z komputera użytkownika do Google przez tymczasowy adres URL przesyłania Google; sonarpad.com nie otrzymuje ani nie przechowuje danych wideo. Backend jedynie autoryzuje dostęp, wymusza model Gemini/poziom Standard i limity użycia, rozlicza wykorzystanie oraz zwraca odpowiedź Gemini.

4. Ulepszono edycję zapisanych projektów audiodeskrypcji. Można teraz zmieniać kilka opisów po kolei bez konieczności natychmiastowego stosowania każdej zmiany. Zmiany pozostają w pamięci; po naciśnięciu „Zastosuj tekst” Sonarpad sprawdza każdy zmodyfikowany opis względem zapisanego zakresu czasu, a następnie zapisuje wszystkie prawidłowe zmiany razem. Jeśli opis nie mieści się w swoim zakresie, fokus wraca do niego bez utraty pozostałych oczekujących zmian.

5. Dodano „Dostosuj głos” bezpośrednio przed „Utwórz audiodeskrypcję”. Nowe okno pozwala wybrać silnik, głos, szybkość i głośność oraz zawiera „Testuj głos”. Po naciśnięciu OK fokus wraca dokładnie do „Dostosuj głos”, a wybrane wartości są używane podczas tworzenia audiodeskrypcji. Jeśli okno nie zostanie użyte, synteza działa dokładnie tak jak wcześniej.


6. Rozszerzono sterowanie głosem w zapisanych projektach audiodeskrypcji. W oknie edycji projektu oprócz silnika i głosu dostępne są teraz także szybkość, głośność oraz „Testuj głos”. Po zastosowaniu ustawień głosu Sonarpad ponownie sprawdza wszystkie istniejące opisy z nowymi parametrami syntezy i przebudowuje plik MP3 tylko wtedy, gdy wszystkie nadal mieszczą się w zapisanych przedziałach czasowych. Przedziały bez dialogów, czasy Visual Evidence, opisy Gemini i analiza czasowa projektu są ponownie wykorzystywane bez ponownego uruchamiania analizy AI.

Wersja 0.9.4 – 2026-09-04

Audiodeskrypcja z AI
1. Naprawiono problem z filmami Matroska/WebM zawierającymi nietypowo wysoki wewnętrzny znacznik czasu rozpoczęcia, który mógł zatrzymać generowanie audiodeskrypcji z błędem „invalid Gemini chunk timeline”. Sonarpad normalizuje teraz czas trwania pliku źródłowego i fragmentów Gemini tylko po wykryciu tego nietypowego układu znaczników czasu, pozostawiając zwykłe filmy oraz dotychczas działające zachowanie audiodeskrypcji bez zmian.
2. Ulepszono ducking audiodeskrypcji, aby miks brzmiał bardziej naturalnie. Oryginalny dźwięk jest teraz płynnie ściszany jeszcze przed rozpoczęciem głosu i stopniowo wraca do normalnego poziomu po zakończeniu opisu; przy opisach znajdujących się bardzo blisko siebie poziom tła pozostaje stabilny, bez ciągłego ściszania i podgłaśniania.
3. Naprawiono problem, który mógł powodować błąd końcowego eksportu audiodeskrypcji w przypadku niektórych plików AVI i innych źródeł z dźwiękiem 5.1/wielokanałowym, gdy dekodowanie kończyło się niepełną przeplataną ramką audio. Sonarpad bezpiecznie uzupełnia teraz wyłącznie tę ostatnią częściową ramkę dokładnie taką liczbą próbek ciszy, jaka jest konieczna; kompletne ramki oraz zwykłe pliki mono, stereo i wielokanałowe pozostają bez zmian.


Wersja 0.9.3 – 2026-09-03

Głosy SAPI5
1. Naprawiono problem, przez który niektóre lokalne głosy SAPI5 mogły nie mówić przy włączonym przesuwaniu kursora, podczas czytania wieloma głosami lub tworzenia audiobooków/MP3. Sonarpad używa teraz ścieżki syntezy SAPI5 do pliku, która działa niezawodnie w Windows i nadal pozwala anulować syntezę, a zwykłe odtwarzanie bezpośrednie pozostaje bez zmian.
2. Poprawiono pozycję kursora podczas wielogłosowego czytania dialogów. Znaczniki głosu automatycznie wstawiane przez Sonarpad dla dialogów są teraz traktowane wyłącznie jako metadane odtwarzania, a nie jako znaki w edytorze, dzięki czemu po F4 lub F6 kursor nie przeskakuje przed rzeczywisty tekst. Czytanie jednym głosem oraz jawne znaczniki <voice> w dokumentach pozostają bez zmian.

Audiodeskrypcja z AI
1. Dodano pole wyboru „Pokaż klucz API” bezpośrednio po polu klucza API Gemini. Domyślnie jest wyłączone; po włączeniu tymczasowo pokazuje cały klucz, aby można było sprawdzić, czy został wklejony w całości. Po ponownym otwarciu okna klucz jest znów ukryty.

Podcasty i Wikipedia
1. Po zapisaniu nagrania podcastu Sonarpad pyta teraz, czy otworzyć folder zawierający zapisany plik, tak jak po zapisywaniu multimediów z YouTube/streamingu.
2. Gdy kolejny artykuł z Wikipedii jest importowany do edytora zawierającego już tekst, nowy artykuł jest teraz dodawany na końcu zamiast na początku. Kursor zostaje ustawiony na początku nowo zaimportowanego artykułu.


Wersja 0.9.2 – 2026-09-02

Audiodeskrypcja AI
1. Naprawiono problem, który mógł powodować błąd audiodeskrypcji AI podczas końcowego eksportu do MP3 w filmach z dźwiękiem wielokanałowym, na przykład 5.1. Sonarpad automatycznie miksuje teraz dźwięk wielokanałowy do stereo tylko wtedy, gdy jest to wymagane do kodowania MP3, bez zmiany eksportu mono lub stereo.
2. Przy uruchamianiu audiodeskrypcji AI dla filmu zawierającego wiele ścieżek audio Sonarpad pyta teraz przed rozpoczęciem przetwarzania, której ścieżki użyć. Dostępne pole kombi można zmieniać strzałkami; OK uruchamia audiodeskrypcję z wybraną ścieżką, a Anuluj zamyka okno audiodeskrypcji i przywraca fokus do edytora Sonarpad.

YouTube i strumieniowanie
1. Naprawiono problem, przez który uruchomienie audiodeskrypcji AI dla filmu znajdującego się na stronie 2 lub dalszej playlisty albo kanału YouTube mogło ponownie otworzyć okno wyboru YouTube i odebrać fokus oknu audiodeskrypcji. Sonarpad zamyka teraz selektor prawidłowo, bez powrotu do poprzednich stron.
Wersja 0.9.1 – 2026-09-01

Pobieranie z YouTube
• Naprawiono problem, przez który okna postępu pobierania z YouTube/streamingu mogły wielokrotnie wracać na pierwszy plan po przełączeniu do innej aplikacji za pomocą Alt+Tab. Pobieranie działa teraz w tle bez przejmowania fokusu.
• Ulepszono dostępność postępu pobierania. Po powrocie do okna postępu czytniki ekranu mogą odczytać bieżący stan i procent. W przypadku playlist Sonarpad podaje także numer bieżącego elementu, łączną liczbę elementów i tytuł.
• Naprawiono fałszywe zgłoszenia zawieszenia przez watchdog podczas długich pobrań i konwersji, gdy okno postępu nadal odpowiadało.
• Do pobierania playlist dodano pole kombi Format. Z listy filmów można nacisnąć Tab i wybrać MP4, MP3, M4A, OPUS, OGG, WAV lub FLAC przed rozpoczęciem pobierania wielu elementów.
• Przeorganizowano zapisywanie multimediów strumieniowych. Format i jakość są teraz wybierane podczas zapisywania, a nie w początkowym oknie wyszukiwania strumienia. „Zapisz multimedia” otwiera jedno okno Formatu i Jakości, a pobieranie playlist udostępnia oba pola kombi.

Audiodeskrypcja z AI
• Naprawiono problem, który mógł uniemożliwiać uruchomienie audiodeskrypcji z AI dla niektórych filmów MKV. Sonarpad lepiej obsługuje teraz filmy z nieregularnymi lub brakującymi znacznikami czasu.

Wersja 0.9.0 – 2026-08-31

Audiodeskrypcja z AI — nowa główna funkcja
• W Narzędzia > Multimedia dodano „Utwórz audiodeskrypcję z AI”. Sonarpad analizuje dźwięk, wyszukuje miejsca bez dialogów, generuje opisy za pomocą Gemini i używa dostępnych już silników mowy, nie mówiąc ponad dialogami.
• Ulepszono synchronizację między tym, co dzieje się w filmie, a opisami oraz dodano automatyczne sprawdzanie czasów generowanych przez Gemini.
• „Włącz rozszerzone pauzy” jest domyślnie wyłączone. Opcję można włączyć w materiałach z dużą liczbą dialogów lub niewielką ilością wolnego miejsca, aby umożliwić wstawianie dłuższych opisów.
• Sonarpad może próbować rozpoznawać postacie i używać ich imion. Katalogi postaci można zachowywać między odcinkami serialu, aby poprawić ciągłość.
• Projekt można zapisać, później poprawić opisy i ponownie wyeksportować bez ponownego generowania wszystkiego przez Gemini.
• Jeśli proces zostanie przerwany, Sonarpad zachowuje postęp i pozwala kontynuować audiodeskrypcję. Po wyczerpaniu limitu Gemini można poczekać, zmienić model lub przerwać bez utraty ukończonej pracy.
• Okno pozwala wybrać język, poziom szczegółowości, model Gemini, silnik mowy i głos oraz zapamiętuje używane ustawienia.
• Moduł jest dostępny we wszystkich 17 językach Sonarpada. Podczas generowania interfejs pokazuje tylko postęp, bieżący stan i Anuluj; po zakończeniu MP3 można otworzyć bezpośrednio w wewnętrznym odtwarzaczu.

E-booki i dokumenty
• Dodano import Kindle bez DRM w formatach MOBI, AZW i AZW3, z tekstem i rozdziałami dostępnymi w edytorze i indeksie.
• Dodano obsługę DAISY 2.02 i DAISY 3. Audiobooki DAISY korzystają z wewnętrznego odtwarzacza Sonarpada i respektują nawigację oraz granice rozdziałów.
• Kindle i DAISY są importowane bez nadpisywania oryginalnego pliku; Kindle chronione DRM są wyraźnie odrzucane.
• Poprawiono „Zapisz jako” dla EPUB: po wybraniu TXT lub innego formatu używane jest właściwe rozszerzenie, a oryginalny EPUB pozostaje powiązany z otwartym dokumentem.

RSS i artykuły
• Dodano wielokrotny wybór artykułów RSS, aby usuwać kilka artykułów w jednej operacji.
• RSS obsługuje teraz prawdziwe foldery zachowywane podczas importu i eksportu OPML, w tym puste foldery.
• Kanały można porządkować wewnątrz bieżącego folderu poleceniami Przenieś w górę, Przenieś w dół, Przenieś na początek, Przenieś na koniec i Przenieś na pozycję.

Dostępność, przewodniki i interfejs
• Przewodniki Sonarpada zostały uporządkowane i wyposażone w spis treści oraz pełny przewodnik po audiodeskrypcji z AI.
• Naprawiono problem niemieckiego tłumaczenia, który mógł uniemożliwiać wyświetlanie okien Otwórz, Zapisz jako i innych okien wyboru plików.

Głosy i języki
• Katalog głosów Google TTS do pobrania został rozszerzony ze 104 do 156 pakietów i z 53 do 81 wariantów językowych.
• Dodano nowe pakiety Google TTS oraz zlokalizowane nazwy kolejnych języków w całym interfejsie.

Wersja 0.8.4 – 2026-07-24

Edycja dokumentów EPUB
• Sonarpad potrafi teraz nie tylko otwierać dokumenty EPUB, lecz także je edytować i ponownie zapisywać w formacie EPUB z zachowaniem oryginalnego formatowania, spisu treści, przypisów, obrazów, arkuszy stylów, metadanych i odsyłaczy wewnętrznych.
• Format EPUB jest dostępny w oknie „Zapisz jako” dla dokumentów otwartych z pliku EPUB. Podczas zapisu aktualizowany jest wyłącznie zmieniony tekst, a struktura książki pozostaje nienaruszona.

Niezawodność audiobooków
• Naprawiono sporadyczny problem, przez który po pięciu nieudanych próbach Google TTS jednostka syntezy była po cichu pomijana, a w gotowym audiobooku mogło brakować fragmentu tekstu.
• Jednostki Google są teraz ponawiane aż do powodzenia lub anulowania przez użytkownika. Uruchamianie procesów jest rozłożone w czasie, aby ograniczyć tymczasowe konflikty z Chrome i plikami; Sonarpad przerywa też tworzenie zamiast zapisywać audiobook z brakującym segmentem.
• Audiobooki Edge ponawiają teraz bez stałego limitu tymczasowe błędy sieci, WebSocket, przekroczenia czasu, ograniczenia usługi i nieprawidłowego dźwięku, aż do powodzenia lub anulowania przez użytkownika, również przy głosach mieszanych i podziale według czasu. SAPI4 i SAPI5 zachowują adaptacyjne, ograniczone próby; jeśli segment nadal się nie powiedzie, Sonarpad przerywa proces bez zapisywania niekompletnego audiobooka.

Nawigacja w bibliotekach cyfrowych
• Wyniki LibriVox, Internet Archive i Project Gutenberg korzystają teraz z nawigacji stronami, tak jak YouTube: „Przejdź do poprzednich wyników” znajduje się na początku listy, a „Przejdź do następnych wyników” na końcu.
• Poprawiono przełączanie fokusu w LibriVox: po otwarciu książki lub rozdziału fokus NVDA nie jest już przenoszony do głównego edytora przed otwarciem następnej listy lub odtwarzacza.
• Dodano ochronę fokusu podczas wyszukiwania i wczytywania książek LibriVox: zlokalizowane okno ładowania pozostaje na pierwszym planie przez cały czas wykonywania żądania, dzięki czemu fokus NVDA nie przechodzi do Wiersza polecenia, Windows Terminal ani innej aplikacji.

Pobieranie playlist YouTube
• Do playlist YouTube dodano dostępne polecenie wielokrotnego wyboru, które pozwala wskazać filmy do pobrania bez zmiany dotychczasowego polecenia „Zapisz multimedia” dla aktualnie odtwarzanego elementu.
• Wybrane elementy są pobierane kolejno w formacie i jakości wybranych podczas otwierania playlisty, otrzymują numerowane nazwy zachowujące pierwotną kolejność i są zapisywane w osobnym folderze wewnątrz skonfigurowanego folderu Multimedia.
• Okno zawiera polecenia „Zaznacz wszystko” i „Odznacz wszystko”, ogłasza liczbę wybranych elementów, pozwala anulować z zachowaniem ukończonych plików i wyraźnie informuje o elementach, których nie udało się pobrać.
• Elementy playlisty są teraz natywnymi polami wyboru: czytniki ekranu automatycznie ogłaszają tytuł, typ kontrolki i stan zaznaczenia, bez dodawania słów do widocznego tytułu i bez wymuszonych komunikatów głosowych.

Wersja 0.8.3 – 2026-07-23

Tryb ciemny
• Dodano tryb ciemny, który można włączyć w menu Widok i który jest zapisywany w preferencjach użytkownika.
• Ciemny motyw obejmuje edytor, menu, okna dodatkowe i główne elementy sterujące, a kolory tekstu są dostosowywane w celu zachowania czytelności i dostępności.

Język niemiecki
• Dodano język niemiecki jako pełny język interfejsu, wybierany w Opcjach.
• Wiadomości i RSS, sprawdzanie pisowni, kalendarz i wszystkie cytaty, darowizny, przewodnik oraz dziennik zmian są w całości dostępne po niemiecku.

Portugalski brazylijski i Wiadomości Google
• Dodano portugalski brazylijski jako pełny język interfejsu, niezależny od portugalskiego używanego w Portugalii i dostępny w Opcjach.
• Cały interfejs, kalendarz i wszystkie cytaty, sprawdzanie pisowni, darowizny, podręcznik oraz dziennik zmian są dostępne po portugalsku brazylijskim.
• Wiadomości Google obsługują teraz lokalizację brazylijską, kategorie brazylijskie i osobne domyślne brazylijskie źródła RSS.
• Gdy kanał je udostępnia, powiązane źródła tej samej wiadomości są wyświetlane jako dostępne elementy podrzędne w drzewie.

LibriVox
• Zoptymalizowano wyszukiwanie w LibriVox, aby uniknąć nadmiernej liczby zapytań do usługi i zawieszania interfejsu. Usunięto rozległe skanowanie katalogu, zmniejszono liczbę prób i wprowadzono krótsze limity czasu.

Synteza mowy
• Sekwencje trzech lub większej liczby kropek są teraz normalizowane przed odczytem, dzięki czemu niektóre głosy nie wypowiadają „kropka kropka” ani nie tworzą fragmentów złożonych wyłącznie ze znaków interpunkcyjnych.

Powiązane artykuły Google News
• Dla każdej wiadomości, jeśli są dostępne, wyświetlane są teraz powiązane artykuły, czyli inne artykuły opisujące tę samą wiadomość. Aby je przeczytać, wystarczy rozwinąć artykuł główny, gdy Sonarpad poinformuje, że dostępne są powiązane artykuły. Jeśli ktoś nie chce rozwijać tej sekcji, wystarczy nacisnąć Enter na artykule głównym i przeczytać wiadomość tak jak dotychczas.
• Powiązane artykuły korzystają teraz z tego samego systemu przeczytane/nieprzeczytane co artykuły główne, wraz z dostępnymi komunikatami, datą i godziną, zapisywaniem stanu oraz jego zachowaniem po odświeżeniu źródeł lub ponownym uruchomieniu Sonarpada.

Zapowiedzi w częściach audiobooków
• W opcjach dźwięku dodano pole kombi „Zapowiedź na początku każdej części”. W audiobookach podzielonych na wiele plików każda część może rozpoczynać się bez zapowiedzi albo od tytułu książki, tytułu i numeru części, nazwy pliku lub nazwy pliku i numeru części.

Wersja 0.8.2 – 2026-07-17

Biblioteki cyfrowe i audiobooki
• Dodano Project Gutenberg z wyszukiwaniem według tytułu lub autora oraz wyborem języka.
• Książki EPUB z Project Gutenberg są pobierane do folderu Dokumenty\Sonarpad\Documents; po zakończeniu pobierania Sonarpad pyta, czy od razu otworzyć książkę w edytorze.
• Dodano Internet Archive do wyszukiwania i słuchania kolekcji audio, w tym dawnych audycji radiowych, przemówień i muzyki na żywo.
• Dodano LibriVox do wyszukiwania audiobooków według tytułu lub autora oraz bezpośredniego odtwarzania rozdziałów za pomocą tego samego odtwarzacza co podcasty.
• Trzy nowe funkcje są dostępne w menu Narzędzia, a po włączeniu grupowania menu również w sekcji Czytanie.

Długie transkrypcje audio
• Naprawiono transkrypcję długich plików audio: dźwięk jest teraz automatycznie dzielony na 15-minutowe części, transkrybowany kolejno, a następnie ponownie łączony, co zapobiega błędom występującym przy długich nagraniach.

YouTube
• Najbardziej przydatne działania, które wcześniej były dostępne dopiero po otwarciu filmu z YouTube i wejściu do menu Odtwarzanie, są teraz dostępne także bezpośrednio w menu kontekstowym tego samego filmu, na przykład „Transkrybuj bieżące audio”, „Utwórz audiodeskrypcję z pomocą AI” i „Zapisz media”, co ułatwia obsługę.
• Dodano polecenie „Kopiuj link”, dostępne także pod skrótem Ctrl+C, które kopiuje do schowka adres URL wybranego filmu, playlisty lub kanału YouTube.

Wersja 0.8.1 – 2026-07-16

Synteza mowy Google
• Naprawiono uruchamianie Google TTS w systemach Windows, w których połączenia zaakceptowane przez wewnętrzny serwer przeglądarki dziedziczyły nieblokujący tryb gniazda, powodując błąd 10035 i uniemożliwiając działanie pobranych głosów.
• Sonarpad czeka teraz na pełne załadowanie silnika WASM w Chrome lub Edge przed odsłuchem głosu albo czytaniem klawiszem F5, zapobiegając błędowi „Chrome WASM TTS engine was not loaded”.
• Ukryta przeglądarka wyłącza tłumaczenie stron i dostępność procesu renderującego, aby nie ogłaszać opcji takich jak „Przetłumacz stronę” i nie zakłócać poleceń czytania.
• Panel „Głosy w edytorze” pokazuje teraz przycisk „Zarządzaj głosami Google...” po wybraniu silnika Google i od razu odświeża listę zainstalowanych głosów po zamknięciu menedżera.
• Ostrzeżenia o zależnościach wyświetlane podczas usuwania pakietów głosów Google są teraz przetłumaczone na wszystkie języki interfejsu.

Obsługa aktualizacji
• Po automatycznej aktualizacji okno zakończenia z listą zmian otwiera się po początkowym przywróceniu fokusu i pozostaje na pierwszym planie, zamiast pojawiać się dopiero po naciśnięciu klawisza Tab.

Dokumenty PDF
• Naprawiono pliki PDF, których osadzony tekst zawierał znaki NUL i był obcinany przy pierwszym z nich podczas wczytywania do edytora.
• Gdy pdf-extract zwróci osadzone znaki NUL, Sonarpad ponawia ekstrakcję przez PDFium; pozostałe znaki NUL są usuwane przed przekazaniem tekstu do kontrolek Windows, dzięki czemu dalsza część dokumentu zostaje zachowana.

Dostępność menu
• Usunięto obliczanie mnemonik w czasie działania programu: klawisze dostępu są teraz zapisane jawnie we wszystkich 15 tłumaczeniach interfejsu i pozostają takie same przy każdym uruchomieniu.
• Sprawdzono wszystkie stałe pozycje głównych menu i podmenu, w tym Odtwarzanie, czcionki, Zapisz obraz oraz Pokaż indeks EPUB; brakujące lub powtarzające się mnemoniki wśród pozycji tego samego poziomu poprawiono bezpośrednio w tłumaczeniach.
• Testy automatyczne wyłącznie weryfikują teraz tłumaczenia i zgłaszają błąd, gdy mnemoniki brakuje, jest nieprawidłowa lub powtórzona; nie zmieniają już etykiet podczas działania programu.
• W wyjątkowo rozbudowanych menu, gdy przetłumaczone etykiety nie zawierają wystarczającej liczby różnych znaków, wyświetlany jest jawny numeryczny klawisz dostępu w standardowej postaci Windows „(&1)”.

Wersja 0.8.0 – 2026-07-15

Słownik internetowy
• Dodano język niemiecki do internetowego słownika Wiktionary.
• Niemieckie definicje i synonimy są teraz prawidłowo rozpoznawane zgodnie ze strukturą niemieckiego Wiktionary.

Niezawodność audiobooków SAPI5
• Tworzenie audiobooków SAPI5 nadal używa do 12 równoległych procesów roboczych, gdy wybrany głos generuje prawidłowe wyniki.
• Każda część jest sprawdzana na podstawie rozmiaru pliku, szacowanego czasu i ostrożnego porównania z przypisanym tekstem.
• Brakujące lub podejrzane części są automatycznie generowane ponownie przy stopniowo mniejszej współbieżności: 12, 8, 6, 4, 2 i na końcu 1 proces. Powtarzane są tylko problematyczne części.
• Niezawodny limit jest zapamiętywany oddzielnie dla każdego głosu SAPI5, bez spowalniania głosów działających poprawnie z 12 procesami.
• Kontrola końcowa zapobiega cichemu zaakceptowaniu pliku MP3 znacznie krótszego niż wygenerowane części.
• Szczegóły są zapisywane w `sapi5_audiobook_diagnostic.log`.
• Każda jednostka syntezy SAPI5 działa teraz w oddzielnym, ukrytym procesie Sonarpad. Jeśli głos firmy trzeciej ulegnie awarii, zamykany jest tylko ten worker, a główna aplikacja pozostaje uruchomiona.
• Podczas tego samego tworzenia audiobooka niedokończone części są natychmiast ponawiane z następnym niższym poziomem współbieżności; części już zweryfikowane zostają zachowane.
• Odzyskiwanie przy następnym uruchomieniu pozostaje dodatkowym zabezpieczeniem tylko na wypadek przerwania głównej aplikacji lub pracy komputera.

Procesy audiobooków SAPI4
• Liczba procesów SAPI4 wybrana przez użytkownika jest teraz respektowana do technicznego maksimum 64; usunięto wcześniejszy ukryty limit 16.
• Rzeczywista liczba jest zmniejszana tylko wtedy, gdy audiobook zawiera mniej jednostek pracy niż zażądano.
• Jeśli jeden lub więcej procesów mostka SAPI4 ulegnie awarii, ukończone części są zachowywane, a tylko nieudane jednostki są automatycznie ponawiane z coraz mniejszą współbieżnością.
• Sonarpad sprawdza teraz kod zakończenia mostka SAPI4 i odrzuca puste lub nieprawidłowe części audio.

Konfiguracja proxy
• W ustawieniach sieci dodano osobne pole portu proxy.
• Port można podać niezależnie od adresu proxy; jest sprawdzany w zakresie od 1 do 65535 i prawidłowo zastępuje port już obecny w adresie URL.

Wyszukiwanie radia według języka i kraju
• Filtry Język i Kraj są teraz uzupełniane wszystkimi pozycjami dostępnymi w katalogu Radio Browser i nie są już ograniczone do stałej listy.
• Nazwy języków są teraz rozpoznawane również wtedy, gdy Radio Browser podaje je w innym alfabecie, w formie rodzimej, jako skróty lub połączenia kilku języków, i są wyświetlane w aktualnym języku interfejsu. Wartości, które nie są rzeczywistymi językami, takie jak liczby, gatunki muzyczne, kraje lub ogólne opisy, są odfiltrowywane.
• Katalog jest aktualizowany w tle, a w razie niedostępności Radio Browsera nadal działa lista zapasowa.
• Zduplikowane pozycje językowe Radio Browsera, które po tłumaczeniu mają identyczną nazwę, są teraz łączone w jeden element listy, co zapobiega cichym przejściom w czytnikach ekranu.

Najważniejsze ulepszenie: synchronizacja czytania i kursora
• Synchronizacja odczytu głosowego z ruchem kursora została znacząco ulepszona dla wszystkich obsługiwanych silników mowy.
• Po włączeniu opcji „Przesuwaj kursor podczas czytania” Sonarpad korzysta ze wspólnego systemu postępu dla Microsoft Edge Neural, Google TTS, SAPI4, SAPI5 i OneCore.
• Kursor dokładniej podąża za faktycznie wypowiadanym tekstem, z bardziej spójnym podziałem zdań i ich fragmentów.
• Znacznie ograniczono wyprzedzanie, opóźnienia, nieregularne skoki i różnice między silnikami mowy.
• Prawidłowa pozycja jest lepiej zachowywana po wstrzymaniu, wznowieniu, wyszukiwaniu w dokumencie lub zmianie silnika.

Oddzielne pliki podczas nagrywania podcastu
• Dodano opcję „Zapisz mikrofon oraz dźwięk systemowy lub dźwięk aplikacji w osobnych plikach”.
• Podczas jednoczesnego nagrywania mikrofonu i innego źródła Sonarpad może utworzyć jeden plik tylko z mikrofonem oraz drugi z dźwiękiem systemowym, jedną aplikacją lub wybranymi aplikacjami.
• Rozdzielanie źródeł jest dostępne w MP3 i WAV.
• Gdy opcja jest wyłączona, nadal tworzony jest jeden zmiksowany plik.
• Oddzielne pliki ułatwiają regulację głośności, usuwanie szumów i późniejszy montaż podcastów, wywiadów i poradników.

Planowane nagrania radiowe
• Nagrania radiowe można teraz planować z wyprzedzeniem.
• Dla każdego nagrania można wybrać stację, dzień, godzinę i minutę rozpoczęcia oraz czas trwania.
• Dostępny jest własny czas trwania od 1 do 1440 minut.
• Nagranie może zostać wykonane raz, codziennie lub co tydzień.
• Okno wyraźniej pokazuje trwające i zaplanowane nagrania, planowaną datę i godzinę, czas trwania oraz czas pozostały do rozpoczęcia.
• Harmonogram zadań Windows może uruchomić nagranie automatycznie, nawet gdy Sonarpad nie jest otwarty.

Kalendarz
• Dodano kompletny kalendarz dostępny z klawiatury.
• Można przeglądać poprzednie i następne dni, szybko wrócić do dzisiaj oraz sprawdzić święta i rocznice.
• Dodano patrona dnia i cytat dnia, które można przeczytać, odsłuchać lub skopiować.
• Przypomnienia można tworzyć, edytować, usuwać, odkładać i oznaczać jako wykonane.
• Powiadomienia mogą pojawiać się o dokładnej godzinie lub wcześniej i korzystać z harmonogramu Windows również przy zamkniętym Sonarpadzie.

Pogoda
• Dodano sekcję prognozy pogody.
• Można wyszukać miasto i szybko ponownie otworzyć ostatnio sprawdzane miejsca.
• Dostępne są bieżące warunki, temperatura, minimum i maksimum, wilgotność, prawdopodobieństwo opadów oraz prognoza na kolejne dni.
• Można wybrać stopnie Celsjusza, Fahrenheita lub tryb automatyczny.

Filmy w kinach
• Dodano sekcję z filmami aktualnie wyświetlanymi w kinach i nadchodzącymi premierami.
• Dostępne są wyszukiwanie po tytule, opis fabuły, data premiery i odtwarzanie zwiastuna.

Synteza mowy Google
• Dodano Google TTS do czytania dokumentów i tworzenia audiobooków.
• Dodano menedżer głosów pozwalający je wyświetlać, filtrować według języka, pobierać i usuwać niepotrzebne głosy.
• Można regulować szybkość, głośność i wysokość głosu.
• Wysokość głosów Google Natural jest stosowana bezpośrednio przez silnik, co daje bardziej naturalny i stabilny rezultat.
• Poprawiono szybkość reakcji i niezawodność Google TTS, dostosowując limity czasu syntezy do wybranej szybkości.
• Ograniczono zbędne oczekiwanie i poprawiono obsługę błędów i przerwań.

Spis treści EPUB
• Sonarpad rozpoznaje teraz spis treści osadzony w książkach EPUB.
• Jego obecność jest ogłaszana i można go otworzyć z menu Widok.
• Rozdziały i podrozdziały są wyświetlane hierarchicznie.
• Naciśnięcie Enter natychmiast przenosi do wybranego miejsca.

Wiadomości i źródła RSS
• Rozszerzono sekcję Wiadomości o nowe narzędzia wyszukiwania i organizacji.
• Dodano wybór języka wiadomości.
• Można przeszukiwać źródła RSS i czytać wiadomości ze swojego miasta.
• Źródła społeczności można przeglądać, dodawać do własnej kolekcji i przesyłać społeczności Sonarpad.

Nagrywanie podcastów
• Można nagrywać tylko mikrofon, cały dźwięk systemowy, jedną aplikację, wiele wybranych aplikacji albo mikrofon i aplikacje jednocześnie.
• Można wybrać urządzenie mikrofonowe i źródło dźwięku, osobno regulować głośność i obserwować poziomy w czasie rzeczywistym.
• Dodano wstrzymywanie i wznawianie, zapis MP3 lub WAV, wybór bitrate MP3 i folderu docelowego.
• Podczas nagrywania komputer może pozostać aktywny.

Radio
• Sekcja Radio została gruntownie przeorganizowana.
• Stacje można wyszukiwać według nazwy lub dowolnego tekstu, języka, kraju, miasta, gatunku muzycznego lub kategorii.
• Poprawiono zarządzanie ulubionymi i dodano szybkie zerowanie wszystkich filtrów.
• Stacje można przesyłać społeczności Sonarpad.
• Dodano nagrywanie na żywo, tryb „Nagrywaj i odtwarzaj”, listę nagrań oraz ich zarządzanie i usuwanie.
• Nagrania radiowe są przechowywane we własnym folderze w głównym katalogu nagrań.

Odtwarzanie multimediów
• Znacząco poprawiono stabilność odtwarzacza multimedialnego.
• Naprawiono problem mogący blokować mpv i poprawiono komunikację z odtwarzaczem.
• Ulepszono otwieranie różnych typów plików multimedialnych.
• Sonarpad zapamiętuje teraz używany poziom głośności.
• Poprawiono obsługę strumieni i nagrań.
• Naprawiono otwieranie plików z Windows przez dwukrotne kliknięcie lub „Otwórz za pomocą”.

Dokumenty PDF
• Dodano rozpoznawanie pól formularzy w PDF.
• Sonarpad może odnaleźć pola do wypełnienia, przedstawić je w dostępnej postaci tekstowej, umożliwić edycję i zapisać dane w PDF.
• Poprawiono obliczanie pozycji kursora podczas czytania, szczególnie przy znakach wielobajtowych i złożonych strukturach.

Dostępność i klawiatura
• Poprawiono standardowe polecenia edycji w całym programie.
• Kopiuj, wytnij, wklej, zaznacz wszystko, cofnij i ponów są prawidłowo wysyłane do pola z fokusem, także w oknach dodatkowych i dialogach.
• Naprawiono problem z aktualizacją monitorów brajlowskich.
• Poprawiono zarządzanie fokusem i wybór języka w Wikipedii.
• Dodano grupowanie funkcji menu Narzędzia według kategorii.
• Dodano konfigurowalne działania do szybkiego otwierania Kalendarza, Pogody i Filmów w kinach.

Audiobooki
• Poprawiono tworzenie audiobooków przy otwartych oknach dialogowych lub modalnych.
• Obsługa postępu jest bardziej odporna i ignoruje nieaktualne aktualizacje dźwięku.
• Google TTS może być używany również do tworzenia audiobooków z regulacją szybkości, głośności i wysokości.

Sztuczna inteligencja
• Domyślny model Gemini został zaktualizowany do `gemini-3.5-flash`.

Poprawki ogólne
• Naprawiono kilka zawieszeń podczas odtwarzania przez mpv.
• Naprawiono otwieranie niektórych plików audio i wideo.
• Poprawiono zarządzanie poleceniami wysyłanymi do odtwarzacza.
• Naprawiono przywracanie kursora podczas czytania.
• Poprawiono stabilność tworzenia audiobooków.
• Poprawiono ogólną obsługę multimediów, RSS, radia i EPUB.

Wersja 0.7.1 – 2026-05-13

Nowości i ulepszenia
• Utworzono oficjalną stronę sonarpad.com, nowe miejsce odniesienia do śledzenia najnowszych informacji, pobierania najnowszej wersji programu, czytania komentarzy odwiedzających oraz, w przyszłości, słuchania wszystkich podcastów Sonarpad. Do menu Pomoc dodano także pozycję „Odwiedź sonarpad.com”, która pozwala szybko otworzyć oficjalną stronę.
• Naprawiono problem, przez który pliki z akcentami lub znakami specjalnymi powodowały błąd podczas uruchamiania transkrypcji głosowej.
• Od teraz w menu Widok pozycje takie jak Automatyczne zawijanie wierszy i Pokazuj wideo podczas odtwarzania zawsze będą pokazywać prawidłowy stan, włączony lub wyłączony.
• Ulepszono wyszukiwanie w YouTube, umożliwiając powrót klawiszem Esc do poprzedniej strony lub ekranu.
• Dodano wstępną kontrolę sprawdzającą, czy wideo można odtworzyć. Ulepszono także odtwarzanie: Sonarpad może teraz odtwarzać również filmy lub playlisty oznaczone jako mix, które wcześniej nie były odtwarzane.
• Ulepszono obsługę automatycznych zakładek. Wcześniej, jeśli opcja Automatyczne zakładki była włączona, a następnie wyłączona, te zakładki pozostawały; teraz program prawidłowo je ignoruje, dopóki opcja nie zostanie ponownie włączona. Ponadto po dojściu do końca pliku multimedialnego zakładka zostanie automatycznie usunięta.
• Ulepszono obsługę tagów przy aktywnych dialogach. Sonarpad poprawnie obsługuje teraz obie funkcje, pozwalając wstawiać tagi także wtedy, gdy opcja dialogów jest aktywna.
• Ulepszono ustawienia głosu, wyraźnie rozdzielając każdy silnik, dzięki czemu regulacja jest dokładniejsza. Profile głosu prawidłowo zachowują ustawienia dla każdego pojedynczego silnika: Edge, Sapi5 i Sapi4.
• Dodano tag do wstawiania pauz, bezpośrednio z opcji lub z panelu głosów po naciśnięciu Tab z edytora. Dostępne opcje to: 250 ms, 500 ms, 1 sekunda, 2 sekundy lub czas niestandardowy.
• Naprawiono zachowanie podczas odtwarzania filmu z YouTube i uruchamiania transkrypcji. Teraz po powrocie za pomocą Alt+Tab fokus będzie prawidłowo ustawiony na przycisku Anuluj aktywnej transkrypcji.
• Transkrypcje są teraz automatycznie zapisywane po zakończeniu procesu.
• Ulepszono import z Wikipedii. Można wybrać, czy czytać tylko jedną sekcję i potem z artykułu wrócić do wyszukiwania klawiszem Esc, czy zaimportować cały artykuł. Można także wybrać język Wikipedii.
• Dodano sekcję radia z całego świata, w której można wyszukiwać stacje radiowe według kraju, języka i gatunku. Można także dodawać lokalne stacje radiowe do bazy danych Sonarpada, aby inni użytkownicy również mogli ich słuchać. Radio można też dodać do ulubionych.
• Dodano sekcję tras do obliczania przejazdów z wyborem środka: pieszo, rowerem, samochodem lub na wózku inwalidzkim. Można wybrać trasę najkrótszą lub najszybszą oraz zdecydować, czy pokazywać mijane gminy. Po zaimportowaniu trasy można także zapisać mapę wizualną z menu Plik, Zapisz obraz.
• Dodano pozycję Drukuj w menu Plik. Sonarpad będzie drukował pliki TXT własnym systemem, a dla innych plików, takich jak DOCX, PDF i podobne, użyje powiązanego programu, aby jak najlepiej zachować oryginalny układ.
• Zintegrowano w Sonarpadzie usługę tłumaczenia dla każdego dokumentu, dostępną z menu kontekstowego edytora. Użytkownik może korzystać z bezpłatnych usług DeepL i Google Translate bez podawania żadnego klucza API; po wpisaniu klucza API Gemini może tłumaczyć za pomocą Gemini.
• W menu tłumaczenia użytkownik może wybrać język docelowy. Menu automatycznie zmienia kolejność: jeśli użytkownik najpierw wybierze angielski, potem francuski, a potem włoski, te trzy opcje będą widoczne na górze menu języków.
• Jeśli użytkownik wpisze swój klucz API Gemini, będzie mógł także korzystać z funkcji Streść tekst, również dostępnej w menu kontekstowym, aby streszczać dowolny artykuł.
• Do menu Odtwarzaj, widocznego podczas odtwarzania pliku multimedialnego, dodano menu do dzielenia bieżącego medium. Działa z MP3, MP4 i innymi formatami, dzieląc według liczby części albo według czasu trwania każdej części.

Wersja 0.7.0 – 2026-04-25

Nowości
• Dodano obsługę odtwarzacza mpv do odtwarzania strumieniowego. Filmy z YouTube i obsługiwanych stron są teraz odtwarzane natychmiast; jeśli użytkownik zdecyduje się je zachować, są pobierane jak wcześniej. W przypadku transkrypcji treści strumieniowych są one najpierw pobierane, a następnie transkrybowane. Odtwarzacz mpv jest również używany do otwierania lokalnych plików wideo oraz obsługi napisów, co zapewnia lepszą kompatybilność z wieloma formatami.
• Ulepszono nagrywanie podcastów z dźwięku systemowego: teraz można wybrać nagrywanie całego dźwięku systemowego, jednej aplikacji albo wielu aplikacji jednocześnie. Ta opcja jest zintegrowana ze zwykłym nagrywaniem, więc nadal można osobno włączać lub wyłączać mikrofon.
• Dodano język hindi. Przetłumaczono interfejs oraz dodano RSS, dziennik zmian i przewodnik Sonarpad.
• Dodano opcję w zakładce Edytor, która zawsze przenosi kursor na początek wiersza przy użyciu strzałek w górę i w dół.
• Dodano opcję w menu "Konwertuj audio", umożliwiającą konwersję audio do M4B.

Poprawki
• W komentarzach YouTube otwieranych z poziomu „Odtwarzaj dźwięk ze strumienia...” Sonarpad ładuje teraz na początku tylko pierwszych 50 komentarzy głównych, zawsze wraz ze wszystkimi odpowiedziami do tych komentarzy, i dodaje na końcu pozycję umożliwiającą wczytanie wszystkich komentarzy na żądanie.
• Zakładki są teraz wyświetlane i obsługiwane według pozycji zarówno w dokumentach tekstowych, jak i w plikach multimedialnych, zamiast według kolejności utworzenia. Jeśli zakładka już istnieje w tej samej pozycji, nie jest dodawana ponownie.
• Dodano opcję w menu Zakładki, która po włączeniu umożliwia automatyczne zarządzanie zakładkami. Podczas odtwarzania pliku lokalnego lub strumieniowego i jego zamknięcia Sonarpad automatycznie ustawi zakładkę na podstawie osiągniętej pozycji, a po ponownym otwarciu pliku wznowi odtwarzanie od tego miejsca. To samo dotyczy plików tekstowych: jeśli tekst zostanie otwarty i kursor zostanie przesunięty, Sonarpad zapamięta tę pozycję po zamknięciu; jeśli rozpocznie się czytanie, zostanie zapisana ostatnio przeczytana fraza, a czytanie zostanie wznowione dokładnie od tego miejsca.
• Do menu Widok dodano pozycję umożliwiającą wyświetlanie renderowania wideo dla plików lokalnych lub strumieniowych. Zawartość wideo jest pokazywana w powiększonym oknie, w którym wszystkie elementy sterujące są ukryte, chyba że zostanie naciśnięty klawisz Alt albo kursor myszy zostanie przesunięty w górną część okna. Dzięki temu użytkownicy słabowidzący powinni otrzymać większą i bardziej wygodną w użyciu zawartość.

Wersja 0.6.9 – 2026-04-08

Poprawki
• Ulepszono działanie funkcji Znajdź w plikach: po otwarciu Przeglądaj folder fokus od razu trafia na listę folderów; po otwarciu wyniku klawiszem Enter wszystkie skróty klawiaturowe nadal działają; klawisz Esc przywraca wcześniej wybrany wynik; a po powrocie przez Alt+Tab fokus trafia do pola wyszukiwania albo na listę wyników, jeśli była otwarta.
• F5 zawsze rozpoczynał czytanie od początku. Zostało to poprawione i czytanie zaczyna się teraz od bieżącej pozycji kursora, z zachowaniem `Shift+F5` i `Ctrl+F5` do przechodzenia do poprzedniego lub następnego zdania.
• Po użyciu Przejdź do wiersza naciśnięcie Esc mogło przenosić fokus poza Sonarpad. Teraz fokus poprawnie wraca do edytora.
• Opcja `Zawijanie wierszy` jest teraz stosowana od razu także do już otwartych dokumentów, bez konieczności ponownego otwierania pliku.

Wersja 0.6.8 – 2026-04-07

Nowości
• Dodano nową pozycję w menu Odtwarzanie, która umożliwia transkrypcję dowolnego pliku audio lub wideo za pomocą Whisper. W Opcjach dostępna jest nowa sekcja „AI i transkrypcja”, w której można wybrać model, włączyć opcjonalną obsługę CUDA dla kart graficznych NVIDIA, zachować oryginalny język oraz włączyć lub wyłączyć znaczniki czasu.
• Dodano w menu Odtwarzanie nową akcję `Transkrybuj bieżący folder`, która transkrybuje wszystkie obsługiwane pliki audio z folderu aktualnie otwartego medium i łączy je w jeden dokument, z dedykowanym oknem postępu, informacją o bieżącym pliku i możliwością anulowania. Można ją też uruchomić skrótem `Alt+Shift+C`.
• Dodano możliwość korzystania z dyktowania głosowego offline, działającego tak samo jak transkrypcja audio. Domyślnie naciśnij `Ctrl+Shift+Spacja`, aby rozpocząć dyktowanie, i naciśnij ten sam skrót ponownie, aby je zakończyć; skrót można dostosować w Opcjach. Od drugiego uruchomienia dyktowanie działa szybciej, ponieważ silnik pozostaje gotowy w pamięci; na komputerach z mniej niż 4 GB RAM to wstępne ładowanie i ponowne użycie są automatycznie wyłączane.
• Dodano nową opcję edytora, domyślnie wyłączoną, dzięki której `Esc` zamyka okno edytora.
• Wyszukiwanie podcastów domyślnie korzysta teraz z `iTunes + Spreaker`, z filtrowaniem duplikatów, gdy ten sam podcast jest dostępny na obu platformach.
• Ulepszono wyszukiwanie i przeglądanie podcastów Apple: wyszukiwanie podcastów, przeglądanie kategorii oraz listy top podcastów w kategoriach korzystają teraz z wybranego kraju katalogu podcastów. W Opcje > RSS / Podcast można pozostawić `Automatycznie`, aby używać kraju systemowego, albo ręcznie wybrać inny kraj.
• Zwiększono limit wyników dla kategorii podcastów Apple. Przy pierwszym otwarciu nadal ładowane jest pierwszych 50 wyników jak dotąd; po wybraniu `Załaduj więcej wyników` Sonarpad pobiera do 200 wyników łącznie (limit Apple) i pozwala przechodzić przez kolejne strony przy zachowaniu płynnego działania.
• Sonarpad jest teraz dostępny także na Macu, choć na razie z częściowym zestawem funkcji. Link do projektu: https://github.com/Ambro86/Sonarpad-Mac

Ulepszenia
• Dodano ponad 50 wybieralnych krajów dla katalogu podcastów, dzięki czemu można teraz wybierać spośród znacznie większej liczby katalogów narodowych.
• Funkcja „Odtwórz dźwięk ze streamingu...” pozwala teraz także wyszukiwać w YouTube po dowolnym tekście albo wkleić link do kanału lub playlisty YouTube, aby wyświetlić ich wyniki.
• Ulepszono sposób wyświetlania wyników w „Odtwórz dźwięk ze streamingu...”: wpisy YouTube zawierają teraz tytuł, czas trwania, kanał i liczbę wyświetleń w czytelniejszym formacie.
• „Odtwórz dźwięk ze streamingu...” obsługuje teraz również komentarze YouTube: można je otworzyć z menu kontekstowego, czytać odpowiedzi i rozwijać wątki komentarzy klawiszem Strzałka w prawo.
• Dodano ulubione YouTube dla kanałów i playlist w „Odtwórz dźwięk ze streamingu...”: można je dodawać z wyników za pomocą menu kontekstowego, otwierać bezpośrednio z listy Ulubione dostępnej po naciśnięciu Tab zaraz za polem adresu URL/zapytania YouTube oraz usuwać później z tej samej listy również przez menu kontekstowe. W wynikach wyszukiwania YouTube menu kontekstowe jest dostępne tylko dla kanałów i playlist.
• Funkcja „Odtwórz dźwięk ze streamingu...” potrafi teraz poprosić o dane logowania, gdy strona wymaga zalogowania. Użytkownik może je wpisać, zapisać dla danej strony i później zarządzać zapisanymi danymi w Opcje > Audio.
• Poprawiono fokus podczas „Odtwórz dźwięk ze streamingu...”, dzięki czemu okno postępu pozostaje stabilniejsze podczas pobierania i konwersji.
• Dodano dwie nowe akcje czytania w menu Głos: `Poprzednie zdanie` i `Następne zdanie`, z konfigurowalnymi skrótami do przeskakiwania podczas czytania tekstu.
• Domyślny skrót dla `Wykonaj plik w interpreterze` to teraz `Ctrl+Shift+F5`, dzięki czemu `Shift+F5` może być domyślnie używany dla `Poprzednie zdanie`.
• Dodano zarządzanie profilami głosu w Opcje > Głos: profile można dodawać, zmieniać nazwę i usuwać.
• Rozszerzono w Opcje > Audio wybór interwału przewijania wstecz podczas odtwarzania o nowe wartości od 1 sekundy do 2 godzin.
• Dodano tłumaczenie rosyjskie dzięki Dmitriyowi.
• Dodano w Opcje > Audio nową możliwość wyboru formatu nazwy części audiobooka: `Tytuł + numer`, `Tylko numer` albo `Numer + tytuł`.
• Dodano w menu kontekstowym artykułów RSS akcję dodawania artykułu do ulubionych.
• Źródło RSS "Ulubione" można usunąć; zostanie utworzone ponownie automatycznie po dodaniu nowego artykułu do ulubionych.
• Dodano skróty klawiaturowe RSS do przenoszenia źródeł w górę/w dół: `Ctrl+Shift+Strzałka w górę` i `Ctrl+Shift+Strzałka w dół`.
• Ulepszono okno RSS, dodając zintegrowany podgląd artykułu, dzięki czemu tekst można przeglądać bezpośrednio tam i szybko przejść do niego klawiszem Tab przed otwarciem pełnego artykułu w edytorze.
• Dodano w RSS wyraźną pozycję „Załaduj więcej wiadomości” na końcu źródła, gdy dostępne są kolejne elementy; naciśnięcie Enter wczytuje następny blok i przenosi fokus na pierwszy nowy artykuł.
• W słowniku głosowym podczas dodawania lub edycji podmiany dostępne jest teraz pole „Uwzględniaj wielkość liter”, które pozwala zdecydować, czy dana podmiana ma rozróżniać wielkie i małe litery.
Poprawki
• Funkcja „Odtwórz dźwięk ze streamingu...” uwzględnia teraz limit pamięci podręcznej podcastów ustawiony już w Opcjach, a ten sam limit obowiązuje także przy odtwarzaniu audiodeskrypcji.
• Poprawiono import z Wikipedii, który na niektórych stronach nie importował poprawnie cytatów obecnych w tekście.
• Ulepszono parser stron internetowych: na niektórych stronach WordPress nie były uwzględniane elementy list oraz niektóre nagłówki sekcji.
• Teraz przy użyciu „Przejdź do wiersza” pole jest wstępnie wypełniane bieżącym numerem wiersza.
• Poprawiono eksport OPML podcastów i RSS, dzięki czemu eksportowane pliki są teraz akceptowane przez iTunes.
• Poprawiono transkrypcję plików multimedialnych: teraz po zamknięciu wygenerowanego dokumentu skrótem Alt+F4 Sonarpad pyta, czy zapisać plik, i proponuje prawidłową nazwę opartą na nazwie transkrybowanego pliku zamiast na pierwszym wierszu tekstu.
• Dodano lokalizowane komunikaty potwierdzenia poprawnego importu i eksportu OPML źródeł RSS oraz podcastów.
• Naprawiono problem, przez który w „Odtwórz dźwięk ze streamingu...” po wpisaniu wyszukiwanej frazy i wybraniu kanału YouTube z wyników program mógł sprawiać wrażenie zawieszonego zamiast otworzyć filmy z tego kanału.
• Naprawiono błąd, przez który lista otwartych plików była wyświetlana w menu Pomoc zamiast w menu Okno.
• Naprawiono przypadek brzegowy streamingu, w którym odtwarzanie mogło się rozpocząć, ale okno „Pobieranie streamingu” pozostawało otwarte, gdy pobrany plik już pasował do formatu docelowego.
• Naprawiono zachowanie konwersji dla streamingu MP3: gdy strumień jest już w MP3 i użytkownik wybierze jawny bitrate MP3 (np. 128 kbps), Sonarpad teraz ponownie koduje do wybranego bitrate zamiast pomijać konwersję.
• Naprawiono skrót `Alt+Shift+L`: teraz poprawnie otwiera listę rozdziałów podczas odtwarzania.
• Naprawiono skrót `Alt+Shift+T`: teraz poprawnie uruchamia „Transkrybuj bieżące audio” zamiast otwierać menu Narzędzia.
• Jeśli dźwięk jest już odtwarzany, Sonarpad przy uruchamianiu transkrypcji automatycznie wstrzymuje to odtwarzanie przed rozpoczęciem pracy.
• Naprawiono problem, przez który po zaimportowaniu artykułu z Wikipedii import mógł się udać, ale tekst artykułu nie był widoczny na ekranie.
• Dodano obsługę osadzonych rozdziałów podcastów z lokalnych plików multimedialnych (np. metadanych rozdziałów MP3): gdy feed/URL nie udostępnia rozdziałów, Sonarpad ładuje je teraz w tle z pobranego pliku, dzięki czemu odtwarzanie startuje od razu, a rozdziały są stosowane, gdy tylko będą gotowe.
• Naprawiono wczytywanie rozdziałów dla pobranych odcinków podcastów otwieranych jako zwykłe lokalne pliki multimedialne: osadzone rozdziały są teraz dostępne także w tym przypadku, a nie tylko po uruchomieniu odtwarzania z okna Podcasty.
• Naprawiono finalizację audiobooków MP3 w SAPI4 i SAPI5: plik końcowy jest teraz poprawnie finalizowany, co zapobiega niepełnym lub niestabilnym plikom po długich eksportach.
• Dodano wyraźny pasek postępu dla etapu finalizacji we wszystkich trybach tworzenia audiobooków: po zakończeniu tworzenia Sonarpad ogłasza i pokazuje osobną fazę finalizacji z widocznym postępem.
• Naprawiono błąd głosów dialogowych: parametry szybkości/tonu/głośności dla pierwszego i drugiego głosu dialogowego są teraz poprawnie stosowane podczas syntezy.
• Ulepszono wykrywanie kodowania dla japońskich plików `.txt`: dodano bezpieczny fallback Shift_JIS/CP932 dla przypadków mojibake, z zachowaniem dotychczasowego działania dla UTF/diakrytyków/chińskiego.
• Wewnętrzna refaktoryzacja bezpieczeństwa: konwersja do implementacji safe tam, gdzie to możliwe, oraz drastyczne zmniejszenie liczby linii kodu unsafe.

Wersja 0.6.7 – 2026-03-02
Ulepszenia
• Ora il programma riesce a gestire Sostituisci tutto in modo massivo su file grandi con un gran numero di sostituzioni.
• Zaktualizowano tłumaczenie polskie dzięki DJ Graco.
• Dodano tłumaczenie litewskie.
• Dodano tłumaczenie chińskie.
• Od teraz częste wersje beta będą publikowane w sekcji Releases projektu, aby użytkownicy mogli testować nowe zmiany przed następną stabilną wersją.
• Dodano skrót `Ctrl+.` do wstawiania znaku wielokropka (…).
• Ulepszono obsługę rozdziałów podcastów: nawigacja rozdziałów działa teraz bardziej niezawodnie, także dla odcinków bezpośrednich/streamingowych, w których rozdziały nie są osadzone w pliku MP3, dzięki wykorzystaniu metadanych rozdziałów z feedu/URL jako fallback, gdy są dostępne. Dodano skróty `Ctrl+Alt+PageUp` (poprzedni rozdział) i `Ctrl+Alt+PageDown` (następny rozdział).
• Zreorganizowano foldery wyjściowe do `Dokumenty\\Sonarpad`: pliki są teraz zapisywane w dedykowanych podfolderach `audiobooks`, `documents`, `recordings` i `media`, z automatyczną migracją ze starych ścieżek.
• Ulepszono obsługę bardzo dużych plików tekstowych (także 60 MB): płynniejsze otwieranie i nawigacja linia po linii, szczególnie z czytnikami ekranu.
• Zaktualizowano przewodniki we wszystkich językach i zasoby lokalizacyjne całej aplikacji, w tym teksty darowizn oraz tłumaczenia instalatora NSIS (nowe ciągi dla chińskiego uproszczonego i litewskiego oraz uzupełnione tłumaczenie ukraińskie setupu).
• Dodano globalną obsługę proxy sieciowego (HTTP/HTTPS oraz SOCKS5/SOCKS5H) dla funkcji online, z walidacją przy zapisie opcji: nieprawidłowe proxy jest sygnalizowane i usuwane automatycznie.
• Dodano nową funkcję w menu Narzędzia: „Odtwórz dźwięk ze streamingu...”, która pozwala wkleić adres URL (YouTube lub bezpośredni link do mediów), wybrać format wyjściowy oraz profil jakości/bitrate (w tym oryginalną jakość/bitrate dla MP3 i MP4) i odtworzyć materiał w odtwarzaczu Sonarpad.
• Dodano obsługę systemowego klawisza multimedialnego Play/Pause (słuchawki/klawiatura): teraz steruje zarówno odtwarzaniem multimediów, jak i pauzą/wznowieniem czytania tekstu (z priorytetem odtwarzacza multimediów, gdy oba są aktywne).
• Dodano nową pozycję w Plik > Ostatnie pliki: „Wyczyść ostatnie pliki”, aby szybko wyczyścić listę ostatnio używanych dokumentów.
• Rozszerzono opcje bitrate w konwersji audio i ustawieniach nagrywania podcastu: dodano niższe wartości (64/96 kbps) oraz zwiększono MP3 do 320 kbps, z ujednoliconą walidacją i obsługą enkodera.
• Rozszerzono podział audiobooka według czasu do 60 minut.
• Ulepszono podział audiobooka na części: użytkownik może teraz ręcznie wpisać liczbę części, z walidacją od 1 do 100.
• Dodano nowy tryb Widok > Tylko do odczytu, aby blokować przypadkowe edycje tekstu przy zachowaniu pełnego odczytu i nawigacji po dokumentach.
• Dodano dostępny pasek postępu podczas aktualizacji programu, aby czytniki ekranu mogły na bieżąco śledzić postęp pobierania.
• Dodano nowy, dyskretny pasek stanu w głównym oknie z liczbą znaków, słów oraz pozycją wiersz/kolumna (np. "Znaki (ze spacjami): 11. | Słowa: 2. | Ln 1, Col 12"), bez zakłócania fokusu NVDA.
• Dodano nową opcję w menu Widok dla zawijania wierszy, aby można było szybko włączać/wyłączać zawijanie bez otwierania Opcji.
• Dodano w Edycja > Tekst nowe akcje zwiększania/zmniejszania wcięcia ze skrótami Ctrl+Shift+. (wcięcie) i Ctrl+Shift+, (usuń wcięcie), ponieważ gdy włączone jest „Pokaż głosy w edytorze”, klawisz Tab jest zarezerwowany do nawigacji w panelu głosów.
• Dodano lokalizowane wyświetlanie daty i godziny w artykułach RSS oraz odcinkach podcastów, z formatem dopasowanym do języka interfejsu.
• Dodano nową akcję w menu kontekstowym RSS do udostępniania wybranego artykułu przez e-mail.
• Dodano szczegółowe opcje potwierdzania usuwania w Opcje > RSS i podcasty: dla RSS (kanał/artykuł/oba/brak) i dla podcastów (podcast/odcinek/oba/brak).
• Dodano konfigurowalne szybkie kopiowanie RSS skrótem Ctrl+C (Opcje > RSS i podcasty): kopiowanie tytułu, URL, treści artykułu albo wszystkiego razem.
• Ujednolicono przepływ RSS: „Dodaj źródło” obsługuje teraz zarówno adresy URL feedów, jak i słowa kluczowe (z automatycznym generowaniem feedu Google News), bez osobnej funkcji wyszukiwania.
• Po naciśnięciu Ctrl+A program ogłasza teraz zakończenie akcji, co daje czytelniejszą informację zwrotną dla czytników ekranu.
• Dodano Shift+F3 dla „Znajdź poprzedni” w menu Edycja, jako uzupełnienie F3 „Znajdź następny”.
• Ulepszono komunikat po zamianie, dodając poprawne formy liczby pojedynczej i mnogiej (np. „1 zamianę” vs „2 zamiany”).
• Dodano w oknie słownika wybór języka wyszukiwania, z domyślną opcją Auto (język interfejsu) oraz możliwością ręcznego wyboru.
• Dodano nową kartę Skróty w Opcjach do personalizacji skrótów klawiaturowych, z wykrywaniem konfliktów i ostrzeżeniem, gdy skrót jest już przypisany do innej akcji.
• Dodano wstępną obsługę przełączników wiersza poleceń: `-h`/`--help` pokazują szybką pomoc, a `--version` wypisuje wersję programu.
• Uproszczono ręczną regulację prędkości i tonu: pola ręczne używają teraz skali wyśrodkowanej na 100, gdzie 100 oznacza wartość normalną.
• Ulepszono wybór głosów Microsoft zarówno w Opcje > Głos, jak i w panelu głosów edytora: dodano zlokalizowaną listę języków do filtrowania głosów po języku, a tryb „tylko głosy wielojęzyczne” pozostał pojedynczą listą bez podziału na języki (lista języków jest wtedy ukrywana).
• Dodano konfigurację głosu dialogów w Opcje > Głos z pełną nawigacją klawiszem Tab, opartą na tym samym modelu głosów co główny interfejs (silnik, filtr języka Edge, głos oraz etykietowane szybkość/ton/głośność); dodano też opcjonalny drugi głos dialogów z tymi samymi kontrolkami (silnik, filtr języka Edge, głos, szybkość/ton/głośność) do naprzemiennego czytania dialogów; reguły dialogów są zapisywane w konfiguracji `.ini`, bez modyfikowania tekstu dokumentu.
• Ulepszono etykietę Cofnij: pozycja Edycja > Cofnij pokazuje teraz, co zostanie cofnięte (np. edycja tekstu, cytowanie/odcytowanie linii lub wstawienie tagu głosu), pozostając niedostępna, gdy nie ma czego cofać.
Poprawki błędów
• Naprawiono obsługę otwierania RTF: pliki `.rtf` są teraz wyodrębniane i wyświetlane jako czytelny tekst, a nie surowy znacznik RTF (np. `{\\rtf1...}`).
• Naprawiono otwieranie chińskich plików tekstowych kodowanych jako GB18030/GBK: Sonarpad poprawnie je wykrywa i dekoduje, eliminując nieczytelny tekst (mojibake).
• Ulepszono tworzenie audiobooków M4B o metadane i znaczniki rozdziałów; naprawiono problem „chipmunk” (zbyt wysoki/szybki głos) w generowanych plikach M4B.
• Naprawiono interfejs bitrate w oknie zapisu audiobooka: usunięto teksty zakodowane na stałe po włosku i dodano 64 kbps do listy wybieralnych bitrate.
• Naprawiono „Zapisz wszystko” (Ctrl+Shift+S): wszystkie otwarte zmodyfikowane dokumenty są teraz wykrywane niezawodnie (także nowe/niezapisane karty), a zapis wszystkich działa poprawnie dla każdego pliku, otwierając „Zapisz jako”, gdy to potrzebne.
• Poprawiono kolejność artykułów RSS z Google News: gdy data publikacji jest dostępna, artykuły są teraz wyświetlane od najnowszego do najstarszego.
• Poprawiono powiązanie etykiet NVDA w oknie słownika: pole wyszukiwania i lista języka ogłaszają teraz właściwe etykiety.
• Poprawiono obsługę klawiatury w oknie Właściwości RSS/Podcast: Tab/Shift+Tab przechodzą teraz do przycisku OK, Enter aktywuje OK, Esc bezpiecznie zamyka okno, a fokus poprawnie wraca do listy RSS/Podcast.
• Poprawiono historię cofania w RSS/Podcast: Ctrl+Z obsługuje teraz wielopoziomowe cofanie usunięć (artykułów/odcinków i źródeł), a nie tylko ostatniej akcji.
• Ulepszono komunikaty usuwania w RSS/Podcast dzięki jawnym ogłoszeniom (usunięto RSS, usunięto artykuł RSS, usunięto odcinek podcastu).
• Ulepszono zachowanie fokusu po usunięciu/cofnięciu w RSS/Podcast: w RSS w razie potrzeby niezawodnie wybierany jest pierwszy kanał, a powtarzanie komunikatów czytnika ekranu podczas opóźnionej ponownej selekcji zostało ograniczone.

Wersja 0.6.6 – 2026-02-13
Ulepszenia
• Dodano „Automatyczne formatowanie dla TTS” w menu Edycja, aby szybko przygotować tekst do odczytu (usuwa markdown/cudzysłowy i scala połamane linie).
• Ulepszono wstawianie tagów głosu: gdy tekst jest zaznaczony, tagi są teraz poprawnie nakładane zarówno na pojedynczą linię, jak i na zaznaczenie wielowierszowe.
• Dodano opcję w ustawieniach Audio, aby wybrać domyślny folder zapisu audiobooków (domyślnie: Dokumenty\\Sonarpad Audiobooks).
• W oknie zapisu audiobooka, gdy aktywny jest podział na części, dodano nową opcję (włączoną domyślnie) tworzenia dedykowanego podfolderu dla wygenerowanych części.
• Eksport audiobooków zapisuje teraz MP3 w stereo z bitrate wybranym przez użytkownika dla głosów Edge, SAPI5 i SAPI4.
• Dodano obsługę głosów SAPI5 32-bit przez bridge, aby można było używać także głosów dostępnych tylko w silnikach 32-bit.
• Przeniesiono funkcje głosowe do dedykowanego menu „Głos i audio” oraz dodano/doprecyzowano opcję „Konwertuj audio”, która służy do konwersji dowolnego obsługiwanego pliku multimedialnego do MP3, AAC, OGG, Opus, FLAC, WAV i AIFF.
• Dodano usuwanie pojedynczych artykułów RSS i pojedynczych odcinków podcastów (klawisz Delete + menu kontekstowe z potwierdzeniem), bez usuwania całego źródła RSS/podcastu, wraz z cofnięciem ostatniego usunięcia (pojedynczy artykuł/odcinek lub całe źródło RSS/podcastu).
• Dodano eksport źródeł RSS do OPML w oknie RSS, aby łatwo zapisać i ponownie zaimportować aktualne źródła.
• Dodano funkcję „Wyszukaj RSS po słowie kluczowym” w oknie RSS: po wpisaniu słowa kluczowego Sonarpad automatycznie generuje adres RSS Google News i otwiera okno dodawania źródła z już uzupełnionymi polami, dzięki czemu feed tematyczny można utworzyć jednym krokiem.
• Dodano tłumaczenie serbskie dzięki Mila Kuran.
• Dodano tłumaczenie ukraińskie dzięki Ivan Shtefuriak.
• Dodano otwieranie wielu plików multimedialnych naraz: po otwarciu kilku plików tworzona jest kolejka odtwarzania zamiast zastępowania bieżącego pliku.
• Dodano skróty zmiennego przewijania podczas odtwarzania: przy bazie 1 minuty strzałka lewo/prawo przewija o 60 s, Shift+strzałka lewo/prawo o 20 s, a Ctrl+strzałka lewo/prawo o 3 minuty.
• Dodano skróty do poprzedniego/następnego utworu w odtwarzaczu: Ctrl+PageUp i Ctrl+PageDown.
• Dodano opcję „Reset głośności” i zgrupowano akcje resetu w dedykowanym podmenu „Reset” w Odtwarzaniu, razem z „Reset prędkości” i „Reset tonu”.
• Ulepszenia instalatora: setup.exe pozwala teraz wybrać między skojarzeniem wszystkich obsługiwanych typów plików a ręcznym wyborem rozszerzeń; MSI również udostępnia wybór per rozszerzenie w drzewie funkcji (domyślnie bez zmian: wszystko włączone).
• Dodano nowe menu „Okno” z opcją „Otwarte dokumenty...”, aby szybko przełączać się między aktualnie otwartymi plikami.
• Zaktualizowano opcję Widok > Czcionka: pełny selektor został zastąpiony szybkim podmenu z popularnymi czcionkami (Arial, Calibri, Consolas, Segoe UI, Tahoma, Verdana, Times New Roman, Georgia), z zachowaniem aktualnego rozmiaru tekstu.
• Ulepszono odczyt RSS i podcastów dzięki dwóm osobnym komunikatom: węzły źródeł ogłaszają „nowe elementy”, gdy feed/podcast ma nowości, a pojedyncze artykuły RSS i odcinki podcastów ogłaszają „nieprzeczytane”/„nieodtworzone”; to zachowanie można wyłączyć w Opcjach.
Poprawki błędów
• Naprawiono wyodrębnianie tekstu EPUB dla książek zawierających komentarze HTML inline (<!-- ... -->): tekst rozdziałów jest teraz poprawnie parsowany zamiast być częściowo lub całkowicie pomijany.
• Naprawiono słownik Wiktionary dla języka hiszpańskiego i obsługę cache słownika: słowa takie jak „agua” są teraz poprawnie znajdowane, a stare wpisy „nie znaleziono słowa” nie są już ponownie używane.
• Naprawiono kodowanie przy imporcie artykułów RSS dla niektórych hiszpańskich źródeł (np. El Mundo): akcenty i „ñ” są teraz poprawnie zachowywane w tymczasowym edytorze.
• Naprawiono dekodowanie ANSI dla plików środkowoeuropejskich (np. czeski/polski): Sonarpad lepiej rozróżnia teraz UTF-8 i ANSI oraz wybiera właściwą stronę kodową (w tym Windows-1250), dzięki czemu znaki diakrytyczne nie są zniekształcone.
• Naprawiono zapisywanie źródeł RSS z parametrami w URL (np. `rss.aspx?c=...`): takie feedy są teraz poprawnie zapisywane i przywracane po ponownym uruchomieniu Sonarpad.
• Naprawiono otwieranie plików wskaźnikowych Google Drive (`.gdoc`, `.gsheet`, `.gslides`) z menu kontekstowego Eksploratora: gdy bezpośredni odczyt kończył się błędem „Incorrect function (os error 1)”, Sonarpad używa teraz fallbacku shell-open i dokument otwiera się poprawnie.
• Naprawiono odczyt starszych plików Excel `.xls` (Excel 2010): stare pliki binarne są teraz poprawnie wykrywane i dekodowane zamiast pokazywać uszkodzony tekst (np. `ÐÏ_à¡±...`).
• Naprawiono sposób ogłaszania błędów pisowni: błędy są teraz ponownie odczytywane podczas późniejszego przeglądania tekstu, a ten sam błąd jest znów zgłaszany po usunięciu i ponownym wpisaniu.
• Naprawiono operacje tekstowe na liniach (np. Ctrl+Q / Ctrl+Shift+Q, sortowanie/odwracanie/unikalne/łączenie linii): po zaznaczeniu jednej linii przez Shift+Strzałka w dół sąsiednie linie nie są już łączone ani obcinane.
• Naprawiono działanie wielowierszowe operacji liniowych (Ctrl+Q / Ctrl+Shift+Q i narzędzia pokrewne): gdy RichEdit zwraca separatory linii jako samo CR, są one teraz poprawnie normalizowane i przetwarzane są wszystkie zaznaczone linie bez ucinania pierwszego znaku.
• Rozszerzono normalizację wejścia TTS o widoczne symbole spacji/tabulatora/nowej linii (␠/U+2420, ␣/U+2423, ␉/U+2409, ␊/U+240A, ␍/U+240D, ␤/U+2424), które przy głosach wielojęzycznych mogły powodować powtarzanie akapitów.
• Dopracowano sanitizację tekstu dla Edge TTS przez jedną, wspólną ścieżkę walidacji: normalizacja nietypowych/niewidocznych spacji, skracanie długich sekwencji interpunkcji (np. "...", "!!!", "???") oraz pomijanie fragmentów złożonych wyłącznie z interpunkcji, aby uniknąć pętli odtwarzania.
• Naprawiono komunikat czasu odtwarzania (Ctrl+I) dla strumieni MP3/podcast: bieżący czas jest teraz ograniczany do długości ścieżki, a odtwarzanie zatrzymuje się automatycznie, gdy pozycja wyjdzie poza koniec.
• Ulepszono pokrycie lokalizacji instalatora: setup.exe zawiera teraz także czeski, polski, francuski i serbski, a MSI pozostaje pojedynczym pakietem en-US, aby uniknąć zamieszania w wydaniach.
• Naprawiono czyszczenie podczas deinstalacji wpisów menu kontekstowego: „Otwórz za pomocą Sonarpad” jest teraz usuwane niezawodnie, także w starszych scenariuszach rejestru.
• Naprawiono niezawodność pauzy/wznawiania w SAPI5: pauza pod F4 działa teraz poprawnie, a wznowienie wraca do oczekiwanego miejsca zamiast startować od początku.
• Naprawiono przepływ pauza + przewijanie + wznowienie w odtwarzaniu multimediów: po pauzie i przewinięciu Strzałka lewo/prawo naciśnięcie Spacji niezawodnie wznawia od bieżącej pozycji zamiast zatrzymywać odtwarzanie lub uruchamiać je od początku.

Wersja 0.6.5 – 2026-02-07
Ulepszenia
• Poprawiona wersja hiszpańska dzięki Arturo Fernandez Rivas.
• Dodano opcję dzielenia audiobooków EPUB na rozdziały.
• Importy RSS używają teraz dedykowanej tymczasowej karty (zlokalizowany tytuł); Zapisz jako zamienia ją w zwykły dokument.
• Komunikaty czytnika ekranu są teraz również wysyłane do JAWS, gdy jest dostępny.
Poprawki błędów
• Odczyt od kursora (F5) teraz zaczyna się dokładnie w miejscu kursora. Wcześniej mógł startować kilka linii wyżej, bo offset kursora nie odpowiadał pozycjom CRLF/UTF-16.
• Naprawiono problem z odświeżaniem: przy pisaniu na zaznaczeniu wcześniejszy tekst mógł znikać do czasu przesunięcia zaznaczenia.
• Poprawiono parser rozdziałów EPUB: strony okładki lub tylko z obrazami nie generują już odczytu CSS (np. "padding") ani tytułów „Sconosciuto”.
• Naprawiono błąd przy dzieleniu audiobooków z EPUB według czasu: Edge TTS mógł się wyłożyć na pustych lub zbyt długich fragmentach ("Edge audio not sent").
• Artykuły RSS teraz dekodują encje HTML (np. &quot;, &amp;, &lt;, &gt;).
• Zapis/Zapisz jako teraz podpowiada nazwę istniejącego pliku przy zapisie formatów nienadpisywalnych (np. EPUB), zamiast pierwszej linii.
• Naprawiono problem, przez który podcasty z nowymi odcinkami nie były oznaczane jako nieodtworzone, oraz zmieniono „Nieodsłuchane” na „Nieodtworzone” jako bardziej profesjonalne.

Wersja 0.6.4 – 2026-02-05
Ulepszenia
• Program został przemianowany na Sonarpad, aby podkreślić dźwięk i audio jako klucz tego programu.
• Dodano wybór ścieżek audio w menu Odtwarzanie dla plików multimedialnych z wieloma ścieżkami audio (np. MKV z wieloma językami).
• Podcasty teraz wyraźnie wskazują te nieprzesłuchane z prefiksem „Nieprzesłuchane" przed nazwą.
• Nowy system tagów do zmiany głosu w tekście. Przykłady:
  - Głosy Microsoft (Edge): <voice edge it-IT-IsabellaNeural>Cześć</voice>
  - Głosy SAPI5: <voice sapi5 Microsoft Helena Desktop>Cześć</voice>
  - Głosy SAPI4: <voice sapi4 #1>Cześć</voice>
  - Z prędkością/tonem/głośnością: <voice edge it-IT-ElsaNeural speed=-20 pitch=-5 volume=-10>Cześć</voice>
• Rozszerzono kategorie podcastów.
• Dodano opcję w menu kontekstowym tworzenia audiobooka z zaznaczenia.
• Dodano podział audiobooka według długości, z możliwością wyboru nazwy pierwszego pliku.
• Zlokalizowano etykietę autora w odczycie artykułów (np. "by", "di", "par").
• Dodano opcje wcięć (tabulatory/spacje z szerokością) oraz Tab/Shift+Tab do wcinania/odwcinania zaznaczonych linii.
• Poprawiono czyszczenie Markdown: obsługa wypunktowań „*” gdy zachowanie list jest wyłączone.
Poprawki błędów
• Naprawiono błąd, przez który audiobooki SAPI4 mogły być tworzone inaczej niż oczekiwano.
• Okno Znajdź w plikach: naciśnięcie Enter na wyniku otwiera teraz w prawidłowej pozycji fragmentu, a Esc wraca do wyników.
• Okno Opcje: poprawiono układ wizualny kart Ogólne, Głos, Edytor i Audio, aby uniknąć brakujących lub uciętych kontrolek.
• Naprawiono problem z zakładkami podczas zmiany prędkości odtwarzania.
• Naprawiono problem z Podcast Index i kategoriami, które nie wyświetlały się poprawnie.
• Naprawiono problem z apostrofem rozbijającym czytanie: nie ma już osobnego czytania dialogów, używane są tagi głosu.

Wersja 0.6.3 – 30.01.2026
Ulepszenia
• Ulepszone wykrywanie mikrofonu.
• Dodano natychmiastowe odtwarzanie dla wszystkich formatów.
Poprawki błędów
• Naprawiono awarię w oknie kategorii podcastów.

Wersja 0.6.2 – 30.01.2026
Nowe funkcje
• Dodano obsługę wykonywania plików (Shift+F5). Użytkownicy mogą wybrać interpreter (np. python) w Opcjach, wyszukać go na komputerze, a naciśnięcie Shift+F5 uruchamia bieżący skrypt. Pliki HTML otwierają się w przeglądarce.
• Dodano obsługę plików wskaźników Google Docs (.gdoc, .gsheet, .gslides), które automatycznie otwierają się w domyślnej przeglądarce.
• Dodano obsługę formatu audiobooków M4B (Apple/AAC).
• Dodano opcję "Pokaż odcinki" w menu kontekstowym wyników wyszukiwania podcastów, aby przeglądać i odtwarzać odcinki bez subskrypcji.
• Dodano funkcję "Idź do linii" (menu Edycja lub Ctrl+J), aby szybko przejść do konkretnego numeru linii.
• Dodano opcje menu kontekstowego do porządkowania kanałów RSS i podcastów (alfabetycznie lub według daty).
• Dodano domyślne wietnamskie kanały RSS.
• Dodano pole testowe mikrofonu w oknie nagrywania, aby sprawdzić poziomy przed rozpoczęciem.
• Dodano "Pokaż opis" dla odcinków podcastów w menu kontekstowym.
• Dodano obsługę rozszerzonych formatów audio/wideo przez FFmpeg: mkv, avi, mov, m4v, webm, mpg, ts, wmv, flv, vob, 3gp, flac, ogg, wma, aiff.
• Dodano obsługę zsynchronizowanego odczytu napisów (srt, vtt, ass, sub, sbv, lrc, smi) za pomocą NVDA lub wybranego głosu. Program szuka pliku napisów o tej samej nazwie co plik multimedialny. Dodano opcje "Importuj napisy" i "Usuń napisy" w menu Odtwarzanie dla plików o różnych nazwach.
• Dodano skojarzenia plików dla wszystkich nowych obsługiwanych formatów audio/wideo w menu kontekstowym "Otwórz w Sonarpad".
• Dodano ustawienie regulacji wysokości dźwięku dla dowolnego pliku.
• Dodano opcję w Ustawieniach ogólnych, aby włączyć lub wyłączyć anonimowe raporty o błędach. Dodano wpis w menu Pomoc, aby utworzyć diagnostyczny plik ZIP.
• Dodano opcję używania innego głosu dla dialogów, zarówno do czytania na żywo, jak i tworzenia audiobooków.
• Dodano przeglądarkę kategorii podcastów do eksplorowania podcastów według kategorii (biznes, sztuka, sport itp.).
Ulepszenia
• Otwarcie pliku audio/wideo z Eksploratora otwiera teraz bezpośrednio widok odtwarzacza zamiast edytora tekstu.
• Usunięto monit o OCR dla niedostępnych plików PDF; OCR jest teraz wykonywany automatycznie, aby poprawić szybkość i wrażenia użytkownika.
• Ulepszono Dostępny Terminal: odczyt NVDA pamięta teraz ostatnio przeczytaną linię dla lepszej ciągłości.
• SAPI 4: Tworzenie audiobooków jest teraz w pełni zrównoleglone i prawie natychmiastowe. Dodano monit o wybór liczby współbieżnych procesów.
• SAPI 4: Wyeliminowano wąskie gardło konwersji WAV do MP3 poprzez równoległe konwertowanie fragmentów podczas syntezy.
• SAPI 4: Ulepszono obsługę błędów i automatyczne czyszczenie plików tymczasowych.
• Okno Znajdź: Zmieniono nazwę "Regex" na "Wyrażenie regularne" dla jasności i dodano brakujące tłumaczenia dla opcji wyszukiwania.
• Audiobooki M4B: Lepsza obsługa wyjścia; podział na części/znaczniki tworzy teraz pojedynczy plik M4B z metadanymi rozdziałów, w tym tytułem i autorem.
• Odtwarzacz: Naprawiono precyzję zakładek i ogłaszania czasu, gdy prędkość odtwarzania nie wynosi 1.0x.
• Przywrócono nawigację Ctrl+Tab i Ctrl+Shift+Tab w Opcjach.
• Dodano opcję w menu Odtwarzanie, aby natychmiast zresetować prędkość do Normalnej (1.0x).
• Zaktualizowano wszystkie zależności do najnowszych wersji dla lepszej wydajności i stabilności.
• Zintegrowano FFmpeg z dynamicznym ładowaniem DLL, aby zapewnić kompatybilność bez blokowania uruchamiania.
• Zaktualizowano filtry pobierania podcastów, aby uwzględnić nowe formaty audio/wideo.
• Zablokowano zapisywanie plików audio/wideo przez Ctrl+S, aby uniknąć uszkodzenia.
• Ulepszono import transkrypcji YouTube, czyniąc go bardziej odpornym i niezawodnym.
• Ulepszono odporność dzielenia audiobooków na części, zapewniając, że żaden tekst nie zostanie utracony.
• Instalator jest teraz w pełni wielojęzyczny, obsługując włoski, angielski, hiszpański, portugalski, szwedzki i wietnamski w oparciu o język systemu użytkownika. Angielski jest domyślny dla nieobsługiwanych systemów.
• Kategorie podcastów: naciśnięcie Enter na kategorii potwierdza teraz wybór (odpowiednik przycisku OK).
• Ulepszono system wykrywania zawieszania, aby uniknąć fałszywych alarmów, gdy otwarte są modalne okna dialogowe (komunikaty o błędach, "nie znaleziono tekstu").
Poprawki
• Naprawiono błąd, przez który dziennik zmian nie otwierał się przy starcie.
• Naprawiono błąd, przez który monit o OCR nie pojawiał się dla niedostępnych plików PDF otwieranych z Eksploratora.
• Naprawiono błąd przy starcie, który mógł powodować utratę fokusu lub zamknięcie okna natychmiast po otwarciu.
• Naprawiono krytyczny błąd w wyszukiwaniu regex, który uniemożliwiał znalezienie tekstu, w tym problemy z "Wyszukiwaniem cyklicznym" i opcją "Kropka odpowiada nowej linii" z zakończeniami linii Windows.
Lokalizacja
• Dodano tłumaczenie na język polski.
• Dodano tłumaczenie na język francuski.
• Dodano tłumaczenie na język czeski (dzięki Radkowi Žaludowi i Jiri Holzingerowi).

Wersja 0.6.1 – 20.01.2026
Poprawki
• Naprawiono błąd, przez który włączenie "Pokaż głosy w edytorze" powodowało zatrzymanie odtwarzania podcastu.
• Naprawiono problem, przez który niektórych podcastów nie można było dodać przez URL, ponieważ URL był ucinany.
• Naprawiono błąd, przez który normalne adresy URL nie mogły być już dodawane w funkcji kanału RSS.
• Naprawiono problem, przez który opcja języka Wikipedii była wyświetlana wielokrotnie w różnych zakładkach ustawień.
• Usunięto tworzenie plików debugowania, które były nieprawidłowo generowane nawet w trybie release.
Ulepszenia
• Ulepszono obsługę głosów Microsoft, które teraz używają dedykowanej metody odtwarzania z innym user agentem.
• Dodano obsługę plików MP4.

Wersja 0.6.0 – 20.01.2026
Nowe funkcje
• Dodano sprawdzanie pisowni. Z menu kontekstowego użytkownicy mogą sprawdzić, czy bieżące słowo jest poprawne, a jeśli nie, uzyskać sugestie pisowni.
• Dodano import i eksport podcastów przez pliki OPML.
• Dodano obsługę wyszukiwania Podcast Index oprócz iTunes. Użytkownicy mogą wprowadzić swój darmowy klucz API i sekret (generowane tylko przy użyciu adresu e-mail).
• Dodano obsługę głosów SAPI4, zarówno do czytania w czasie rzeczywistym, jak i tworzenia audiobooków.
• Dodano automatyczny fallback OCR dla niedostępnych plików PDF: gdy nie znaleziono tekstu do wyodrębnienia, dokument jest rozpoznawany przez OCR.
• Dodano obsługę słownika przy użyciu Wiktionary. Naciśnięcie klawisza Aplikacji pokazuje definicje, a gdy dostępne, synonimy i tłumaczenia na inne języki.
• Dodano import artykułów z Wikipedii z wyszukiwaniem, wyborem wyników i bezpośrednim importem do edytora.
• Dodano skrót Shift+Enter w module RSS, aby otworzyć artykuł bezpośrednio na oryginalnej stronie internetowej.
Ulepszenia
• Wybór mikrofonu jest teraz zawsze respektowany przez aplikację.
• W oknie podcastów naciśnięcie Enter na odcinku teraz natychmiast ogłasza "ładowanie" przez NVDA, aby potwierdzić akcję.
• W wynikach wyszukiwania podcastów naciśnięcie Enter teraz subskrybuje wybrany podcast.
• Poprawiono i ulepszono etykiety dla skrótów Ctrl+Shift+O i Podcast Ctrl+Shift+P.
• Prędkość i głośność odtwarzania są teraz zapisywane w ustawieniach i zachowywane dla wszystkich plików audio.
• Dodano dedykowany folder pamięci podręcznej dla odcinków podcastów. Użytkownicy mogą zachować odcinki przez "Zachowaj podcast" w menu Odtwarzanie. Pamięć podręczna jest automatycznie czyszczona po przekroczeniu rozmiaru zdefiniowanego przez użytkownika (Opcje → Audio).
• Znacznie ulepszono pobieranie artykułów RSS przy użyciu podszywania się pod libcurl z profilami Chrome i iPhone, zapewniając kompatybilność z ~99% stron.
• Dodano stan przeczytany / nieprzeczytany dla artykułów RSS, z wyraźnym wskazaniem na liście RSS.
• Zamień wszystko teraz raportuje liczbę wykonanych zamian.
• Dodano przycisk Usuń podcast podczas nawigacji po bibliotece podcastów za pomocą Tab.
Poprawki
• Usunięto zbędny wpis "oczekująca aktualizacja" z menu Pomoc (aktualizacje są już obsługiwane automatycznie).
• Naprawiono błąd, przez który naciśnięcie Ctrl+S na otwartym pliku MP3 zapisywało i uszkadzało plik.
• Naprawiono problem z interfejsem użytkownika, gdzie "Audiobooki wsadowo" były wyświetlane jako "(B)… Ctrl+Shift+B" (usunięto zbędną etykietę).
• Naprawiono inteligentne cudzysłowy: po włączeniu normalne cudzysłowy są teraz poprawnie zastępowane inteligentnymi cudzysłowami.
• Naprawiono błąd, przez który użycie "Idź do zakładki" resetowało prędkość odtwarzania do 1.0.
• Naprawiono problem, przez który już pobrane odcinki podcastów były pobierane ponownie zamiast używać wersji z pamięci podręcznej.
Skróty klawiszowe
• F1 otwiera teraz Przewodnik pomocy.
• F2 sprawdza teraz dostępność aktualizacji.
• F7 / F8 skaczą teraz do poprzedniego lub następnego błędu pisowni.
• F9 / F10 szybko przełączają między ulubionymi głosami.
Ulepszenia deweloperskie
• Błędy nie są już milcząco pomijane: usunięto wszystkie wzorce let _ =, a błędy są teraz jawnie obsługiwane (propagowane, logowane lub obsługiwane z fallbackami w stosownych przypadkach).
• Projekt teraz nie kompiluje się, jeśli są ostrzeżenia: zarówno cargo check, jak i cargo clippy muszą przejść czysto, z zaostrzonymi lintami i usuniętymi allow tam, gdzie to możliwe.
• Usunięto niestandardowe implementacje, takie jak pomocniki w stylu strlen / wcslen. Długości ciągów i buforów UTF-16 są teraz wyznaczane z danych posiadanych przez Rust zamiast skanowania pamięci.
• Obsługa DLL została uporządkowana i skonsolidowana wokół libloading, unikając niestandardowej logiki ładowania i parsowania PE.
• Usunięto ręcznie pisane pomocniki parsowania bajtów; całe parsowanie bajtów używa teraz standardowych from_le_bytes / from_be_bytes na sprawdzonych wycinkach.
Te zmiany zmniejszają niepotrzebne użycie unsafe, eliminują potencjalne niezdefiniowane zachowanie i sprawiają, że baza kodu jest bardziej idiomatyczna, solidna i łatwa w utrzymaniu.

Wersja 0.5.9 - 13.01.2026
Nowe funkcje
• Dodano zmianę kolejności RSS z menu kontekstowego (góra/dół/do pozycji) ze sprawdzaniem nieprawidłowej pozycji.
• Dodano menu kontekstowe artykułu z otwieraniem oryginalnej strony i udostępnianiem przez WhatsApp, Facebook i X.
• Dodano skrót Esc, aby powrócić z importowanych artykułów do listy RSS.
• Dodano tryb podcastów: wyszukiwanie, subskrypcja, słuchanie; zmiana kolejności subskrypcji; Esc zatrzymuje odtwarzanie i wraca do listy; Enter na odcinku rozpoczyna odtwarzanie.
• Dodano kontrolę prędkości odtwarzania dla podcastów i plików MP3.
• Dodano Ctrl+T, aby przejść do określonego czasu.
• Dodano przycisk podglądu głosu za polem wyboru głośności.
• Dodano wyszukiwanie i zamianę za pomocą wyrażeń regularnych (styl Notepad++).
• Dodano import RSS z plików OPML i TXT.
• Dodano opcję włączenia "Otwórz w Sonarpad" w Eksploratorze plików, w tym w wersjach portable.
Ulepszenia
• Ulepszono wybór prędkości/tonu/głośności głosu, respektując maksymalne limity TTS.
• Różne ulepszenia RSS, aby pobierać wszystkie artykuły bez przesuwania fokusu NVDA podczas aktualizacji.
• Ulepszono odtwarzanie dźwięku dzięki dedykowanemu menu, ogłaszaniu czasu Ctrl+I i głośności do 300%.
• Dodano brakujące skróty dla niektórych funkcji.
• Zreorganizowano menu Edycja z podmenu czyszczenia tekstu.
• Zreorganizowano Opcje w zakładki, z nawigacją Ctrl+Tab i Ctrl+Shift+Tab.
• Czytnik RSS pobiera teraz pełną treść artykułu, pasującą do widoku przeglądarki.
Poprawki
• Naprawiono usuwanie cyfr na początku linii podczas czyszczenia Markdown.
• Naprawiono wyzwalanie cofania przez AltGr+Z.
• Naprawiono anulowanie nagrywania audiobooka, aby zatrzymywało się szybko.
Lokalizacja
• Dodano tłumaczenie wietnamskie (dzięki Anh Đức Nguyễn).

Wersja 0.5.8 - 10.01.2026
Nowe funkcje
• Dodano regulację głośności dla mikrofonu i dźwięku systemowego podczas nagrywania podcastów.
• Dodano nową funkcję importu artykułów ze stron internetowych lub kanałów RSS, w tym najważniejsze kanały dla każdego języka.
• Dodano funkcję usuwania wszystkich zakładek dla bieżącego pliku.
• Dodano funkcję usuwania zduplikowanych linii i zduplikowanych kolejnych linii.
• Dodano funkcję zamykania wszystkich kart lub okien z wyjątkiem bieżącego.
• Dodano wpis Darowizny w menu Pomoc dla wszystkich języków.
Ulepszenia
• Ulepszono dostępny terminal, aby zapobiec niektórym awariom.
• Ulepszono i naprawiono klawisze dostępu i skróty klawiaturowe w całej aplikacji.
• Naprawiono problem, przez który zamknięcie okna odtwarzania audio nie zatrzymywało odtwarzania.
• Dodano okna dialogowe potwierdzenia dla ważnych działań (np. usuń zduplikowane linie, usuń łączniki na końcu linii, usuń wszystkie zakładki w bieżącym pliku). Okno dialogowe nie jest wyświetlane, gdy akcja nie ma zastosowania.
• Dodano możliwość usuwania kanałów/stron RSS z biblioteki poprzez wybranie ich i naciśnięcie Delete.
• Dodano menu kontekstowe w oknie RSS do edycji lub usuwania kanałów/stron RSS.
• Usunięto ustawienie przenoszenia ustawień do bieżącego folderu; aplikacja teraz obsługuje to automatycznie na podstawie lokalizacji (jeśli folder exe nazywa się "sonarpad portable" lub exe znajduje się na dysku wymiennym, ustawienia trafiają do folderu exe w `config`, w przeciwnym razie `%APPDATA%\Sonarpad`, z fallbackiem do exe `config`, jeśli preferowany folder nie jest zapisywalny).

3. Dodano opcjonalną usługę Sonarpad AI do audiodeskrypcji z AI. Użytkownicy mogą nadal korzystać z własnego klucza API Gemini albo wybrać usługę Sonarpad i wpisać osobisty kod Sonarpad. Kod jest chroniony przez Windows DPAPI. W trybie usługi przygotowane fragmenty wideo są wysyłane bezpośrednio z komputera użytkownika do Google przez tymczasowy adres URL przesyłania Google; sonarpad.com nie otrzymuje ani nie przechowuje danych wideo. Backend jedynie autoryzuje dostęp, wymusza model Gemini/poziom Standard i limity użycia, rozlicza wykorzystanie oraz zwraca odpowiedź Gemini.

Version 0.5.7 - 2026-01-05
New features
• Added Batch Audiobooks feature to convert multiple files/folders at once.
• Added support for Markdown files (.md).
• Added file encoding selection when opening text files.
• Added option in the accessible terminal to announce new lines with NVDA.
Improvements
• Audiobook recording now saves natively to MP3 when selected.
• User can now choose the position of the "unsaved changes" asterisk (*) in the window title.
• Improved the update system robustness across different scenarios.
• Added "Remove Hyphens" in Edit menu to fix OCR line-endings.

Version 0.5.6 - 2026-01-04
Fixes
  Improved Find in Files so pressing Enter opens the file exactly at the selected snippet.
Improvements
  Added PPT/PPTX support (open as text).
  Opening non-text formats now saves as .txt to avoid formatting corruption (PDF/DOC/DOCX/EPUB/HTML/PPT/PPTX).
  Added podcast recording from microphone and system audio (File menu, Ctrl+Shift+R).

Version 0.5.5 – 2026-01-03
New features
• Added an accessible terminal optimized for large output and screen readers (Ctrl+Shift+P).
• Added a setting to save user settings in the current folder (portable mode).
Fixes
• Improved Find in Files snippets so the preview stays aligned with the match.

Version 0.5.4 – 2026-01-03
Improvements
• Fixed Normalize Whitespace (Ctrl+Shift+Enter).
• Added HTML/HTM support (open as text).

Version 0.5.3 – 2026-01-02
New features
• Added Find in Files.
• Added new text tools: Normalize Whitespace, Hard Line Break, and Strip Markdown.
• Added Text Statistics (Alt+Y).
• Added new list commands in the Edit menu:
• Order Items (Alt+Shift+O)
• Keep Unique Items (Alt+Shift+K)
• Reverse Items (Alt+Shift+Z)
• Added Quote / Unquote Lines (Ctrl+Q / Ctrl+Shift+Q).
Localization
• Added Spanish localization.
• Added Portuguese localization.
Improvements
• When an EPUB file is open, Save now automatically switches to Save As and exports the content as a .txt file to prevent EPUB corruption.

## 0.5.2 - 2026-01-01
- Added a changelog.
- Added open-with-Sonarpad options and file associations for supported files during installation.
- Improved message localization (errors, dialogs, audiobook export).
- Added part selection when using "Split audiobook based on text", with a "Require the marker at line start" option.
- Added YouTube transcript import with language selection, timestamp option, and improved focus handling.

## 0.5.1 - 2025-12-31
- Automatic updates with confirmation, improved error handling and notifications.
- Audiobook export improvements (text-based split, SAPI5/Media Foundation, advanced controls).
- TTS improvements (pause/resume, replacement dictionary, favorites).
- View menu and voice/favorites panels, text color and size.
- Default language from system locale and localization improvements.
- CI and Windows packaging (artifacts, MSI/NSIS, cache).

## 0.5.0 - 2025-12-27
- Modular refactor (editor, file handler, menu, search).
- Windows build/packaging workflow and README/license updates.
- Fix TAB navigation in the Help window.

## 0.5 - 2025-12-27
- Preliminary version bump.

## 0.1.0 - 2025-12-25
- Initial release: project structure and README.

10. Fixed segment reanalysis timing when mapping an independently analyzed mini-film back to the original movie. Sonarpad now applies the same small chunk-duration reconciliation used by the normal full analysis to descriptions, visual-evidence timestamps, and protected dialogue intervals, preventing progressive sub-second drift near the end of a chunk from moving narration onto speech.

