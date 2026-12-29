#import "szablon.typ": raport, sref, todo
#import "@preview/fletcher:0.5.8" as fletcher: diagram, edge, node

#show: raport.with(
  title: [Movie Snob -- aplikacja do oceniania filmów],
  course: [Bezpieczeństwo aplikacji webowych],
  authors: (("Kamil Pomykała", "174725"), ("Michał Zielonka", "173745")),
  supervisor: [dr inż. Bartosz Trybus],
)

/*
--------------------
Helpers
--------------------
*/

#let client-fill = rgb("#dbeafe")
#let server-fill = rgb("#fef3c7")
#let data-fill = rgb("#dcfce7")
#let external-fill = rgb("#f1f5f9")

/* Dense table used across the report; paths and types need a smaller font to fit. */
#let data-table(..args) = {
  set text(size: 9pt)
  set par(leading: 0.7em, justify: false)
  table(
    align: left + horizon,
    inset: (x: 5pt, y: 6pt),
    ..args,
  )
}

/* Placeholder for a chapter that belongs to the security part of the report. */
#let michal(body) = todo[(Michał Zielonka) #body]

/* Database table drawn as a diagram node. */
#let entity(name, ..columns) = {
  set text(size: 8pt)
  set par(leading: 0.55em, justify: false)
  align(left, stack(spacing: 6pt, strong(name), line(length: 9em, stroke: 0.5pt), columns.pos().join(linebreak())))
}

/*
--------------------
Start of content
--------------------
*/

= Wstęp <wstep>

== Cel i zakres projektu

Zgodnie z opisem zadania projektowego celem było zaprojektowanie i zaimplementowanie aplikacji webowej z uwzględnieniem zagadnień bezpieczeństwa na każdym etapie prac. Tematem jest Movie Snob -- serwis, w którym użytkownicy wyszukują filmy, wystawiają im oceny, piszą recenzje i komentują opinie innych osób. Dane o filmach pochodzą z zewnętrznego serwisu The Movie Database (TMDB) @tmdb-docs.

Rozdziały #sref(<projekt>)--#sref(<uruchomienie>) opisują aplikację: jej funkcje, architekturę, bazę danych, interfejs HTTP, implementację i sposób uruchomienia. Rozdziały #sref(<model-zagrozen>)--#sref(<dlug>) zawierają analizę bezpieczeństwa. Ścieżki plików podawane w tekście są względne wobec katalogu `app` w repozytorium.

== Podział prac i repozytorium

#figure(
  data-table(
    columns: (auto, 1fr),
    table.header([*Osoba*], [*Zakres prac*]),
    [Kamil Pomykała],
    [projekt i implementacja aplikacji, baza danych, integracja z TMDB, testy automatyczne, obraz Docker i CI, rozdziały #sref(<projekt>)--#sref(<uruchomienie>) raportu],

    [Michał Zielonka],
    [analiza bezpieczeństwa: model zagrożeń, OWASP Top 10:2025, podatności komponentów, scenariusz wdrożenia, weryfikacja zabezpieczeń i dług bezpieczeństwa, rozdziały #sref(<model-zagrozen>)--#sref(<dlug>) raportu],
  ),
  caption: [Podział prac w zespole],
) <tab-podzial>

Repozytorium projektu: #link("https://github.com/Akasiek/movie-snob").

= Projekt aplikacji <projekt>

== Przeznaczenie i funkcje <funkcje>

Movie Snob jest przeznaczony dla osób, które chcą prowadzić publiczny dziennik obejrzanych filmów i czytać opinie innych. Treści są publiczne: przeglądanie nie wymaga konta, a logowanie jest potrzebne dopiero do ich tworzenia. Aplikacja udostępnia następujące funkcje:

- wyszukiwanie filmów i strona filmu z opisem, obsadą, średnią ocen i recenzjami;
- strona główna z filmami popularnymi w danym tygodniu i najnowszymi ocenami;
- ocena filmu w skali od 1 do 10 z opcjonalną recenzją, którą można oznaczyć jako zawierającą spoilery;
- polubienia i komentarze pod ocenami;
- publiczny profil z listą ocen użytkownika;
- rejestracja, logowanie, odzyskiwanie hasła, zmiana nazwy i hasła oraz usunięcie konta;
- moderacja, czyli usuwanie ocen, recenzji i komentarzy przez administratora.

Każdy użytkownik może ocenić dany film tylko raz, a ponowne wysłanie formularza aktualizuje istniejącą ocenę. Polubić i skomentować można każdą ocenę, także bez recenzji.

== Architektura systemu <architektura>

Aplikacja składa się z frontendu w Vue 3, backendu w języku Rust i relacyjnej bazy PostgreSQL. Backend jest jednym procesem, który obsługuje żądania HTTP, realizuje logikę biznesową i kontroluje dostęp. Przepływ danych przedstawia @fig-architektura. Czerwona linia przerywana otacza środowisko serwerowe. Połączenia, które ją przecinają, przechodzą przez granicę zaufania, czyli łączą środowiska o różnym poziomie zaufania.

Vue działa w przeglądarce, a nie na serwerze. Backend wskazuje w odpowiedzi komponent do wyświetlenia i jego dane, a widok tworzy z nich przeglądarka. Przy pierwszym wejściu odpowiedzią jest dokument HTML, a przy kolejnych przejściach JSON.

#figure(
  {
    set text(size: 8.5pt)
    set par(leading: 0.6em, justify: false)
    diagram(
      spacing: (9.5em, 5.5em),
      node-stroke: 0.6pt,
      node-shape: fletcher.shapes.rect,
      node-inset: 8pt,
      node((0, 0), [*Przeglądarka* \ uruchamia \ Vue 3 + Inertia], fill: client-fill, name: <browser>),
      node((1, 0), [*Reverse proxy* \ HTTPS (wdrożenie)], fill: server-fill, stroke: (dash: "dotted"), name: <proxy>),
      node((2, 0), [*Backend* \ Rust, port 8000], fill: server-fill, name: <app>),
      node((2, 1), [*PostgreSQL* \ dane, sesje, cache], fill: data-fill, name: <db>),
      node((0, 1), [*Obrazy i czcionki* \ image.tmdb.org \ fonts.bunny.net], fill: external-fill, name: <cdn>),
      node((2, -1), [*TMDB API* \ api.themoviedb.org], fill: external-fill, name: <tmdb>),
      node((1, -1), [*Resend* \ api.resend.com \ (opcjonalnie)], fill: external-fill, stroke: (dash: "dotted"), name: <resend>),
      node(
        enclose: (<proxy>, <app>, <db>),
        stroke: (paint: red.darken(20%), dash: "dashed"),
        inset: 14pt,
        snap: false,
      ),
      edge(<browser>, <proxy>, "-|>", [żądanie HTTPS], label-side: left, label-pos: 42%, shift: 6pt),
      edge(<proxy>, <browser>, "-|>", [HTML / JSON \ (komponent + dane)], label-side: left, label-pos: 58%, shift: 6pt),
      edge(<proxy>, <app>, "<|-|>", [HTTP], label-side: left),
      edge(<app>, <db>, "<|-|>", [SQL], label-side: left),
      edge(<app>, <tmdb>, "<|-|>", [HTTPS, token Bearer], label-side: left, label-pos: 70%),
      edge(<app>, <resend>, "-|>", [HTTPS, e-mail], label-side: left, label-pos: 70%),
      edge(<browser>, <cdn>, "<|-", [HTTPS], label-side: right),
    )
  },
  caption: [Architektura systemu z przepływem danych i granicą zaufania środowiska serwerowego],
) <fig-architektura>

