//! This module provides common utility functions

use std::collections::HashMap;
// spell-checker: ignore axxxxxbcd
use std::ffi::{OsStr, OsString};
use std::io::{self, BufWriter, Write};
use std::ops::Neg;
use std::path::{Path, PathBuf};
use std::process::Command;

use anyhow::{Result, anyhow};
use either_or_both::EitherOrBoth;
use indexmap::IndexMap;
use log::{Level, debug, log_enabled, trace};
use nix::libc;
use simplematch::Options;
use which::{which, which_in};

use crate::error::Error;
use crate::metrics::model::Metric;

/// The wildcard options of the benchmark filter (`--filter`) and pass-through environment variables
///
/// `*`, `?`, character classes `[...]` and escaping with `\`. The matching is case-sensitive.
pub const DOWILD_OPTIONS: Options<u8> = Options::new().enable_escape(true).enable_classes(true);

/// The union over two [`IndexMaps`][IndexMap]
#[derive(Debug)]
pub struct Union<K, V> {
    primary: IndexMap<K, V>,
    secondary: IndexMap<K, V>,
}

/// The consuming iterator over the [`Union`] returning owned data by cloning it
#[derive(Debug)]
pub struct UnionIterator<'a, K, V> {
    primary_iter: indexmap::map::Iter<'a, K, V>,
    secondary_iter: indexmap::map::Iter<'a, K, V>,
    union: &'a Union<K, V>,
}

impl<K, V> Union<K, V> {
    /// Creates a new `Union` over two [`IndexMaps`][IndexMap].
    pub fn new(primary: IndexMap<K, V>, secondary: IndexMap<K, V>) -> Self {
        Self { primary, secondary }
    }

    /// Crate a consuming iterator over this `Union`
    pub fn into_iter(&self) -> UnionIterator<'_, K, V>
    where
        K: Clone + core::hash::Hash + Eq,
        V: Clone,
    {
        UnionIterator {
            primary_iter: self.primary.iter(),
            secondary_iter: self.secondary.iter(),
            union: self,
        }
    }

    /// Consumes the union and returns all entries merged into a single map.
    ///
    /// Keys that appear in both maps are stored as `EitherOrBoth::Both`, while keys that appear in
    /// only one map are stored as `EitherOrBoth::Left` or `EitherOrBoth::Right` respectively.
    pub fn collect(self) -> IndexMap<K, EitherOrBoth<V>>
    where
        K: core::hash::Hash + Eq,
    {
        let mut result: IndexMap<K, EitherOrBoth<V>> = self
            .primary
            .into_iter()
            .map(|(k, v)| (k, EitherOrBoth::Left(v)))
            .collect();

        for (k, v) in self.secondary {
            if let Some(value) = result.get_mut(&k) {
                value.insert_right(v);
            } else {
                result.insert(k, EitherOrBoth::Right(v));
            }
        }

        result
    }
}

impl<K, V> Iterator for UnionIterator<'_, K, V>
where
    K: Clone + core::hash::Hash + Eq,
    V: Clone,
{
    type Item = (K, EitherOrBoth<V>);

    fn next(&mut self) -> Option<Self::Item> {
        if let Some((key, value)) = self.primary_iter.next() {
            if let Some(other_value) = self.union.secondary.get(key) {
                Some((
                    key.clone(),
                    EitherOrBoth::Both(value.clone(), other_value.clone()),
                ))
            } else {
                Some((key.clone(), EitherOrBoth::Left(value.clone())))
            }
        } else if let Some((key, value)) = self
            .secondary_iter
            .find(|&(key, _)| !self.union.primary.contains_key(key))
        {
            Some((key.clone(), EitherOrBoth::Right(value.clone())))
        } else {
            None
        }
    }
}

/// Convert a boolean value to a `yes` or `no` string
pub fn bool_to_yesno(value: bool) -> String {
    if value {
        "yes".to_owned()
    } else {
        "no".to_owned()
    }
}

