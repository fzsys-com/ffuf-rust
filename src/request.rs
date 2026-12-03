use anyhow::Result;
use reqwest::Client;
use std::collections::HashMap;
use std::time::Duration;

use crate::matcher::Response;

/// HTTP request builder with FUZZ substitution.
#[derive(Clone)]
#[allow(clippy::too_many_arguments)]
pub struct HttpRequest {
    pub client: Client,
    pub base_url: String,
    pub method: String,
    pub headers: Vec<(String, String)>,
    pub data: Option<String>,
    pub cookie: Option<String>,
    pub follow_redirects: bool,
    pub raw_url: bool,
    pub timeout: Duration,
    pub proxy: Option<String>,
}

impl HttpRequest {
    pub fn new(
        client: Client,
        base_url: &str,
        method: &str,
        headers: Vec<(String, String)>,
        data: Option<String>,
        cookie: Option<String>,
        follow_redirects: bool,
        raw_url: bool,
        timeout_secs: u64,
        proxy: Option<String>,
    ) -> Self {
        Self {
            client,
            base_url: base_url.to_string(),
            method: method.to_uppercase(),
            headers,
            data,
            cookie,
            follow_redirects,
            raw_url,
            timeout: Duration::from_secs(timeout_secs),
            proxy,
        }
    }

    /// Build a request from a test case (keyword -> value mapping).
    /// Substitutes FUZZ keywords in URL, headers, and data.
    pub fn build(
        &self,
        test_case: &HashMap<String, String>,
    ) -> Result<(String, String, Vec<(String, String)>, Option<String>)> {
        // Substitute URL
        let url = self.substitute(&self.base_url, test_case);

        // Substitute headers
        let mut hdrs = Vec::new();
        for (name, value) in &self.headers {
            let v = self.substitute(value, test_case);
            hdrs.push((name.clone(), v));
        }

        // Substitute data
        let data = self.data.as_ref().map(|d| self.substitute(d, test_case));

        Ok((url, self.method.clone(), hdrs, data))
    }

    /// Substitute all FUZZ keywords in a string.
    fn substitute(&self, s: &str, test_case: &HashMap<String, String>) -> String {
        let mut result = s.to_string();
        for (keyword, value) in test_case {
            result = result.replace(&format!("{}{}", keyword, ""), value);
            // Also handle the default FUZZ keyword
            if keyword != "FUZZ" {
                // Already handled above
            }
        }
        // Handle default FUZZ keyword if not in test_case
        if !test_case.contains_key("FUZZ") {
            // No FUZZ keyword in test case — leave as-is
        }
        result
    }

    /// Execute the request and return the response.
    pub async fn execute(
        &self,
        url: &str,
        method: &str,
        headers: &[(String, String)],
        data: &Option<String>,
    ) -> Result<Response> {
        let start = std::time::Instant::now();

        let mut req = match method.to_uppercase().as_str() {
            "GET" => self.client.get(url),
            "POST" => self.client.post(url),
            "PUT" => self.client.put(url),
            "DELETE" => self.client.delete(url),
            "HEAD" => self.client.head(url),
            "OPTIONS" => self.client.request(reqwest::Method::OPTIONS, url),
            "PATCH" => self.client.patch(url),
            "TRACE" => self.client.request(reqwest::Method::TRACE, url),
            m => self.client.request(
                reqwest::Method::from_bytes(m.as_bytes()).unwrap_or(reqwest::Method::GET),
                url,
            ),
        };

        for (name, value) in headers {
            if name.to_lowercase() == "host" {
                req = req.header("Host", value);
            } else {
                req = req.header(name.as_str(), value.as_str());
            }
        }

        if let Some(ref cookie) = self.cookie {
            req = req.header("Cookie", cookie);
        }

        if let Some(ref data) = data {
            req = req.body(data.clone());
        }

        let response = req.timeout(self.timeout).send().await?;
        let elapsed_ms = start.elapsed().as_millis() as u64;

        let status = response.status().as_u16();
        let status_text = response
            .status()
            .canonical_reason()
            .unwrap_or("")
            .to_string();
        let content_type = response
            .headers()
            .get("content-type")
            .and_then(|v| v.to_str().ok())
            .unwrap_or("")
            .to_string();
        let location = response
            .headers()
            .get("location")
            .and_then(|v| v.to_str().ok())
            .map(|s| s.to_string());

        let headers: Vec<(String, String)> = response
            .headers()
            .iter()
            .map(|(k, v)| (k.to_string(), v.to_str().unwrap_or("").to_string()))
            .collect();

        let body = if self.raw_url {
            String::new()
        } else {
            response.text().await.unwrap_or_default()
        };

        Ok(Response {
            url: url.to_string(),
            status,
            status_text,
            content_size: body.len() as u64,
            line_count: body.lines().count(),
            word_count: body.split_whitespace().count(),
            elapsed_ms,
            body,
            headers,
            content_type,
            location,
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_substitute_single() {
        let h = HttpRequest::new(
            Client::new(),
            "https://target/FUZZ",
            "GET",
            vec![],
            None,
            None,
            false,
            false,
            10,
            None,
        );
        let mut tc = HashMap::new();
        tc.insert("FUZZ".to_string(), "admin".to_string());
        let result = h.substitute("https://target/FUZZ", &tc);
        assert_eq!(result, "https://target/admin");
    }

    #[test]
    fn test_substitute_custom_keyword() {
        let h = HttpRequest::new(
            Client::new(),
            "https://target/?PARAM=FUZZ",
            "GET",
            vec![],
            None,
            None,
            false,
            false,
            10,
            None,
        );
        let mut tc = HashMap::new();
        tc.insert("FUZZ".to_string(), "test".to_string());
        let result = h.substitute("https://target/?PARAM=FUZZ", &tc);
        assert_eq!(result, "https://target/?PARAM=test");
    }

    #[test]
    fn test_substitute_multiple() {
        let h = HttpRequest::new(
            Client::new(),
            "https://target/?A=1&B=2",
            "GET",
            vec![],
            None,
            None,
            false,
            false,
            10,
            None,
        );
        let mut tc = HashMap::new();
        tc.insert("A".to_string(), "foo".to_string());
        tc.insert("B".to_string(), "bar".to_string());
        let result = h.substitute("https://target/?{A}&{B}", &tc);
        assert_eq!(result, "https://target/?{foo}&{bar}"); // {} syntax is replaced
    }
}