W systemie występują cztery granice zaufania, z których ostatnia leży poza środowiskiem serwerowym:

+ *Przeglądarka -- serwer.* Wszystkie dane od klienta są niezaufane. Backend sprawdza je ponownie, nawet jeśli wcześniej zrobił to formularz.
+ *Backend -- TMDB.* Odpowiedzi pochodzą z systemu poza kontrolą zespołu. Są zamieniane na struktury o określonych typach, a brak odpowiedzi nie zatrzymuje całej aplikacji (podrozdział #sref(<tmdb>)).
+ *Backend -- Resend.* Po włączeniu wysyłki poczty zewnętrzna usługa otrzymuje adres e-mail użytkownika i wiadomość z linkiem do zresetowania hasła.
+ *Przeglądarka -- serwery obrazów i czcionek.* Plakaty i czcionki przeglądarka pobiera bezpośrednio, więc zewnętrzne serwery poznają adres IP użytkownika.

Opis zadania przewiduje REST API i tokeny JWT. Za zgodą prowadzącego zastąpiono je protokołem Inertia i sesjami opartymi na ciasteczkach. Z backendu korzysta tylko jeden klient, czyli własny frontend działający pod tym samym adresem, więc osobne API i tokeny dla innych klientów nie są potrzebne. Sesję zapisaną w bazie serwer może unieważnić natychmiast, a jej identyfikator w ciasteczku `HttpOnly` jest niedostępny dla kodu JavaScript. Kosztem jest odczyt sesji z bazy przy żądaniach oraz konieczność ochrony przed CSRF.

Baza danych działa w tym samym środowisku co backend i w konfiguracji produkcyjnej nie wystawia portu na zewnątrz (podrozdział #sref(<kontenery>)).

== Przypadki użycia <przypadki-uzycia>

Aplikacja rozróżnia gościa, zalogowanego użytkownika i administratora. Autor treści jest szczególnym przypadkiem użytkownika: ma dodatkowe uprawnienia, ale tylko do własnych ocen, polubień i komentarzy. Administrator moderuje treści wszystkich użytkowników. Przypadki użycia przedstawia @fig-przypadki. Każdy kolejny aktor dziedziczy możliwości poprzedniego; wyjątkiem są rejestracja, logowanie i odzyskiwanie hasła, dostępne tylko dla gościa.

#let actor(position, label, name) = node(
  position,
  stack(
    spacing: 3pt,
    align(center, circle(radius: 4pt, stroke: 0.7pt)),
    align(center, box(width: 16pt, height: 20pt, {
      place(line(start: (8pt, 0pt), end: (8pt, 11pt), stroke: 0.7pt))
      place(line(start: (1pt, 4pt), end: (15pt, 4pt), stroke: 0.7pt))
      place(line(start: (8pt, 11pt), end: (2pt, 20pt), stroke: 0.7pt))
      place(line(start: (8pt, 11pt), end: (14pt, 20pt), stroke: 0.7pt))
    })),
    align(center, strong(label)),
  ),
  stroke: none,
  name: name,
)
#let use-case(position, label, name) = node(
  position,
  label,
  shape: fletcher.shapes.ellipse,
  fill: client-fill,
  inset: 9pt,
  name: name,
)