/// Clears the close-on-exec flag on a raw file descriptor.
///
/// This ensures the descriptor remains open across a successful `exec` call.
///
/// # Safety
///
/// The caller must ensure `fd` refers to a valid, open file descriptor for the entire duration of
/// this function.
pub unsafe fn clear_cloexec(fd: libc::c_int) -> std::io::Result<()> {
    // SAFETY: The caller guarantees `fd` is a valid open file descriptor.
    let flags = unsafe { libc::fcntl(fd, libc::F_GETFD) };

    if flags == -1 {
        return Err(std::io::Error::last_os_error());
    }

    // SAFETY: The caller guarantees `fd` is valid, and `flags` came from `F_GETFD` for this fd.
    let result = unsafe { libc::fcntl(fd, libc::F_SETFD, flags & !libc::FD_CLOEXEC) };

    if result == -1 {
        Err(std::io::Error::last_os_error())
    } else {
        Ok(())
    }
}

/// Closes `source` if it differs from `target`.
///
/// This is useful after duplicating a file descriptor onto a fixed target number, where closing the
/// original source is only correct when it is not already the target descriptor.
///
/// # Safety
///
/// The caller must ensure `source` can be safely closed when it differs from `target`, including
/// ensuring there is no remaining owner that will also close it.
pub unsafe fn close_if_different(source: libc::c_int, target: libc::c_int) -> std::io::Result<()> {
    if source != target {
        // SAFETY: The caller guarantees `source` is a valid descriptor that may be closed here.
        unsafe { close_raw_fd(source) }?;
    }

    Ok(())
}

/// Closes a raw file descriptor.
///
/// # Safety
///
/// The caller must ensure `fd` refers to a valid open file descriptor and that no other owner will
/// attempt to close it afterwards.
pub unsafe fn close_raw_fd(fd: libc::c_int) -> std::io::Result<()> {
    // SAFETY: The caller guarantees `fd` is a valid open file descriptor that may be closed here.
    let result = unsafe { libc::close(fd) };

    if result == -1 {
        Err(std::io::Error::last_os_error())
    } else {
        Ok(())
    }
}

/// Copy a directory recursively from `source` to `dest` preserving mode, ownership and timestamps
///
/// If `follow_symlinks` is true copy the symlinked file or directory instead of the symlink itself
pub fn copy_directory(source: &Path, dest: &Path, follow_symlinks: bool) -> Result<()> {
    let cp = resolve_binary_path("cp", None)?;
    let mut command = Command::new(&cp);

    // Using short options ensures compatibility with FreeBSD and Linux
    if follow_symlinks {
        // -H: Follow command-line symbolic links
        // -L: always follow symbolic links in SOURCE
        command.args(["-H", "-L"]);
    }

    // -v: Verbose
    // -R: Recursive
    // -p: preserve timestamps, file mode, ownership
    command.args(["-v", "-R", "-p"]);
    command.arg(source);
    command.arg(dest);
    let (stdout, stderr) = command
        .output()
        .map_err(|error| Error::LaunchError(cp.clone(), error.to_string()))
        .and_then(|output| {
            if output.status.success() {
                Ok((output.stdout, output.stderr))
            } else {
                Err(Error::new_process_error(
                    cp.to_string_lossy().to_string(),
                    output,
                    None,
                ))
            }
        })?;

    if !stdout.is_empty() {
        trace!("copy fixtures: stdout:");
        if log_enabled!(Level::Trace) {
            write_all_to_stderr(&stdout);
        }
    }
    if !stderr.is_empty() {
        trace!("copy fixtures: stderr:");
        if log_enabled!(Level::Trace) {
            write_all_to_stderr(&stderr);
        }
    }
    Ok(())
}

