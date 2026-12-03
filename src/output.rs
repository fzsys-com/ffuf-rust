use colored::Colorize;
use serde::Serialize;
use std::collections::HashMap;
use std::fs;
use std::path::Path;

use crate::cli::CliArgs;
use crate::matcher::Response;

/// Output handler for print and file saving.
#[derive(Debug, Clone)]
pub struct Output {
    json_output: bool,
    color: bool,
    verbose: bool,
    silent: bool,
    output_file: Option<String>,
    output_dir: Option<String>,
    output_format: String,
    matches: Vec<MatchRecord>,
}

#[derive(Debug, Clone, Serialize)]
pub struct MatchRecord {
    pub input: HashMap<String, String>,
    pub url: String,
    pub status: u16,
    pub status_text: String,
    pub content_size: u64,
    pub line_count: usize,
    pub word_count: usize,
    pub elapsed_ms: u64,
    pub content_type: String,
    pub location: Option<String>,
    pub body: String,
}

impl Output {
    pub fn new(args: &CliArgs) -> Self {
        Self {
            json_output: args.json_output,
            color: args.color,
            verbose: args.verbose,
            silent: args.silent,
            output_file: args.output_file.clone(),
            output_dir: args.output_dir.clone(),
            output_format: format!("{:?}", args.output_format).to_lowercase(),
            matches: Vec::new(),
        }
    }

    /// Print a match to stdout.
    pub fn print_match(&self, resp: &Response, tc: &HashMap<String, String>) {
        if self.silent {
            return;
        }

        let record = MatchRecord {
            input: tc.clone(),
            url: resp.url.clone(),
            status: resp.status,
            status_text: resp.status_text.clone(),
            content_size: resp.content_size,
            line_count: resp.line_count,
            word_count: resp.word_count,
            elapsed_ms: resp.elapsed_ms,
            content_type: resp.content_type.clone(),
            location: resp.location.clone(),
            body: if self.verbose {
                resp.body.clone()
            } else {
                String::new()
            },
        };

        if self.json_output {
            if let Ok(json) = serde_json::to_string(&record) {
                println!("{}", json);
            }
        } else {
            // Standard ffuf-style output
            if self.color {
                let _status_str = match resp.status {
                    200..=299 => resp.status.to_string().green(),
                    300..=399 => resp.status.to_string().yellow(),
                    400..=499 => resp.status.to_string().red(),
                    500..=599 => resp.status.to_string().magenta(),
                    _ => resp.status.to_string().normal(),
                };
                println!(
                    "{}\t{}\t{}\t{} B\t{}",
                    format!("[{}]", resp.status).green(),
                    resp.status_text.green(),
                    resp.url.green(),
                    resp.content_size.to_string().dimmed(),
                    format!("[{}ms]", resp.elapsed_ms).dimmed()
                );
            } else {
                println!(
                    "[{}]\t{}\t{}\t{} B\t[{}ms]",
                    resp.status, resp.status_text, resp.url, resp.content_size, resp.elapsed_ms
                );
            }
        }
    }

    /// Save matches to output files.
    pub fn save_files(&self, base_url: &str) -> anyhow::Result<()> {
        // Save to output file
        if let Some(ref path) = self.output_file {
            let content = match self.output_format.as_str() {
                "json" => self.format_json(base_url),
                "csv" | "ecsv" => self.format_csv(base_url),
                _ => self.format_json(base_url),
            };
            if let Some(parent) = Path::new(path).parent() {
                if !parent.as_os_str().is_empty() {
                    fs::create_dir_all(parent)?;
                }
            }
            fs::write(path, content)?;
        }

        // Save to output directory
        if let Some(ref dir) = self.output_dir {
            fs::create_dir_all(dir)?;
            let json_content = self.format_json(base_url);
            fs::write(Path::new(dir).join("results.json"), json_content)?;
        }

        Ok(())
    }

    fn format_json(&self, base_url: &str) -> String {
        #[derive(Serialize)]
        struct OutputWrapper {
            url: String,
            method: String,
            results: Vec<MatchRecord>,
        }

        let wrapper = OutputWrapper {
            url: base_url.to_string(),
            method: String::new(),
            results: self.matches.clone(),
        };

        serde_json::to_string_pretty(&wrapper).unwrap_or_default()
    }

    fn format_csv(&self, _base_url: &str) -> String {
        let mut csv = String::new();
        csv.push_str("input,url,status,lines,words,content-size,ms,content-type\n");
        for m in &self.matches {
            let input_str: String = m
                .input
                .iter()
                .map(|(k, v)| format!("{}={}", k, v))
                .collect::<Vec<_>>()
                .join(",");
            csv.push_str(&format!(
                "{},{},{},{},{},{},{},{}\n",
                input_str,
                m.url,
                m.status,
                m.line_count,
                m.word_count,
                m.content_size,
                m.elapsed_ms,
                m.content_type
            ));
        }
        csv
    }
}
