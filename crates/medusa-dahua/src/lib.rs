//! Talks to a Dahua NVR. Read-only.

mod digest;

pub use digest::{authorization, parse_challenge, Challenge};

#[cfg(test)]
mod tests {
    #[test]
    fn the_crate_builds() {
        assert_eq!(env!("CARGO_PKG_NAME"), "medusa-dahua");
    }
}