#figure(
  {
    set text(size: 8.5pt)
    set par(leading: 0.55em, justify: false)
    diagram(
      spacing: (9em, 0.5em),
      node-stroke: 0.6pt,
      actor((0, 1), [Gość], <guest>),
      actor((0, 4), [Użytkownik], <user>),
      actor((0, 7), [Autor treści], <author>),
      use-case((1, 0), [Przeglądanie filmów, \ recenzji i profili], <browse>),
      use-case((1, 1), [Wyszukiwanie filmów], <search>),
      use-case((1, 2), [Rejestracja, logowanie, \ odzyskiwanie hasła], <login>),
      use-case((1, 3), [Ocena i recenzja filmu], <rate>),
      use-case((1, 4), [Polubienie i komentarz], <react>),
      use-case((1, 5), [Zarządzanie kontem], <account>),
      use-case((1, 6), [Edycja i usunięcie \ własnej oceny], <own-rating>),
      use-case((1, 7), [Edycja i usunięcie \ własnego komentarza], <own-comment>),
      use-case((1, 8), [Cofnięcie własnego \ polubienia], <own-like>),
      actor((0, 9.5), [Administrator], <admin>),
      use-case((1, 9), [Usunięcie \ cudzej oceny], <any-rating>),
      use-case((1, 10), [Usunięcie \ cudzego komentarza], <any-comment>),
      edge(<admin>, <any-rating>),
      edge(<admin>, <any-comment>),
      edge(<admin>, <author>, "-|>"),
      edge(<guest>, <browse>),
      edge(<guest>, <search>),
      edge(<guest>, <login>),
      edge(<user>, <rate>),
      edge(<user>, <react>),
      edge(<user>, <account>),
      edge(<author>, <own-rating>),
      edge(<author>, <own-comment>),
      edge(<author>, <own-like>),
      edge(<user>, <guest>, "-|>"),
      edge(<author>, <user>, "-|>"),
    )
  },
  caption: [Diagram przypadków użycia; strzałka oznacza dziedziczenie uprawnień],
) <fig-przypadki>

== Role i uprawnienia <uprawnienia>

Uprawnienia zależą od trzech warunków: czy żądanie pochodzi od zalogowanego użytkownika, czy zasób należy do niego i czy ma on rolę administratora. Zestawia je @tab-uprawnienia. Gość i użytkownik różnią się obecnością ważnej sesji, a administratora wyróżnia kolumna `is_admin` w tabeli `users`.

Rolę administratora nadaje i odbiera wyłącznie polecenie `users:admin` uruchamiane na serwerze. Żaden formularz jej nie ustawia, więc przejęcie konta administratora nie pozwala tworzyć kolejnych. Rola jest odczytywana z bazy, a nie z sesji, dlatego jej odebranie działa od następnego żądania. Administrator może usuwać cudze treści, ale nie może ich edytować, ponieważ zmieniony tekst nadal byłby podpisany nazwą autora.

#figure(
  data-table(
    columns: (1fr, auto, auto, auto, auto),
    align: (x, _) => if x == 0 { left + horizon } else { center + horizon },
    table.header([*Operacja*], [*Gość*], [*Użytkownik*], [*Autor treści*], [*Administrator*]),
    [Przeglądanie filmów, recenzji, komentarzy i profili],
    [tak],
    [tak],
    [tak],
    [tak],
    [Rejestracja, logowanie i odzyskiwanie hasła],
    [tak],
    [nie],
    [nie],
    [nie],
    [Wystawienie oceny i recenzji],
    [nie],
    [tak],
    [tak],
    [tak],
    [Polubienie i skomentowanie oceny],
    [nie],
    [tak],
    [tak],
    [tak],
    [Zmiana oceny, recenzji i komentarza],
    [nie],
    [nie],
    [tak],
    [tylko własne],
    [Usunięcie oceny, recenzji i komentarza],
    [nie],
    [nie],
    [tak],
    [wszystkie],
    [Cofnięcie polubienia],
    [nie],
    [nie],
    [tak],
    [tylko własne],
    [Zmiana nazwy i hasła, usunięcie konta],
    [nie],
    [tylko własne],
    [tylko własne],
    [tylko własne],
    [Nadanie roli administratora],
    [nie],
    [nie],
    [nie],
    [nie],
  ),
  caption: [Role i uprawnienia],
) <tab-uprawnienia>

== Projekt bazy danych <baza-danych>

Schemat bazy tworzą migracje z katalogu `database/migrations`. Dane biznesowe zajmują pięć tabel, których powiązania pokazuje @fig-erd. Oprócz nich istnieją tabele techniczne: `sessions` z danymi sesji oraz tabele pamięci podręcznej.

#figure(
  diagram(
    spacing: (5.5em, 3em),
    node-stroke: 0.6pt,
    node-inset: 8pt,
    node-fill: data-fill,
    node-shape: fletcher.shapes.rect,
    node(
      (0, 0),
      entity([users], [id (PK)], [username (UQ)], [email (UQ)], [email_verified_at], [password], [remember_token], [is_admin]),
      name: <users>,
    ),
    node(
      (1, 0),
      entity([ratings], [id (PK)], [user_id (FK)], [movie_id (FK)], [score], [review], [has_spoilers]),
      name: <ratings>,
    ),
    node(
      (2, 0),
      entity(
        [movies],
        [id (PK)],
        [tmdb_id (UQ)],
        [title],
        [original_title],
        [release_year],
        [poster_path],
        [synced_at],
      ),
      name: <movies>,
    ),
    node((0, 1), entity([review_likes], [id (PK)], [user_id (FK)], [rating_id (FK)]), name: <likes>),
    node((1, 1), entity([review_comments], [id (PK)], [user_id (FK)], [rating_id (FK)], [body]), name: <comments>),
    edge(<users>, <ratings>, "1-n"),
    edge(<movies>, <ratings>, "1-n"),
    edge(<users>, <likes>, "1-n"),
    edge(<users>, <comments>, "1-n"),
    edge(<ratings>, <likes>, "1-n"),
    edge(<ratings>, <comments>, "1-n"),
  ),
  caption: [Schemat relacyjnej bazy danych (PK -- klucz główny, FK -- klucz obcy, UQ -- wartość unikalna); pominięto kolumny `created_at` i `updated_at`],
) <fig-erd>

Najważniejsze reguły są zapisane w samej bazie, dzięki czemu obowiązują także przy równoczesnych żądaniach lub błędzie w kodzie aplikacji @postgres-docs. @lst-migracja przedstawia migrację tworzącą tabelę ocen.

