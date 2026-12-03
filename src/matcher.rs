use regex::Regex;
use serde::{Deserialize, Serialize};

/// Response data for matching/filtering.
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct Response {
    pub url: String,
    pub status: u16,
    pub status_text: String,
    pub content_size: u64,
    pub line_count: usize,
    pub word_count: usize,
    pub elapsed_ms: u64,
    pub body: String,
    pub headers: Vec<(String, String)>,
    pub content_type: String,
    pub location: Option<String>,
}

impl Response {
    pub fn new() -> Self {
        Self {
            url: String::new(),
            status: 0,
            status_text: String::new(),
            content_size: 0,
            line_count: 0,
            word_count: 0,
            elapsed_ms: 0,
            body: String::new(),
            headers: Vec::new(),
            content_type: String::new(),
            location: None,
        }
    }

    /// Compute derived fields from body.
    pub fn compute_stats(&mut self) {
        self.line_count = self.body.lines().count();
        self.word_count = self.body.split_whitespace().count();
        self.content_size = self.body.len() as u64;
    }
}

/// A matcher that checks if a response should be reported.
#[derive(Debug, Clone, Default)]
pub struct Matchers {
    pub codes: Option<CodeMatcher>,
    pub size: Option<SizeMatcher>,
    pub lines: Option<CountMatcher>,
    pub words: Option<CountMatcher>,
    pub regex: Option<RegexMatcher>,
    pub time: Option<TimeMatcher>,
    pub mode: SetOperator,
}

/// A filter that removes responses from results.
#[derive(Debug, Clone, Default)]
pub struct Filters {
    pub codes: Option<CodeMatcher>,
    pub size: Option<SizeMatcher>,
    pub lines: Option<CountMatcher>,
    pub words: Option<CountMatcher>,
    pub regex: Option<RegexMatcher>,
    pub time: Option<TimeMatcher>,
    pub mode: SetOperator,
}

#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub enum SetOperator {
    #[default]
    And,
    Or,
}

impl From<&str> for SetOperator {
    fn from(s: &str) -> Self {
        match s.to_lowercase().as_str() {
            "and" => SetOperator::And,
            _ => SetOperator::Or,
        }
    }
}

// --- Code matching ---

#[derive(Debug, Clone)]
pub struct CodeMatcher {
    pub codes: Vec<u16>,
    pub all: bool,
}

impl CodeMatcher {
    pub fn parse(s: &str) -> Option<Self> {
        let s = s.trim();
        if s.is_empty() {
            return None;
        }
        if s == "all" {
            return Some(Self {
                codes: vec![],
                all: true,
            });
        }
        let mut codes = Vec::new();
        for part in s.split(',') {
            let part = part.trim();
            if part.is_empty() {
                continue;
            }
            if part.contains('-') {
                let range: Vec<&str> = part.split('-').collect();
                if range.len() == 2 {
                    if let (Ok(lo), Ok(hi)) = (range[0].parse::<u16>(), range[1].parse::<u16>()) {
                        codes.extend(lo..=hi);
                    }
                }
            } else if let Ok(code) = part.parse::<u16>() {
                codes.push(code);
            }
        }
        if codes.is_empty() {
            None
        } else {
            Some(Self { codes, all: false })
        }
    }

    pub fn matches(&self, status: u16) -> bool {
        if self.all {
            return true;
        }
        self.codes.contains(&status)
    }
}

// --- Size matching ---

#[derive(Debug, Clone)]
pub struct SizeMatcher {
    pub sizes: Vec<u64>,
}

impl SizeMatcher {
    pub fn parse(s: &str) -> Option<Self> {
        let s = s.trim();
        if s.is_empty() {
            return None;
        }
        let mut sizes = Vec::new();
        for part in s.split(',') {
            let part = part.trim();
            if part.is_empty() {
                continue;
            }
            if part.contains('-') {
                let range: Vec<&str> = part.split('-').collect();
                if range.len() == 2 {
                    if let (Ok(lo), Ok(hi)) = (range[0].parse::<u64>(), range[1].parse::<u64>()) {
                        for i in lo..=hi {
                            sizes.push(i);
                        }
                    }
                }
            } else if let Ok(size) = part.parse::<u64>() {
                sizes.push(size);
            }
        }
        if sizes.is_empty() {
            None
        } else {
            Some(Self { sizes })
        }
    }

