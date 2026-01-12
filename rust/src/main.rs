use clap::Parser;
use ed25519_dalek::Keypair;
use rand::rngs::OsRng;
use std::fs;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};
use std::sync::{mpsc, Arc};
use std::thread;
use std::time::{Duration, Instant};

const BASE58_ALPHABET: &str =
  "123456789ABCDEFGHJKLMNPQRSTUVWXYZabcdefghijkmnopqrstuvwxyz";
const REPORT_EVERY: u64 = 5_000;

#[derive(Parser, Debug)]
#[command(name = "vanity-wallet-rs")]
#[command(about = "Generate Solana vanity addresses (Rust)")]
struct Args {
  #[arg(short, long)]
  prefix: Option<String>,

  #[arg(short, long)]
  suffix: Option<String>,

  #[arg(long)]
  case_insensitive: bool,

  #[arg(short, long)]
  out: Option<PathBuf>,

  #[arg(long)]
  out_base58: Option<PathBuf>,

  #[arg(short, long)]
  threads: Option<usize>,

  #[arg(long)]
  max_attempts: Option<u64>,

  #[arg(long)]
  max_seconds: Option<f64>,

  #[arg(long)]
  silent: bool,

  #[arg(long)]
  print_address_only: bool,
}

struct FoundKey {
  address: String,
  secret: [u8; 64],
}

fn validate_pattern(pattern: &str, label: &str, case_sensitive: bool) -> Result<(), String> {
  if pattern.is_empty() {
    return Err(format!("{label} must be non-empty."));
  }

  if case_sensitive {
    for ch in pattern.chars() {
      if !BASE58_ALPHABET.contains(ch) {
        return Err(format!(
          "Invalid character \"{ch}\" in {label}. Base58 excludes 0, O, I, and l."
        ));
      }
    }
    return Ok(());
  }

  for ch in pattern.chars() {
    let is_digit = ('1'..='9').contains(&ch);
    let is_alpha = ch.is_ascii_alphabetic();
    if !is_digit && !is_alpha {
      return Err(format!(
        "Invalid {label}. Use only letters A-Z or a-z and digits 1-9 for case-insensitive matching."
      ));
    }
  }

  Ok(())
}

fn normalize_pattern(pattern: &str, case_sensitive: bool) -> String {
  if case_sensitive {
    pattern.to_string()
  } else {
    pattern.to_ascii_lowercase()
  }
}

fn matches_prefix_suffix(
  address: &str,
  prefix: Option<&str>,
  suffix: Option<&str>,
  case_sensitive: bool,
) -> bool {
  if case_sensitive {
    if let Some(prefix) = prefix {
      if !address.starts_with(prefix) {
        return false;
      }
    }
    if let Some(suffix) = suffix {
      if !address.ends_with(suffix) {
        return false;
      }
    }
    return true;
  }

  let normalized = address.to_ascii_lowercase();
  if let Some(prefix) = prefix {
    if !normalized.starts_with(prefix) {
      return false;
    }
  }
  if let Some(suffix) = suffix {
    if !normalized.ends_with(suffix) {
      return false;
    }
  }
  true
}

fn format_number(value: u64) -> String {
  let raw = value.to_string();
  let mut out = String::new();
  for (index, ch) in raw.chars().rev().enumerate() {
    if index > 0 && index % 3 == 0 {
      out.push(',');
    }
    out.push(ch);
  }
  out.chars().rev().collect()
}

fn resolve_output_name(prefix: Option<&str>, suffix: Option<&str>) -> String {
  if let (Some(prefix), Some(suffix)) = (prefix, suffix) {
    return format!("{prefix}_{suffix}");
  }
  if let Some(prefix) = prefix {
    return prefix.to_string();
  }
  if let Some(suffix) = suffix {
    return format!("suffix-{suffix}");
  }
  "vanity".to_string()
}

fn resolve_base58_path(out_path: &Path, out_base58: Option<PathBuf>) -> PathBuf {
  if let Some(path) = out_base58 {
    return path;
  }
  let dir = out_path.parent().unwrap_or_else(|| Path::new("."));
  let stem = out_path
    .file_stem()
    .and_then(|name| name.to_str())
    .unwrap_or("vanity");
  dir.join(format!("{stem}.base58"))
}

