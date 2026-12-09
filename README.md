# Forma — konfigurator zabudowy meblowej

Webowy konfigurator zabudowy w milimetrach: responsywny edytor Svelte 5 z
podglądem SVG, rekurencyjnymi segmentami oraz API Rust/Axum zapisującym projekty
w PostgreSQL.

## Uruchomienie przez Docker Compose

1. Skopiuj `.env.example` do `.env` i ustaw własne, niepuste
   `POSTGRES_PASSWORD`. Przy składaniu `DATABASE_URL` używaj znaków
   alfanumerycznych, `_` i `-`; dla innych znaków podaj `DATABASE_URL` z
   hasłem zakodowanym procentowo.
2. Uruchom `docker compose up --build`.
3. Otwórz `http://localhost:8080`.

Baza nie wystawia portu na hosta, dane przechowuje nazwany wolumen
`postgres_data`. Migracje uruchamia backend przy starcie.
Interfejs jest domyślnie dostępny tylko lokalnie. Przed wystawieniem aplikacji
do sieci publicznej dodaj uwierzytelnianie i izolację projektów między
użytkownikami — MVP ich nie zawiera.

## Uruchomienie lokalne

Wymagany PostgreSQL oraz Rust i Node.js.

```powershell
# baza: utwórz bazę forma oraz ustaw DATABASE_URL na lokalny adres
cd backend
$env:DATABASE_URL = "postgres://user:password@localhost:5432/forma"
cargo run

# drugi terminal
cd frontend
npm ci
npm run dev
```

Vite przekazuje `/api` do backendu na `127.0.0.1:3000`. Endpoint healthcheck:
`/health`.
Frontend i API korzystają z proxy same-origin; backend nie przyznaje dostępu
CORS obcym originom.

## Weryfikacja

Backend: `cargo fmt --check`, `cargo clippy --all-targets -- -D warnings`,
`cargo test`. Frontend: `npm run lint`, `npm run check`, `npm test`,
`npm run build`.

Test zapisu/odczytu CRUD wymaga osobnej, testowej bazy PostgreSQL:
`$env:TEST_DATABASE_URL = "postgres://user:password@localhost:5432/forma_test"`
oraz `cargo test --test api -- --ignored` (uruchamiaj wyłącznie na bazie
przeznaczonej do testów).

Kontrakt CRUD i struktura projektu: [`docs/api.md`](docs/api.md).
