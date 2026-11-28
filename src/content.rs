use memmap2::Mmap;
use std::fs::File;
use std::io::Read;
use std::ops::Deref;
use std::path::Path;

const MMAP_MIN: u64 = 4 << 20;

pub enum Content {
    Owned(Vec<u8>),
    Mapped(Mmap),
}

impl Deref for Content {
    type Target = [u8];
    fn deref(&self) -> &[u8] {
        match self {
            Content::Owned(v) => v,
            Content::Mapped(m) => m,
        }
    }
}

/// Zero-copy slice over a thread-local reusable buffer, an mmap, or an owned `Vec<u8>`.
pub enum SliceContent<'a> {
    Borrowed(&'a [u8]),
    Mapped {
        map: Mmap,
        start: usize,
        end: usize,
    },
    Owned {
        buf: Vec<u8>,
        start: usize,
        end: usize,
    },
}

impl<'a> SliceContent<'a> {
    pub fn from_owned(buf: Vec<u8>) -> Self {
        let end = buf.len();
        SliceContent::Owned { buf, start: 0, end }
    }

    pub fn from_content(c: Content) -> Self {
        match c {
            Content::Owned(buf) => Self::from_owned(buf),
            Content::Mapped(map) => {
                let end = map.len();
                SliceContent::Mapped { map, start: 0, end }
            }
        }
    }

    pub fn slice_head(self, n: usize) -> Self {
        match self {
            SliceContent::Borrowed(s) => SliceContent::Borrowed(&s[..s.len().min(n)]),
            SliceContent::Mapped { map, start, end } => SliceContent::Mapped {
                map,
                start,
                end: end.min(start.saturating_add(n)),
            },
            SliceContent::Owned { buf, start, end } => SliceContent::Owned {
                buf,
                start,
                end: end.min(start.saturating_add(n)),
            },
        }
    }

    pub fn strip_prefix_bytes(self, n: usize) -> Self {
        match self {
            SliceContent::Borrowed(s) => SliceContent::Borrowed(&s[n.min(s.len())..]),
            SliceContent::Mapped { map, start, end } => SliceContent::Mapped {
                map,
                start: (start + n).min(end),
                end,
            },
            SliceContent::Owned { buf, start, end } => SliceContent::Owned {
                buf,
                start: (start + n).min(end),
                end,
            },
        }
    }
}

impl Deref for SliceContent<'_> {
    type Target = [u8];
    fn deref(&self) -> &[u8] {
        match self {
            SliceContent::Borrowed(s) => s,
            SliceContent::Mapped { map, start, end } => &map[*start..*end],
            SliceContent::Owned { buf, start, end } => &buf[*start..*end],
        }
    }
}

/// Read `path` into a caller-owned reusable buffer (or mmap when >= 4 MiB),
/// avoiding per-file heap allocation and the extra EOF `read()` syscall on regular files.
pub fn read_into<'a>(path: &Path, buf: &'a mut Vec<u8>) -> std::io::Result<SliceContent<'a>> {
    let mut f = File::open(path)?;
    let meta = f.metadata()?;
    let len = meta.len();
    if len >= MMAP_MIN {
        // SAFETY: read-only mapping; a concurrent truncation can SIGBUS, same
        // trade-off ripgrep makes for large files.
        let map = unsafe { Mmap::map(&f)? };
        let end = map.len();
        return Ok(SliceContent::Mapped { map, start: 0, end });
    }
    buf.clear();
    if meta.is_file() && len > 0 {
        buf.reserve(len as usize + 1);
    }
    f.read_to_end(buf)?;
    Ok(SliceContent::Borrowed(buf.as_slice()))
}

pub fn read(path: &Path) -> std::io::Result<Content> {
    let mut f = File::open(path)?;
    let len = f.metadata()?.len();
    if len >= MMAP_MIN {
        // SAFETY: read-only mapping; a concurrent truncation can SIGBUS, same
        // trade-off ripgrep makes for large files.
        let m = unsafe { Mmap::map(&f)? };
        Ok(Content::Mapped(m))
    } else {
        let mut v = Vec::with_capacity(len as usize + 1);
        f.read_to_end(&mut v)?;
        Ok(Content::Owned(v))
    }
}

/// Same heuristic family as grep/ripgrep: a NUL byte in the first 8 KiB means binary.
pub fn is_binary(b: &[u8]) -> bool {
    memchr::memchr(0, &b[..b.len().min(8192)]).is_some()
}

/// Load searchable UTF-8/text bytes for `path`, routing container/document
/// formats through `adapters` and returning `Ok(None)` for binary/unreadable
/// containers. Regular files keep the zero-overhead fast path.
pub fn load_searchable(path: &Path, ocr: bool) -> std::io::Result<Option<Content>> {
    if crate::adapters::is_adapted_path(path, ocr) {
        return Ok(crate::adapters::extract(path, ocr)?.map(Content::Owned));
    }
    let c = read(path)?;
    if is_binary(&c) {
        Ok(None)
    } else {
        Ok(Some(c))
    }
}
