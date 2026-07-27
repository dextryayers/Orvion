use base64::Engine;

#[derive(Clone, Copy, PartialEq, Default)]
pub enum DecoderMode {
    #[default]
    Decode,
    Encode,
}

#[derive(Clone, Copy, PartialEq, Default)]
pub enum DecoderType {
    #[default]
    Url,
    Base64,
    Base64Url,
    Hex,
    Jwt,
    HtmlEntities,
}

pub struct DecodeResult {
    pub input: String,
    pub output: String,
    pub error: Option<String>,
}

pub struct JwtParts {
    pub header: String,
    pub payload: String,
    pub signature: String,
    pub algorithm: String,
}

pub fn process(decoder_type: DecoderType, mode: DecoderMode, input: &str) -> DecodeResult {
    let input = input.to_string();
    match (decoder_type, mode) {
        (DecoderType::Url, DecoderMode::Encode) => DecodeResult {
            input: input.clone(),
            output: url_encode(&input),
            error: None,
        },
        (DecoderType::Url, DecoderMode::Decode) => match url_decode(&input) {
            Ok(output) => DecodeResult { input, output, error: None },
            Err(e) => DecodeResult { input, output: String::new(), error: Some(e) },
        },
        (DecoderType::Base64, DecoderMode::Encode) => DecodeResult {
            input: input.clone(),
            output: base64_encode(&input, false),
            error: None,
        },
        (DecoderType::Base64, DecoderMode::Decode) => match base64_decode(&input, false) {
            Ok(output) => DecodeResult { input, output, error: None },
            Err(e) => DecodeResult { input, output: String::new(), error: Some(e) },
        },
        (DecoderType::Base64Url, DecoderMode::Encode) => DecodeResult {
            input: input.clone(),
            output: base64_encode(&input, true),
            error: None,
        },
        (DecoderType::Base64Url, DecoderMode::Decode) => match base64_decode(&input, true) {
            Ok(output) => DecodeResult { input, output, error: None },
            Err(e) => DecodeResult { input, output: String::new(), error: Some(e) },
        },
        (DecoderType::Hex, DecoderMode::Encode) => DecodeResult {
            input: input.clone(),
            output: hex_encode(&input),
            error: None,
        },
        (DecoderType::Hex, DecoderMode::Decode) => match hex_decode(&input) {
            Ok(output) => DecodeResult { input, output, error: None },
            Err(e) => DecodeResult { input, output: String::new(), error: Some(e) },
        },
        (DecoderType::Jwt, _) => match decode_jwt(&input) {
            Ok(parts) => DecodeResult {
                input,
                output: format!(
                    "HEADER:\n{}\n\nPAYLOAD:\n{}\n\nSIGNATURE:\n{}\n\nALGORITHM:\n{}",
                    parts.header, parts.payload, parts.signature, parts.algorithm
                ),
                error: None,
            },
            Err(e) => DecodeResult { input, output: String::new(), error: Some(e) },
        },
        (DecoderType::HtmlEntities, DecoderMode::Encode) => DecodeResult {
            input: input.clone(),
            output: html_encode(&input),
            error: None,
        },
        (DecoderType::HtmlEntities, DecoderMode::Decode) => match html_decode(&input) {
            Ok(output) => DecodeResult { input, output, error: None },
            Err(e) => DecodeResult { input, output: String::new(), error: Some(e) },
        },
    }
}

pub fn decode_jwt(token: &str) -> Result<JwtParts, String> {
    let parts: Vec<&str> = token.split('.').collect();
    if parts.len() != 3 {
        return Err("Invalid JWT: token must contain exactly 3 dot-separated segments".to_string());
    }
    if parts.iter().any(|p| p.is_empty()) {
        return Err("Invalid JWT: all segments must be non-empty".to_string());
    }

    let engine = base64::engine::general_purpose::URL_SAFE_NO_PAD;

    let header_bytes = engine
        .decode(parts[0].as_bytes())
        .map_err(|e| format!("Failed to decode JWT header: {e}"))?;
    let payload_bytes = engine
        .decode(parts[1].as_bytes())
        .map_err(|e| format!("Failed to decode JWT payload: {e}"))?;

    let header = String::from_utf8(header_bytes)
        .map_err(|e| format!("JWT header is not valid UTF-8: {e}"))?;
    let payload = String::from_utf8(payload_bytes)
        .map_err(|e| format!("JWT payload is not valid UTF-8: {e}"))?;

    let algorithm = extract_algorithm(&header);

    Ok(JwtParts {
        header,
        payload,
        signature: parts[2].to_string(),
        algorithm,
    })
}

