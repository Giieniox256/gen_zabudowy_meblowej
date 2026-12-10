# API — Forma cabinet planner

Baza ścieżek: `/api`. Dane są przesyłane jako JSON w UTF-8. UUID-y są tekstowe,
a nazwy pól używają `camelCase`. Wszystkie wymiary są całkowitymi milimetrami.

## Projekt i model konfiguracji

```json
{
  "name": "Zabudowa w sypialni",
  "cabinet": {
    "schemaVersion": 2,
    "width": 2000,
    "height": 2400,
    "depth": 600,
    "panelThickness": 18,
    "frontGap": 2,
    "material": "Płyta meblowa",
    "edgeOverrides": {},
    "root": {
      "type": "leaf",
      "id": "60c83157-b20e-4912-9fb0-c905d40b5e3a",
      "content": "shelves",
      "count": 3,
      "front": true
    }
  }
}
```

Węzeł `root`/`first`/`second` jest rekurencyjny. Liść (`type: "leaf"`) ma
`content: "empty" | "shelves" | "drawers"`, `count` 0–20 i `front`. `front`
określa, czy element istnieje produkcyjnie. Widoczność frontu jest stanem
widoku frontendowego, nie częścią konfiguracji przesyłanej lub zapisywanej
przez API.

Podział (`type: "split"`) ma `direction: "vertical" | "horizontal"`,
`measuredSegment: "first" | "second"`, `dimensionMm` oraz potomków `first` i
`second`. `dimensionMm` to wymiar użyteczny wskazanego segmentu; grubość
przegrody odejmowana jest od przestrzeni rodzica dokładnie raz. `first` oznacza
segment lewy/górny, `second` prawy/dolny. Oba segmenty muszą mieć co najmniej
100 mm. Dla półek walidator wymaga co najmniej 100 mm wolnej przestrzeni
pomiędzy każdą parą półek oraz korpusem; wymiary szuflad muszą pomieścić płytę
i minimalne użyteczne wnętrze. Identyfikatory wszystkich węzłów muszą być
unikalne.

`schemaVersion` ma obecnie wartość `2`. Dane starszego schematu, które
przechowują `ratio`, są akceptowane i konwertowane rekurencyjnie przy odczycie
API. Przeliczenie zaokrągla wymiar do najbliższego milimetra; zmigrowany format
zostanie trwale zapisany przy następnym zapisie projektu. Nowy zapis emituje
wyłącznie format wymiarowany w mm. Ustawienia `material` i
`edgeOverrides` są częścią projektu; override jest indeksowany identyfikatorem
formatki.

Zakres wymiarów: szerokość 300–6000, wysokość 300–4000, głębokość 200–1200,
grubość płyty 12–40, odstęp frontu maksymalnie 20.

## Katalog i generowanie modułów

`GET /api/modules` zwraca katalog zawierający `id`, nazwę, opis, domyślną
zawartość oraz `parameters` (identyfikator, etykieta, minimum, maksimum i
wartość domyślna). Dostępne identyfikatory: `open-shelves`, `with-fronts`,
`drawers`, `mixed`, `custom`.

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
`memberIds` zawiera identyfikatory formatek zgrupowanych w danym wierszu;
zmiana okleiny jest zapisywana dla każdego członka grupy.
`edgeSummary.lengthM` jest sumą długości w metrach, bez ukrytego zapasu.
Materiały i domyślne okleiny mają jawne wartości; `edgeOverrides` pozwala
zachować zmiany dla konkretnych identyfikatorów formatek.

Konwencja pierwszej wersji zakłada pełnowymiarowe boki, górę i dno między
bokami, pełne plecy z tej samej płyty co korpus oraz front szuflady i skrzynkę
z bokami, tyłem i dnem. Skrzynka dzieli wysokość segmentu równomiernie;
szczegółowe luzy montażowe i alternatywne konstrukcje szuflad nie są jeszcze
parametryzowane. Lista rozróżnia wymiary gotowe i wymiary rdzenia przed
okleinowaniem; optymalizacja rozkroju nie jest wykonywana.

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