#figure(
  ```rust
  tx.schema()
      .create("ratings", |table| {
          table.id();
          table.foreign_id("user_id").constrained().cascade_on_delete();
          table.foreign_id("movie_id").constrained().cascade_on_delete();
          table.small_integer("score");
          table.text("review").nullable();
          table.timestamps();

          table.unique(["user_id", "movie_id"]);
          table.index(["movie_id"]);
          table.check("ratings_score_check", col("score").ge(1) & col("score").le(10));
      })
      .await
  ```,
  caption: [Tabela ocen (`2026_12_15_100000_create_ratings_table.rs`)],
) <lst-migracja>

Ograniczenie `unique` dopuszcza jedną ocenę filmu na użytkownika, a `check` pilnuje zakresu od 1 do 10. Klucze obce z opcją `cascade_on_delete` sprawiają, że usunięcie konta usuwa także oceny, polubienia i komentarze użytkownika. Analogiczne ograniczenie w tabeli `review_likes` nie pozwala polubić oceny dwa razy.

Szczególnej ochrony wymagają dane, które wymienia @tab-dane-wrazliwe. Pozostałe dane biznesowe są z założenia publiczne.

#figure(
  data-table(
    columns: (auto, 1fr, 1.4fr),
    table.header([*Dane*], [*Znaczenie*], [*Sposób przechowywania*]),
    [`users.password`],
    [umożliwia przejęcie konta],
    [skrót bcrypt, domyślny koszt 12],
    [`users.email`],
    [dana osobowa i login],
    [tekst jawny; nie trafia do odpowiedzi serwera],
    [`users.remember_token`],
    [podtrzymuje logowanie],
    [tekst jawny; do przeglądarki trafia tylko w zaszyfrowanym ciasteczku],
    [`sessions`],
    [identyfikatory sesji, adresy IP, nagłówki przeglądarek],
    [zawartość sesji szyfrowana na produkcji (`SESSION_ENCRYPT=true`); adres IP i nagłówek przeglądarki jawne],
  ),
  caption: [Dane wymagające szczególnej ochrony],
) <tab-dane-wrazliwe>

== Interfejs HTTP <interfejs>

Komunikacja frontendu z backendem odbywa się przez protokół Inertia @inertia-docs. Pierwsze żądanie zwraca dokument HTML, a kolejne, wysyłane z nagłówkiem `X-Inertia`, zwracają JSON z nazwą komponentu Vue i jego danymi (@lst-odpowiedz). Adresy odpowiadają zasobom, a metody HTTP operacjom na nich, jednak nie jest to samodzielne REST API: po zapisie serwer odpowiada przekierowaniem, a nie reprezentacją zasobu.

#figure(
  ```json
  {
    "component": "ratings/Show",
    "props": {
      "name": "Movie Snob",
      "auth": { "user": { "username": "kinoman", "is_admin": false } },
      "errors": {},
      "rating": {
        "id": 12, "username": "anna", "score": 9,
        "review": "Still holds up.", "has_spoilers": false,
        "likes_count": 3, "liked": true, "comments_count": 1,
        "movie": { "tmdb_id": 603, "title": "The Matrix" }
      },
      "comments": [
        { "id": 4, "username": "kinoman", "body": "Fair point." }
      ]
    },
    "url": "/ratings/12"
  }
  ```,
  caption: [Uproszczona odpowiedź na `GET /ratings/12` z nagłówkiem `X-Inertia`],
) <lst-odpowiedz>

Trasy zdefiniowano w plikach `src/routes/web.rs` i `src/routes/auth.rs`. Zestawia je @tab-endpointy, a strukturę żądań opisuje @tab-zadania.

#figure(
  data-table(
    columns: (auto, auto, 1fr, auto),
    table.header([*Metoda*], [*Ścieżka*], [*Działanie*], [*Dostęp*]),
    [GET],
    [`/`],
    [strona główna],
    [wszyscy],
    [GET],
    [`/movies`],
    [wyszukiwanie filmów],
    [wszyscy],
    [GET],
    [`/movies/{tmdb_id}`],
    [strona filmu],
    [wszyscy],
    [GET],
    [`/u/{username}`],
    [profil użytkownika],
    [wszyscy],
    [GET],
    [`/ratings/{rating}`],
    [ocena z recenzją i komentarzami],
    [wszyscy],
    [DELETE],
    [`/ratings/{rating}`],
    [usunięcie oceny wraz z recenzją],
    [autor, administrator],
    [GET, POST],
    [`/register`],
    [rejestracja],
    [goście],
    [GET, POST],
    [`/login`],
    [logowanie],
    [goście],
    [GET, POST],
    [`/forgot-password`],
    [prośba o link do zmiany hasła],
    [goście],
    [GET],
    [`/reset-password/{token}`],
    [formularz nowego hasła],
    [goście],
    [POST],
    [`/reset-password`],
    [zapis nowego hasła],
    [goście],
    [POST],
    [`/logout`],
    [wylogowanie],
    [zalogowani],
    [PUT, DELETE],
    [`/movies/{tmdb_id}/rating`],
    [zapis i usunięcie własnej oceny],
    [zalogowani],
    [PUT, DELETE],
    [`/ratings/{rating}/like`],
    [polubienie i jego cofnięcie],
    [zalogowani],
    [POST],
    [`/ratings/{rating}/comments`],
    [dodanie komentarza],
    [zalogowani],
    [PUT],
    [`/comments/{review_comment}`],
    [zmiana komentarza],
    [autor],
    [DELETE],
    [`/comments/{review_comment}`],
    [usunięcie komentarza],
    [autor, administrator],
    [GET],
    [`/settings`],
    [ustawienia konta],
    [zalogowani],
    [PUT],
    [`/settings/profile`],
    [zmiana nazwy użytkownika],
    [zalogowani],
    [PUT],
    [`/settings/password`],
    [zmiana hasła],
    [zalogowani],
    [DELETE],
    [`/settings/account`],
    [usunięcie konta],
    [zalogowani],
    [GET],
    [`/up`],
    [kontrola działania aplikacji],
    [wszyscy],
  ),
  caption: [Trasy aplikacji],
) <tab-endpointy>