fn extract_algorithm(header: &str) -> String {
    if let Ok(val) = serde_json::from_str::<serde_json::Value>(header) {
        if let Some(alg) = val.get("alg").and_then(|v| v.as_str()) {
            return alg.to_string();
        }
    }
    if let Some(pos) = header.find("\"alg\"") {
        let after = &header[pos + 5..];
        if let Some(col) = after.find(':') {
            let rest = after[col + 1..].trim();
            if let Some(s) = rest.strip_prefix('"') {
                if let Some(end) = s.find('"') {
                    return s[..end].to_string();
                }
            }
        }
    }
    "unknown".to_string()
}

fn url_encode(input: &str) -> String {
    let mut output = String::with_capacity(input.len());
    for b in input.bytes() {
        if b.is_ascii_alphanumeric() || b == b'-' || b == b'_' || b == b'.' || b == b'~' {
            output.push(b as char);
        } else {
            use std::fmt::Write;
            write!(output, "%{b:02X}").ok();
        }
    }
    output
}

fn url_decode(input: &str) -> Result<String, String> {
    let bytes = input.as_bytes();
    let mut output = Vec::with_capacity(bytes.len());
    let mut i = 0;
    while i < bytes.len() {
        if bytes[i] == b'%' && i + 2 < bytes.len() {
            let hi = bytes[i + 1];
            let lo = bytes[i + 2];
            if hi.is_ascii_hexdigit() && lo.is_ascii_hexdigit() {
                let val = u8::from_str_radix(
                    unsafe { std::str::from_utf8_unchecked(&bytes[i + 1..i + 3]) },
                    16,
                )
                .unwrap();
                output.push(val);
                i += 3;
                continue;
            }
        }
        if bytes[i] == b'+' {
            output.push(b' ');
        } else {
            output.push(bytes[i]);
        }
        i += 1;
    }
    String::from_utf8(output).map_err(|e| format!("URL decode error: {e}"))
}

fn base64_encode(input: &str, url_safe: bool) -> String {
    if url_safe {
        base64::engine::general_purpose::URL_SAFE.encode(input.as_bytes())
    } else {
        base64::engine::general_purpose::STANDARD.encode(input.as_bytes())
    }
}

fn base64_decode(input: &str, url_safe: bool) -> Result<String, String> {
    let engine = if url_safe {
        base64::engine::general_purpose::URL_SAFE
    } else {
        base64::engine::general_purpose::STANDARD
    };
    let bytes = engine
        .decode(input.as_bytes())
        .map_err(|e| format!("Base64 decode error: {e}"))?;
    String::from_utf8(bytes).map_err(|e| format!("Base64 output is not valid UTF-8: {e}"))
}

fn hex_encode(input: &str) -> String {
    let mut output = String::with_capacity(input.len() * 2);
    for b in input.bytes() {
        use std::fmt::Write;
        write!(output, "{b:02x}").ok();
    }
    output
}

fn hex_decode(input: &str) -> Result<String, String> {
    let input = input.trim();
    let bytes = input.as_bytes();
    if bytes.is_empty() {
        return Err("Empty hex string".to_string());
    }
    if bytes.len() % 2 != 0 {
        return Err("Hex string must have an even number of characters".to_string());
    }
    if !bytes.iter().all(|b| b.is_ascii_hexdigit()) {
        return Err("Hex string contains invalid characters".to_string());
    }
    let decoded: Result<Vec<u8>, _> = bytes
        .chunks(2)
        .map(|chunk| {
            let s = unsafe { std::str::from_utf8_unchecked(chunk) };
            u8::from_str_radix(s, 16)
        })
        .collect();
    let decoded = decoded.map_err(|e| format!("Hex decode error: {e}"))?;
    String::from_utf8(decoded).map_err(|e| format!("Hex output is not valid UTF-8: {e}"))
}

