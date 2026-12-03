use anyhow::Result;
use colored::Colorize;

use indicatif::{ProgressBar, ProgressStyle};
use reqwest::Client;
use std::collections::HashMap;
use std::sync::Arc;
use std::time::{Duration, Instant};

use crate::cli::CliArgs;
use crate::matcher::{build_filters, build_matchers, Filters, Matchers};
use crate::output::Output;
use crate::request::HttpRequest;
use crate::wordlist::Wordlist;

/// The main fuzzer engine.
pub struct Fuzzer {
    args: CliArgs,
    #[allow(dead_code)]
    client: Client,
    request: HttpRequest,
    test_cases: Vec<HashMap<String, String>>,
    matchers: Matchers,
    filters: Filters,
    output: Output,
}

impl Fuzzer {
    pub fn new(args: CliArgs) -> Result<Self> {
        // Build HTTP client
        let mut client_builder = Client::builder()
            .timeout(Duration::from_secs(args.timeout))
            .danger_accept_invalid_certs(true);

        if args.proxy.is_some() {
            if let Some(ref proxy_url) = args.proxy {
                let proxy = if proxy_url.starts_with("socks5") || proxy_url.starts_with("socks4") {
                    reqwest::Proxy::all(proxy_url)
                } else {
                    reqwest::Proxy::all(proxy_url)
                };
                match proxy {
                    Ok(p) => client_builder = client_builder.proxy(p),
                    Err(e) => anyhow::bail!("Invalid proxy: {}", e),
                }
            }
        }

        if args.follow_redirects {
            client_builder = client_builder.redirect(reqwest::redirect::Policy::limited(5));
        }

        if !args.http2 {
            client_builder = client_builder.http1_only();
        }

        let client = client_builder.build()?;

        // Parse wordlists
        let mut wordlists = Vec::new();
        for wl_path in &args.wordlists {
            let wl = Wordlist::load(wl_path)?;
            wordlists.push(wl);
        }

        // Generate test cases
        let mode_str = match &args.mode {
            crate::cli::MultiWordlistMode::Clusterbomb => "clusterbomb",
            crate::cli::MultiWordlistMode::Pitchfork => "pitchfork",
            crate::cli::MultiWordlistMode::Sniper => "sniper",
        };
        let test_cases = Wordlist::generate_test_cases(&wordlists, mode_str)?;

        // Expand extensions
        let test_cases = if let Some(ref exts) = args.extensions {
            let ext_list: Vec<String> = exts
                .split(',')
                .map(|e| e.trim().to_string())
                .filter(|e| !e.is_empty())
                .collect();
            if ext_list.is_empty() {
                test_cases
            } else {
                let mut expanded = Vec::new();
                for tc in &test_cases {
                    if let Some(fuzz_val) = tc.get("FUZZ") {
                        let mut new_tc = tc.clone();
                        new_tc.insert("FUZZ".to_string(), format!("{}{}", fuzz_val, ""));
                        expanded.push(new_tc);
                        for ext in &ext_list {
                            let mut new_tc = tc.clone();
                            new_tc.insert("FUZZ".to_string(), format!("{}.{}", fuzz_val, ext));
                            expanded.push(new_tc);
                        }
                    }
                }
                expanded
            }
        } else {
            test_cases
        };

        // Build request
        let headers: Vec<(String, String)> = args
            .headers
            .iter()
            .filter_map(|h| {
                let colon_idx = h.find(':')?;
                Some((
                    h[..colon_idx].trim().to_string(),
                    h[colon_idx + 1..].trim().to_string(),
                ))
            })
            .collect();

        let request = HttpRequest::new(
            client.clone(),
            &args.url,
            &args.method,
            headers,
            args.data.clone(),
            args.cookie.clone(),
            args.follow_redirects,
            args.raw_url,
            args.timeout,
            args.proxy.clone(),
        );

        // Build matchers and filters
        let matchers = build_matchers(
            args.match_codes.as_deref(),
            args.match_size.as_deref(),
            args.match_lines.as_deref(),
            args.match_words.as_deref(),
            args.match_regex.as_deref(),
            args.match_time.as_deref(),
            &args.match_mode,
        );

        let filters = build_filters(
            args.filter_codes.as_deref(),
            args.filter_size.as_deref(),
            args.filter_lines.as_deref(),
            args.filter_words.as_deref(),
            args.filter_regex.as_deref(),
            args.filter_time.as_deref(),
            &args.filter_mode,
        );

        let output = Output::new(&args);

        Ok(Self {
            args,
            client,
            request,
            test_cases,
            matchers,
            filters,
            output,
        })
    }

