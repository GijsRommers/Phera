//! The status line and headers of the response being built.
//!
//! `header('Content-Type: application/json')` replaces the default MIME type.

use phera_extension_api::RequestState;

/// What `header()` and `http_response_code()` have decided so far.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ResponseHead {
    pub status: u16,
    /// Whether the script decided the status, rather than the default.
    status_set: bool,
    /// In the order they were set. Names keep the spelling the script used;
    /// they are compared without regard to case.
    pub headers: Vec<(String, Vec<u8>)>,
    /// Only spellings that cannot be rebuilt as `name: value`. Indexed like
    /// `headers`, with empty entries for canonical lines and no storage for an all-canonical head.
    original_lines: Vec<Vec<u8>>,
}

impl Default for ResponseHead {
    fn default() -> Self {
        ResponseHead {
            status: 200,
            status_set: false,
            headers: Vec::new(),
            original_lines: Vec::new(),
        }
    }
}

impl ResponseHead {
    /// The web SAPI adds its default content type immediately before the header callback.
    pub fn prepare(state: &mut RequestState) {
        let head = state.get_or_default::<Self>();
        if head.header("Content-Type").is_none() {
            head.apply(b"Content-type: text/html; charset=UTF-8", false);
        }
    }

    /// PHP replaces the default status for a hidden fatal error.
    pub fn set_error_status(state: &mut RequestState) {
        let head = state.get_or_default::<Self>();
        if head.status == 200 {
            head.status = 500;
        }
    }

    pub(crate) fn set_status(&mut self, status: u16) {
        self.status = status;
        self.status_set = true;
    }

    /// The status, or none when the script has not decided one.
    pub(crate) fn chosen_status(&self) -> Option<u16> {
        self.status_set.then_some(self.status)
    }

    /// Applies one `header()` line.
    ///
    /// Two forms are special in PHP. `HTTP/1.1 404 Not Found` sets the status
    /// instead of adding a header. `Location: ...` also turns the status into
    /// a redirect, unless the script already chose a 3xx status or 201.
    pub(crate) fn apply(&mut self, line: &[u8], replace: bool) {
        if let Some(status) = status_line(line) {
            self.set_status(status);
            return;
        }
        let Some(colon) = line.iter().position(|&byte| byte == b':') else {
            return;
        };
        let (name, rest) = line.split_at(colon);
        let name = String::from_utf8_lossy(name).trim().to_string();
        let value = rest[1..].trim_ascii();
        if name.is_empty() {
            return;
        }

        let already_redirecting = self.status == 201 || (300..400).contains(&self.status);
        if name.eq_ignore_ascii_case("location") && !already_redirecting {
            self.set_status(302);
        }
        if replace {
            self.remove(&name);
        }
        // A trimmed or lossy name and unusual whitespace must round-trip
        // byte-for-byte through headers_list(), even after replacements.
        if name.as_bytes() != &line[..colon]
            || !rest.starts_with(b": ")
            || rest.len() != 2 + value.len()
        {
            self.original_lines
                .resize_with(self.headers.len(), Vec::new);
            self.original_lines.push(line.to_vec());
        }
        self.headers.push((name, value.to_vec()));
    }

    pub(crate) fn retain(&mut self, keep: impl Fn(&(String, Vec<u8>)) -> bool) {
        if !self.original_lines.is_empty() {
            let mut headers = self.headers.iter();
            self.original_lines
                .retain(|_| headers.next().is_some_and(&keep));
        }
        self.headers.retain(keep);
    }

    pub(crate) fn remove(&mut self, name: &str) {
        self.retain(|(existing, _)| !existing.eq_ignore_ascii_case(name));
    }

    pub(crate) fn append_cookie(&mut self, value: Vec<u8>) {
        self.headers.push(("Set-Cookie".into(), value));
    }

    pub(crate) fn clear(&mut self) {
        self.headers.clear();
        self.original_lines.clear();
    }

    pub(crate) fn lines(&self) -> impl ExactSizeIterator<Item = Vec<u8>> + '_ {
        self.headers
            .iter()
            .enumerate()
            .map(
                |(index, (name, value))| match self.original_lines.get(index) {
                    Some(line) if !line.is_empty() => line.clone(),
                    _ => [name.as_bytes(), b": ", value].concat(),
                },
            )
    }

    /// Set the coding applied by PHP's output handler.
    pub fn set_content_coding(&mut self, coding: &str) {
        self.apply(format!("Content-Encoding: {coding}").as_bytes(), true);
        self.apply(b"Vary: Accept-Encoding", false);
    }

    /// The value of a header, if the script set it.
    pub fn header(&self, name: &str) -> Option<&[u8]> {
        self.headers
            .iter()
            .find(|(existing, _)| existing.eq_ignore_ascii_case(name))
            .map(|(_, value)| value.as_slice())
    }
}

/// The status in a line such as `HTTP/1.1 404 Not Found`.
fn status_line(line: &[u8]) -> Option<u16> {
    let rest = line
        .get(..5)
        .filter(|prefix| prefix.eq_ignore_ascii_case(b"HTTP/"))
        .and_then(|_| line.get(5..))?;
    let code = rest.split(|&byte| byte == b' ').nth(1)?;
    let status: u16 = std::str::from_utf8(code).ok()?.parse().ok()?;
    (100..=599).contains(&status).then_some(status)
}

#[cfg(test)]
mod tests {
    use super::ResponseHead;

    #[test]
    fn header_list_rebuilds_only_canonical_lines() {
        let mut head = ResponseHead::default();
        head.apply(b"X-A: one", true);
        head.append_cookie(b"a=b".to_vec());
        head.apply(b"X-B: two: \xff", true);
        assert!(head.original_lines.is_empty());
        assert_eq!(
            head.lines().collect::<Vec<_>>(),
            [
                b"X-A: one".as_slice(),
                b"Set-Cookie: a=b",
                b"X-B: two: \xff"
            ]
        );

        head.apply(b"X-A:\tthree", false);
        head.apply(b"X-C:", false);
        head.apply(b"X-D:  four", false);
        head.apply(b"X-\xff: five", false);
        head.apply(b"x-a: six", true);
        head.remove("set-cookie");
        assert_eq!(
            head.lines().collect::<Vec<_>>(),
            [
                b"X-B: two: \xff".as_slice(),
                b"X-C:",
                b"X-D:  four",
                b"X-\xff: five",
                b"x-a: six"
            ]
        );
        head.clear();
        head.apply(b"X-C: seven", true);
        assert_eq!(head.lines().next().unwrap(), b"X-C: seven");
    }
}