/// Duplicates `source` onto `target` and ensures the target is inherited across `exec`.
///
/// If `source` and `target` are the same descriptor, this only clears `FD_CLOEXEC` on `target`.
/// Otherwise this behaves like `dup2(source, target)`.
///
/// # Safety
///
/// The caller must ensure `source` is a valid open file descriptor. The caller must also ensure
/// that reassigning `target` is correct for the current process state and that `target` is safe to
/// reuse as a duplicated descriptor.
pub unsafe fn dup_to_inheritable_fd(
    source: libc::c_int,
    target: libc::c_int,
) -> std::io::Result<()> {
    if source == target {
        // SAFETY: The caller guarantees `target` is a valid open file descriptor.
        unsafe { clear_cloexec(target) }
    } else {
        // SAFETY: The caller guarantees `source` is valid and that duplicating it onto `target`
        // is sound in the current pre-exec process state.
        let result = unsafe { libc::dup2(source, target) };

        if result == -1 {
            Err(std::io::Error::last_os_error())
        } else {
            Ok(())
        }
    }
}

/// Calculate the difference between `new` and `old` as factor
pub fn factor_diff(new: Metric, old: Metric) -> f64 {
    if new == old {
        return 1f64;
    }

    let new_float: f64 = new.into();
    let old_float: f64 = old.into();

    if new > old {
        if old == Metric::Int(0) {
            f64::INFINITY
        } else {
            new_float / old_float
        }
    } else if new == Metric::Int(0) {
        f64::NEG_INFINITY
    } else {
        (old_float / new_float).neg()
    }
}

/// Returns `true` if the name of a pass-through environment variable is a wildcard pattern
fn is_env_pattern(name: &OsStr) -> bool {
    name.as_encoded_bytes()
        .iter()
        .any(|byte| matches!(byte, b'*' | b'?' | b'['))
}

/// Make a `path` absolute with the `base_dir` as prefix
pub fn make_absolute<B, T>(base_dir: B, path: T) -> PathBuf
where
    B: AsRef<Path>,
    T: AsRef<Path>,
{
    let (base_dir, path) = (base_dir.as_ref(), path.as_ref());
    if path.strip_prefix(base_dir).is_ok() {
        path.to_owned()
    } else {
        base_dir.join(path)
    }
}

/// Make a `path` relative to the `base_dir`
pub fn make_relative<B, T>(base_dir: B, path: T) -> PathBuf
where
    B: AsRef<Path>,
    T: AsRef<Path>,
{
    let (base_dir, path) = (base_dir.as_ref(), path.as_ref());
    path.strip_prefix(base_dir).unwrap_or(path).to_owned()
}

/// Returns all `envs` whose name matches the wildcard `pattern`, sorted by name.
///
/// The `pattern` can contain `*` to match any amount of characters, `?` to match a single
/// character and character classes like `[abc]`, `[a-c]` or `[!abc]`. A `\` escapes the special
/// meaning of these characters. The pattern has to match the whole name and is case-sensitive.
pub fn match_envs<I>(pattern: &OsStr, envs: I) -> Vec<(OsString, OsString)>
where
    I: IntoIterator<Item = (OsString, OsString)>,
{
    let pattern = pattern.as_encoded_bytes();
    let mut matches = envs
        .into_iter()
        .filter(|(key, _)| {
            simplematch::dowild_with(pattern, key.as_encoded_bytes(), DOWILD_OPTIONS)
        })
        .collect::<Vec<_>>();
    matches.sort_by(|(a, _), (b, _)| a.cmp(b));
    matches
}

/// Calculate the difference between `new` and `old` as percentage
pub fn percentage_diff(new: Metric, old: Metric) -> f64 {
    if new == old {
        return 0f64;
    }

    let new: f64 = new.into();
    let old: f64 = old.into();

    let diff = (new - old) / old;
    diff * 100.0f64
}

