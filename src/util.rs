pub fn u8str(input: &[u8]) -> &str {
    std::str::from_utf8(input).unwrap()
}
