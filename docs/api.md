# API — Forma cabinet planner

Baza ścieżek: `/api`. Dane są przesyłane jako JSON w UTF-8. UUID-y są tekstowe,
a nazwy pól używają `camelCase`. Wszystkie wymiary są całkowitymi milimetrami.

## Projekt i model konfiguracji

```json
{
  "name": "Zabudowa w sypialni",
  "cabinet": {
    "schemaVersion": 3,
    "material": "Płyta meblowa",
    "edgeOverrides": {},
    "boxes": [
      {
        "id": "60c83157-b20e-4912-9fb0-c905d40b5e3a",
        "name": "BOX 1",
        "width": 1000,
        "height": 1800,
        "depth": 500,
        "panelThickness": 18,
        "frontGap": 2,
        "root": {
          "type": "leaf",
          "id": "70c83157-b20e-4912-9fb0-c905d40b5e3a",
          "content": "drawers",
          "count": 3,
          "front": true,
          "drawerSystem": "blum"
        }
      }
    ]
  }
}
```

Zabudowa składa się z ordered listy modułów `boxes`, ustawianych obok siebie
od lewej do prawej. Każdy BOX ma własne wymiary, grubość płyty, odstęp frontu i
własne drzewo segmentów. Projekt musi mieć od 1 do 20 BOX-ów. Identyfikatory
BOX-ów i wszystkich węzłów segmentów muszą być unikalne w obrębie całego
projektu. Nazwa BOX-a ma od 1 do 100 znaków.

Zakres wymiarów każdego BOX-a: szerokość 300–6000, wysokość 300–4000,
głębokość 200–1200, grubość płyty 12–40, odstęp frontu maksymalnie 20.

Węzeł `root`/`first`/`second` jest rekurencyjny. Liść (`type: "leaf"`) ma
`content: "empty" | "shelves" | "drawers"`, `count` 0–20, `front` oraz
`drawerSystem: "skrzyniowa" | "blum" | "gtv" | "rejs"`. Pole `drawerSystem`
jest istotne tylko dla zawartości `drawers`; domyślną wartością jest
`skrzyniowa`. `front` określa, czy element istnieje produkcyjnie. Widoczność
frontu jest stanem widoku frontendowego, nie częścią konfiguracji
przesyłanej lub zapisywanej przez API.

Podział (`type: "split"`) ma `direction: "vertical" | "horizontal"`,
`measuredSegment: "first" | "second"`, `dimensionMm` oraz potomków `first`
i `second`. `dimensionMm` to wymiar użyteczny wskazanego segmentu; grubość
przegrody odejmowana jest od przestrzeni rodzica dokładnie raz. `first`
oznacza segment lewy/górny, `second` prawy/dolny. Oba segmenty muszą mieć co
najmniej 100 mm. Dla półek walidator wymaga co najmniej 100 mm wolnej
przestrzeni pomiędzy każdą parą półek oraz korpusem. Dla szuflad sprawdzany
jest odstęp systemowy lub grubość płyty, minimalna wysokość frontu oraz
użyteczna głębokość.

`schemaVersion` ma obecnie wartość `3`. Starsze projekty z jednym korpusem
(`width`, `height`, `depth`, `panelThickness`, `frontGap`, `root`) oraz
podziałami procentowymi (`ratio`) są akceptowane przy odczycie API. Backend
opakowuje taki projekt jako `BOX 1`, rekurencyjnie przelicza `ratio` na
wymiary w mm, zaokrąglając do najbliższego milimetra, i zapisuje nowy format
przy następnym zapisie projektu. Identyfikator migrowanego BOX-a jest
wyprowadzany deterministycznie ze starego identyfikatora korzenia, więc
kolejne odczyty tego samego projektu nie zmieniają identyfikatorów. Klucze
`edgeOverrides` dawnych formatek są automatycznie przepisywane na nowe
identyfikatory zawierające BOX. Nowy zapis emituje wyłącznie format
wieloboxowy z wymiarami w mm. Wersje schematu wyższe niż 3 są odrzucane.

## Katalog i generowanie modułów

`GET /api/modules` zwraca katalog zawierający `id`, nazwę, opis, domyślną
zawartość oraz `parameters` (identyfikator, etykieta, minimum, maksimum i
wartość domyślną). Dostępne identyfikatory: `open-shelves`, `with-fronts`,
`drawers`, `mixed`, `custom`. Moduł `custom` oznacza pusty BOX z czterech płyt
zewnetrznych. Endpointy są zachowane dla zgodności i narzędzi; bieżący
interfejs użytkownika dodaje puste BOX-y lokalnie, bez katalogu modułów.