/// Try to resolve the absolute path of a binary from the `PATH` and relative paths
///
/// If the binary is a name without path separators the PATH is tried, otherwise if not absolute
/// a relative path is tried. If the path is already absolute checks if it is executable.
pub fn resolve_binary_path<T>(binary: T, current_dir: Option<&Path>) -> Result<PathBuf>
where
    T: AsRef<OsStr>,
{
    let binary = binary.as_ref();
    let result = if let Some(current_dir) = current_dir {
        which_in(binary, option_env!("PATH"), current_dir)
    } else {
        which(binary)
    };
    match result {
        Ok(path) => {
            debug!("Found '{}': '{}'", binary.to_string_lossy(), path.display());
            Ok(path)
        }
        Err(error) => Err(anyhow! {
            "{error}: '{0}' could not be found. Is '{0}' installed, executable and in the PATH?",
            binary.to_string_lossy()
        }),
    }
}

/// Resolves the environment variables and create key, value pairs out of them.
///
/// Variables with a `None` value are pass-through variables and resolved with
/// [`resolve_pass_through_env`]. If a variable occurs more than once, the last one wins.
pub fn resolve_envs<I, T>(envs: I) -> HashMap<OsString, OsString>
where
    I: IntoIterator<Item = T>,
    T: Into<(OsString, Option<OsString>)>,
{
    let mut resolved = HashMap::new();
    for pair in envs {
        let (key, value) = pair.into();
        match value {
            Some(value) => {
                resolved.insert(key, value);
            }
            None => resolved.extend(resolve_pass_through_env(&key)),
        }
    }
    resolved
}

/// Resolves a pass-through environment variable from the current environment.
///
/// If the `name` contains a wildcard character (`*`, `?` or `[`), it is a pattern and all
/// variables of the current environment with a matching name are returned, sorted by name. See
/// [`match_envs`] for the pattern syntax. Otherwise, the variable with exactly this name is
/// returned. Variables which don't exist in the current environment are ignored.
pub fn resolve_pass_through_env(name: &OsStr) -> Vec<(OsString, OsString)> {
    if is_env_pattern(name) {
        match_envs(name, std::env::vars_os())
    } else {
        std::env::var_os(name)
            .map(|value| (name.to_owned(), value))
            .into_iter()
            .collect()
    }
}

/// Format a float as string depending on the number of digits of the integer-part
///
/// The higher the number of integer-part digits the lower the number of fractional-part digits.
/// This procedure accounts for the fractional-part being less significant the higher the value of
/// the floating point number gets.
pub fn to_string_signed_short(n: f64) -> String {
    let n_abs = n.abs();

    if n_abs < 10.0f64 {
        format!("{n:+.5}")
    } else if n_abs < 100.0f64 {
        format!("{n:+.4}")
    } else if n_abs < 1000.0f64 {
        format!("{n:+.3}")
    } else if n_abs < 10000.0f64 {
        format!("{n:+.2}")
    } else if n_abs < 100_000.0_f64 {
        format!("{n:+.1}")
    } else {
        format!("{n:+.0}")
    }
}

/// Format a float as string depending on the number of digits of the integer-part without sign
///
/// Same as [`to_string_signed_short`] but without a sign.
pub fn to_string_unsigned_short(n: f64) -> String {
    to_string_signed_short(n)[1..].to_owned()
}

/// Trim a slice of `u8` from ascii whitespace
pub fn trim(bytes: &[u8]) -> &[u8] {
    let Some(from) = bytes.iter().position(|x| !x.is_ascii_whitespace()) else {
        return &bytes[0..0];
    };
    let to = bytes
        .iter()
        .rposition(|x| !x.is_ascii_whitespace())
        .unwrap();
    &bytes[from..=to]
}

/// Truncate a utf-8 [`std::str`] to a given `len`
pub fn truncate_str_utf8(string: &str, len: usize) -> &str {
    if let Some((pos, c)) = string
        .char_indices()
        .take_while(|(i, c)| i + c.len_utf8() <= len)
        .last()
    {
        &string[..pos + c.len_utf8()]
    } else {
        &string[..0]
    }
}

/// Dump all data to `stderr`
pub fn write_all_to_stderr(bytes: &[u8]) {
    if !bytes.is_empty() {
        let stderr = io::stderr();
        let stderr = stderr.lock();
        let mut writer = BufWriter::new(stderr);
        writer
            .write_all(bytes)
            .and_then(|()| writer.flush())
            .unwrap();
        if bytes.last().is_none_or(|l| *l != b'\n') {
            eprintln!();
        }
    }
}