    pub fn matches(&self, size: u64) -> bool {
        self.sizes.contains(&size)
    }
}

// --- Count matching (lines/words) ---

#[derive(Debug, Clone)]
pub struct CountMatcher {
    pub counts: Vec<usize>,
}

impl CountMatcher {
    pub fn parse(s: &str) -> Option<Self> {
        let s = s.trim();
        if s.is_empty() {
            return None;
        }
        let mut counts = Vec::new();
        for part in s.split(',') {
            let part = part.trim();
            if part.is_empty() {
                continue;
            }
            if part.contains('-') {
                let range: Vec<&str> = part.split('-').collect();
                if range.len() == 2 {
                    if let (Ok(lo), Ok(hi)) = (range[0].parse::<usize>(), range[1].parse::<usize>())
                    {
                        counts.extend(lo..=hi);
                    }
                }
            } else if let Ok(count) = part.parse::<usize>() {
                counts.push(count);
            }
        }
        if counts.is_empty() {
            None
        } else {
            Some(Self { counts })
        }
    }

    pub fn matches(&self, count: usize) -> bool {
        self.counts.contains(&count)
    }
}

// --- Regex matching ---

#[derive(Debug, Clone)]
pub struct RegexMatcher {
    pub pattern: Regex,
}

impl RegexMatcher {
    pub fn parse(s: &str) -> Option<Self> {
        if s.trim().is_empty() {
            return None;
        }
        Regex::new(s.trim()).ok().map(|re| Self { pattern: re })
    }

    pub fn matches(&self, body: &str) -> bool {
        self.pattern.is_match(body)
    }
}

// --- Time matching ---

#[derive(Debug, Clone)]
pub struct TimeMatcher {
    pub threshold_ms: u64,
    pub greater_than: bool,
}

impl TimeMatcher {
    /// Parse ">100" or "<100"
    pub fn parse(s: &str) -> Option<Self> {
        let s = s.trim();
        if s.starts_with('>') {
            let ms = s.trim_start_matches(">").trim().parse::<u64>().ok()?;
            Some(Self {
                threshold_ms: ms,
                greater_than: true,
            })
        } else if s.starts_with('<') {
            let ms = s.trim_start_matches("<").trim().parse::<u64>().ok()?;
            Some(Self {
                threshold_ms: ms,
                greater_than: false,
            })
        } else {
            None
        }
    }

    pub fn matches(&self, elapsed_ms: u64) -> bool {
        if self.greater_than {
            elapsed_ms > self.threshold_ms
        } else {
            elapsed_ms < self.threshold_ms
        }
    }
}

impl Matchers {
    /// Check if a response matches any matcher (using the configured mode).
    pub fn is_match(&self, resp: &Response) -> bool {
        let mut results = Vec::new();

        if let Some(ref m) = self.codes {
            results.push(m.matches(resp.status));
        }
        if let Some(ref m) = self.size {
            results.push(m.matches(resp.content_size));
        }
        if let Some(ref m) = self.lines {
            results.push(m.matches(resp.line_count));
        }
        if let Some(ref m) = self.words {
            results.push(m.matches(resp.word_count));
        }
        if let Some(ref m) = self.regex {
            results.push(m.matches(&resp.body));
        }
        if let Some(ref m) = self.time {
            results.push(m.matches(resp.elapsed_ms));
        }

        if results.is_empty() {
            // No matchers configured — match nothing
            return false;
        }

        match self.mode {
            SetOperator::And => results.iter().all(|&r| r),
            SetOperator::Or => results.iter().any(|&r| r),
        }
    }
}

impl Filters {
    /// Check if a response should be filtered out.
    pub fn is_filtered(&self, resp: &Response) -> bool {
        let mut results = Vec::new();

        if let Some(ref f) = self.codes {
            results.push(f.matches(resp.status));
        }
        if let Some(ref f) = self.size {
            results.push(f.matches(resp.content_size));
        }
        if let Some(ref f) = self.lines {
            results.push(f.matches(resp.line_count));
        }
        if let Some(ref f) = self.words {
            results.push(f.matches(resp.word_count));
        }
        if let Some(ref f) = self.regex {
            results.push(f.matches(&resp.body));
        }
        if let Some(ref f) = self.time {
            results.push(f.matches(resp.elapsed_ms));
        }

        if results.is_empty() {
            return false;
        }

        match self.mode {
            SetOperator::And => results.iter().all(|&r| r),
            SetOperator::Or => results.iter().any(|&r| r),
        }
    }
}

