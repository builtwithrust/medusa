fn main() {}

#[cfg(test)]
mod tests {
    #[test]
    fn the_tool_builds() {
        assert_eq!(env!("CARGO_PKG_NAME"), "medusa-probe");
    }
}
