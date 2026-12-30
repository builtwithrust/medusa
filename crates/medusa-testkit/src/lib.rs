//! A fake NVR and made-up video, for tests only.

#[cfg(test)]
mod tests {
    #[test]
    fn the_crate_builds() {
        assert_eq!(env!("CARGO_PKG_NAME"), "medusa-testkit");
    }
}
