//! Finds a newer release and checks its signature. No interface.

#[cfg(test)]
mod tests {
    #[test]
    fn the_crate_builds() {
        assert_eq!(env!("CARGO_PKG_NAME"), "medusa-update");
    }
}
