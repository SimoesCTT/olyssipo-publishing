use olyssipo::*;
use std::path::PathBuf;
use std::process::ExitCode;

fn arg(args: &[String], name: &str) -> Option<String> {
    args.windows(2).find(|w| w[0] == name).map(|w| w[1].clone())
}

fn usage() -> ExitCode {
    eprintln!(
        "olyssipo — OLYSSIPO Publishing platform core\n\n\
         USAGE:\n  olyssipo validate <isbn>\n  olyssipo check-digit <12-digits>\n  \
         olyssipo allocate --title T --author A --format ebook|paperback|hardcover|audiobook \\\n      \
         --language en --price-cents 999 --currency USD [--config config/publisher.conf] [--registry data/catalogue.jsonl]\n  \
         olyssipo royalty --list-cents 999 [--retailer-pct 30] [--pipe-pct 10] [--author-pct 70]\n  \
         olyssipo export [--registry data/catalogue.jsonl]\n  olyssipo catalogue [--registry data/catalogue.jsonl]"
    );
    ExitCode::from(2)
}

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let Some(cmd) = args.first().map(|s| s.as_str()) else { return usage() };
    let registry = PathBuf::from(arg(&args, "--registry").unwrap_or_else(|| "data/catalogue.jsonl".into()));
    match cmd {
        "validate" => match args.get(1) {
            Some(isbn) if validate_isbn13(isbn) => {
                println!("valid ISBN-13: {}", normalize_isbn(isbn));
                ExitCode::SUCCESS
            }
            Some(isbn) => {
                println!("INVALID ISBN-13: {isbn}");
                ExitCode::from(1)
            }
            None => usage(),
        },
        "check-digit" => match args.get(1).and_then(|s| isbn13_check_digit(&normalize_isbn(s)).ok()) {
            Some(d) => {
                println!("{d}");
                ExitCode::SUCCESS
            }
            None => usage(),
        },
        "allocate" => {
            let cfg_path = PathBuf::from(arg(&args, "--config").unwrap_or_else(|| "config/publisher.conf".into()));
            let run = || -> Result<Book> {
                let cfg = Config::load(&cfg_path)?;
                if !cfg.isbn_block_registered {
                    eprintln!("WARNING: ISBN block is an unregistered PLACEHOLDER. Allocated numbers are NOT real ISBNs until NLB registration replaces the prefix in {}.", cfg_path.display());
                }
                allocate(
                    &cfg,
                    &registry,
                    &arg(&args, "--title").ok_or_else(|| Error::Msg("--title required".into()))?,
                    &arg(&args, "--author").ok_or_else(|| Error::Msg("--author required".into()))?,
                    &arg(&args, "--format").unwrap_or_else(|| "ebook".into()),
                    &arg(&args, "--language").unwrap_or_else(|| "en".into()),
                    arg(&args, "--price-cents").and_then(|v| v.parse().ok()).unwrap_or(0),
                    &arg(&args, "--currency").unwrap_or_else(|| "USD".into()),
                )
            };
            match run() {
                Ok(book) => {
                    println!("{}", book.to_json());
                    ExitCode::SUCCESS
                }
                Err(e) => {
                    eprintln!("error: {e}");
                    ExitCode::from(1)
                }
            }
        }
        "royalty" => {
            let list: u64 = arg(&args, "--list-cents").and_then(|v| v.parse().ok()).unwrap_or(0);
            let pct = |n: &str, d: u32| arg(&args, n).and_then(|v| v.parse().ok()).unwrap_or(d);
            match royalty_split(list, pct("--retailer-pct", 30), pct("--pipe-pct", 10), pct("--author-pct", 70)) {
                Ok(s) => {
                    println!(
                        "list {}c = retailer {}c + pipe {}c + author {}c + publisher {}c",
                        s.list_cents, s.retailer_cents, s.pipe_cents, s.author_cents, s.publisher_cents
                    );
                    ExitCode::SUCCESS
                }
                Err(e) => {
                    eprintln!("error: {e}");
                    ExitCode::from(1)
                }
            }
        }
        "export" => match load_registry(&registry) {
            Ok(books) => {
                print!("{}", onix_like_export(&books));
                ExitCode::SUCCESS
            }
            Err(e) => {
                eprintln!("error: {e}");
                ExitCode::from(1)
            }
        },
        "catalogue" => match load_registry(&registry) {
            Ok(books) => {
                for b in &books {
                    println!("{}  {} — {} ({}, {}, {} {})", b.isbn, b.title, b.author, b.format, b.language, b.price_cents, b.currency);
                }
                println!("{} title(s)", books.len());
                ExitCode::SUCCESS
            }
            Err(e) => {
                eprintln!("error: {e}");
                ExitCode::from(1)
            }
        },
        _ => usage(),
    }
}
