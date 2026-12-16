# Ports And Adapters

The core of the program depends on two traits. Concrete code for HTTP, the
rating services and the terminal sits outside them.

## Dependency picture

```text
╔═ Driving side ═══════════════════════════════════════════╗
║  src/main.rs ──> cli::run      (cli/args, cli/render)    ║
╚══════════════════════════╤═══════════════════════════════╝
                           ▼
╔═ Application (ports) ════════════════════════════════════╗
║  trait RatingSource            trait HttpClient          ║
╚════════════▲═════════════════════════▲═══════════════════╝
             │ implements              │ implements
╔═ Driven side (adapters) ═════════════╧═══════════════════╗
║  Uscf  Lichess  ChessCom  Fide      UreqHttpClient       ║
╚══════════════════════════╤═══════════════════════════════╝
                           ▼
╔═ Domain ═════════════════════════════════════════════════╗
║  RatingProfile  PlayerIdentity  Ratings  RatingMetadata  ║
║  Provider  Category  Candidate  uscf_math                ║
╚══════════════════════════════════════════════════════════╝
```

Data flow: arguments → configuration → `rating_source(provider, http)` →
`fetch(player)` → `RatingProfile` → rendered output.

The domain imports nothing from the other layers, and the ports import only the
domain. Adapters never construct their own HTTP client.

## Ports

- `HttpClient::get(url) -> Result<String, HttpError>`
- `RatingSource::fetch(player) -> Result<Option<RatingProfile>, FetchError>`.
  `Ok(None)` means the provider has no usable data. `FetchError` distinguishes
  an HTTP failure, an unreadable response and an ambiguous name.

## Wiring

`main` creates the `UreqHttpClient` and the configuration path and passes them
to `cli::run`, which picks a source with `adapters::rating_source`. Tests call
`cli::run` with a stub client and capture its output.

`cli::run` turns `FetchError` into what the user sees: an HTTP failure prints a
warning and "No ratings found", an ambiguous name lists the candidates, and an
unreadable response exits with a non-zero status.

## Adding a provider

1. Add a variant to `domain::Provider`; the compiler points out each `match`
   that needs it.
2. Implement `RatingSource` in a new file under `src/adapters/`.
3. Add its flag to `ProviderFlags` and `Cli::provider` in `src/cli/args.rs`.
