use std::fmt;
use std::rc::Rc;

/// A PHP string: an arbitrary byte string (need not be UTF-8), cheap to clone
/// and copy-on-write, with amortised O(1) append for `.=`.
#[derive(Default, Clone)]
pub struct PhpString(Rc<Vec<u8>>);

const _: () = assert!(std::mem::size_of::<PhpString>() == 8);

impl PhpString {
    pub fn new() -> Self {
        PhpString(Rc::new(Vec::new()))
    }

    /// Appends bytes, cloning the backing buffer only when shared.
    pub fn push_bytes(&mut self, bytes: &[u8]) {
        Rc::make_mut(&mut self.0).extend_from_slice(bytes);
    }

    /// Appends what `write` writes (about `extra` bytes) for a
    /// concatenation that keeps its result in place, `$text = $text . $more`
    /// as string interpolation compiles: into the buffer itself when this
    /// handle owns it, otherwise into a copy with room to grow, so that the
    /// appends after it need no new buffer.
    pub fn append_growing(&mut self, extra: usize, write: impl FnOnce(&mut Vec<u8>)) {
        if let Some(buffer) = Rc::get_mut(&mut self.0) {
            write(buffer);
            return;
        }
        let mut buffer = Vec::with_capacity(self.0.len().saturating_add(extra).saturating_mul(2));
        buffer.extend_from_slice(&self.0);
        write(&mut buffer);
        self.0 = Rc::new(buffer);
    }

    /// Borrows mutable bytes only when this PHP string owns its buffer.
    /// A secure erase can preserve the bytes visible to other PHP values.
    pub fn as_unique_bytes_mut(&mut self) -> Option<&mut [u8]> {
        Rc::get_mut(&mut self.0).map(Vec::as_mut_slice)
    }

    /// Mutate the bytes, preserving other PHP values that share this buffer.
    pub fn make_mut_bytes(&mut self) -> &mut [u8] {
        Rc::make_mut(&mut self.0).as_mut_slice()
    }

    /// The bytes as an owned buffer: moved out when this is the only
    /// handle on them, copied otherwise.
    pub fn into_bytes(self) -> Vec<u8> {
        Rc::try_unwrap(self.0).unwrap_or_else(|shared| shared.as_ref().clone())
    }

    #[inline(always)]
    pub fn as_bytes(&self) -> &[u8] {
        &self.0
    }

    #[inline(always)]
    pub fn len(&self) -> usize {
        self.0.len()
    }

    /// Number of values sharing the backing storage, for `debug_zval_dump()`.
    pub fn storage_owners(&self) -> usize {
        Rc::strong_count(&self.0)
    }

    #[inline]
    pub fn is_empty(&self) -> bool {
        self.0.is_empty()
    }

    pub fn to_string_lossy(&self) -> String {
        String::from_utf8_lossy(&self.0).into_owned()
    }
}

impl From<&str> for PhpString {
    fn from(s: &str) -> Self {
        PhpString(Rc::new(s.as_bytes().to_vec()))
    }
}

impl From<String> for PhpString {
    fn from(s: String) -> Self {
        PhpString(Rc::new(s.into_bytes()))
    }
}

impl From<Vec<u8>> for PhpString {
    fn from(b: Vec<u8>) -> Self {
        PhpString(Rc::new(b))
    }
}

impl From<&[u8]> for PhpString {
    fn from(b: &[u8]) -> Self {
        PhpString(Rc::new(b.to_vec()))
    }
}

impl PartialEq for PhpString {
    #[inline]
    fn eq(&self, other: &Self) -> bool {
        Rc::ptr_eq(&self.0, &other.0) || self.0 == other.0
    }
}

impl Eq for PhpString {}

impl Ord for PhpString {
    fn cmp(&self, other: &Self) -> std::cmp::Ordering {
        self.0.cmp(&other.0)
    }
}

impl PartialOrd for PhpString {
    fn partial_cmp(&self, other: &Self) -> Option<std::cmp::Ordering> {
        Some(self.cmp(other))
    }
}

impl std::hash::Hash for PhpString {
    fn hash<H: std::hash::Hasher>(&self, state: &mut H) {
        self.0.hash(state);
    }
}

impl std::ops::Deref for PhpString {
    type Target = [u8];
    #[inline(always)]
    fn deref(&self) -> &[u8] {
        &self.0
    }
}

impl fmt::Debug for PhpString {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{:?}", self.to_string_lossy())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn copy_on_write() {
        let a = PhpString::from("hello");
        let mut b = a.clone();
        b.push_bytes(b" world");
        assert_eq!(&*a, b"hello");
        assert_eq!(&*b, b"hello world");
    }

    #[test]
    fn append_amortised() {
        let mut s = PhpString::new();
        for i in 0..10_000u32 {
            s.push_bytes(i.to_string().as_bytes());
        }
        assert_eq!(s.len(), 38890);
    }
}
