//! OLYSSIPO Publishing platform core (std-only).
//!
//! ISBN allocation, catalogue registry, royalty splits and ONIX-like
//! JSON export. ISBNs allocated from an unregistered placeholder block
//! are NOT real ISBNs; see `config/publisher.conf`.

use std::collections::BTreeMap;
use std::fmt;
use std::fs;
use std::path::Path;

#[derive(Debug)]
pub enum Error {
    Msg(String),
    Io(std::io::Error),
}
impl fmt::Display for Error {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Error::Msg(m) => write!(f, "{m}"),
            Error::Io(e) => write!(f, "{e}"),
        }
    }
}
impl From<std::io::Error> for Error {
    fn from(e: std::io::Error) -> Self {
        Error::Io(e)
    }
}
pub type Result<T> = std::result::Result<T, Error>;
fn err<T>(m: impl Into<String>) -> Result<T> {
    Err(Error::Msg(m.into()))
}

// ---------- ISBN-13 ----------

/// Check digit for the first 12 digits of an ISBN-13 (mod-10, weights 1/3).
pub fn isbn13_check_digit(first12: &str) -> Result<u8> {
    let d: Vec<u8> = first12.bytes().collect();
    if d.len() != 12 || !d.iter().all(|b| b.is_ascii_digit()) {
        return err("ISBN body must be exactly 12 digits");
    }
    let sum: u32 = d
        .iter()
        .enumerate()
        .map(|(i, b)| (b - b'0') as u32 * if i % 2 == 0 { 1 } else { 3 })
        .sum();
    Ok(((10 - (sum % 10)) % 10) as u8)
}

/// Strip hyphens/spaces.
pub fn normalize_isbn(s: &str) -> String {
    s.chars().filter(|c| c.is_ascii_digit()).collect()
}

pub fn validate_isbn13(s: &str) -> bool {
    let n = normalize_isbn(s);
    n.len() == 13
        && (n.starts_with("978") || n.starts_with("979"))
        && isbn13_check_digit(&n[..12]).map(|c| c == n.as_bytes()[12] - b'0').unwrap_or(false)
}

/// Build a full ISBN-13 from block prefix + zero-padded title element.
pub fn build_isbn(block_prefix: &str, title_digits: usize, title_number: u64) -> Result<String> {
    if !block_prefix.bytes().all(|b| b.is_ascii_digit()) || block_prefix.is_empty() {
        return err("block prefix must be digits");
    }
    if block_prefix.len() + title_digits != 12 {
        return err(format!(
            "block prefix ({} digits) + title element ({title_digits}) must equal 12",
            block_prefix.len()
        ));
    }
    if title_number >= 10u64.pow(title_digits as u32) {
        return err("title number exceeds block capacity; a larger block is required");
    }
    let body = format!("{block_prefix}{title_number:0width$}", width = title_digits);
    Ok(format!("{body}{}", isbn13_check_digit(&body)?))
}

// ---------- Config ----------

#[derive(Debug, Clone)]
pub struct Config {
    pub publisher_name: String,
    pub isbn_block_prefix: String,
    pub isbn_title_digits: usize,
    pub isbn_block_registered: bool,
    pub retailer_pct: u32,
    pub pipe_pct: u32,
    pub author_pct: u32,
}

impl Config {
    pub fn parse(text: &str) -> Result<Config> {
        let mut m: BTreeMap<String, String> = BTreeMap::new();
        for line in text.lines() {
            let line = line.trim();
            if line.is_empty() || line.starts_with('#') {
                continue;
            }
            if let Some((k, v)) = line.split_once('=') {
                m.insert(k.trim().into(), v.trim().into());
            }
        }
        let get = |k: &str| m.get(k).cloned().ok_or_else(|| Error::Msg(format!("missing config key {k}")));
        let num = |k: &str| -> Result<u32> {
            get(k)?.parse().map_err(|_| Error::Msg(format!("config {k} must be a number")))
        };
        Ok(Config {
            publisher_name: get("publisher_name")?,
            isbn_block_prefix: get("isbn_block_prefix")?,
            isbn_title_digits: num("isbn_title_digits")? as usize,
            isbn_block_registered: get("isbn_block_registered")? == "true",
            retailer_pct: num("retailer_pct")?,
            pipe_pct: num("pipe_pct")?,
            author_pct: num("author_pct")?,
        })
    }
    pub fn load(path: &Path) -> Result<Config> {
        Self::parse(&fs::read_to_string(path)?)
    }
    pub fn block_capacity(&self) -> u64 {
        10u64.pow(self.isbn_title_digits as u32)
    }
}

// ---------- Catalogue ----------

#[derive(Debug, Clone, PartialEq)]
pub struct Book {
    pub isbn: String,
    pub title: String,
    pub author: String,
    pub format: String,   // ebook | paperback | hardcover | audiobook
    pub language: String, // BCP-47-ish, e.g. en, pt, ms
    pub price_cents: u64,
    pub currency: String, // ISO 4217, e.g. USD
    pub publisher: String,
    pub isbn_registered: bool,
}

