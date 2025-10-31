# Web Scraper

A minimal Rust web scraper that extracts links from webpages.

## Building

```bash
cargo build --release
```

## Running

```bash
./target/release/web-scraper <url>
```

Or use cargo directly:

```bash
cargo run --release -- <url>
```

## Example

```bash
./target/release/web-scraper https://www.rust-lang.org
```

This will fetch the page and print all links found on it.

## Dependencies

- `reqwest` - HTTP client
- `scraper` - HTML parsing
- `tokio` - Async runtime

## Future Improvements

- CSS selector support
- Output to file (JSON, CSV)
- Filtering and pattern matching
- Multi-page crawling
- Concurrent request handling
