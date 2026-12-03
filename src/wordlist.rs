use anyhow::{Context, Result};
use std::collections::HashMap;
use std::fs;
use std::path::Path;

/// A wordlist loaded from file, with optional keyword.
#[derive(Debug, Clone)]
pub struct Wordlist {
    pub keyword: String,
    pub entries: Vec<String>,
    pub file_path: String,
}

impl Wordlist {
    /// Load a wordlist from a file path.
    /// Format: `/path/to/file` or `/path/to/file:KEYWORD`
    pub fn load(path: &str) -> Result<Self> {
        let (file_path, keyword) = if let Some(colon_idx) = path.rfind(':') {
            if colon_idx > 0 && Path::new(&path[..colon_idx]).exists() {
                (
                    path[..colon_idx].to_string(),
                    path[colon_idx + 1..].to_string(),
                )
            } else {
                (path.to_string(), "FUZZ".to_string())
            }
        } else {
            (path.to_string(), "FUZZ".to_string())
        };

        let content = fs::read_to_string(&file_path)
            .with_context(|| format!("Failed to read wordlist: {}", file_path))?;

        let mut entries = Vec::new();
        for line in content.lines() {
            let trimmed = line.trim();
            if trimmed.is_empty() {
                continue;
            }
            // Skip comments
            if trimmed.starts_with('#') {
                continue;
            }
            entries.push(trimmed.to_string());
        }

        if entries.is_empty() {
            anyhow::bail!("Wordlist '{}' is empty", file_path);
        }

        Ok(Self {
            keyword,
            entries,
            file_path,
        })
    }

    /// Generate all test cases based on the mode.
    /// Returns a vector of HashMaps, each mapping keyword -> value.
    pub fn generate_test_cases(
        wordlists: &[Wordlist],
        mode: &str,
    ) -> Result<Vec<HashMap<String, String>>> {
        match mode {
            "clusterbomb" => Self::clusterbomb(wordlists),
            "pitchfork" => Self::pitchfork(wordlists),
            "sniper" => Self::sniper(wordlists),
            other => anyhow::bail!("Unknown mode: {}", other),
        }
    }

    fn clusterbomb(wordlists: &[Wordlist]) -> Result<Vec<HashMap<String, String>>> {
        if wordlists.is_empty() {
            anyhow::bail!("No wordlists provided");
        }

        let total: usize = wordlists.iter().map(|w| w.entries.len()).product();

        let mut results = Vec::with_capacity(total);
        let mut indices: Vec<usize> = vec![0; wordlists.len()];

        let mut i = 0usize;
        loop {
            let mut case = HashMap::new();
            for (wi, w) in wordlists.iter().enumerate() {
                case.insert(w.keyword.clone(), w.entries[indices[wi]].clone());
            }
            results.push(case);

            i += 1;
            if i >= total {
                break;
            }

            // Increment indices (odometer-style)
            for j in (0..wordlists.len()).rev() {
                indices[j] += 1;
                if indices[j] < wordlists[j].entries.len() {
                    break;
                }
                indices[j] = 0;
            }
        }

        Ok(results)
    }

    fn pitchfork(wordlists: &[Wordlist]) -> Result<Vec<HashMap<String, String>>> {
        if wordlists.is_empty() {
            anyhow::bail!("No wordlists provided");
        }

        let max_len = wordlists.iter().map(|w| w.entries.len()).max().unwrap_or(0);
        let mut results = Vec::with_capacity(max_len);

        for i in 0..max_len {
            let mut case = HashMap::new();
            for w in wordlists {
                if i < w.entries.len() {
                    case.insert(w.keyword.clone(), w.entries[i].clone());
                }
            }
            if !case.is_empty() {
                results.push(case);
            }
        }

        Ok(results)
    }

    fn sniper(wordlists: &[Wordlist]) -> Result<Vec<HashMap<String, String>>> {
        if wordlists.is_empty() {
            anyhow::bail!("No wordlists provided");
        }

        let mut results = Vec::new();
        for (wi, w) in wordlists.iter().enumerate() {
            for entry in &w.entries {
                let mut case = HashMap::new();
                // Fill non-target keywords with their first entry
                for (other_i, other) in wordlists.iter().enumerate() {
                    if other_i != wi {
                        if let Some(first) = other.entries.first() {
                            case.insert(other.keyword.clone(), first.clone());
                        }
                    }
                }
                case.insert(w.keyword.clone(), entry.clone());
                results.push(case);
            }
        }

        Ok(results)
    }

