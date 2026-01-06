use serde::Deserialize;

#[derive(Debug, Deserialize)]
pub struct UserString {
    pub first: String,
    pub last: String,
}

/// Without Cow: always owned => always allocates `String`s during deserialization.
pub fn parse_users_string(json: &str) -> Result<Vec<UserString>, serde_json::Error> {
    serde_json::from_str(json)
}

/// Without Cow: you typically return `String` every time, even when you could have borrowed.
pub fn strip_prefix_or_add_no_cow(s: &str) -> String {
    if let Some(rest) = s.strip_prefix("user:") {
        rest.to_string() // alloc even though it was just a slice
    } else {
        format!("user:{s}") // alloc
    }
}