#figure(
  data-table(
    columns: (auto, 1fr),
    table.header([*Żądanie*], [*Pola i reguły*]),
    [`GET /movies`],
    [`q` -- do 100 znaków; `page` -- od 1 do 500],
    [`POST /register`],
    [`username` -- od 3 do 63 znaków: małe litery, cyfry i podkreślenia, unikalna; `email` -- poprawny, do 255 znaków, unikalny; `password` -- co najmniej 8 znaków, powtórzone],

    [`POST /login`],
    [`email`, `password`, opcjonalnie `remember`],
    [`POST /forgot-password`],
    [`email`],
    [`POST /reset-password`],
    [`token`, `email`, `password` powtórzone],
    [`PUT /movies/{tmdb_id}/rating`],
    [`score` -- od 1 do 10; `review` -- opcjonalna, do 5000 znaków; `has_spoilers` -- wartość logiczna],

    [`POST /ratings/{rating}/comments`, \ `PUT /comments/{review_comment}`],
    [`body` -- wymagane, do 2000 znaków],
    [`PUT /settings/profile`],
    [`username` -- jak przy rejestracji],
    [`PUT /settings/password`],
    [`current_password`, `password` powtórzone],
    [`DELETE /settings/account`],
    [`current_password`],
  ),
  caption: [Struktura żądań i reguły walidacji],
) <tab-zadania>

Błędy walidacji odsyłają użytkownika do formularza z komunikatami przy polach. Pozostałe błędy to 403 (brak uprawnień do zasobu lub nieudana kontrola CSRF), 404 (brak zasobu) i 429 (przekroczony limit prób). Gość, który wywoła operację wymagającą konta, jest przekierowywany na stronę logowania.

= Implementacja <implementacja>

== Technologie i komponenty <technologie>

Backend powstał w języku Rust z frameworkiem Laravel for Rust @laravel-rust-docs, który dostarcza routing, ORM, sesje, walidację i klienta HTTP. Rust wyklucza w bezpiecznym kodzie wiele błędów zarządzania pamięcią, a system typów pozwala wykryć część pomyłek już podczas kompilacji. Frontend korzysta z Vue 3 i TypeScriptu. @tab-komponenty podaje najważniejsze komponenty. Wersje bibliotek odczytano z plików `Cargo.lock` i `pnpm-lock.yaml`, które zawierają również wszystkie zależności pośrednie.

#figure(
  data-table(
    columns: (auto, auto, 1fr),
    table.header([*Komponent*], [*Wersja*], [*Zastosowanie*]),
    table.cell(colspan: 3)[_Backend_],
    [Rust],
    [co najmniej 1.99],
    [język i kompilator],
    [laravel-rust],
    [0.3.0],
    [framework aplikacji],
    [inertia-laravel-rust],
    [0.1.2],
    [obsługa protokołu Inertia],
    [axum / hyper],
    [0.8.9 / 1.13.0],
    [serwer HTTP (zależność pośrednia)],
    [tokio],
    [1.54.1],
    [środowisko asynchroniczne],
    [tokio-postgres],
    [0.7.19],
    [sterownik bazy (zależność pośrednia)],
    [rustls],
    [0.23.47],
    [TLS (zależność pośrednia)],
    [bcrypt],
    [0.19.3],
    [skróty haseł (zależność pośrednia)],
    [serde / serde_json],
    [1.0.229 / 1.0.154],
    [serializacja danych],
    [mimalloc],
    [0.1.52],
    [alokator pamięci],
    table.cell(colspan: 3)[_Frontend_],
    [Vue],
    [3.5.47],
    [interfejs użytkownika],
    [\@inertiajs/vue3],
    [3.11.0],
    [komunikacja z backendem],
    [TypeScript],
    [5.9.3],
    [typowanie],
    [Tailwind CSS],
    [4.3.3],
    [style],
    [reka-ui / shadcn-vue],
    [2.12.0 / 2.9.0],
    [komponenty interfejsu],
    [\@vueuse/core],
    [15.1.0],
    [funkcje pomocnicze Vue],
    [vue-sonner],
    [2.1.0],
    [powiadomienia],
    [vite-plus],
    [1.8.0],
    [budowanie i kontrola kodu],
    table.cell(colspan: 3)[_Środowisko_],
    [PostgreSQL],
    [19 (obraz alpine)],
    [baza danych],
    [Node.js / pnpm],
    [24 / 12.14.0],
    [budowanie frontendu],
    [Debian],
    [trixie-slim],
    [obraz produkcyjny],
  ),
  caption: [Najważniejsze komponenty i ich wersje],
) <tab-komponenty>

== Struktura kodu

Kod podzielono według odpowiedzialności, co ułatwia odnalezienie fragmentów omawianych w raporcie (@tab-struktura). Typowe żądanie przechodzi przez router i warstwy pośrednie, następnie trafia do funkcji obsługi z katalogu `handlers`, która korzysta z modeli lub usługi TMDB i zwraca stronę albo przekierowanie.