    /// Expand FUZZ keyword with extensions.
    /// "FUZZ" + exts ["php", "txt"] -> ["FUZZphp", "FUZZtxt"] (appended to each entry)
    pub fn expand_extensions(
        entries: &[String],
        extensions: &[String],
        is_dirsearch: bool,
    ) -> Vec<String> {
        let mut expanded = Vec::new();

        // Always include the bare entry
        for entry in entries {
            expanded.push(entry.clone());
        }

        for entry in entries {
            for ext in extensions {
                if is_dirsearch {
                    // DirSearch compat: append .ext
                    expanded.push(format!("{}.{}", entry, ext));
                } else {
                    // Default: append ext directly
                    expanded.push(format!("{}.{}", entry, ext));
                }
            }
        }

        expanded
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::io::Write;
    use tempfile::TempDir;

    fn create_wordlist(dir: &TempDir, name: &str, content: &str) -> String {
        let path = dir.path().join(name);
        let mut file = fs::File::create(&path).unwrap();
        file.write_all(content.as_bytes()).unwrap();
        path.to_str().unwrap().to_string()
    }

    #[test]
    fn test_load_simple() {
        let dir = TempDir::new().unwrap();
        let path = create_wordlist(&dir, "list.txt", "foo\nbar\nbaz\n");
        let wl = Wordlist::load(&path).unwrap();
        assert_eq!(wl.entries, vec!["foo", "bar", "baz"]);
        assert_eq!(wl.keyword, "FUZZ");
    }

    #[test]
    fn test_load_with_keyword() {
        let dir = TempDir::new().unwrap();
        let path = create_wordlist(&dir, "list.txt", "admin\nuser\n");
        let wl = Wordlist::load(&format!("{}:USER", path)).unwrap();
        assert_eq!(wl.entries, vec!["admin", "user"]);
        assert_eq!(wl.keyword, "USER");
    }

    #[test]
    fn test_skip_comments() {
        let dir = TempDir::new().unwrap();
        let path = create_wordlist(&dir, "list.txt", "# comment\nfoo\n\nbar\n# another\n");
        let wl = Wordlist::load(&path).unwrap();
        assert_eq!(wl.entries, vec!["foo", "bar"]);
    }

    #[test]
    fn test_clusterbomb() {
        let a = Wordlist {
            keyword: "A".into(),
            entries: vec!["a1".into(), "a2".into()],
            file_path: "a".into(),
        };
        let b = Wordlist {
            keyword: "B".into(),
            entries: vec!["b1".into()],
            file_path: "b".into(),
        };
        let cases = Wordlist::generate_test_cases(&[a, b], "clusterbomb").unwrap();
        assert_eq!(cases.len(), 2);
        assert_eq!(cases[0].get("A"), Some(&"a1".to_string()));
        assert_eq!(cases[0].get("B"), Some(&"b1".to_string()));
        assert_eq!(cases[1].get("A"), Some(&"a2".to_string()));
    }

    #[test]
    fn test_pitchfork() {
        let a = Wordlist {
            keyword: "A".into(),
            entries: vec!["a1".into(), "a2".into(), "a3".into()],
            file_path: "a".into(),
        };
        let b = Wordlist {
            keyword: "B".into(),
            entries: vec!["b1".into(), "b2".into()],
            file_path: "b".into(),
        };
        let cases = Wordlist::generate_test_cases(&[a, b], "pitchfork").unwrap();
        assert_eq!(cases.len(), 3);
    }

    #[test]
    fn test_sniper() {
        let a = Wordlist {
            keyword: "A".into(),
            entries: vec!["a1".into(), "a2".into()],
            file_path: "a".into(),
        };
        let b = Wordlist {
            keyword: "B".into(),
            entries: vec!["b1".into(), "b2".into()],
            file_path: "b".into(),
        };
        let cases = Wordlist::generate_test_cases(&[a, b], "sniper").unwrap();
        assert_eq!(cases.len(), 4);
    }

    #[test]
    fn test_expand_extensions() {
        let entries = vec!["admin".to_string()];
        let exts = vec!["php".to_string(), "txt".to_string()];
        let expanded = Wordlist::expand_extensions(&entries, &exts, false);
        assert_eq!(expanded, vec!["admin", "admin.php", "admin.txt"]);
    }
}
