# API — Forma cabinet planner

Baza ścieżek: `/api`. Dane są przesyłane jako JSON w UTF-8. UUID-y są tekstowe,
a nazwy pól używają `camelCase`. Wszystkie wymiary są całkowitymi milimetrami.

## Projekt i model konfiguracji

```json
{
  "name": "Zabudowa w sypialni",
  "cabinet": {
    "schemaVersion": 5,
    "material": "Płyta meblowa",
    "edgeOverrides": {},
    "plinthHeightMm": 100,
    "leftFillerMm": null,
    "rightFillerMm": null,
    "topFillerMm": 30,
    "boxes": [
      {
        "id": "60c83157-b20e-4912-9fb0-c905d40b5e3a",
        "name": "BOX 1",
        "width": 1000,
        "height": 1800,
        "depth": 500,
        "panelThickness": 18,
        "frontGap": 2,
        "stackedOnBoxId": null,
        "carcassJoin": "between_sides",
        "root": {
          "type": "leaf",
          "id": "70c83157-b20e-4912-9fb0-c905d40b5e3a",
          "content": "drawers",
          "count": 3,
          "front": true,
          "drawerSystem": "blum",
          "drawerSideHeight": "M",
          "drawerRunnerLengthMm": 450
        }
      }
    ]
  }
}
```

Zabudowa składa się z ordered listy modułów `boxes`. BOX-y bazowe
(`stackedOnBoxId: null`) są ustawiane obok siebie od lewej do prawej (bez przerwy)
i stoją na cokole. BOX może być nadstawką (`stackedOnBoxId` = id BOX-a pod
spodem): lewy brzeg jest wyrównany do lewego brzegu BOX-a bazowego, stoi
bezpośrednio na nim, a jego szerokość można ustawić niezależnie (może obejmować
kilka BOX-ów niżej), pod warunkiem że w całości jest podparty BOX-ami na tym
samym poziomie i nie nachodzi na inne BOX-y. Głębokość nadstawki musi być taka
sama jak BOX-a pod spodem. Projekt musi mieć od 1 do 20 BOX-ów. Identyfikatory
BOX-ów i wszystkich węzłów segmentów muszą być unikalne. Nazwa BOX-a ma od 1 do
100 znaków.

Zakres wymiarów każdego BOX-a: szerokość 300–6000, wysokość 300–4000,
głębokość 200–1200, grubość płyty 12–40, odstęp frontu maksymalnie 20.

`carcassJoin` określa sposób łączenia wieńców z bokami (wspólnie góra/dół):
- `between_sides` (domyślnie) – wieniec między bokami (kręcony do boku): boki `H × D`, wieńce `(W - 2*t) × D`.
- `on_top_of_sides` – wieniec nakładany (kręcony od góry/dołu): boki `(H - 2*t) × D`, wieńce `W × D`.

Wykończenie zabudowy (poziom całej zabudowy): `plinthHeightMm` (cokół, domyślnie
`100`, wymagany, 40–300 mm) oraz opcjonalne blendy `leftFillerMm`,
`rightFillerMm`, `topFillerMm` (`null` = brak, albo 18–400 mm). Cokół i blendy
są doliczane do wymiarów zewnętrznych rysunku technicznego i generują formatki
(`plinth`, `filler`) w rozpisie. Cokół generowany jest tylko dla BOX-ów stojących
na podłodze (bez `stackedOnBoxId`).

Węzeł `root`/`first`/`second` jest rekurencyjny. Liść (`type: "leaf"`) ma
`content: "empty" | "shelves" | "drawers"`, `count` 0–20, `front` oraz pola
konfiguracji szuflad: `drawerSystem: "skrzyniowa" | "blum" | "gtv" | "rejs"`,
`drawerSideHeight` (kod wysokości boku systemowego) i `drawerRunnerLengthMm`
(długość prowadnicy NL). Pola szuflad są istotne tylko dla `content: "drawers"`;
domyślne wartości to `skrzyniowa`, pierwszy profil (`H100`) i najdłuższa
prowadnica mieszcząca się w głębokości BOX-a. `front` określa, czy element
istnieje produkcyjnie. Widoczność frontu jest stanem widoku frontendowego.

Systemy szuflad (profile boków / min. wysokość wnęki / wysokość tyłu):
- `skrzyniowa`: H100/120/150/180/220, NL 250–600.
- `blum`: N(69/83/39), M(84/99/54), K(116/131/84), D(204/224/199), NL 270–650.
- `gtv`: H84, H116, H167, H199, NL 250–550.
- `rejs`: H86, H118, H167, H199, NL 270–550.

Podział (`type: "split"`) ma `direction: "vertical" | "horizontal"`,
`measuredSegment: "first" | "second"`, `dimensionMm` oraz potomków `first`
i `second`. `dimensionMm` to wymiar użyteczny wskazanego segmentu; grubość
przegrody odejmowana jest od przestrzeni rodzica dokładnie raz.

`schemaVersion` ma obecnie wartość `5`. Starsze projekty (schema 1–4) są
akceptowane przy odczycie API: backend migruje je (wielobox/mm, domyślny cokół,
domyślne parametry szuflad, `stackedOnBoxId=null`, `carcassJoin=between_sides`),
a następny zapis emituje wyłącznie format schema 5. Wersje schematu wyższe
niż 5 są odrzucane.

## Katalog i generowanie modułów

`GET /api/modules` zwraca katalog. `POST /api/modules/{moduleId}/generate`
przyjmuje parametry i zwraca zwalidowany obiekt `Cabinet` (schema 5).

## Rozpis formatek

`POST /api/cut-list/preview` przyjmuje `Cabinet` i zwraca wyliczoną listę
produkcyjną; `GET /api/projects/{id}/cut-list` analogicznie dla zapisanego projektu.

Odpowiedź zawiera `items`, `edgeSummary`, `totalAreaM2` i `totalItems`.
`lengthMm`/`widthMm` to wymiary gotowe; `substrateLengthMm`/`substrateWidthMm`
to wymiary rdzenia przed okleinowaniem. Kolejność `edges`: `front`, `back`,
`left`, `right` (`null` = brak).

Każdy BOX: dwa boki oraz wieniec górny i dolny (wymiary wg `carcassJoin`), plus
cokół (`plinth`, tylko BOX-y na podłodze). Blendy (`filler`) są elementami
poziomu zabudowy. `sourceSegment` zawiera nazwę BOX-a i identyfikator.
`memberIds` zawiera identyfikatory formatek zgrupowanych w wierszu.

Szuflady: `skrzyniowa` – front, 2 boki, tył, dno z płyty. Systemy `blum`/`gtv`/`rejs`
– bez `drawer-side` (metalowe boki), front/tył/dno wg profilu i NL. Luzy
montażowe przybliżone katalogowo (MVP). Optymalizacja rozkroju nie jest wykonywana.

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

Błędy: `{ "error": { "code": "...", "message": "..." } }`. Nieznane błędy 500
zwracają `internal_error` bez szczegółów wewnętrznych.