#figure(
  data-table(
    columns: (auto, 1fr),
    table.header([*Ścieżka*], [*Zawartość*]),
    [`src/app.rs`],
    [konfiguracja aplikacji: baza, sesje, routing, zaufane proxy],
    [`src/routes/`],
    [definicje tras i wymagań dostępu],
    [`src/http/handlers/`],
    [obsługa żądań i reguły walidacji],
    [`src/models/`],
    [modele, relacje i polityki dostępu],
    [`src/console/`],
    [polecenie nadające rolę administratora],
    [`src/services/tmdb.rs`],
    [klient TMDB],
    [`database/migrations/`],
    [schemat bazy danych],
    [`resources/js/pages/`],
    [strony Vue],
    [`resources/js/components/`],
    [komponenty interfejsu],
    [`tests/`],
    [testy automatyczne],
  ),
  caption: [Organizacja kodu źródłowego],
) <tab-struktura>

== Uwierzytelnianie i sesje <uwierzytelnianie>

Aplikacja używa sesji przechowywanych w bazie. Przeglądarka otrzymuje ciasteczko z identyfikatorem sesji, dla którego framework domyślnie ustawia atrybuty `HttpOnly` i `SameSite=Lax`. Atrybut `Secure` jest włączany, gdy adres w `APP_URL` zaczyna się od `https`. Sesja wygasa po 120 minutach bezczynności @laravel-rust-docs.

@lst-logowanie przedstawia obsługę logowania. Licznik nieudanych prób jest powiązany z parą adres e-mail i adres IP. Po pięciu błędach w ciągu minuty kolejne próby kończą się odpowiedzią 429, a udane logowanie zeruje licznik.

#figure(
  ```rust
  pub async fn store(auth: Auth<User>, login: ValidRequest<Login>) -> laravel::Result<Redirect> {
      let limit = Limit::per_minute(5);
      let key = format!("login:{}|{}", login.email, login.request().ip());

      rate_limit::check(&key, limit).await??;

      if let Err(error) = auth
          .attempt(&login.email, &login.password)
          .remember(login.remember)
          .await
      {
          rate_limit::hit(&key, limit).await?;
          return Err(error);
      }

      rate_limit::clear(&key).await?;

      Ok(Redirect::intended(welcome::show, ()))
  }
  ```,
  caption: [Logowanie z limitem prób (`src/http/handlers/sessions.rs`)],
) <lst-logowanie>

Metoda `attempt` porównuje hasło ze skrótem bcrypt i po sukcesie nadaje sesji nowy identyfikator, co chroni przed atakiem _session fixation_. Opcja `remember` tworzy dodatkowe zaszyfrowane ciasteczko ważne 400 dni. Zmiana lub zresetowanie hasła unieważnia pozostałe sesje i takie ciasteczka na innych urządzeniach @laravel-rust-docs.

Link do zmiany hasła jest jednorazowy i ważny 60 minut. Odpowiedź na prośbę o link brzmi tak samo niezależnie od tego, czy konto istnieje, a liczbę takich żądań ograniczono do pięciu na minutę. Zmiana hasła i usunięcie konta wymagają podania obecnego hasła.

== Kontrola dostępu <kontrola-dostepu>

Pierwszy poziom kontroli znajduje się w definicji tras. Operacje zapisu należą do grupy z warstwą `Authenticate`, więc żądanie gościa nie dociera do funkcji obsługi (@lst-trasy).

#figure(
  ```rust
  route.middleware(Authenticate).group(|route| {
      route.put("/movies/{tmdb_id}/rating", ratings::update);
      route.delete("/movies/{tmdb_id}/rating", ratings::destroy);
      route.post("/ratings/{rating}/comments", review_comments::store);
      route.put("/comments/{review_comment}", review_comments::update);
      route.delete("/comments/{review_comment}", review_comments::destroy);
      // ...
  });
  ```,
  caption: [Fragment definicji tras wymagających zalogowania (`src/routes/web.rs`)],
) <lst-trasy>

Drugi poziom dotyczy konkretnego zasobu. Komentarz jest wskazywany identyfikatorem w adresie, dlatego przed operacją backend sprawdza politykę dostępu (@lst-polityka). Edytować komentarz może tylko autor, a usunąć go autor lub administrator. Odmowa kończy się błędem 403. Analogiczna polityka `RatingPolicy` chroni usuwanie ocen pod adresem `/ratings/{rating}`.

#figure(
  ```rust
  #[policy]
  impl ReviewCommentPolicy {
      pub fn update(user: &User, comment: &ReviewComment) -> bool {
          user.id == comment.user_id
      }

      pub fn delete(user: &User, comment: &ReviewComment) -> bool {
          user.is_admin || user.id == comment.user_id
      }
  }
  ```,
  caption: [Polityka dostępu do komentarza (`src/models/review_comment.rs`)],
) <lst-polityka>

Zapis własnej oceny i polubienia nie wymaga polityki. Zapytanie zawsze zawiera identyfikator użytkownika z sesji, a nie z żądania, więc nie da się wskazać cudzego rekordu. Frontend ukrywa niedostępne przyciski, ale służy to tylko wygodzie -- o dostępie decyduje backend.

== Przetwarzanie danych wejściowych <walidacja>

Każdy formularz ma odpowiadającą mu strukturę z typami i regułami walidacji (@lst-walidacja). Atrybut `validate(authenticated)` lub `validate(anyone)` określa, kto może wysłać formularz. Jest obowiązkowy -- bez niego kod się nie kompiluje @laravel-rust-docs.

#figure(
  ```rust
  #[laravel::input(fills = Rating)]
  #[validate(authenticated)]
  pub struct UpdateRating {
      #[validate(required, min_value(1), max_value(10))]
      score: i16,
      #[validate(max_length(5000))]
      review: Option<String>,
      #[serde(default)]
      has_spoilers: bool,
  }
  ```,
  caption: [Struktura i walidacja oceny (`src/http/handlers/ratings.rs`)],
) <lst-walidacja>

