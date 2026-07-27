use std::collections::HashMap;

use regex::Regex;

pub struct Sequencer {
    pub sample_size: usize,
    pub parallel_fetches: usize,
}

#[derive(Debug, Clone)]
pub struct TokenAnalysis {
    pub tokens: Vec<String>,
    pub character_frequency: HashMap<char, usize>,
    pub entropy: f64,
    pub chi_square_p_value: f64,
    pub bit_runs_p_value: f64,
    pub approximate_entropy: f64,
    pub min_token_length: usize,
    pub max_token_length: usize,
    pub unique_tokens: usize,
    pub recommendation: String,
    pub predictable: bool,
}

impl Default for Sequencer {
    fn default() -> Self {
        Self {
            sample_size: 1000,
            parallel_fetches: 8,
        }
    }
}

impl Sequencer {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn extract_tokens(
        &self,
        source: &str,
        pattern: &str,
    ) -> Result<Vec<String>, String> {
        let re = Regex::new(pattern).map_err(|e| format!("Invalid regex: {e}"))?;
        let tokens: Vec<String> = re
            .captures_iter(source)
            .filter_map(|cap| cap.get(1).or_else(|| cap.get(0)))
            .map(|m| m.as_str().to_string())
            .collect();
        if tokens.is_empty() {
            return Err("No tokens found matching the pattern".to_string());
        }
        Ok(tokens)
    }

    pub fn analyze(&self, tokens: &[String]) -> TokenAnalysis {
        let total = tokens.len() as f64;
        if total == 0.0 {
            return TokenAnalysis {
                tokens: tokens.to_vec(),
                character_frequency: HashMap::new(),
                entropy: 0.0,
                chi_square_p_value: 0.0,
                bit_runs_p_value: 0.0,
                approximate_entropy: 0.0,
                min_token_length: 0,
                max_token_length: 0,
                unique_tokens: 0,
                recommendation: "No tokens to analyze".to_string(),
                predictable: true,
            };
        }

        let joined: String = tokens.iter().flat_map(|t| t.chars()).collect();
        let total_chars = joined.len() as f64;

        let mut char_freq: HashMap<char, usize> = HashMap::new();
        for c in joined.chars() {
            *char_freq.entry(c).or_default() += 1;
        }

        let entropy = self.calculate_entropy(&char_freq, total_chars);
        let chi_square = self.chi_square_test(&char_freq, total_chars);
        let bit_runs = self.runs_test(tokens);
        let approx_entropy = self.approximate_entropy(&joined, 2);

        let unique_count = {
            let mut set: Vec<&str> = tokens.iter().map(|s| s.as_str()).collect();
            set.sort();
            set.dedup();
            set.len()
        };
        let min_len = tokens.iter().map(|t| t.len()).min().unwrap_or(0);
        let max_len = tokens.iter().map(|t| t.len()).max().unwrap_or(0);

        let (predictable, recommendation) = self.generate_recommendation(
            entropy,
            chi_square,
            unique_count,
            tokens.len(),
        );

        TokenAnalysis {
            tokens: tokens.to_vec(),
            character_frequency: char_freq,
            entropy,
            chi_square_p_value: chi_square,
            bit_runs_p_value: bit_runs,
            approximate_entropy: approx_entropy,
            min_token_length: min_len,
            max_token_length: max_len,
            unique_tokens: unique_count,
            recommendation,
            predictable,
        }
    }

    fn calculate_entropy(
        &self,
        freq: &HashMap<char, usize>,
        total: f64,
    ) -> f64 {
        if total <= 0.0 {
            return 0.0;
        }
        let mut entropy = 0.0;
        for &count in freq.values() {
            let p = count as f64 / total;
            if p > 0.0 {
                entropy -= p * p.log2();
            }
        }
        entropy
    }

    fn chi_square_test(
        &self,
        freq: &HashMap<char, usize>,
        total: f64,
    ) -> f64 {
        if total <= 0.0 || freq.is_empty() {
            return 1.0;
        }
        let expected = total / freq.len() as f64;
        let mut chi_square = 0.0;
        for &count in freq.values() {
            let diff = count as f64 - expected;
            chi_square += diff * diff / expected;
        }
        let degrees_of_freedom = freq.len().saturating_sub(1) as f64;
        if degrees_of_freedom <= 0.0 {
            return 1.0;
        }
        let p_value = 1.0 - (chi_square / (chi_square + degrees_of_freedom));
        p_value.max(0.0).min(1.0)
    }

    fn runs_test(&self, tokens: &[String]) -> f64 {
        if tokens.len() < 2 {
            return 1.0;
        }
        let bit_string: String = tokens
            .iter()
            .flat_map(|t| {
                t.bytes().map(|b| {
                    if b.count_ones() % 2 == 0 {
                        '0'
                    } else {
                        '1'
                    }
                })
            })
            .collect();

        if bit_string.len() < 2 {
            return 1.0;
        }

        let mut runs = 1;
        let chars: Vec<char> = bit_string.chars().collect();
        for i in 1..chars.len() {
            if chars[i] != chars[i - 1] {
                runs += 1;
            }
        }

        let n = bit_string.len() as f64;
        let ones = chars.iter().filter(|&&c| c == '1').count() as f64;
        let zeros = n - ones;

        if ones == 0.0 || zeros == 0.0 {
            return 0.0;
        }

        let expected_runs = (2.0 * ones * zeros) / n + 1.0;
        let std_dev = ((2.0 * ones * zeros * (2.0 * ones * zeros - n))
            / (n * n * (n - 1.0)))
            .sqrt();

        if std_dev <= 0.0 {
            return 1.0;
        }

        let z = (runs as f64 - expected_runs).abs() / std_dev;
        let p_value = 2.0 * (1.0 - self.normal_cdf(z));
        p_value.max(0.0).min(1.0)
    }