fn html_encode(input: &str) -> String {
    let mut output = String::with_capacity(input.len());
    for c in input.chars() {
        match c {
            '&' => output.push_str("&amp;"),
            '<' => output.push_str("&lt;"),
            '>' => output.push_str("&gt;"),
            '"' => output.push_str("&quot;"),
            '\'' => output.push_str("&#39;"),
            _ => output.push(c),
        }
    }
    output
}

fn html_decode(input: &str) -> Result<String, String> {
    let mut output = String::with_capacity(input.len());
    let mut entity = String::new();
    let mut in_entity = false;

    for c in input.chars() {
        if in_entity {
            if c == ';' {
                let decoded = match entity.as_str() {
                    "amp" => Some("&"),
                    "lt" => Some("<"),
                    "gt" => Some(">"),
                    "quot" => Some("\""),
                    "#39" => Some("'"),
                    _ => None,
                };
                match decoded {
                    Some(s) => output.push_str(s),
                    None => {
                        if entity.starts_with('#') {
                            let codepoint = if entity.starts_with("#x") || entity.starts_with("#X") {
                                u32::from_str_radix(&entity[2..], 16)
                            } else {
                                entity[1..].parse::<u32>()
                            };
                            if let Ok(cp) = codepoint {
                                if let Some(ch) = char::from_u32(cp) {
                                    output.push(ch);
                                    entity.clear();
                                    in_entity = false;
                                    continue;
                                }
                            }
                        }
                        output.push('&');
                        output.push_str(&entity);
                        output.push(';');
                    }
                }
                entity.clear();
                in_entity = false;
            } else {
                entity.push(c);
            }
        } else if c == '&' {
            in_entity = true;
            entity.clear();
        } else {
            output.push(c);
        }
    }

    if in_entity {
        output.push('&');
        output.push_str(&entity);
    }

    Ok(output)
}

pub fn auto_detect(input: &str) -> Option<DecoderType> {
    let input = input.trim();
    if input.is_empty() {
        return None;
    }

    let parts: Vec<&str> = input.split('.').collect();
    if parts.len() == 3 && parts.iter().all(|p| !p.is_empty()) {
        let engine = base64::engine::general_purpose::URL_SAFE_NO_PAD;
        if engine.decode(parts[0].as_bytes()).is_ok()
            && engine.decode(parts[1].as_bytes()).is_ok()
        {
            return Some(DecoderType::Jwt);
        }
    }

    if input.len() >= 2
        && input.len() % 2 == 0
        && input.chars().all(|c| c.is_ascii_hexdigit())
    {
        if let Ok(bytes) = (0..input.len())
            .step_by(2)
            .map(|i| u8::from_str_radix(&input[i..i + 2], 16))
            .collect::<Result<Vec<u8>, _>>()
        {
            if !bytes.is_empty()
                && bytes.iter().any(|b| b.is_ascii_graphic() || b.is_ascii_whitespace())
            {
                return Some(DecoderType::Hex);
            }
        }
    }

    if input.len() >= 4
        && input
            .chars()
            .all(|c| c.is_ascii_alphanumeric() || c == '+' || c == '/' || c == '=')
    {
        if let Ok(bytes) =
            base64::engine::general_purpose::STANDARD.decode(input.as_bytes())
        {
            if !bytes.is_empty()
                && bytes.iter().any(|b| b.is_ascii_graphic() || b.is_ascii_whitespace())
            {
                return Some(DecoderType::Base64);
            }
        }
    }

    if input.contains('%') {
        if let Ok(decoded) = url_decode(input) {
            if decoded != input {
                return Some(DecoderType::Url);
            }
        }
    }

    if input.contains('&')
        && (input.contains("&amp;")
            || input.contains("&lt;")
            || input.contains("&gt;")
            || input.contains("&quot;")
            || input.contains("&#39;")
            || input.contains("&#"))
    {
        return Some(DecoderType::HtmlEntities);
    }

    None
}
