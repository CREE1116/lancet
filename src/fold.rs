//! Canonical case folding shared by the indexer and the query planner.
//!
//! Literal matching uses `regex` with `(?i)`, i.e. Unicode *simple* case
//! folding: a text char `d` matches a pattern char `c` iff both are in the same
//! simple-fold orbit. We map every char to a canonical representative of its
//! orbit, so `fold(c) == fold(d)` exactly when they match. Trigrams computed on
//! folded text are therefore a sound filter for case-insensitive literals.

use regex_syntax::hir::{ClassUnicode, ClassUnicodeRange};
use std::cell::RefCell;
use std::collections::HashMap;

thread_local! {
    static CACHE: RefCell<HashMap<char, char>> = RefCell::new(HashMap::new());
}

fn fold_slow(c: char) -> char {
    let mut cls = ClassUnicode::new([ClassUnicodeRange::new(c, c)]);
    cls.case_fold_simple();
    let min = cls.ranges().first().map(|r| r.start()).unwrap_or(c);
    if min.is_ascii() {
        min.to_ascii_lowercase()
    } else {
        min
    }
}

#[inline]
pub fn fold_char(c: char) -> char {
    if c.is_ascii() {
        return c.to_ascii_lowercase();
    }
    let u = c as u32;
    // Caseless scripts that dominate non-ASCII text we care about.
    if (0xAC00..=0xD7A3).contains(&u)
        || (0x3040..=0x30FF).contains(&u)
        || (0x4E00..=0x9FFF).contains(&u)
    {
        return c;
    }
    CACHE.with(|m| *m.borrow_mut().entry(c).or_insert_with(|| fold_slow(c)))
}

/// Fold UTF-8 text (invalid byte sequences are copied unchanged).
pub fn fold_bytes(input: &[u8], out: &mut Vec<u8>) {
    out.reserve(input.len());
    for chunk in input.utf8_chunks() {
        let mut s = chunk.valid();
        while !s.is_empty() {
            let n = s.bytes().position(|b| b >= 0x80).unwrap_or(s.len());
            out.extend(s.as_bytes()[..n].iter().map(u8::to_ascii_lowercase));
            s = &s[n..];
            let mut end = s.len();
            for (i, ch) in s.char_indices() {
                if ch.is_ascii() {
                    end = i;
                    break;
                }
                let mut buf = [0u8; 4];
                out.extend_from_slice(fold_char(ch).encode_utf8(&mut buf).as_bytes());
            }
            s = &s[end..];
        }
        out.extend_from_slice(chunk.invalid());
    }
}

pub fn fold_str(s: &str) -> String {
    s.chars().map(fold_char).collect()
}

/// Sorted, deduplicated trigram keys (3 bytes packed into a `u32`).
pub fn trigrams(folded: &[u8]) -> Vec<u32> {
    if folded.len() < 3 {
        return Vec::new();
    }
    if folded.len() <= 65_536 {
        let mut v: Vec<u32> = folded
            .windows(3)
            .map(|w| ((w[0] as u32) << 16) | ((w[1] as u32) << 8) | w[2] as u32)
            .collect();
        v.sort_unstable();
        v.dedup();
        return v;
    }
    let mut acc: Vec<u32> = Vec::new();
    let step = 65_534usize;
    let mut start = 0usize;
    while start + 3 <= folded.len() {
        let end = (start + 65_536).min(folded.len());
        acc.extend(
            folded[start..end]
                .windows(3)
                .map(|w| ((w[0] as u32) << 16) | ((w[1] as u32) << 8) | w[2] as u32),
        );
        if acc.len() >= 262_144 {
            acc.sort_unstable();
            acc.dedup();
        }
        if end == folded.len() {
            break;
        }
        start += step;
    }
    acc.sort_unstable();
    acc.dedup();
    acc
}

/// Set on keys that hold a trigram exactly as written (not folded). Only trigrams
/// with an ASCII capital get one: an all-lowercase trigram's key is the same either
/// way. Folded keys use 24 bits, so the two kinds never collide.
pub const CASE_KEY: u32 = 1 << 24;