fn ensure_directory(path: &Path) -> std::io::Result<()> {
  if let Some(parent) = path.parent() {
    if !parent.as_os_str().is_empty() {
      fs::create_dir_all(parent)?;
    }
  }
  Ok(())
}

fn temp_path(path: &Path) -> PathBuf {
  let file_name = path
    .file_name()
    .and_then(|name| name.to_str())
    .unwrap_or("output");
  let mut tmp_path = path.to_path_buf();
  tmp_path.set_file_name(format!("{file_name}.tmp"));
  tmp_path
}

fn write_text_atomic(path: &Path, content: &str) -> std::io::Result<()> {
  ensure_directory(path)?;
  let tmp = temp_path(path);
  fs::write(&tmp, format!("{content}\n"))?;
  #[cfg(unix)]
  {
    use std::os::unix::fs::PermissionsExt;
    let perms = fs::Permissions::from_mode(0o600);
    fs::set_permissions(&tmp, perms)?;
  }
  fs::rename(tmp, path)?;
  Ok(())
}

fn write_json_atomic(path: &Path, values: &[u8]) -> std::io::Result<()> {
  let json = serde_json::to_string_pretty(&values)
    .map_err(|err| std::io::Error::new(std::io::ErrorKind::Other, err))?;
  write_text_atomic(path, &json)
}

fn worker_loop(
  prefix: Option<String>,
  suffix: Option<String>,
  case_sensitive: bool,
  stop: Arc<AtomicBool>,
  total_attempts: Arc<AtomicU64>,
  tx: mpsc::Sender<FoundKey>,
) {
  let mut local_attempts = 0u64;
  let mut rng = OsRng {};

  loop {
    if stop.load(Ordering::Relaxed) {
      break;
    }

    let keypair = Keypair::generate(&mut rng);
    let address = bs58::encode(keypair.public.to_bytes()).into_string();
    local_attempts += 1;

    if matches_prefix_suffix(
      &address,
      prefix.as_deref(),
      suffix.as_deref(),
      case_sensitive,
    ) {
      total_attempts.fetch_add(local_attempts, Ordering::Relaxed);
      stop.store(true, Ordering::Relaxed);
      let found = FoundKey {
        address,
        secret: keypair.to_bytes(),
      };
      let _ = tx.send(found);
      return;
    }

    if local_attempts >= REPORT_EVERY {
      total_attempts.fetch_add(local_attempts, Ordering::Relaxed);
      local_attempts = 0;
    }
  }

  if local_attempts > 0 {
    total_attempts.fetch_add(local_attempts, Ordering::Relaxed);
  }
}