/// Build matchers from CLI args.
pub fn build_matchers(
    match_codes: Option<&str>,
    match_size: Option<&str>,
    match_lines: Option<&str>,
    match_words: Option<&str>,
    match_regex: Option<&str>,
    match_time: Option<&str>,
    match_mode: &str,
) -> Matchers {
    Matchers {
        codes: match_codes.and_then(CodeMatcher::parse),
        size: match_size.and_then(SizeMatcher::parse),
        lines: match_lines.and_then(CountMatcher::parse),
        words: match_words.and_then(CountMatcher::parse),
        regex: match_regex.and_then(RegexMatcher::parse),
        time: match_time.and_then(TimeMatcher::parse),
        mode: SetOperator::from(match_mode),
    }
}

/// Build filters from CLI args.
pub fn build_filters(
    filter_codes: Option<&str>,
    filter_size: Option<&str>,
    filter_lines: Option<&str>,
    filter_words: Option<&str>,
    filter_regex: Option<&str>,
    filter_time: Option<&str>,
    filter_mode: &str,
) -> Filters {
    Filters {
        codes: filter_codes.and_then(CodeMatcher::parse),
        size: filter_size.and_then(SizeMatcher::parse),
        lines: filter_lines.and_then(CountMatcher::parse),
        words: filter_words.and_then(CountMatcher::parse),
        regex: filter_regex.and_then(RegexMatcher::parse),
        time: filter_time.and_then(TimeMatcher::parse),
        mode: SetOperator::from(filter_mode),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn make_response(status: u16, body: &str) -> Response {
        let mut r = Response::new();
        r.status = status;
        r.body = body.to_string();
        r.compute_stats();
        r
    }

    #[test]
    fn test_code_matcher_single() {
        let m = CodeMatcher::parse("404").unwrap();
        assert!(m.matches(404));
        assert!(!m.matches(200));
    }

    #[test]
    fn test_code_matcher_range() {
        let m = CodeMatcher::parse("200-299").unwrap();
        assert!(m.matches(200));
        assert!(m.matches(299));
        assert!(!m.matches(300));
    }

    #[test]
    fn test_code_matcher_all() {
        let m = CodeMatcher::parse("all").unwrap();
        assert!(m.matches(200));
        assert!(m.matches(404));
        assert!(m.matches(999));
    }

    #[test]
    fn test_size_matcher() {
        let m = SizeMatcher::parse("4242").unwrap();
        assert!(m.matches(4242));
        assert!(!m.matches(4243));
    }

    #[test]
    fn test_regex_matcher() {
        let m = RegexMatcher::parse(r"error").unwrap();
        assert!(m.matches("something error happened"));
        assert!(!m.matches("all good"));
    }

    #[test]
    fn test_time_matcher() {
        let m = TimeMatcher::parse(">100").unwrap();
        assert!(m.matches(200));
        assert!(!m.matches(50));

        let m = TimeMatcher::parse("<100").unwrap();
        assert!(m.matches(50));
        assert!(!m.matches(200));
    }

    #[test]
    fn test_matchers_or() {
        let mut m = Matchers::default();
        m.mode = SetOperator::Or;
        m.codes = Some(CodeMatcher {
            codes: vec![404],
            all: false,
        });
        m.size = Some(SizeMatcher { sizes: vec![4242] });

        let resp = make_response(404, "short");
        assert!(m.is_match(&resp)); // matches code

        let resp = make_response(200, &"x".repeat(4242));
        assert!(m.is_match(&resp)); // matches size
    }

    #[test]
    fn test_matchers_and() {
        let mut m = Matchers::default();
        m.mode = SetOperator::And;
        m.codes = Some(CodeMatcher {
            codes: vec![404],
            all: false,
        });
        m.size = Some(SizeMatcher { sizes: vec![4242] });

        let resp = make_response(404, "short");
        assert!(!m.is_match(&resp)); // code matches but size doesn't
    }

    #[test]
    fn test_filters() {
        let f = Filters {
            codes: Some(CodeMatcher {
                codes: vec![404],
                all: false,
            }),
            ..Default::default()
        };
        let resp = make_response(404, "not found");
        assert!(f.is_filtered(&resp));

        let resp = make_response(200, "ok");
        assert!(!f.is_filtered(&resp));
    }
}
