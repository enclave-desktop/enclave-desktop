/// Single definition of the application window title, shared by the binary's
/// window setup and the unit test below.
pub const APP_TITLE: &str = "Enclave Desktop";

#[cfg(test)]
mod tests {
    use super::APP_TITLE;

    #[test]
    fn app_title_is_exact_nonempty_string() {
        assert_eq!(APP_TITLE, "Enclave Desktop");
        assert!(!APP_TITLE.is_empty());
    }
}
