use std::fs;

use observatory_domain::{AuditScope, ProjectSnapshot, is_safe_project_relative_path};
use observatory_project_state::AuditPreferences;

use super::super::scope::ScopeData;

#[derive(Debug, Clone, Default)]
pub(super) struct SourceFacts {
    pub files_considered: usize,
    pub files_read: usize,
    pub bytes_read: u64,
    pub read_failures: usize,
    pub files_skipped_by_budget: usize,
    pub maximum_block_depth: usize,
    pub maximum_loop_depth: usize,
    pub unwrap_expect_count: usize,
    pub panic_abort_count: usize,
    pub potential_secret_literals: usize,
    pub hardcoded_string_lines: usize,
    pub documentation_lines: usize,
    pub async_function_count: usize,
    pub synchronization_primitive_count: usize,
    pub blocking_async_call_count: usize,
    pub unsafe_count: usize,
    pub allocation_in_loop_count: usize,
    pub nested_iteration_hotspots: usize,
    pub n_plus_one_candidates: usize,
    pub io_in_loop_count: usize,
    pub structured_log_count: usize,
    pub unstructured_log_count: usize,
    pub insecure_cipher_markers: usize,
    pub weak_randomness_markers: usize,
    pub hardened_kdf_markers: usize,
    pub zeroization_markers: usize,
    pub classical_crypto_markers: usize,
    pub post_quantum_markers: usize,
    pub contract_markers: usize,
    pub invariant_markers: usize,
    pub ghost_markers: usize,
    pub spec_refinement_markers: usize,
    pub snippet_scanned: bool,
}

impl SourceFacts {
    pub fn collect(
        snapshot: &ProjectSnapshot,
        scope: &AuditScope,
        data: &ScopeData<'_>,
        preferences: &AuditPreferences,
    ) -> Self {
        let mut facts = Self {
            files_considered: data.files.len(),
            ..Self::default()
        };
        let maximum_bytes = preferences
            .interactive_source_megabyte_limit
            .saturating_mul(1024 * 1024);
        for file in &data.files {
            if facts.files_read >= preferences.interactive_source_file_limit
                || facts.bytes_read.saturating_add(file.size_bytes) > maximum_bytes
            {
                facts.files_skipped_by_budget = facts.files_skipped_by_budget.saturating_add(1);
                continue;
            }
            if !is_safe_project_relative_path(&file.relative_path) {
                facts.read_failures = facts.read_failures.saturating_add(1);
                continue;
            }
            let path = snapshot.root.join(&file.relative_path);
            let Ok(text) = fs::read_to_string(path) else {
                facts.read_failures = facts.read_failures.saturating_add(1);
                continue;
            };
            facts.files_read = facts.files_read.saturating_add(1);
            facts.bytes_read = facts.bytes_read.saturating_add(text.len() as u64);
            facts.scan_text(&text);
        }
        if let AuditScope::Snippet { text, .. } = scope {
            facts.scan_text(text);
            facts.snippet_scanned = true;
        }
        facts
    }

    #[must_use]
    pub fn coverage_percent(&self) -> f64 {
        if self.snippet_scanned || self.files_considered == 0 {
            return 100.0;
        }
        self.files_read as f64 / self.files_considered as f64 * 100.0
    }

    fn scan_text(&mut self, text: &str) {
        let mut block_depth = 0_usize;
        let mut loop_depths = Vec::<usize>::new();
        let file_has_async = text.contains("async fn") || text.contains("async move");
        for line in text.lines() {
            let trimmed = line.trim();
            let lowered = trimmed.to_ascii_lowercase();
            let closing = trimmed.chars().take_while(|value| *value == '}').count();
            block_depth = block_depth.saturating_sub(closing);
            loop_depths.retain(|depth| *depth <= block_depth);

            if starts_loop(trimmed) {
                loop_depths.push(block_depth.saturating_add(1));
                self.maximum_loop_depth = self.maximum_loop_depth.max(loop_depths.len());
                if loop_depths.len() > 1 {
                    self.nested_iteration_hotspots =
                        self.nested_iteration_hotspots.saturating_add(1);
                }
            }
            self.scan_line(trimmed, &lowered, file_has_async, !loop_depths.is_empty());

            let opening = trimmed.chars().filter(|value| *value == '{').count();
            let all_closing = trimmed.chars().filter(|value| *value == '}').count();
            block_depth = block_depth
                .saturating_add(opening)
                .saturating_sub(all_closing.saturating_sub(closing));
            self.maximum_block_depth = self.maximum_block_depth.max(block_depth);
        }
    }