/// Exact-case keys ([`CASE_KEY`]) for the trigrams of `input` that contain an ASCII
/// capital, sorted and deduplicated, appended to `out`. Case-sensitive searches
/// require these, so `PM_RESUME` isn't narrowed by `res`, `sum`, `ume` alone.
pub fn case_grams(input: &[u8], out: &mut Vec<u32>) {
    let mut acc: Vec<u32> = Vec::new();
    if input.len() < 3 {
        return;
    }
    let last = input.len() - 3; // last window start
    let mut next = 0usize; // first window start not emitted yet
    for (i, b) in input.iter().enumerate() {
        if !b.is_ascii_uppercase() {
            continue;
        }
        // The windows holding byte i start at i-2..=i.
        let (lo, hi) = (i.saturating_sub(2).max(next), i.min(last));
        for w in input[lo..].windows(3).take((hi + 1).saturating_sub(lo)) {
            acc.push(CASE_KEY | ((w[0] as u32) << 16) | ((w[1] as u32) << 8) | w[2] as u32);
        }
        next = next.max(hi + 1);
        if acc.len() >= 262_144 {
            acc.sort_unstable();
            acc.dedup();
        }
    }
    acc.sort_unstable();
    acc.dedup();
    out.extend(acc);
}

thread_local! {
    /// One bit per possible key (folded and exact-case: 2^25 bits, 4 MiB), cleared
    /// after each file. Deduplicating as keys are produced means only distinct keys
    /// get sorted; sorting every window, duplicates included, dominated indexing.
    static SEEN: RefCell<Vec<u64>> = const { RefCell::new(Vec::new()) };
}

/// Every key the index stores for `input`: its folded trigrams, then the
/// exact-case ones ([`case_grams`]), sorted and deduplicated. Equal to
/// [`file_grams_bounded`] followed by [`case_grams`], using bounded scratch memory.
pub fn index_grams(input: &[u8]) -> Vec<u32> {
    SEEN.with(|cell| {
        let mut seen = cell.borrow_mut();
        if seen.is_empty() {
            seen.resize(((CASE_KEY as usize) << 1) / 64, 0);
        }
        let mut out: Vec<u32> = Vec::new();
        let mut push = |seen: &mut [u64], k: u32| {
            let (w, m) = ((k >> 6) as usize, 1u64 << (k & 63));
            if seen[w] & m == 0 {
                seen[w] |= m;
                out.push(k);
            }
        };
        let key = |w: &[u8]| ((w[0] as u32) << 16) | ((w[1] as u32) << 8) | w[2] as u32;
        // Folded trigrams, folding at most 64 KiB at a time (2 bytes carried over).
        const CHUNK: usize = 65_536;
        let mut buf: Vec<u8> = Vec::with_capacity(CHUNK.min(input.len()) + 16);
        let flush = |buf: &mut Vec<u8>, seen: &mut [u64], push: &mut dyn FnMut(&mut [u64], u32)| {
            if buf.len() >= 3 {
                for w in buf.windows(3) {
                    push(seen, key(w));
                }
                let from = buf.len() - 2;
                buf.copy_within(from.., 0);
                buf.truncate(2);
            }
        };
        for uchunk in input.utf8_chunks() {
            let mut s = uchunk.valid();
            while !s.is_empty() {
                let mut take = CHUNK.min(s.len());
                while take < s.len() && !s.is_char_boundary(take) {
                    take += 1;
                }
                fold_bytes(&s.as_bytes()[..take], &mut buf);
                if buf.len() >= CHUNK {
                    flush(&mut buf, &mut seen, &mut push);
                }
                s = &s[take..];
            }
            if !uchunk.invalid().is_empty() {
                buf.extend_from_slice(uchunk.invalid());
                if buf.len() >= CHUNK {
                    flush(&mut buf, &mut seen, &mut push);
                }
            }
        }
        flush(&mut buf, &mut seen, &mut push);
        // Exact-case keys: the windows around each ASCII capital.
        if input.len() >= 3 {
            let last = input.len() - 3;
            let mut next = 0usize;
            for (i, b) in input.iter().enumerate() {
                if b.is_ascii_uppercase() {
                    let (lo, hi) = (i.saturating_sub(2).max(next), i.min(last));
                    for st in lo..=hi {
                        push(&mut seen, CASE_KEY | key(&input[st..st + 3]));
                    }
                    next = next.max(hi + 1);
                }
            }
        }
        for &k in &out {
            seen[(k >> 6) as usize] &= !(1u64 << (k & 63));
        }
        out.sort_unstable();
        out
    })
}