/// Dump all data to `stdout`
pub fn write_all_to_stdout(bytes: &[u8]) {
    if !bytes.is_empty() {
        let stdout = io::stdout();
        let stdout = stdout.lock();
        let mut writer = BufWriter::new(stdout);
        writer
            .write_all(bytes)
            .and_then(|()| writer.flush())
            .unwrap();
        if bytes.last().is_none_or(|l| *l != b'\n') {
            println!();
        }
    }
}

/// Convert a `yes` or `no` string to a boolean value
///
/// This method is the counterpart to [`bool_to_yesno`] and can fail if the string doesn't match
/// exactly (case-sensitive).
pub fn yesno_to_bool(value: &str) -> Option<bool> {
    match value.trim() {
        "yes" => Some(true),
        "no" => Some(false),
        _ => None,
    }
}

#[cfg(test)]
mod tests {
    use std::os::fd::IntoRawFd as _;

    use indexmap::indexmap;
    use nix::unistd::pipe;
    use rstest::rstest;

    use super::*;

    #[rstest]
    #[case::empty_0("", 0, "")]
    #[case::empty_1("", 1, "")]
    #[case::single_0("a", 0, "")]
    #[case::single_1("a", 1, "a")]
    #[case::single_2("a", 2, "a")]
    #[case::two_0("ab", 0, "")]
    #[case::two_1("ab", 1, "a")]
    #[case::two_2("ab", 2, "ab")]
    #[case::two_3("ab", 3, "ab")]
    #[case::two_usize_max("ab", usize::MAX, "ab")]
    #[case::hundred_0(&"a".repeat(100), 0, "")]
    #[case::hundred_99(&"ab".repeat(50), 99, &"ab".repeat(50)[..99])]
    #[case::hundred_100(&"a".repeat(100), 100, &"a".repeat(100))]
    #[case::hundred_255(&"a".repeat(100), 255, &"a".repeat(100))]
    #[case::multi_byte_0("µ", 0, "")]
    #[case::multi_byte_1("µ", 1, "")]
    #[case::multi_byte_2("µ", 2, "µ")]
    #[case::multi_byte_3("µ", 3, "µ")]
    #[case::uni_then_multi_byte_0("aµ", 0, "")]
    #[case::uni_then_multi_byte_1("aµ", 1, "a")]
    #[case::uni_then_multi_byte_2("aµ", 2, "a")]
    #[case::uni_then_multi_byte_3("aµ", 3, "aµ")]
    #[case::uni_then_multi_byte_4("aµ", 4, "aµ")]
    #[case::multi_byte_then_uni_0("µa", 0, "")]
    #[case::multi_byte_then_uni_1("µa", 1, "")]
    #[case::multi_byte_then_uni_2("µa", 2, "µ")]
    #[case::multi_byte_then_uni_3("µa", 3, "µa")]
    #[case::multi_byte_then_uni_4("µa", 4, "µa")]
    fn test_truncate_str(#[case] input: &str, #[case] len: usize, #[case] expected: &str) {
        assert_eq!(truncate_str_utf8(input, len), expected);
    }

