# Plan: generator zabudowy meblowej

## 1. Stan początkowy i technologie

Repozytorium zawiera obecnie jedynie podstawową konfigurację i `README.md`, dlatego plan obejmuje również utworzenie struktury aplikacji.

Technologie są ustalone następująco:

- **Backend: Rust**, z frameworkiem **Axum**.
- **Dostęp do bazy: SQLx** z zapytaniami sprawdzanymi podczas kompilacji.
- **Baza danych: PostgreSQL**.
- **Frontend: Svelte 5 + Vite + TypeScript** w trybie strict.
- **Podgląd 2D: natywne SVG**, bez dodatkowej biblioteki graficznej.
- **Uruchamianie: Docker i Docker Compose**.

Backend nie będzie napisany w Node.js ani innym języku. Node.js będzie używany wyłącznie podczas budowania frontendu Svelte/Vite. Obraz produkcyjny backendu będzie zawierał skompilowaną binarną aplikację Rust.

## 2. Zakres MVP

Generator ma umożliwiać:

- podanie szerokości, wysokości i głębokości zabudowy w milimetrach,
- wyświetlenie czytelnego podglądu 2D od frontu na jasnym tle,
- dzielenie szafy na segmenty,
- rekurencyjne dzielenie segmentów w pionie i poziomie,
- dodawanie do wybranych segmentów półek albo szuflad,
- dodawanie frontów do wybranych segmentów,
- natychmiastową aktualizację podglądu po każdej zmianie,
- zapisanie i ponowne otwarcie konfiguracji projektu.

### Założenia początkowe

- Głębokość jest zapisywana i walidowana, ale nie zmienia kształtu widoku frontowego.
- Domyślna grubość płyty wynosi 18 mm, a odstęp frontu 2 mm. Są to parametry modelu, a nie wartości rozrzutzone po kodzie.
- Podział segmentu jest binarny i domyślnie odbywa się w proporcji 50/50, z możliwością zmiany proporcji.
- Zawartość można dodawać wyłącznie do segmentów końcowych, czyli takich, które nie mają dalszych podziałów.
- Segment może być pusty, zawierać półki albo szuflady. Półki i szuflady nie występują jednocześnie w tym samym segmencie w ramach MVP.
- Półki i szuflady są początkowo rozmieszczane równomiernie.
- Front jest opcjonalny i przypisany do konkretnego segmentu końcowego.
- Zmiana wymiarów całej szafy proporcjonalnie przelicza wszystkie segmenty.
- Próba podziału segmentu zawierającego półki, szuflady lub front wymaga potwierdzenia usunięcia tej zawartości.

Poza zakresem pierwszej wersji pozostają: widok 3D, lista cięcia, wycena, integracje z systemami produkcyjnymi, zaawansowane systemy otwierania oraz indywidualne przesuwanie każdej półki i szuflady.

## 3. Model danych i reguły domenowe

Zabudowa będzie reprezentowana jako rekurencyjne drzewo segmentów, a nie płaska lista prostokątów.

```text
Cabinet
├── width, height, depth
├── panelThickness, frontGap
└── root: Segment
    ├── Split
    │   ├── direction: vertical | horizontal
    │   ├── ratio: 0–1
    │   ├── first: Segment
    │   └── second: Segment
    └── Leaf
        ├── content: empty | shelves | drawers
        ├── count
        └── front: optional
```

Podział pionowy tworzy segment lewy i prawy, a podział poziomy górny i dolny. Każdy segment otrzymuje stabilny identyfikator, który umożliwia zaznaczenie i edycję.

Współrzędne segmentów nie będą zapisane w bazie. Geometria będzie wyliczana na podstawie:

- wymiarów zabudowy,
- grubości płyty,
- kierunków i proporcji podziałów,
- liczby półek lub szuflad,
- odstępów frontów.

Dzięki temu zmiana wymiarów szafy nie wymaga ręcznego przeliczania zapisanych współrzędnych.

### Walidacja

