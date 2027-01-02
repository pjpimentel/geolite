use std::io::Write;
use std::time::Instant;

pub fn command_handler_optimize_house_numbers(sqlite_path: &str) {
  crate::interfaces::cli::require_sqlite(sqlite_path);
  print!("\x1b[1;32moptimizing\x1b[0m house numbers...");
  let _ = std::io::stdout().flush();
  let start = Instant::now();
  let Some((bytes_before, bytes_after)) = crate::house_number::repository::optimize(sqlite_path)
  else {
    println!("\n\x1b[1;32mskipping\x1b[0m optimize-house-numbers — the base has no house number");
    return;
  };
  let elapsed = start.elapsed().as_secs_f64();
  println!(
    "\n\x1b[1;32moptimized\x1b[0m house numbers in {elapsed:.1}s  {} → {}",
    super::fmt_size(bytes_before),
    super::fmt_size(bytes_after),
  );
}
