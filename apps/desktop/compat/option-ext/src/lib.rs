//! The Option comparison used by the desktop's pinned `dirs-sys` dependency.
#![forbid(unsafe_code)]

/// Compare an optional value with a borrowed candidate.
pub trait OptionExt<T> {
    /// Return true when this option holds a value equal to `candidate`.
    fn contains<U: ?Sized>(&self, candidate: &U) -> bool
    where
        T: PartialEq<U>;
}

impl<T> OptionExt<T> for Option<T> {
    fn contains<U: ?Sized>(&self, candidate: &U) -> bool
    where
        T: PartialEq<U>,
    {
        self.as_ref().is_some_and(|value| value == candidate)
    }
}

#[cfg(test)]
mod tests {
    use super::OptionExt;

    #[test]
    fn xdg_keys_can_select_one_directory_or_leave_the_filter_open() {
        assert!(Some("DOCUMENTS").contains(&"DOCUMENTS"));
        assert!(!Some("DOCUMENTS").contains(&"DESKTOP"));
        assert!(!None::<&str>.contains(&"DOCUMENTS"));
    }
}
