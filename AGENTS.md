# Projekt: web app (Rust backend + Svelte frontend)

## Struktura
- `backend/` – Rust, Axum, sqlx, Postgres
- `frontend/` – Svelte 5 + Vite + TypeScript
- Kontrakt API: `docs/api.md` (lub OpenAPI). Zmiana API = aktualizacja kontraktu i obu stron.

## Komendy
- Backend: `cargo fmt --check`, `cargo clippy --all-targets -- -D warnings`, `cargo test`
- Baza: `cargo sqlx prepare` po zmianie zapytań lub migracji
- Frontend: `npm run lint`, `npm run check`, `npm test`, `npm run build`
- Po każdej zmianie uruchom komendy dla dotkniętej części.

## Rust – zasady
- Handlery cienkie, logika w warstwie serwisów. Współdzielony stan w jednym `AppState` (Clone, wewnątrz `Arc`).
- Jeden typ `AppError` (thiserror) implementujący `IntoResponse`, a `From` dla błędów sqlx i innych, żeby działało `?`.
- Zakaz `.unwrap()` i `.expect()` w kodzie produkcyjnym (dozwolone w testach i przy starcie aplikacji).
- Błędy 5xx loguj z pełnym szczegółem przez `tracing::error!`, a klientowi zwracaj tylko stabilny kod i bezpieczny komunikat. Nigdy surowy tekst błędu sqlx.
- Zapytania przez `sqlx::query!`/`query_as!` (sprawdzane w czasie kompilacji). Migracje w `migrations/`.
- Logowanie wyłącznie przez `tracing` (`#[instrument(skip(state))]`), bez `println!`.
- Middleware przez `tower-http`: trace, timeout, cors, compression.
- Walidację wejścia rób w extractorach lub typach, nie w handlerze.
- Preferuj typy domenowe (newtype) zamiast gołych `String`/`i64`. Unikaj zbędnych `clone()`.
- Kod `unsafe` tylko po jawnej zgodzie.

## Svelte – zasady
- Svelte 5 z runami (`$state`, `$derived`, `$effect`). Nie używaj starej składni `$:` ani stores tam, gdzie wystarczą runy.
- TypeScript w trybie strict, zakaz `any`.
- Cała komunikacja z API w jednym module `src/lib/api/`, z typowanymi odpowiedziami.
- Małe komponenty, dostępność (aria, etykiety, nawigacja klawiaturą).
- Nowych zależności unikaj. Najpierw sprawdź, czy da się to zrobić natywnie.

## Ogólne
- Małe, skupione zmiany i testy do nowej logiki oraz poprawek błędów.
- Bez commitów i `git push` bez wyraźnej prośby.
- Sekretów nie commituj. Konfiguracja przez zmienne środowiskowe, a `.env.example` aktualizuj.