pub fn json_escape(s: &str) -> String {
    let mut out = String::with_capacity(s.len());
    for c in s.chars() {
        match c {
            '"' => out.push_str("\\\""),
            '\\' => out.push_str("\\\\"),
            '\n' => out.push_str("\\n"),
            '\r' => out.push_str("\\r"),
            '\t' => out.push_str("\\t"),
            c if (c as u32) < 0x20 => out.push_str(&format!("\\u{:04x}", c as u32)),
            c => out.push(c),
        }
    }
    out
}

impl Book {
    /// One JSON object (registry line / ONIX-like product record).
    pub fn to_json(&self) -> String {
        format!(
            "{{\"isbn\":\"{}\",\"isbn_registered\":{},\"title\":\"{}\",\"author\":\"{}\",\"format\":\"{}\",\"language\":\"{}\",\"price_cents\":{},\"currency\":\"{}\",\"publisher\":\"{}\"}}",
            self.isbn,
            self.isbn_registered,
            json_escape(&self.title),
            json_escape(&self.author),
            json_escape(&self.format),
            json_escape(&self.language),
            self.price_cents,
            json_escape(&self.currency),
            json_escape(&self.publisher),
        )
    }
}

/// Extract a `"key":"value"` string field from our own registry JSON.
fn json_str(line: &str, key: &str) -> Option<String> {
    let pat = format!("\"{key}\":\"");
    let start = line.find(&pat)? + pat.len();
    let mut out = String::new();
    let mut chars = line[start..].chars();
    while let Some(c) = chars.next() {
        match c {
            '\\' => match chars.next()? {
                'n' => out.push('\n'),
                'r' => out.push('\r'),
                't' => out.push('\t'),
                other => out.push(other),
            },
            '"' => return Some(out),
            c => out.push(c),
        }
    }
    None
}
fn json_num(line: &str, key: &str) -> Option<u64> {
    let pat = format!("\"{key}\":");
    let start = line.find(&pat)? + pat.len();
    let digits: String = line[start..].chars().take_while(|c| c.is_ascii_digit()).collect();
    digits.parse().ok()
}

pub fn parse_registry(text: &str) -> Vec<Book> {
    text.lines()
        .filter(|l| !l.trim().is_empty() && !l.trim_start().starts_with('#'))
        .filter_map(|l| {
            Some(Book {
                isbn: json_str(l, "isbn")?,
                isbn_registered: l.contains("\"isbn_registered\":true"),
                title: json_str(l, "title")?,
                author: json_str(l, "author")?,
                format: json_str(l, "format")?,
                language: json_str(l, "language")?,
                price_cents: json_num(l, "price_cents")?,
                currency: json_str(l, "currency")?,
                publisher: json_str(l, "publisher")?,
            })
        })
        .collect()
}

pub fn load_registry(path: &Path) -> Result<Vec<Book>> {
    if !path.exists() {
        return Ok(Vec::new());
    }
    Ok(parse_registry(&fs::read_to_string(path)?))
}

/// Allocate the next ISBN in the configured block and append the book
/// to the registry file (JSON lines). Title numbers are never reused.
pub fn allocate(
    cfg: &Config,
    registry_path: &Path,
    title: &str,
    author: &str,
    format: &str,
    language: &str,
    price_cents: u64,
    currency: &str,
) -> Result<Book> {
    let existing = load_registry(registry_path)?;
    let used: Vec<u64> = existing
        .iter()
        .filter(|b| b.isbn.starts_with(&cfg.isbn_block_prefix))
        .filter_map(|b| {
            let n = normalize_isbn(&b.isbn);
            n[cfg.isbn_block_prefix.len()..12].parse().ok()
        })
        .collect();
    let next = (0..cfg.block_capacity())
        .find(|n| !used.contains(n))
        .ok_or_else(|| Error::Msg("ISBN block exhausted; register a larger block".into()))?;
    let book = Book {
        isbn: build_isbn(&cfg.isbn_block_prefix, cfg.isbn_title_digits, next)?,
        title: title.into(),
        author: author.into(),
        format: format.into(),
        language: language.into(),
        price_cents,
        currency: currency.into(),
        publisher: cfg.publisher_name.clone(),
        isbn_registered: cfg.isbn_block_registered,
    };
    let mut text = if registry_path.exists() {
        fs::read_to_string(registry_path)?
    } else {
        String::new()
    };
    if !text.is_empty() && !text.ends_with('\n') {
        text.push('\n');
    }
    text.push_str(&book.to_json());
    text.push('\n');
    if let Some(parent) = registry_path.parent() {
        fs::create_dir_all(parent)?;
    }
    fs::write(registry_path, text)?;
    Ok(book)
}