`POST /api/modules/{moduleId}/generate` przyjmuje:

```json
{
  "width": 1200,
  "height": 2100,
  "depth": 550,
  "panelThickness": 18,
  "frontGap": 2,
  "shelfCount": 3,
  "drawerCount": 4
}
```

Odpowiedzią jest zwalidowany obiekt `Cabinet` wspólnego modelu projektu.
Nieznany moduł lub niepoprawne parametry zwracają `400`.

## Rozpis formatek

`POST /api/cut-list/preview` przyjmuje bieżący obiekt `Cabinet` i zwraca
wyliczoną listę produkcyjną; wynik nie jest zapisywany jako odrębna kopia.
`GET /api/projects/{id}/cut-list` zwraca analogiczny wynik dla projektu
zapisanego wcześniej.

Odpowiedź zawiera `items`, `edgeSummary`, `totalAreaM2` i `totalItems`.
`lengthMm` i `widthMm` są wymiarami gotowymi. `substrateLengthMm` i
`substrateWidthMm` są wymiarami płyty przed okleinowaniem; system odejmuje
grubość okleiny na odpowiednich krawędziach od wymiaru rdzenia. Kolejność
krawędzi w `edges` jest `front`, `back`, `left`, `right`. Brak okleiny oznaczony
jest jako `null`.

Każdy BOX jest rozliczany niezależnie: dwa boki oraz wieniec górny i dolny.
`sourceSegment` zawiera nazwę BOX-a, źródłowy segment oraz identyfikator BOX-a,
a identyfikatory formatek zawierają identyfikator BOX-a. Dzięki temu korpusy
BOX-ów o identycznych wymiarach i nazwach pozostają rozdzielone w rozpisie. `memberIds` zawiera identyfikatory
formatek zgrupowanych w danym wierszu; zmiana okleiny jest zapisywana dla
każdego członka grupy. `edgeSummary.lengthM` jest sumą długości w metrach, bez
ukrytego zapasu. Materiały i domyślne okleiny mają jawne wartości;
`edgeOverrides` pozwala zachować zmiany dla konkretnych identyfikatorów
formatek.

Dla klasycznych szuflad skrzyniowych każda szuflada jest rozliczana jako front,
dwa boki, tył i dno z płyty. Dla systemów `blum`, `gtv` i `rejs` boki szuflady
są elementami metalowymi, dlatego rozpis nie generuje formatki
`drawer-side`; zawiera front, tył i dno z płyty. Przyjęte w pierwszej wersji
odliczenia szerokości wynoszą: `skrzyniowa` — grubość płyty, `blum` — 37 mm,
`gtv` — 36 mm, `rejs` — 36 mm na każdą stronę. Wysokość szuflad jest dzielona
równomiernie, a głębokość skrzynki jest wyliczana po odjęciu dwóch grubości
płyty. Szczegółowe luzy montażowe i alternatywne serie prowadnic nie są jeszcze
parametryzowane.

Lista rozróżnia wymiary gotowe i wymiary rdzenia przed okleinowaniem;
optymalizacja rozkroju nie jest wykonywana.

## Endpointy

| Metoda | Ścieżka | Opis | Odpowiedzi |
|---|---|---|---|
| GET | `/health` | Healthcheck serwera | `200 text/plain` |
| GET | `/api/projects` | Lista projektów | `200 Project[]` |
| POST | `/api/projects` | Utworzenie projektu | `200 Project`, `400` |
| GET | `/api/projects/{id}` | Odczyt projektu | `200 Project`, `404` |
| PUT | `/api/projects/{id}` | Zapis zmian | `200 Project`, `400`, `404` |
| DELETE | `/api/projects/{id}` | Usunięcie projektu | `204`, `404` |
| GET | `/api/modules` | Katalog generatorów | `200 Module[]` |
| POST | `/api/modules/{moduleId}/generate` | Generowanie konfiguracji modułu | `200 Cabinet`, `400` |
| GET | `/api/projects/{id}/cut-list` | Rozpis zapisanego projektu | `200 CutList`, `404` |
| POST | `/api/cut-list/preview` | Rozpis niezapisanej konfiguracji | `200 CutList`, `400` |

Odpowiedź `Project` zawiera pola żądania oraz `id`, `createdAt` i `updatedAt`.
Błędy mają postać `{ "error": { "code": "...", "message": "..." } }`.
Nieznane błędy infrastruktury zwracają `500 internal_error` bez szczegółów
wewnętrznych.