Do bazy trafiają tylko pola wymienione w strukturze. Dopisanie do żądania pola `user_id` nie zmieni więc właściciela oceny, co sprawdza test `a_rating_cannot_be_saved_for_someone_else`. Zapytania buduje ORM, który przekazuje wartości jako parametry, a nie fragmenty SQL. Aplikacja nie zawiera ręcznie składanych zapytań.

Recenzje i komentarze są zwykłym tekstem. Vue koduje znaki specjalne w wyrażeniach `{{ }}` @vue-docs, a w kodzie nie użyto dyrektywy `v-html`, która omija to zabezpieczenie.

Żądania zapisujące lub usuwające dane są chronione przed CSRF, czyli wysłaniem ich przez obcą stronę w imieniu zalogowanego użytkownika. Framework najpierw sprawdza nagłówek `Sec-Fetch-Site`, w którym przeglądarka podaje, czy żądanie pochodzi z tej samej aplikacji. Jeśli nagłówek tego nie potwierdza, żądanie musi zawierać token zapisany w sesji, którego obca strona nie może odczytać. W przeciwnym razie serwer zwraca odpowiedź 403.

== Ograniczanie danych w odpowiedziach <odpowiedzi>

Wszystkie dane przekazane do komponentu Vue są widoczne w przeglądarce, także te, których interfejs nie wyświetla. Z tego powodu recenzje i komentarze nie są wysyłane razem z modelem `User`. Struktury `RatingCard` i `CommentCard` zawierają jedynie nazwę autora, bez adresu e-mail (@lst-karta).

#figure(
  ```rust
  /// Only the username leaves the server; `User` would also serialize the email.
  #[derive(Serialize)]
  pub struct CommentCard {
      id: u64,
      username: String,
      body: String,
      created_at: Timestamp,
      updated_at: Timestamp,
  }
  ```,
  caption: [Dane komentarza wysyłane do przeglądarki (`src/http/handlers/review_comments.rs`)],
) <lst-karta>

Hasło i token zapamiętania logowania są oznaczone w modelu jako pomijane przy serializacji. Inertia dodatkowo szyfruje stan stron zapisywany w historii przeglądarki (`encrypt_history`), a wylogowanie usuwa klucz. Przycisk „wstecz” nie pokaże wtedy danych poprzedniego użytkownika.

== Integracja z TMDB <tmdb>

Backend pobiera z TMDB wyniki wyszukiwania, listę popularnych filmów i szczegóły filmu. Zapytania wysyła wyłącznie serwer, dzięki czemu token dostępu nie trafia do przeglądarki. Token pochodzi ze zmiennej środowiskowej `TMDB_TOKEN`. Konfigurację klienta przedstawia @lst-tmdb.

#figure(
  ```rust
  fn tmdb() -> PendingRequest {
      let token = laravel::config().section::<Tmdb>().token.clone();

      client::base_url("https://api.themoviedb.org/3")
          .token(token)
          .accept_json()
          .query([("language", "en-US")])
          .timeout(5.seconds())
          .ensure_successful()
  }
  ```,
  caption: [Klient TMDB (`src/services/tmdb.rs`)],
) <lst-tmdb>

Adres serwera jest stały, a z żądania użytkownika pochodzą tylko tekst wyszukiwania, numer strony i liczbowy identyfikator filmu. Odpowiedzi trafiają do pamięci podręcznej: wyniki wyszukiwania na godzinę, popularne filmy na 6 godzin, a szczegóły filmu na dobę. Zmniejsza to liczbę zapytań i zależność od dostępności usługi. Błędne odpowiedzi nie są zapisywane.

Skutki awarii TMDB zależą od strony. Strona główna działa dalej bez listy popularnych filmów, a błąd jest zapisywany w logach. Profile i recenzje korzystają z lokalnej kopii podstawowych danych filmu, więc również pozostają dostępne. Wyszukiwanie, ocenianie i strona filmu wymagają odpowiedzi TMDB lub ważnego wpisu w pamięci podręcznej.

== Obsługa błędów i logi <bledy>

Błędy są przekazywane typem `Result` do frameworka, który zamienia je na odpowiedź HTTP i stronę `Error.vue`. W obrazie produkcyjnym `APP_DEBUG=false`, więc użytkownik widzi ogólny komunikat, a szczegóły trafiają do logów na standardowym wyjściu błędów kontenera. Aplikacja nie zapisuje osobnych zdarzeń biznesowych, takich jak nieudane logowania czy usunięcia kont.

== Testy automatyczne <testy>

Katalog `tests` zawiera 71 testów. Wysyłają one żądania do aplikacji i sprawdzają odpowiedzi oraz stan bazy danych, a odpowiedzi TMDB są w nich zastępowane przygotowanymi danymi. Obejmują m.in. rejestrację, limit logowań, reset hasła, walidację, dostęp do cudzych zasobów, uprawnienia administratora i niedostępność TMDB. @lst-test pokazuje test kontroli dostępu do komentarza.

#figure(
  ```rust
  app.put(&url)
      .acting_as(&other)
      .form([("body", "Hijacked")])
      .await
      .assert_forbidden();
  app.delete(&url).acting_as(&other).await.assert_forbidden();
  ```,
  caption: [Fragment testu `users_edit_and_delete_only_their_own_comments` (`tests/review_comments.rs`)],
) <lst-test>

Przepływ CI (`.github/workflows/ci.yml`) po każdej zmianie w głównej gałęzi sprawdza formatowanie, uruchamia analizę statyczną `clippy` i testy, a dla frontendu kontroluje typy i buduje zasoby.

= Uruchomienie i konfiguracja <uruchomienie>

== Środowisko deweloperskie