/// ONIX-like export: a JSON array of product records with the fields
/// retailer/library feeds need. Not a substitute for a full ONIX 3.0
/// feed; the server phase generates real ONIX XML.
pub fn onix_like_export(books: &[Book]) -> String {
    let items: Vec<String> = books
        .iter()
        .map(|b| {
            format!(
                "  {{\"record_reference\":\"{}\",\"notification_type\":\"03\",\"product_identifier\":{{\"type\":\"15\",\"value\":\"{}\"}},\"title\":\"{}\",\"contributor\":{{\"role\":\"A01\",\"name\":\"{}\"}},\"language\":\"{}\",\"product_form\":\"{}\",\"publisher\":\"{}\",\"price\":{{\"amount_cents\":{},\"currency\":\"{}\"}}}}",
                b.isbn,
                b.isbn,
                json_escape(&b.title),
                json_escape(&b.author),
                json_escape(&b.language),
                match b.format.as_str() {
                    "ebook" => "ED",
                    "paperback" => "BC",
                    "hardcover" => "BB",
                    "audiobook" => "AJ",
                    _ => "ZZ",
                },
                json_escape(&b.publisher),
                b.price_cents,
                json_escape(&b.currency),
            )
        })
        .collect();
    format!("[\n{}\n]\n", items.join(",\n"))
}

// ---------- Royalties ----------

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct RoyaltySplit {
    pub list_cents: u64,
    pub retailer_cents: u64,
    pub pipe_cents: u64,
    pub author_cents: u64,
    pub publisher_cents: u64,
}

/// Split one sale. Retailer and pipe take their percent of list price;
/// the remainder is split author/publisher. Rounding residue goes to
/// the author so the parts always sum to the list price.
pub fn royalty_split(list_cents: u64, retailer_pct: u32, pipe_pct: u32, author_pct: u32) -> Result<RoyaltySplit> {
    if retailer_pct + pipe_pct >= 100 {
        return err("retailer_pct + pipe_pct must be under 100");
    }
    if author_pct > 100 {
        return err("author_pct must be 0-100");
    }
    let retailer = list_cents * retailer_pct as u64 / 100;
    let pipe = list_cents * pipe_pct as u64 / 100;
    let remainder = list_cents - retailer - pipe;
    let publisher = remainder * (100 - author_pct) as u64 / 100;
    let author = remainder - publisher;
    Ok(RoyaltySplit {
        list_cents,
        retailer_cents: retailer,
        pipe_cents: pipe,
        author_cents: author,
        publisher_cents: publisher,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn check_digit_known_isbn() {
        // 978-0-306-40615-7 is a long-standing valid example.
        assert_eq!(isbn13_check_digit("978030640615").unwrap(), 7);
        assert!(validate_isbn13("978-0-306-40615-7"));
        assert!(!validate_isbn13("978-0-306-40615-8"));
        assert!(!validate_isbn13("1234567890123"));
        assert!(!validate_isbn13("97803064061"));
    }

    #[test]
    fn build_and_capacity() {
        let isbn = build_isbn("9780000000", 2, 0).unwrap();
        assert!(validate_isbn13(&isbn));
        assert!(build_isbn("9780000000", 2, 100).is_err());
        assert!(build_isbn("978000", 2, 0).is_err());
    }

    #[test]
    fn config_parse() {
        let cfg = Config::parse(include_str!("../config/publisher.conf")).unwrap();
        assert_eq!(cfg.publisher_name, "OLYSSIPO Publishing");
        assert!(!cfg.isbn_block_registered);
        assert_eq!(cfg.block_capacity(), 100);
    }

    #[test]
    fn royalty_sums_to_list() {
        let s = royalty_split(999, 30, 10, 70).unwrap();
        assert_eq!(s.retailer_cents + s.pipe_cents + s.author_cents + s.publisher_cents, 999);
        assert_eq!(s.retailer_cents, 299);
        assert_eq!(s.pipe_cents, 99);
        // Direct sale, no pipe: author keeps more.
        let d = royalty_split(999, 30, 0, 70).unwrap();
        assert!(d.author_cents > s.author_cents);
        assert!(royalty_split(999, 90, 10, 70).is_err());
    }

    #[test]
    fn registry_roundtrip_and_allocation() {
        let dir = std::env::temp_dir().join(format!("olyssipo-test-{}", std::process::id()));
        let reg = dir.join("catalogue.jsonl");
        let _ = fs::remove_dir_all(&dir);
        let cfg = Config::parse(include_str!("../config/publisher.conf")).unwrap();
        let a = allocate(&cfg, &reg, "First \"Quoted\" Book", "A. Author", "ebook", "en", 999, "USD").unwrap();
        let b = allocate(&cfg, &reg, "Second", "A. Author", "paperback", "ms", 899, "USD").unwrap();
        assert_ne!(a.isbn, b.isbn);
        assert!(validate_isbn13(&a.isbn) && validate_isbn13(&b.isbn));
        assert!(!a.isbn_registered);
        let books = load_registry(&reg).unwrap();
        assert_eq!(books.len(), 2);
        assert_eq!(books[0].title, "First \"Quoted\" Book");
        let onix = onix_like_export(&books);
        assert!(onix.contains("\"product_form\":\"ED\""));
        assert!(onix.contains("\"product_form\":\"BC\""));
        let _ = fs::remove_dir_all(&dir);
    }
}
