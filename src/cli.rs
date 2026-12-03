use clap::{ArgAction, Parser, ValueEnum};

#[derive(Debug, Clone, ValueEnum)]
pub enum MultiWordlistMode {
    Clusterbomb,
    Pitchfork,
    Sniper,
}

#[derive(Debug, Clone, ValueEnum)]
pub enum RecursionStrategy {
    Default,
    Greedy,
}

#[derive(Debug, Clone, ValueEnum)]
pub enum OutputFormat {
    Json,
    Ejson,
    Html,
    Md,
    Csv,
    Ecsv,
    All,
}

/// A fast web fuzzer written in Rust
#[derive(Debug, Clone, Parser)]
#[command(
    name = "ffuf-rust",
    version,
    about = "A fast web fuzzer written in Rust — inspired by ffuf"
)]
pub struct CliArgs {
    // === INPUT OPTIONS ===
    /// Wordlist file path and (optional) keyword separated by colon.
    /// eg. '/path/to/wordlist:KEYWORD'
    #[arg(short = 'w', long = "wordlist", value_name = "FILE:KEYWORD")]
    pub wordlists: Vec<String>,

    /// Command producing the input. --input-num is required when using this input method. Overrides -w.
    #[arg(long = "input-cmd", value_name = "CMD")]
    pub input_cmd: Option<String>,

    /// Number of inputs to test. Used in conjunction with --input-cmd.
    #[arg(long = "input-num", default_value = "100", value_name = "NUM")]
    pub input_num: u32,

    /// Shell to be used for running command
    #[arg(long = "input-shell", default_value = "/bin/sh", value_name = "SHELL")]
    pub input_shell: String,

    /// Multi-wordlist operation mode
    #[arg(long = "mode", default_value = "clusterbomb", value_name = "MODE")]
    pub mode: MultiWordlistMode,

    /// Comma separated list of extensions. Extends FUZZ keyword.
    #[arg(short = 'e', long = "extensions", value_name = "EXT1,EXT2")]
    pub extensions: Option<String>,

    /// DirSearch wordlist compatibility mode
    #[arg(short = 'D', long = "dirst compat")]
    pub dirsearch_compat: bool,

    /// Encoders for keywords, eg. 'FUZZ:urlencode b64encode'
    #[arg(long = "enc", value_name = "ENCODERS")]
    pub encoders: Option<String>,

    /// Ignore wordlist comments
    #[arg(long = "ignore-comments")]
    pub ignore_comments: bool,

    /// File containing the raw http request
    #[arg(long = "request", value_name = "FILE")]
    pub request_file: Option<String>,

    /// Protocol to use along with raw request
    #[arg(long = "request-proto", default_value = "https", value_name = "PROTO")]
    pub request_proto: String,

    // === HTTP OPTIONS ===
    /// Target URL
    #[arg(short = 'u', long = "url", value_name = "URL")]
    pub url: String,

    /// Header "Name: Value". Multiple -H flags are accepted.
    #[arg(short = 'H', long = "header", value_name = "Name: Value")]
    pub headers: Vec<String>,

