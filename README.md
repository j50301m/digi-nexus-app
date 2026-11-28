<h1>
  <a href="https://diginexus.app/">
    <picture>
      <source media="(prefers-color-scheme: dark)" srcset="./web/public/brand/diginexus-lockup-dark.svg">
      <img src="./web/public/brand/diginexus-lockup-light.svg" alt="DigiNexus" width="288">
    </picture>
  </a>
</h1>

DigiNexus is an unofficial Digimon Card Game simulator. Search cards in four
languages, build decks, play locally or online, challenge bots, and watch replays.

## Run locally

Use Docker Compose, Node.js 22.21.1 and the [pinned Rust toolchain](rust-toolchain.toml).
On Linux x86-64, install `lld` for the workspace linker configuration.

```bash
test -e .env || cp .env.example .env
docker compose up -d --wait postgres redis meilisearch mailpit
cargo run -p migration -- up
cargo run -p api -- reindex
npm ci --prefix web
```

Run `cargo run -p api` and `npm run dev --prefix web` in separate terminals.
Open `http://localhost:5173`. The initial search catalog
is empty. See [card data](docs/card-data.md) to populate it.

## Maintainer links

[Development and tests](docs/development.md) · [Project handbook](docs/README.md) ·
[Report a bug or suggestion](CONTRIBUTING.md) · [Report a vulnerability privately](SECURITY.md)