    fn approximate_entropy(&self, data: &str, m: usize) -> f64 {
        if data.len() < m + 1 {
            return 0.0;
        }
        let n = data.len();
        let mut freq_m: HashMap<String, usize> = HashMap::new();
        let mut freq_m1: HashMap<String, usize> = HashMap::new();

        for i in 0..=n - m {
            let sub = &data[i..i + m];
            *freq_m.entry(sub.to_string()).or_default() += 1;
        }
        for i in 0..=n - m - 1 {
            let sub = &data[i..i + m + 1];
            *freq_m1.entry(sub.to_string()).or_default() += 1;
        }

        let nf = n as f64;
        let phi_m: f64 = freq_m
            .values()
            .map(|&c| {
                let p = c as f64 / nf;
                if p > 0.0 {
                    p * p.ln()
                } else {
                    0.0
                }
            })
            .sum();
        let phi_m1: f64 = freq_m1
            .values()
            .map(|&c| {
                let p = c as f64 / nf;
                if p > 0.0 {
                    p * p.ln()
                } else {
                    0.0
                }
            })
            .sum();

        phi_m - phi_m1
    }

    fn normal_cdf(&self, x: f64) -> f64 {
        0.5 * (1.0 + self.erf_approx(x / (2.0_f64).sqrt()))
    }

    fn erf_approx(&self, x: f64) -> f64 {
        let sign = if x >= 0.0 { 1.0 } else { -1.0 };
        let x = x.abs();

        let a1 = 0.254829592;
        let a2 = -0.284496736;
        let a3 = 1.421413741;
        let a4 = -1.453152027;
        let a5 = 1.061405429;
        let p = 0.3275911;

        let t = 1.0 / (1.0 + p * x);
        let y = 1.0 - (((((a5 * t + a4) * t) + a3) * t + a2) * t + a1) * t * (-x * x).exp();
        sign * y
    }

    fn generate_recommendation(
        &self,
        entropy: f64,
        chi_square: f64,
        unique_count: usize,
        total_count: usize,
    ) -> (bool, String) {
        let mut issues = Vec::new();
        let mut predictable = false;

        if entropy < 2.0 {
            issues.push(format!(
                "Very low entropy ({:.2} bits). Token is highly predictable.",
                entropy
            ));
            predictable = true;
        } else if entropy < 3.5 {
            issues.push(format!(
                "Low entropy ({:.2} bits). Token may be predictable.",
                entropy
            ));
            predictable = true;
        } else {
            issues.push(format!(
                "Good entropy ({:.2} bits). Token appears random.",
                entropy
            ));
        }

        if chi_square < 0.05 {
            issues.push(format!(
                "Character distribution deviates significantly from uniform (p={:.4}).",
                chi_square
            ));
            predictable = true;
        } else {
            issues.push(format!(
                "Character distribution appears uniform (p={:.4}).",
                chi_square
            ));
        }

        let ratio = unique_count as f64 / total_count as f64;
        if ratio < 0.5 {
            issues.push(format!(
                "Only {:.1}% of tokens are unique. Many duplicates detected.",
                ratio * 100.0
            ));
            predictable = true;
        }

        if predictable {
            issues.push("Recommendation: Use a cryptographic random generator (e.g., OsRng) with at least 128 bits of entropy.".to_string());
        } else {
            issues.push("Recommendation: Token generation appears secure. No changes needed.".to_string());
        }

        (predictable, issues.join("\n"))
    }
}

pub fn extract_from_json_body(body: &str, json_path: &str) -> Result<Vec<String>, String> {
    let val: serde_json::Value =
        serde_json::from_str(body).map_err(|e| format!("Invalid JSON: {e}"))?;
    let parts: Vec<&str> = json_path.trim_start_matches('$').trim_start_matches('.').split('.').collect();
    let mut current = &val;
    for part in parts {
        if part.is_empty() {
            continue;
        }
        if let Some(index) = part.parse::<usize>().ok() {
            current = current.get(index).ok_or_else(|| format!("Array index {index} not found"))?;
        } else {
            current = current.get(part).ok_or_else(|| format!("Key '{part}' not found"))?;
        }
    }
    match current {
        serde_json::Value::String(s) => Ok(vec![s.clone()]),
        serde_json::Value::Array(arr) => {
            let tokens: Vec<String> = arr
                .iter()
                .filter_map(|v| v.as_str().map(|s| s.to_string()))
                .collect();
            if tokens.is_empty() {
                Err("Array contains no string values".to_string())
            } else {
                Ok(tokens)
            }
        }
        other => Ok(vec![other.to_string()]),
    }
}

pub fn extract_from_cookies(
    headers: &[(String, String)],
    cookie_name: &str,
) -> Vec<String> {
    headers
        .iter()
        .filter(|(k, _)| k.to_lowercase() == "set-cookie")
        .filter_map(|(_, v)| {
            v.split(';')
                .next()?
                .trim()
                .strip_prefix(cookie_name)
                .and_then(|rest| rest.strip_prefix('='))
                .map(|val| val.to_string())
        })
        .collect()
}