    fn scan_line(
        &mut self,
        trimmed: &str,
        lowered: &str,
        file_has_async: bool,
        inside_loop: bool,
    ) {
        self.unwrap_expect_count += occurrences(trimmed, ".unwrap(")
            + occurrences(trimmed, ".expect(")
            + occurrences(trimmed, "unwrap!");
        self.panic_abort_count += occurrences(trimmed, "panic!(")
            + occurrences(trimmed, "process::abort(")
            + occurrences(trimmed, "intrinsics::abort(");
        self.async_function_count += occurrences(trimmed, "async fn ");
        self.synchronization_primitive_count += count_any(
            trimmed,
            &["Mutex<", "RwLock<", "Atomic", "Semaphore", "Condvar"],
        );
        self.unsafe_count += word_occurrences(trimmed, "unsafe");
        self.documentation_lines += usize::from(
            trimmed.starts_with("///")
                || trimmed.starts_with("//!")
                || trimmed.starts_with("/**")
                || trimmed.starts_with("* "),
        );
        self.hardcoded_string_lines += usize::from(is_probable_hardcoded_string(trimmed));
        self.potential_secret_literals += usize::from(is_probable_secret_literal(lowered));
        self.structured_log_count += count_any(
            trimmed,
            &["tracing::", "trace!(", "debug!(", "info!(", "warn!(", "error!("],
        );
        self.unstructured_log_count += count_any(trimmed, &["println!(", "print!(", "eprintln!("]);
        self.insecure_cipher_markers += count_any(
            &lowered,
            &["ecb", "des", "rc4", "md5", "sha1", "aes-cbc"],
        );
        self.weak_randomness_markers += count_any(
            &lowered,
            &["math.random", "random.random", "rand()", "thread_rng"],
        );
        self.hardened_kdf_markers += count_any(
            &lowered,
            &["argon2", "pbkdf2", "scrypt", "hkdf"],
        );
        self.zeroization_markers += count_any(
            &lowered,
            &["zeroize", "zeromem", "explicit_bzero"],
        );
        self.classical_crypto_markers += count_any(
            &lowered,
            &["rsa", "ecdsa", "ed25519", "x25519", "aes", "chacha20"],
        );
        self.post_quantum_markers += count_any(
            &lowered,
            &["kyber", "ml-kem", "dilithium", "ml-dsa", "falcon", "sphincs"],
        );
        self.contract_markers += count_any(
            &lowered,
            &["requires(", "ensures(", "#[requires", "#[ensures"],
        );
        self.invariant_markers += count_any(&lowered, &["invariant", "loop_invariant"]);
        self.ghost_markers += count_any(&lowered, &["ghost ", "proof fn", "spec fn"]);
        self.spec_refinement_markers += count_any(
            &lowered,
            &["refines", "refinement", "spec_to_code", "spec-to-code"],
        );

        if file_has_async && is_blocking_call(lowered) {
            self.blocking_async_call_count = self.blocking_async_call_count.saturating_add(1);
        }
        if inside_loop {
            if is_allocation(trimmed) {
                self.allocation_in_loop_count = self.allocation_in_loop_count.saturating_add(1);
            }
            if is_database_or_network_call(lowered) {
                self.n_plus_one_candidates = self.n_plus_one_candidates.saturating_add(1);
            }
            if is_io_call(lowered) {
                self.io_in_loop_count = self.io_in_loop_count.saturating_add(1);
            }
        }
    }
}

fn starts_loop(line: &str) -> bool {
    let trimmed = line.trim_start();
    trimmed.starts_with("for ")
        || trimmed.starts_with("while ")
        || trimmed.starts_with("loop {")
        || trimmed.contains(".for_each(")
}

fn is_probable_hardcoded_string(line: &str) -> bool {
    line.contains('"')
        && !line.starts_with("//")
        && !line.starts_with("use ")
        && !line.starts_with("mod ")
        && !line.contains("include_str!")
        && !line.contains("env!(")
}

fn is_probable_secret_literal(lowered: &str) -> bool {
    let named_secret = ["api_key", "apikey", "secret", "token", "password", "private_key"]
        .iter()
        .any(|name| lowered.contains(name));
    named_secret
        && lowered.contains('"')
        && !lowered.contains("env::")
        && !lowered.contains("getenv")
        && !lowered.contains("redact")
}

fn is_blocking_call(lowered: &str) -> bool {
    [
        "std::fs::",
        "thread::sleep",
        "read_to_string(",
        "read_to_end(",
        "write_all(",
        "reqwest::blocking",
    ]
    .iter()
    .any(|pattern| lowered.contains(pattern))
}

fn is_allocation(line: &str) -> bool {
    [
        "Vec::new(",
        "Vec::with_capacity(",
        "String::new(",
        "String::with_capacity(",
        "format!(",
        ".to_owned()",
        ".to_string()",
        ".collect::<Vec",
    ]
    .iter()
    .any(|pattern| line.contains(pattern))
}

fn is_database_or_network_call(lowered: &str) -> bool {
    ["query(", "execute(", "fetch(", "request(", "send(", "select "]
        .iter()
        .any(|pattern| lowered.contains(pattern))
}

fn is_io_call(lowered: &str) -> bool {
    ["read(", "write(", "open(", "read_to_string(", "write_all("]
        .iter()
        .any(|pattern| lowered.contains(pattern))
}

fn count_any(text: &str, patterns: &[&str]) -> usize {
    patterns.iter().map(|pattern| occurrences(text, pattern)).sum()
}

fn word_occurrences(text: &str, word: &str) -> usize {
    text.split(|value: char| !value.is_ascii_alphanumeric() && value != '_')
        .filter(|token| *token == word)
        .count()
}

fn occurrences(text: &str, pattern: &str) -> usize {
    text.match_indices(pattern).count()
}


#[cfg(test)]
mod tests {
    use super::SourceFacts;

    #[test]
    fn coverage_reflects_the_scanned_file_fraction() {
        let facts = SourceFacts {
            files_considered: 4,
            files_read: 1,
            ..SourceFacts::default()
        };
        assert_eq!(facts.coverage_percent(), 25.0);
    }

    #[test]
    fn snippet_coverage_is_complete() {
        let facts = SourceFacts {
            snippet_scanned: true,
            ..SourceFacts::default()
        };
        assert_eq!(facts.coverage_percent(), 100.0);
    }
}
