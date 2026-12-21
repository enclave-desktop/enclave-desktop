/// Whether the application should quit after a window closed, given how many
/// windows remain open. The app quits once its last window is gone.
pub fn should_quit_after_close(remaining_windows: usize) -> bool {
    remaining_windows == 0
}

#[cfg(test)]
mod tests {
    use super::should_quit_after_close;

    #[test]
    fn quits_when_last_window_closes() {
        assert!(should_quit_after_close(0));
    }

    #[test]
    fn keeps_running_while_windows_remain() {
        assert!(!should_quit_after_close(1));
        assert!(!should_quit_after_close(3));
    }
}