Do uruchomienia potrzebne są Docker i token TMDB. Po skopiowaniu pliku `.env.example` do `.env` i uzupełnieniu `TMDB_TOKEN` należy wykonać w katalogu `app` polecenia, które przedstawia @lst-dev. Pierwsze trzy są potrzebne tylko w nowej kopii projektu: instalują pakiety frontendu, generują `APP_KEY` i tworzą tabele w bazie. Aplikacja działa pod adresem `http://localhost:8000`.

#figure(
  ```bash
  docker compose -f compose-dev.yaml run --rm app pnpm install
  docker compose -f compose-dev.yaml run --rm app cargo run -- key:generate
  docker compose -f compose-dev.yaml run --rm app cargo run -- migrate
  docker compose -f compose-dev.yaml up -d
  ```,
  caption: [Uruchomienie środowiska deweloperskiego],
) <lst-dev>

Konfiguracja ta jest przeznaczona tylko do pracy lokalnej, ponieważ baza przyjmuje w niej połączenia bez hasła.

== Obraz i kontenery produkcyjne <kontenery>

Plik `Dockerfile` buduje frontend i backend w osobnych etapach. Do obrazu końcowego trafiają skompilowany program, zasoby i szablony, bez kompilatora i kodu źródłowego. Proces działa jako użytkownik `snob` bez uprawnień administratora. Zależności są instalowane w wersjach z plików blokad (`--locked` i `--frozen-lockfile`).

Plik `compose.yaml` uruchamia aplikację i PostgreSQL. Baza nie publikuje portu, więc jest dostępna tylko w sieci kontenerów. Przy starcie wykonywane są brakujące migracje. Wymagane zmienne opisuje @tab-zmienne; bez `DB_PASSWORD` i `TMDB_TOKEN` usługi się nie uruchomią.

#figure(
  data-table(
    columns: (auto, auto, 1fr),
    table.header([*Zmienna*], [*Wymagana*], [*Znaczenie*]),
    [`DB_PASSWORD`],
    [tak],
    [hasło do bazy danych],
    [`TMDB_TOKEN`],
    [tak],
    [token dostępu do TMDB],
    [`APP_URL`],
    [nie],
    [publiczny adres; wartość z `https` włącza atrybut `Secure` ciasteczek],
    [`APP_PORT`],
    [nie],
    [port aplikacji, domyślnie 8000],
    [`APP_KEY`],
    [nie],
    [klucz szyfrowania ciasteczek; bez niego jest generowany przy pierwszym starcie],
    [`RESEND_API_KEY`],
    [nie],
    [klucz API usługi Resend; włącza wysyłkę poczty],
    [`MAIL_FROM_ADDRESS`],
    [z kluczem Resend],
    [adres nadawcy w domenie zweryfikowanej w Resend],
  ),
  caption: [Zmienne środowiskowe konfiguracji produkcyjnej],
) <tab-zmienne>

Wygenerowany `APP_KEY` jest zapisywany w wolumenie z prawami odczytu tylko dla właściciela pliku. Aplikacja nasłuchuje po HTTP, dlatego przed nią należy umieścić reverse proxy z HTTPS. Nagłówki `X-Forwarded-*` są uwzględniane tylko z adresów prywatnych, co utrudnia fałszowanie adresu IP używanego przez limit logowań.

Rolę administratora nadaje się i odbiera wyłącznie z konsoli serwera (@lst-admin). Aplikacja nie ma do tego formularza ani trasy, więc roli nie da się nadać przez przeglądarkę. Użytkownik musi mieć już konto, a polecenie wskazuje je adresem e-mail.

#figure(
  ```bash
  # Nadanie roli
  docker compose run --rm app users:admin user@example.com
  # Odebranie roli
  docker compose run --rm app users:admin user@example.com --revoke
  ```,
  caption: [Zarządzanie rolą administratora],
) <lst-admin>

Wiadomości z linkiem do zresetowania hasła wysyła usługa Resend, z którą backend łączy się przez HTTPS. Framework nie ma wbudowanej obsługi SMTP. Wysyłkę włącza ustawienie `RESEND_API_KEY` i `MAIL_FROM_ADDRESS`. Bez klucza wiadomości trafiają tylko do logów, więc użytkownik ich nie otrzyma, a osoba z dostępem do logów może użyć linku i przejąć konto. Na produkcji należy więc skonfigurować Resend.

/*
--------------------
Security part, to be written by Michał Zielonka
--------------------
*/

= Model zagrożeń i ocena ryzyka <model-zagrozen>

#michal[Wymagania bezpieczeństwa, zagrożenia i ich konsekwencje, prawdopodobieństwo i skutki, mechanizmy ochrony. Punkt wyjścia: granice zaufania z podrozdziału #sref(<architektura>).]

= OWASP Top 10:2025 <owasp>

#michal[Wszystkie dziesięć kategorii: znaczenie dla aplikacji, zagrożenia, przyjęte rozwiązania lub uzasadnienie, że kategoria nie dotyczy. Do tego zagrożenia spoza listy.]

= Znane podatności komponentów <podatnosci>

#michal[Sprawdzenie CVE dla komponentów, które wymienia @tab-komponenty, źródła informacji i ocena, czy podatności dotyczą używanych wersji.]

= Scenariusz wdrożenia <wdrozenie>

#michal[Infrastruktura, sieć, konfiguracja produkcyjna, ochrona danych, aktualizacje, awarie i incydenty. Punkt wyjścia: kontenery z podrozdziału #sref(<kontenery>).]

= Weryfikacja zabezpieczeń <weryfikacja>

#michal[Sposób i wyniki sprawdzenia mechanizmów ochrony. Istniejące testy opisuje podrozdział #sref(<testy>).]

= Krytyczna ocena i dług bezpieczeństwa <dlug>

#michal[Słabe strony i ograniczenia, ryzyko, działania naprawcze i ich priorytety, z podziałem na rozwiązania zrealizowane i proponowane.]

#bibliography("biblio.yml", title: [Bibliografia])
