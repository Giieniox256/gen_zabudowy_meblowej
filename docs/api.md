# API — Forma cabinet planner

Baza ścieżek: `/api`. Dane są przesyłane jako JSON w UTF-8. UUID-y są tekstowe,
a nazwy pól używają `camelCase`. Wszystkie wymiary są całkowitymi milimetrami.

## Projekt

```json
{
  "name": "Zabudowa w sypialni",
  "cabinet": {
    "width": 2000,
    "height": 2400,
    "depth": 600,
    "panelThickness": 18,
    "frontGap": 2,
    "root": {
      "type": "leaf",
      "id": "60c83157-b20e-4912-9fb0-c905d40b5e3a",
      "content": "shelves",
      "count": 3,
      "front": false
    }
  }
}
```

Węzeł `root`/`first`/`second` jest rekurencyjny. Liść (`type: "leaf"`) ma
`content: "empty" | "shelves" | "drawers"`, `count` 0–20 i `front`. Podział
(`type: "split"`) ma `direction: "vertical" | "horizontal"`, `ratio` 0.05–0.95
i po jednym potomku `first` i `second`. Identyfikatory wszystkich węzłów muszą
być unikalne.

Zakres wymiarów: szerokość 300–6000, wysokość 300–4000, głębokość 200–1200,
grubość płyty 12–40, odstęp frontu maksymalnie 20.

## Endpointy

| Metoda | Ścieżka | Opis | Odpowiedzi |
|---|---|---|---|
| GET | `/health` | Healthcheck serwera | `200 text/plain` |
| GET | `/api/projects` | Lista projektów | `200 Project[]` |
| POST | `/api/projects` | Utworzenie projektu | `200 Project`, `400` |
| GET | `/api/projects/{id}` | Odczyt projektu | `200 Project`, `404` |
| PUT | `/api/projects/{id}` | Zapis zmian | `200 Project`, `400`, `404` |
| DELETE | `/api/projects/{id}` | Usunięcie projektu | `204`, `404` |

Odpowiedź `Project` zawiera pola żądania oraz `id`, `createdAt` i `updatedAt`.
Błędy mają postać `{ "error": { "code": "...", "message": "..." } }`.
Nieznane błędy infrastruktury zwracają `500 internal_error` bez szczegółów
wewnętrznych.