- Wymiary muszą być dodatnie, skończone i mieścić się w uzgodnionych granicach.
- Proporcja podziału musi znajdować się pomiędzy 0 a 1 i pozostawiać obie części użyteczne.
- Segment typu `Split` musi mieć dokładnie dwa poprawne segmenty potomne.
- Zawartość i front mogą występować wyłącznie w segmencie typu `Leaf`.
- Liczba półek i szuflad musi być nieujemna i rozsądnie ograniczona.
- Segment nie może być mniejszy niż minimalna wielkość wynikająca z grubości płyty i konfiguracji zawartości.
- Identyfikatory segmentów muszą być unikalne.
- Backend Rust niezależnie waliduje dane przy zapisie, nawet jeśli zostały już sprawdzone przez frontend.

## 4. Interfejs użytkownika

### Lewy panel — parametry zabudowy

- nazwa projektu,
- szerokość, wysokość i głębokość,
- grubość płyty,
- zapis i przywrócenie projektu,
- komunikaty o błędach wymiarów i zapisu.

### Środek — podgląd 2D SVG

- jasne tło,
- obrys korpusu,
- linie podziałów,
- półki jako poziome elementy,
- szuflady jako wyraźnie rozdzielone prostokąty,
- fronty jako wyróżnione, lekko przezroczyste powierzchnie,
- zaznaczenie aktywnego segmentu,
- automatyczne skalowanie i dopasowanie do dostępnej przestrzeni,
- oznaczenia szerokości i wysokości zabudowy.

### Prawy panel — edycja wybranego segmentu

- aktualne wymiary segmentu,
- „Podziel pionowo” i „Podziel poziomo”,
- proporcja podziału,
- usunięcie podziału po potwierdzeniu,
- wybór: pusto, półki albo szuflady,
- liczba półek lub szuflad,
- przełącznik frontu,
- informacja o przyczynie niedostępności operacji.

Segment będzie wybierany kliknięciem na podglądzie. Formularze i wszystkie operacje będą dostępne z klawiatury, z etykietami oraz odpowiednimi atrybutami ARIA.

## 5. Frontend — Svelte 5

Proponowany podział odpowiedzialności:

- `frontend/src/lib/api/` — jedyny moduł komunikacji z API oraz typy DTO,
- `frontend/src/lib/domain/layout.ts` — czyste funkcje wyliczające geometrię,
- `frontend/src/lib/components/CabinetPreview.svelte` — podgląd SVG,
- `frontend/src/lib/components/DimensionForm.svelte` — wymiary zabudowy,
- `frontend/src/lib/components/SegmentEditor.svelte` — edycja segmentu,
- `frontend/src/routes/+page.svelte` — stan projektu i koordynacja komponentów.

Stan zostanie oparty na runach Svelte 5: `$state`, `$derived` i `$effect`. Nie będzie używana stara składnia `$:` ani stores tam, gdzie wystarczą runy.

Podgląd będzie aktualizowany lokalnie, bez oczekiwania na odpowiedź backendu. TypeScript będzie działał w trybie strict, bez `any`. Komunikacja z API nie będzie rozproszona po komponentach.

## 6. Backend — obowiązkowo Rust

Backend zostanie zaimplementowany w całości w **Rust**, z użyciem Axum, SQLx i PostgreSQL.

Proponowana struktura:

- `backend/src/main.rs` — start aplikacji i konfiguracja serwera,
- `backend/src/config.rs` — konfiguracja ze zmiennych środowiskowych,
- `backend/src/state.rs` — wspólny, klonowalny `AppState`,
- `backend/src/error.rs` — wspólny `AppError` oparty na `thiserror` i implementujący `IntoResponse`,
- `backend/src/domain/` — typy zabudowy, drzewo segmentów i reguły walidacji,
- `backend/src/services/` — operacje projektów i logika domenowa,
- `backend/src/api/` — cienkie handlery Axum, trasy i DTO,
- `backend/migrations/` — migracje PostgreSQL,
- `backend/tests/` — testy domenowe i API.

Zasady implementacji:

- handlery pozostają cienkie, a logika znajduje się w domenie i serwisach,
- zapytania wykorzystują `sqlx::query!` lub `query_as!`,
- błędy SQLx i pozostałe błędy infrastruktury są konwertowane przez `From`, aby działał operator `?`,
- kod produkcyjny nie używa `.unwrap()` ani `.expect()` poza dozwolonym startem aplikacji,
- błędy 5xx są logowane przez `tracing::error!` z pełnym szczegółem, ale klient otrzymuje jedynie stabilny kod i bezpieczny komunikat,
- logowanie odbywa się wyłącznie przez `tracing`,
- middleware `tower-http` obejmuje trace, timeout, CORS i kompresję,
- walidacja wejścia znajduje się w extractorach lub typach, nie w handlerach,
- stosowane są typy domenowe/newtype zamiast niekontrolowanych surowych wartości,
- kod `unsafe` nie jest dodawany bez jawnej zgody.

### API

- `GET /health` — healthcheck backendu,
- `GET /api/projects` — lista zapisanych projektów,
- `POST /api/projects` — utworzenie projektu,
- `GET /api/projects/:id` — pobranie projektu,
- `PUT /api/projects/:id` — zapis zmian,
- `DELETE /api/projects/:id` — usunięcie projektu.

PostgreSQL będzie przechowywał podstawowe metadane projektu oraz drzewo segmentów w `JSONB`. Kontrakt żądań, odpowiedzi, kodów błędów i struktur danych zostanie opisany w `docs/api.md`. Każda zmiana API wymaga aktualizacji kontraktu i typów po obu stronach.

## 7. Docker i Docker Compose

Cała aplikacja będzie uruchamiana za pomocą Dockera. Docker Compose uruchomi trzy współpracujące usługi:

- `frontend` — zbudowana aplikacja Svelte serwowana przez Nginx,
- `backend` — skompilowana aplikacja **Rust/Axum**,
- `postgres` — baza PostgreSQL z trwałym wolumenem.

### Pliki

- `backend/Dockerfile` — wieloetapowy obraz: kompilacja projektu Rust w etapie build, następnie lekki obraz uruchomieniowy zawierający binarny backend Rust,
- `frontend/Dockerfile` — build Node/Vite, następnie Nginx serwujący statyczne pliki,
- `compose.yaml` — usługi, sieć, wolumeny, zależności, zmienne środowiskowe i healthchecki,
- `.dockerignore` — wykluczenie m.in. `target/`, `node_modules/`, `.git/` i lokalnych sekretów,
- `.env.example` — przykładowe porty i konfiguracja bazy bez prawdziwych sekretów,
- konfiguracja Nginx — frontend oraz przekierowanie `/api` do backendu.

Node.js występuje wyłącznie w etapie budowania frontendu. Backend jest kompilowany przez toolchain Rust i uruchamiany jako natywna binarka.

### Kolejność startu

1. PostgreSQL startuje i przechodzi healthcheck `pg_isready`.
2. Backend Rust startuje dopiero po udanym healthchecku bazy.
3. Backend wykonuje migracje SQLx i udostępnia `/health`.
4. Frontend/Nginx przyjmuje ruch i przekazuje żądania `/api` do usługi `backend`.

Frontend korzysta ze względnego adresu `/api`, dzięki czemu adres backendu nie musi być wpisany na stałe podczas buildu. Takie samo źródło frontendu i API upraszcza również CORS.

Dane bazy znajdują się w nazwanym wolumenie i pozostają dostępne po restarcie kontenerów. Port PostgreSQL nie jest domyślnie wystawiony na zewnątrz. Procesy aplikacji działają jako użytkownicy bez uprawnień administratora, a sekrety są przekazywane przez zmienne środowiskowe.

Podstawowe uruchomienie:

```bash
docker compose up --build
```

Konfiguracja deweloperska z przeładowywaniem kodu może zostać dodana jako osobny override, ale nie jest warunkiem ukończenia MVP.

## 8. Kolejność implementacji

