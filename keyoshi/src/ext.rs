pub trait OrNone {
    fn or_none(self) -> String;
}

impl<T: std::fmt::Display> OrNone for Option<T> {
    fn or_none(self) -> String {
        match self {
            Some(v) => v.to_string(),
            None => "(none)".to_string(),
        }
    }
}
