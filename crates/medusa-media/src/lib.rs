//! Shared types for pictures, recordings and errors.

/// Milliseconds on the recorder's own clock: its wall time read as if it were UTC, since 1970-01-01.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct RecMs(pub i64);

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Codec {
    H264,
    H265,
}

/// One picture as the camera encoded it (Annex B). `pts_ms` is `RecMs` for a recording,
/// and milliseconds since the stream opened for live video.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Frame {
    pub pts_ms: i64,
    pub key: bool,
    pub codec: Codec,
    pub data: Vec<u8>,
}

/// A stretch of recording. `end` is not included.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Span {
    pub start: RecMs,
    pub end: RecMs,
    pub event: bool,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum SourceError {
    Unreachable,
    Refused,
    Locked,
    Denied,
    NotFound,
    Stalled,
    Protocol(String),
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_span_does_not_include_its_end() {
        let span = Span {
            start: RecMs(1_000),
            end: RecMs(2_000),
            event: false,
        };
        assert!(span.start.0 <= 1_999 && 1_999 < span.end.0);
        assert!(!(span.start.0 <= 2_000 && 2_000 < span.end.0));
    }
}