### Etap 1 — fundament projektu

- utworzenie backendu Rust/Axum/SQLx i frontendu Svelte/Vite/TypeScript,
- konfiguracja środowiska i `.env.example`,
- pierwsze Dockerfile i `compose.yaml`,
- ustalenie jednostek, modelu i kontraktu API.

### Etap 2 — model i geometria

- rekurencyjne drzewo segmentów,
- operacje podziału i usuwania podziału,
- obliczanie segmentów, półek, szuflad i frontów,
- testy jednostkowe reguł i geometrii.

### Etap 3 — podstawowy edytor

- formularz wymiarów,
- jasny podgląd SVG,
- zaznaczanie segmentów,
- rekurencyjne dzielenie pionowe i poziome,
- proporcjonalne przeliczanie po zmianie wymiarów.

### Etap 4 — zawartość segmentów

- półki, szuflady i fronty,
- kontekstowy panel edycji,
- potwierdzenia operacji usuwających konfigurację,
- obsługa błędnych i niedozwolonych operacji.

### Etap 5 — API Rust i trwały zapis

- migracje PostgreSQL,
- handlery Axum i serwisy,
- walidacja backendu Rust,
- CRUD projektów,
- typowany klient API frontendu,
- `cargo sqlx prepare` po zmianach zapytań lub migracji.

### Etap 6 — dopracowanie Dockera

- optymalizacja wieloetapowych obrazów,
- healthchecki i poprawna kolejność startu,
- trwały wolumen bazy,
- Nginx i przekierowanie `/api`,
- sprawdzenie uruchomienia na czystym środowisku.

### Etap 7 — testy i odbiór

- testy jednostkowe geometrii i walidacji,
- testy komponentów i interakcji edytora,
- testy API oraz zapisu/odczytu projektu,
- testy przeliczania zagnieżdżonych podziałów,
- responsywność, dostępność i stany błędów,
- `cargo fmt --check`,
- `cargo clippy --all-targets -- -D warnings`,
- `cargo test`,
- `npm run lint`,
- `npm run check`,
- `npm test`,
- `npm run build`,
- pełny test przez Docker Compose.

## 9. Testy szczególnie istotne

- podział pionowy i poziomy zachowuje poprawne wymiary,
- zagnieżdżone podziały nie generują ujemnych ani zerowych obszarów,
- suma geometrii segmentów odpowiada dostępnej przestrzeni po odjęciu płyt,
- zmiana wymiarów zachowuje proporcje drzewa,
- półki i szuflady mieszczą się wewnątrz właściwego segmentu,
- front pojawia się wyłącznie na wybranym segmencie,
- segment z podziałami nie może otrzymać zawartości,
- błędne dane są odrzucane zarówno przez frontend, jak i backend Rust,
- odpowiedzi 5xx nie ujawniają surowych błędów SQLx,
- zapis i ponowne pobranie zachowują całą strukturę projektu,
- restart kontenerów nie usuwa zapisanych projektów.

## 10. Kryteria gotowości MVP

1. Użytkownik wpisuje np. `2000 × 2400 × 600 mm` i widzi poprawnie wyskalowaną zabudowę na jasnym tle.
2. Może podzielić szafę pionowo, następnie wybraną część podzielić poziomo i kontynuować zagnieżdżone podziały.
3. Może dodać półki w jednym segmencie, szuflady w drugim oraz fronty tylko na wybranych segmentach.
4. Każda zmiana natychmiast aktualizuje podgląd 2D.
5. Konfigurację można zapisać i ponownie otworzyć bez utraty struktury.
6. Backend działa jako aplikacja napisana i skompilowana w **Rust**, korzystająca z Axum, SQLx i PostgreSQL.
7. Po skopiowaniu `.env.example` do `.env` i uzupełnieniu konfiguracji polecenie `docker compose up --build` uruchamia bazę, wykonuje migracje, startuje backend Rust i wystawia działający frontend.
8. Po `docker compose down` i ponownym uruchomieniu zapisane projekty pozostają dostępne.