fn main() {
  let args = Args::parse();
  let case_sensitive = !args.case_insensitive;
  let silent = args.silent || args.print_address_only;

  if args.prefix.is_none() && args.suffix.is_none() {
    eprintln!("Provide at least one of --prefix or --suffix.");
    std::process::exit(1);
  }

  if let Some(prefix) = args.prefix.as_deref() {
    if let Err(err) = validate_pattern(prefix, "prefix", case_sensitive) {
      eprintln!("{err}");
      std::process::exit(1);
    }
  }

  if let Some(suffix) = args.suffix.as_deref() {
    if let Err(err) = validate_pattern(suffix, "suffix", case_sensitive) {
      eprintln!("{err}");
      std::process::exit(1);
    }
  }

  let normalized_prefix = args
    .prefix
    .as_deref()
    .map(|value| normalize_pattern(value, case_sensitive));
  let normalized_suffix = args
    .suffix
    .as_deref()
    .map(|value| normalize_pattern(value, case_sensitive));

  let output_name = resolve_output_name(args.prefix.as_deref(), args.suffix.as_deref());
  let out_path = args
    .out
    .unwrap_or_else(|| PathBuf::from(format!("keys/{output_name}.json")));
  let base58_path = resolve_base58_path(&out_path, args.out_base58);

  let threads = args.threads.unwrap_or_else(|| {
    thread::available_parallelism()
      .map(|value| value.get())
      .unwrap_or(1)
  });
  if threads < 1 {
    eprintln!("Threads must be at least 1.");
    std::process::exit(1);
  }

  let stop = Arc::new(AtomicBool::new(false));
  let total_attempts = Arc::new(AtomicU64::new(0));
  let (tx, rx) = mpsc::channel::<FoundKey>();

  if !silent {
    println!(
      "Searching for {} with {threads} thread(s)...",
      if args.prefix.is_some() && args.suffix.is_some() {
        format!(
          "prefix \"{}\" and suffix \"{}\"",
          args.prefix.as_deref().unwrap_or(""),
          args.suffix.as_deref().unwrap_or("")
        )
      } else if let Some(prefix) = args.prefix.as_deref() {
        format!("prefix \"{prefix}\"")
      } else if let Some(suffix) = args.suffix.as_deref() {
        format!("suffix \"{suffix}\"")
      } else {
        "target".to_string()
      }
    );
  }

  let mut handles = Vec::with_capacity(threads);
  for _ in 0..threads {
    let tx = tx.clone();
    let stop = Arc::clone(&stop);
    let total_attempts = Arc::clone(&total_attempts);
    let prefix = normalized_prefix.clone();
    let suffix = normalized_suffix.clone();
    let handle = thread::spawn(move || {
      worker_loop(prefix, suffix, case_sensitive, stop, total_attempts, tx)
    });
    handles.push(handle);
  }
  drop(tx);

  let started_at = Instant::now();
  let mut last_attempts = 0u64;
  let mut last_tick = started_at;
  let mut found: Option<FoundKey> = None;
  let mut failure_reason: Option<String> = None;

  loop {
    match rx.recv_timeout(Duration::from_secs(1)) {
      Ok(found_key) => {
        found = Some(found_key);
        break;
      }
      Err(mpsc::RecvTimeoutError::Timeout) => {}
      Err(mpsc::RecvTimeoutError::Disconnected) => {
        break;
      }
    }

    let elapsed = started_at.elapsed().as_secs_f64();
    let attempts = total_attempts.load(Ordering::Relaxed);

    if let Some(max_attempts) = args.max_attempts {
      if attempts >= max_attempts {
        failure_reason = Some(format!(
          "Reached max attempts ({}).",
          format_number(max_attempts)
        ));
        break;
      }
    }

    if let Some(max_seconds) = args.max_seconds {
      if elapsed >= max_seconds {
        failure_reason = Some(format!("Reached max seconds ({max_seconds})."));
        break;
      }
    }

    if !silent {
      let now = Instant::now();
      let interval = now.duration_since(last_tick).as_secs_f64().max(1.0);
      let delta = attempts.saturating_sub(last_attempts);
      let rate = (delta as f64 / interval).round() as u64;
      println!(
        "Attempts: {} | Elapsed: {:.1}s | Rate: {}/s",
        format_number(attempts),
        elapsed,
        format_number(rate)
      );
      last_attempts = attempts;
      last_tick = now;
    }
  }

  stop.store(true, Ordering::Relaxed);
  for handle in handles {
    let _ = handle.join();
  }

  let elapsed = started_at.elapsed().as_secs_f64();
  if let Some(found_key) = found {
    if let Err(err) = write_json_atomic(&out_path, &found_key.secret) {
      eprintln!("Failed to write keypair JSON: {err}");
      std::process::exit(1);
    }
    let base58_key = bs58::encode(found_key.secret).into_string();
    if let Err(err) = write_text_atomic(&base58_path, &base58_key) {
      eprintln!("Failed to write base58 key: {err}");
      std::process::exit(1);
    }

    if args.print_address_only {
      println!("{}", found_key.address);
      return;
    }

    let attempts = total_attempts.load(Ordering::Relaxed);
    println!("Found address: {}", found_key.address);
    println!("Wrote keypair to: {}", out_path.display());
    println!("Wrote base58 key to: {}", base58_path.display());
    println!("Total attempts: {}", format_number(attempts));
    println!("Elapsed: {:.1}s", elapsed);
    return;
  }

  if let Some(reason) = failure_reason {
    eprintln!("{reason}");
    let attempts = total_attempts.load(Ordering::Relaxed);
    eprintln!("Total attempts: {}", format_number(attempts));
    eprintln!("Elapsed: {:.1}s", elapsed);
    std::process::exit(1);
  }

  eprintln!("No result returned from workers.");
  std::process::exit(1);
}
