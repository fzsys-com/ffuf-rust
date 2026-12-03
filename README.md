# ffuf-rust

A fast web fuzzer written in Rust — inspired by [ffuf](https://github.com/ffuf/ffuf).

## Features

- **FUZZ keyword** — place anywhere in URL, headers, or POST data
- **Multi-wordlist modes** — clusterbomb, pitchfork, sniper
- **Matchers** — status code, size, lines, words, regex, response time (and/or)
- **Filters** — same dimensions as matchers
- **Extensions** — append file extensions to FUZZ values
- **Concurrent requests** — tokio + reqwest (rustls), configurable threads
- **Proxy support** — HTTP/HTTPS/SOCKS5
- **Output formats** — CLI (colored), JSON, CSV
- **Auto-calibration** — `--auto-calibration`
- **Delay/rate limiting** — per-request delay or requests-per-second
- **Maxtime** — overall and per-job time limits
- **Recursion** — recursive directory scanning (Phase 2)

## Quick Start

```bash
# Directory discovery
ffuf-rust -w /path/to/wordlist.txt -u https://target/FUZZ

# Match all, filter 404
ffuf-rust -w wordlist.txt -u https://target/FUZZ --match-code all --filter-code 404

# Host header fuzzing
ffuf-rust -w hosts.txt -u https://target/ -H "Host: FUZZ" --match-code 200

# POST data fuzzing
ffuf-rust -w passwords.txt -X POST -d "username=admin&password=FUZZ" -u https://target/login.php --filter-code 401

# Multiple wordlists (clusterbomb)
ffuf-rust -w params.txt:PARAM -w values.txt:VAL -u "https://target/?PARAM=VAL" --match-regex "VAL"

# With extensions
ffuf-rust -w wordlist.txt -u https://target/FUZZ -e php,txt,html

# JSON output
ffuf-rust -w wordlist.txt -u https://target/FUZZ --json

# Save to file
ffuf-rust -w wordlist.txt -u https://target/FUZZ -o results.json

# With proxy
ffuf-rust -w wordlist.txt -u https://target/FUZZ -x http://127.0.0.1:8080

# Rate limiting
ffuf-rust -w wordlist.txt -u https://target/FUZZ --rate 100 -t 50
```

## CLI Options

| Option | Description |
|--------|-------------|
| `-w, --wordlist <FILE:KEYWORD>` | Wordlist file path and optional keyword |
| `-u, --url <URL>` | Target URL (required) |
| `-H, --header <Name: Value>` | HTTP header (multiple allowed) |
| `-X, --method <METHOD>` | HTTP method [default: GET] |
| `-d, --data <DATA>` | POST data |
| `-b, --cookie <COOKIES>` | Cookie data |
| `--input-cmd <CMD>` | External command for input generation |
| `--input-num <NUM>` | Number of inputs for --input-cmd |
| `--mode <MODE>` | Multi-wordlist mode: clusterbomb, pitchfork, sniper |
| `-e, --extensions <EXT1,EXT2>` | File extensions to try |
| `--match-code <CODES>` | Match status codes (or "all") |
| `--match-size <SIZE>` | Match response size |
| `--match-lines <LINES>` | Match line count |
| `--match-words <WORDS>` | Match word count |
| `--match-regex <REGEX>` | Match regex |
| `--match-time <TIME>` | Match response time (>100 or <100) |
| `--mmode <AND/OR>` | Matcher set operator [default: or] |
| `--filter-code <CODES>` | Filter status codes |
| `--filter-size <SIZE>` | Filter response size |
| `--filter-lines <LINES>` | Filter line count |
| `--filter-words <WORDS>` | Filter word count |
| `--filter-regex <REGEX>` | Filter regex |
| `--filter-time <TIME>` | Filter response time |
| `--fmode <AND/OR>` | Filter set operator [default: or] |
| `-t, --threads <N>` | Concurrent threads [default: 40] |
| `--timeout <SECS>` | Request timeout [default: 10] |
| `-x, --proxy <URL>` | Proxy URL |
| `-p, --delay <DELAY>` | Delay between requests (or range "0.1-2.0") |
| `--rate <RPS>` | Requests per second |
| `--maxtime <SECS>` | Max total running time |
| `--maxtime-job <SECS>` | Max per-job time |
| `--auto-calibration` | Auto-calibrate filters |
| `-c, --color` | Colorize output |
| `--json` | JSON output |
| `-o, --output-file <FILE>` | Save results to file |
| `--output-dir <DIR>` | Save results to directory |
| `--output-format <FMT>` | Output format: json, csv |
| `-r, --redirect` | Follow redirects |
| `--raw` | Do not encode URI |
| `-s, --silent` | Silent mode |
| `-v, --verbose` | Verbose output |

## Build

```bash
cargo build --release
# Binary at: target/release/ffuf-rust
```

## Development

```bash
cargo test          # Run all tests
cargo clippy        # Lint
cargo fmt           # Format
```

## License

MIT — see [LICENSE](LICENSE).
