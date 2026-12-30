fn main() {}

#[cfg(test)]
mod tests {
    #[test]
    fn the_program_builds() {
        assert_eq!(env!("CARGO_PKG_NAME"), "medusa-app");
    }
}