/// Extract exact sorted, deduplicated folded trigrams from `input` using a
/// bounded ~64 KiB scratch buffer (prevents multi-hundred-MiB allocations on large files).
pub fn file_grams_bounded(input: &[u8]) -> Vec<u32> {
    if input.len() <= 65_536 {
        let mut folded = Vec::with_capacity(input.len());
        fold_bytes(input, &mut folded);
        return trigrams(&folded);
    }
    const CHUNK: usize = 65_536;
    let mut folded_buf: Vec<u8> = Vec::with_capacity(CHUNK + 16);
    let mut acc: Vec<u32> = Vec::new();

    let flush_buf = |buf: &mut Vec<u8>, acc: &mut Vec<u32>| {
        if buf.len() >= 3 {
            acc.extend(
                buf.windows(3)
                    .map(|w| ((w[0] as u32) << 16) | ((w[1] as u32) << 8) | w[2] as u32),
            );
            if acc.len() >= 262_144 {
                acc.sort_unstable();
                acc.dedup();
            }
            let keep = 2usize;
            let from = buf.len() - keep;
            buf.copy_within(from.., 0);
            buf.truncate(keep);
        }
    };

    for uchunk in input.utf8_chunks() {
        let mut s = uchunk.valid();
        while !s.is_empty() {
            let mut take = CHUNK.min(s.len());
            while take < s.len() && !s.is_char_boundary(take) {
                take += 1;
            }
            fold_bytes(&s.as_bytes()[..take], &mut folded_buf);
            if folded_buf.len() >= CHUNK {
                flush_buf(&mut folded_buf, &mut acc);
            }
            s = &s[take..];
        }
        if !uchunk.invalid().is_empty() {
            folded_buf.extend_from_slice(uchunk.invalid());
            if folded_buf.len() >= CHUNK {
                flush_buf(&mut folded_buf, &mut acc);
            }
        }
    }
    flush_buf(&mut folded_buf, &mut acc);
    acc.sort_unstable();
    acc.dedup();
    acc
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn index_grams_equals_folded_then_case() {
        let mut big = String::new();
        for i in 0..20_000 {
            big.push_str(&format!(
                "Line {i} PM_RESUME spin_lock Ünïcödé \u{212A}elvin\n"
            ));
        }
        let mut bytes = big.into_bytes();
        bytes.extend_from_slice(b"\xff\xfeAB\x80C");
        for input in [&b""[..], b"ab", b"aBc", b"Hello World", &bytes[..]] {
            let mut want = file_grams_bounded(input);
            case_grams(input, &mut want);
            assert_eq!(index_grams(input), want);
            assert_eq!(
                index_grams(input),
                want,
                "second call reuses the cleared bitmap"
            );
        }
    }

    #[test]
    fn case_grams_are_the_windows_with_a_capital() {
        for input in [
            &b""[..],
            b"A",
            b"AB",
            b"ABC",
            b"abc",
            b"xAy",
            b"PM_RESUME x",
            b"aaaaZ",
            b"Zaaaa",
            b"aZaZa\xffQ",
        ] {
            let mut got = Vec::new();
            case_grams(input, &mut got);
            let mut want: Vec<u32> = input
                .windows(3)
                .filter(|w| w.iter().any(u8::is_ascii_uppercase))
                .map(|w| CASE_KEY | ((w[0] as u32) << 16) | ((w[1] as u32) << 8) | w[2] as u32)
                .collect();
            want.sort_unstable();
            want.dedup();
            assert_eq!(got, want, "{input:?}");
        }
    }

    #[test]
    fn orbits_share_representative() {
        assert_eq!(fold_char('K'), fold_char('\u{212A}')); // Kelvin sign
        assert_eq!(fold_char('s'), fold_char('\u{017F}')); // long s
        assert_eq!(fold_char('É'), fold_char('é'));
        assert_eq!(fold_char('Σ'), fold_char('σ'));
        assert_eq!(fold_char('Σ'), fold_char('ς'));
        assert_eq!(fold_char('학'), '학');
    }

    #[test]
    fn bounded_grams_match_eager_across_chunk_boundaries() {
        let mut sample = String::new();
        for i in 0..4000 {
            sample.push_str(&format!(
                "Line {i:04}: \u{212A}elvin 한글_토큰_{i} Σigma_test!\n"
            ));
        }
        assert!(sample.len() > 150_000);
        let mut eager_folded = Vec::new();
        fold_bytes(sample.as_bytes(), &mut eager_folded);
        let mut expected: Vec<u32> = eager_folded
            .windows(3)
            .map(|w| ((w[0] as u32) << 16) | ((w[1] as u32) << 8) | w[2] as u32)
            .collect();
        expected.sort_unstable();
        expected.dedup();

        assert_eq!(file_grams_bounded(sample.as_bytes()), expected);
        assert_eq!(trigrams(&eager_folded), expected);
    }
}
