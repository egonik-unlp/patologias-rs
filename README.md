# patologias-rs

Pathology report manager (cytology and histopathology studies). Built with
[Leptos](https://leptos.dev) + Axum, PostgreSQL via Diesel, and Tailwind.

## Requirements

- Rust, installed with [rustup](https://rustup.rs) (same command on Linux and macOS):

  ```bash
  curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh
  ```

  The nightly toolchain is picked up automatically from `rust-toolchain.toml`.
- PostgreSQL (any recent version) and its client library, `libpq`.

### Linux (Debian/Ubuntu)

```bash
sudo apt install libpq-dev postgresql
```

On Fedora: `sudo dnf install libpq-devel postgresql-server`.

### macOS

```bash
brew install libpq postgresql@16
brew services start postgresql@16
export PQ_LIB_DIR="$(brew --prefix libpq)/lib"   # add to your ~/.zshrc
```

### Postgres with Docker (either OS)

If you'd rather not install Postgres natively (you still need `libpq` from above):

```bash
docker run -d --name patologias-db -p 5432:5432 \
  -e POSTGRES_PASSWORD=postgres -e POSTGRES_DB=patologias postgres:16
```

### Rust tools (both OSes)

```bash
rustup target add wasm32-unknown-unknown --toolchain nightly
cargo install cargo-leptos --locked
```

## Setup

1. Create a `.env` in the project root:

   ```env
   DATABASE_URL=postgres://postgres:postgres@localhost:5432/patologias
   PAGE_LENGTH=20
   ```

   With a native Postgres install, change the user and password to match yours.

2. Create the database (skip this with Docker, which already created it):

   ```bash
   createdb patologias                # macOS (Homebrew)
   sudo -u postgres createdb patologias   # Linux
   ```

## Run

```bash
cargo leptos watch
```

The app runs the database migrations on startup. Open <http://127.0.0.1:3000/login>.
The page reloads automatically when you edit the code.

The first time, create an admin user (after the app has started once, so the tables
exist). The password is read from stdin:

```bash
cargo run --features ssr --bin create-admin -- <username> "<full name>"
```

## Optional

- **Test data:** put `studies-test.csv` in `data/` (CSV files aren't committed), then run
  `cargo run --features ssr --bin load-reports`. It only runs on an empty `studies` table.
- **Release build:** `cargo leptos build --release` writes the server binary to
  `target/release/` and the static site to `target/site/`.