    /// HTTP method to use
    #[arg(
        short = 'X',
        long = "method",
        default_value = "GET",
        value_name = "METHOD"
    )]
    pub method: String,

    /// POST data
    #[arg(short = 'd', long = "data", value_name = "DATA")]
    pub data: Option<String>,

    /// Cookie data "NAME1=VALUE1; NAME2=VALUE2"
    #[arg(short = 'b', long = "cookie", value_name = "COOKIES")]
    pub cookie: Option<String>,

    /// Client cert for authentication
    #[arg(long = "client-cert", value_name = "FILE")]
    pub client_cert: Option<String>,

    /// Client key for authentication
    #[arg(long = "client-key", value_name = "FILE")]
    pub client_key: Option<String>,

    /// Use HTTP2 protocol
    #[arg(long = "http2")]
    pub http2: bool,

    /// Do not fetch the response content
    #[arg(long = "ignore-body")]
    pub ignore_body: bool,

    /// Follow redirects
    #[arg(short = 'r', long = "redirect")]
    pub follow_redirects: bool,

    /// Do not encode URI
    #[arg(long = "raw")]
    pub raw_url: bool,

    /// Target TLS SNI
    #[arg(long = "sni", value_name = "SNI")]
    pub sni: Option<String>,

    /// HTTP request timeout in seconds
    #[arg(long = "timeout", default_value = "10", value_name = "SECS")]
    pub timeout: u64,

    /// Proxy URL (SOCKS5 or HTTP)
    #[arg(short = 'x', long = "proxy", value_name = "URL")]
    pub proxy: Option<String>,

    // === RECURRENCE OPTIONS ===
    /// Scan recursively
    #[arg(long = "recursion")]
    pub recursion: bool,

    /// Maximum recursion depth
    #[arg(long = "recursion-depth", default_value = "0", value_name = "DEPTH")]
    pub recursion_depth: u32,

    /// Recursion strategy
    #[arg(
        long = "recursion-strategy",
        default_value = "default",
        value_name = "STRATEGY"
    )]
    pub recursion_strategy: RecursionStrategy,

    // === MATCHER OPTIONS ===
    /// Match HTTP status codes, or "all"
    #[arg(long = "match-code", value_name = "CODES")]
    pub match_codes: Option<String>,

    /// Match amount of lines in response
    #[arg(long = "match-lines", value_name = "LINES")]
    pub match_lines: Option<String>,

    /// Match regexp
    #[arg(long = "match-regex", value_name = "REGEX")]
    pub match_regex: Option<String>,

    /// Match HTTP response size
    #[arg(long = "match-size", value_name = "SIZE")]
    pub match_size: Option<String>,

    /// Match response time in ms (>100 or <100)
    #[arg(long = "match-time", value_name = "TIME")]
    pub match_time: Option<String>,

    /// Match amount of words in response
    #[arg(long = "match-words", value_name = "WORDS")]
    pub match_words: Option<String>,

    /// Matcher set operator: and, or
    #[arg(long = "mmode", default_value = "or", value_name = "OPERATOR")]
    pub match_mode: String,

    // === FILTER OPTIONS ===
    /// Filter HTTP status codes
    #[arg(long = "filter-code", value_name = "CODES")]
    pub filter_codes: Option<String>,

    /// Filter by amount of lines in response
    #[arg(long = "filter-lines", value_name = "LINES")]
    pub filter_lines: Option<String>,

    /// Filter regexp
    #[arg(long = "filter-regex", value_name = "REGEX")]
    pub filter_regex: Option<String>,

    /// Filter HTTP response size
    #[arg(long = "filter-size", value_name = "SIZE")]
    pub filter_size: Option<String>,

    /// Filter by response time in ms
    #[arg(long = "filter-time", value_name = "TIME")]
    pub filter_time: Option<String>,

    /// Filter by amount of words in response
    #[arg(long = "filter-words", value_name = "WORDS")]
    pub filter_words: Option<String>,

    /// Filter set operator: and, or
    #[arg(long = "fmode", default_value = "or", value_name = "OPERATOR")]
    pub filter_mode: String,

    // === GENERAL OPTIONS ===
    /// Automatically calibrate filtering options
    #[arg(long = "auto-calibration")]
    pub auto_calibrate: bool,

    /// Custom auto-calibration string. Implies -ac
    #[arg(long = "auto-calib-custom", value_name = "STRING")]
    pub auto_calib_custom: Vec<String>,

    /// Per host auto-calibration
    #[arg(long = "auto-calib-host")]
    pub auto_calib_host: bool,

    /// Auto-calibration keyword
    #[arg(
        long = "auto-calib-keyword",
        default_value = "FUZZ",
        value_name = "KEYWORD"
    )]
    pub auto_calib_keyword: String,

    /// Colorize output
    #[arg(short = 'c', long = "color")]
    pub color: bool,

    /// Load configuration from a file
    #[arg(long = "config", value_name = "FILE")]
    pub config_file: Option<String>,

    /// JSON output (newline-delimited)
    #[arg(long = "json")]
    pub json_output: bool,

    /// Maximum running time in seconds for entire process
    #[arg(long = "maxtime", default_value = "0", value_name = "SECS")]
    pub maxtime: u64,

    /// Maximum running time per job in seconds
    #[arg(long = "maxtime-job", default_value = "0", value_name = "SECS")]
    pub maxtime_job: u64,

    /// Seconds of delay between requests, or range "0.1-2.0"
    #[arg(short = 'p', long = "delay", value_name = "DELAY")]
    pub delay: Option<String>,

    /// Rate of requests per second
    #[arg(long = "rate", value_name = "RPS")]
    pub rate: u32,

    /// Silent mode
    #[arg(short = 's', long = "silent")]
    pub silent: bool,

    /// Stop on all error cases
    #[arg(long = "stop-all")]
    pub stop_all: bool,

    /// Stop on spurious errors
    #[arg(long = "stop-error")]
    pub stop_error: bool,

    /// Stop when >95% of responses return 403
    #[arg(long = "stop-forbidden")]
    pub stop_forbidden: bool,

    /// Number of concurrent threads
    #[arg(
        short = 't',
        long = "threads",
        default_value = "40",
        value_name = "THREADS"
    )]
    pub threads: usize,

    /// Verbose output
    #[arg(short = 'v', long = "verbose")]
    pub verbose: bool,

    /// Show version
    #[arg(long = "version", action = ArgAction::SetTrue)]
    pub version: bool,

    // === OUTPUT OPTIONS ===
    /// Write output to file
    #[arg(short = 'o', long = "output-file", value_name = "FILE")]
    pub output_file: Option<String>,

    /// Directory path to store matched results
    #[arg(long = "output-dir", value_name = "DIR")]
    pub output_dir: Option<String>,

    /// Output file format
    #[arg(long = "output-format", default_value = "json", value_name = "FORMAT")]
    pub output_format: OutputFormat,

    /// Don't create output file if no results
    #[arg(long = "output-require")]
    pub output_require: bool,
}