    pub async fn run(self) -> Result<()> {
        let start = Instant::now();
        let total = self.test_cases.len();

        if total == 0 {
            anyhow::bail!("No test cases to run");
        }

        // Show header
        if !self.args.silent {
            let url_display = self.request.base_url.replace("FUZZ", "…");
            println!();
            println!(
                "{} {}",
                "ffuf-rust".bold(),
                format!("{}: {}", url_display, self.request.method).dimmed()
            );
            println!();
        }

        // Progress bar
        let pb = ProgressBar::new(total as u64);
        pb.set_style(
            ProgressStyle::with_template(
                "{spinner:.green} {pos}/{len} [{elapsed}] {per_sec}/s"
            )
            .unwrap().progress_chars("#-")
        );

        // Process test cases with concurrency
        let args = Arc::new(self.args.clone());
        let request = self.request.clone();
        let matchers = self.matchers.clone();
        let filters = self.filters.clone();
        let output = self.output.clone();
        let cases = Arc::new(self.test_cases.clone());

        let threads = self.args.threads;

        // Process in batches
        let mut idx = 0usize;
        let maxtime = self.args.maxtime;
        let maxtime_job = self.args.maxtime_job;

        while idx < total {
            // Check maxtime
            if maxtime > 0 && start.elapsed().as_secs() >= maxtime {
                if !self.args.silent {
                    eprintln!("{}: maxtime reached, stopping", "MAXTIME".yellow());
                }
                break;
            }

            // Check maxtime per job
            if maxtime_job > 0 {
                let job_start = Instant::now();
                let batch_end = (idx + threads).min(total);
                while idx < batch_end {
                    if job_start.elapsed().as_secs() >= maxtime_job {
                        break;
                    }
                    let tc = cases[idx].clone();
                    self.process_test_case(&tc).await;
                    idx += 1;
                    pb.inc(1);
                }
            } else {
                // Concurrent batch
                let batch_end = (idx + threads).min(total);
                let batch: Vec<HashMap<String, String>> = cases[idx..batch_end].to_vec();

                let mut handles = Vec::new();
                for tc in batch {
                    let r = request.clone();
                    let m = matchers.clone();
                    let f = filters.clone();
                    let o = output.clone();
                    let a = Arc::clone(&args);

                    let handle = tokio::spawn(async move {
                        Self::process_test_case_inner(
                            &r, &m, &f, &o, &a, tc,
                        ).await
                    });
                    handles.push(handle);
                }

                for handle in handles {
                    let _ = handle.await;
                    pb.inc(1);
                }

                idx = batch_end;
            }
        }

        pb.finish_with_message(format!("Done: {}/{} in {:?}", total, total, start.elapsed()));

        // Print summary
        if !self.args.silent {
            println!();
            println!(
                "{}",
                format!(
                    "Total requests: {}  |  Time: {:.2}s",
                    total,
                    start.elapsed().as_secs_f64()
                )
                .dimmed()
            );
        }

        // Save output to files
        self.output.save_files(&self.request.base_url)?;

        Ok(())
    }

    async fn process_test_case(&self, tc: &HashMap<String, String>) {
        let request = &self.request;
        let matchers = &self.matchers;
        let filters = &self.filters;
        let output = &self.output;
        let args = &self.args;

        Self::process_test_case_inner(request, matchers, filters, output, args, tc.clone()).await;
    }

    async fn process_test_case_inner(
        request: &HttpRequest,
        matchers: &Matchers,
        filters: &Filters,
        output: &Output,
        args: &CliArgs,
        tc: HashMap<String, String>,
    ) {
        // Build the actual request
        let (url, method, headers, data) = match request.build(&tc) {
            Ok(r) => r,
            Err(_) => return,
        };

        // Execute
        let resp = match request.execute(&url, &method, &headers, &data).await {
            Ok(r) => r,
            Err(e) => {
                if args.stop_error || args.stop_all {
                    eprintln!("{}: {}", "ERROR".red(), e);
                    std::process::exit(1);
                }
                return;
            }
        };

        // Check matchers
        if !matchers.is_match(&resp) {
            return;
        }

        // Check filters
        if filters.is_filtered(&resp) {
            return;
        }

        // It's a match!
        output.print_match(&resp, &tc);
    }
}