    #[rstest]
    #[case::zero(0, 0, 1f64)]
    #[case::float_zero_int_zero(0, 0f64, 1f64)]
    #[case::int_zero_float_zero(0f64, 0, 1f64)]
    #[case::float_zero(0f64, 0f64, 1f64)]
    #[case::infinity_int(1, 0, f64::INFINITY)]
    #[case::infinity_div_int(1f64, 0, f64::INFINITY)]
    #[case::infinity_float(1f64, 0f64, f64::INFINITY)]
    #[case::infinity_float_mixed(1f64, 0, f64::INFINITY)]
    #[case::infinity_div_float(1, 0f64, f64::INFINITY)]
    #[case::negative_infinity(0, 1, f64::NEG_INFINITY)]
    #[case::negative_infinity_float(0f64, 1, f64::NEG_INFINITY)]
    #[case::factor_one(1, 1, 1f64)]
    #[case::factor_minus_two(1, 2, -2f64)]
    #[case::factor_two(2, 1, 2f64)]
    fn test_factor_diff_eq<L, R>(#[case] a: L, #[case] b: R, #[case] expected: f64)
    where
        L: Into<Metric>,
        R: Into<Metric>,
    {
        assert_eq!(factor_diff(a.into(), b.into()), expected);
    }

    #[rstest]
    #[case::empty(indexmap! {}, indexmap! {}, indexmap! {})]
    #[case::left(
        indexmap! {0 => 1},
        indexmap! {},
        indexmap! {0 => EitherOrBoth::Left(1)}
    )]
    #[case::right(
        indexmap! {},
        indexmap! {1 => 2},
        indexmap! {1 => EitherOrBoth::Right(2)}
    )]
    #[case::left_and_right(
        indexmap! {0 => 1},
        indexmap! {1 => 2},
        indexmap! {0 => EitherOrBoth::Left(1), 1 => EitherOrBoth::Right(2)}
    )]
    #[case::both(
        indexmap! {0 => 1},
        indexmap! {0 => 2},
        indexmap! {0 => EitherOrBoth::Both(1, 2)}
    )]
    #[case::both_and_left(
        indexmap! {0 => 1, 1 => 2},
        indexmap! {0 => 2},
        indexmap! {0 => EitherOrBoth::Both(1, 2), 1 => EitherOrBoth::Left(2)}
    )]
    #[case::both_and_right(
        indexmap! {0 => 1},
        indexmap! {0 => 2, 1 => 2},
        indexmap! {0 => EitherOrBoth::Both(1, 2), 1 => EitherOrBoth::Right(2)}
    )]
    fn test_union_iterator(
        #[case] a: IndexMap<i32, i32>,
        #[case] b: IndexMap<i32, i32>,
        #[case] expected: IndexMap<i32, EitherOrBoth<i32>>,
    ) {
        let union: Union<i32, i32> = Union::new(a, b);
        let actual: IndexMap<i32, EitherOrBoth<i32>> = union.into_iter().collect();
        assert_eq!(actual, expected);
    }

    #[test]
    fn test_close_raw_fd_closes_descriptor() {
        let (read_fd, write_fd) = pipe().unwrap();
        let raw_read_fd = read_fd.into_raw_fd();

        // SAFETY: `raw_read_fd` comes from `into_raw_fd`, so this test is its sole owner.
        unsafe { close_raw_fd(raw_read_fd) }.unwrap();

        // SAFETY: `raw_read_fd` is a plain integer here; `fcntl` is used only to verify that the
        // descriptor was actually closed.
        let result = unsafe { libc::fcntl(raw_read_fd, libc::F_GETFD) };
        assert_eq!(result, -1);
        assert_eq!(
            std::io::Error::last_os_error().raw_os_error(),
            Some(libc::EBADF)
        );

        drop(write_fd);
    }

    #[rstest]
    #[case::exact("FOO", false)]
    #[case::empty("", false)]
    #[case::escape_only("FOO\\BAR", false)]
    #[case::any("FOO_*", true)]
    #[case::any_only("*", true)]
    #[case::one("FO?", true)]
    #[case::class("FO[O]", true)]
    fn test_is_env_pattern(#[case] name: &str, #[case] expected: bool) {
        assert_eq!(is_env_pattern(OsStr::new(name)), expected);
    }

    #[rstest]
    #[case::prefix("MY_APP_*", &["MY_APP_A", "MY_APP_B"])]
    #[case::prefix_no_match("OTHER_*", &[])]
    #[case::exact_pattern_needs_full_match("MY_APP", &[])]
    #[case::suffix("*_B", &["MY_APP_B"])]
    #[case::infix("*APP*", &["MY_APP_A", "MY_APP_B", "MY_APPLE"])]
    #[case::all("*", &["FOO", "MY_APPLE", "MY_APP_A", "MY_APP_B", "my_app_c", "STAR*"])]
    #[case::one("FO?", &["FOO"])]
    #[case::class("MY_APP_[A]", &["MY_APP_A"])]
    #[case::class_range("MY_APP_[A-Z]", &["MY_APP_A", "MY_APP_B"])]
    #[case::class_negated("MY_APP_[!A]", &["MY_APP_B"])]
    #[case::case_sensitive("my_app_*", &["my_app_c"])]
    #[case::escaped_any("STAR\\*", &["STAR*"])]
    fn test_match_envs(#[case] pattern: &str, #[case] expected: &[&str]) {
        // The input is deliberately unsorted
        let envs = [
            "MY_APP_B", "FOO", "MY_APP_A", "my_app_c", "MY_APPLE", "STAR*",
        ]
        .map(|key| (OsString::from(key), OsString::from(format!("{key}_value"))));

        let mut expected = expected
            .iter()
            .map(|key| (OsString::from(key), OsString::from(format!("{key}_value"))))
            .collect::<Vec<_>>();
        expected.sort();

        assert_eq!(match_envs(OsStr::new(pattern), envs), expected);
    }

    #[rstest]
    #[case::exact(&[("__GUNGRAUN_UTIL_TEST_A", None)], &[("__GUNGRAUN_UTIL_TEST_A", "a")])]
    #[case::exact_missing(&[("__GUNGRAUN_UTIL_TEST_MISSING", None)], &[])]
    #[case::pattern(
        &[("__GUNGRAUN_UTIL_TEST_*", None)],
        &[("__GUNGRAUN_UTIL_TEST_A", "a"), ("__GUNGRAUN_UTIL_TEST_B", "b")]
    )]
    #[case::pattern_no_match(&[("__GUNGRAUN_UTIL_TEST_MISSING_*", None)], &[])]
    #[case::explicit(&[("__GUNGRAUN_UTIL_TEST_C", Some("c"))], &[("__GUNGRAUN_UTIL_TEST_C", "c")])]
    #[case::explicit_then_pattern(
        &[("__GUNGRAUN_UTIL_TEST_A", Some("x")), ("__GUNGRAUN_UTIL_TEST_*", None)],
        &[("__GUNGRAUN_UTIL_TEST_A", "a"), ("__GUNGRAUN_UTIL_TEST_B", "b")]
    )]
    #[case::pattern_then_explicit(
        &[("__GUNGRAUN_UTIL_TEST_*", None), ("__GUNGRAUN_UTIL_TEST_A", Some("x"))],
        &[("__GUNGRAUN_UTIL_TEST_A", "x"), ("__GUNGRAUN_UTIL_TEST_B", "b")]
    )]
    #[serial_test::serial]
    fn test_resolve_envs(#[case] envs: &[(&str, Option<&str>)], #[case] expected: &[(&str, &str)]) {
        // SAFETY: This test is run serially
        unsafe {
            std::env::set_var("__GUNGRAUN_UTIL_TEST_A", "a");
        }
        // SAFETY: This test is run serially
        unsafe {
            std::env::set_var("__GUNGRAUN_UTIL_TEST_B", "b");
        }

        let actual = resolve_envs(
            envs.iter()
                .map(|(key, value)| (OsString::from(key), value.map(OsString::from))),
        );
        let expected = expected
            .iter()
            .map(|(key, value)| (OsString::from(key), OsString::from(value)))
            .collect::<HashMap<_, _>>();

        // SAFETY: This test is run serially
        unsafe {
            std::env::remove_var("__GUNGRAUN_UTIL_TEST_A");
        }
        // SAFETY: This test is run serially
        unsafe {
            std::env::remove_var("__GUNGRAUN_UTIL_TEST_B");
        }

        assert_eq!(actual, expected);
    }
}
