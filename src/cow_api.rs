use serde::Deserialize;
use std::borrow::Cow;

#[derive(Debug, Deserialize)]
pub struct UserCow<'a> {
    #[serde(borrow)]
    pub first: Cow<'a, str>,
    #[serde(borrow)]
    pub last: Cow<'a, str>,
}

impl<'a> UserCow<'a> {
    /// Converts this `UserCow` into a 100% owned version.
    /// If the fields were borrowed, they are cloned here.
    pub fn into_owned(self) -> UserOwned {
        UserOwned {
            first: self.first.into_owned(),
            last: self.last.into_owned(),
        }
    }
}

#[derive(Debug)]
pub struct UserOwned {
    pub first: String,
    pub last: String,
}

/// Deserializes a list of users using `Cow`.
/// Can avoid allocations if the JSON allows borrowing from the input buffer.
pub fn parse_users_cow<'a>(json: &'a str) -> Result<Vec<UserCow<'a>>, serde_json::Error> {
    serde_json::from_str(json)
}

/// Classic example: a function that sometimes returns a borrowed slice
/// and sometimes needs to allocate/build a `String`.
pub fn strip_prefix_or_add<'a>(s: &'a str) -> Cow<'a, str> {
    if let Some(rest) = s.strip_prefix("user:") {
        Cow::Borrowed(rest)
    } else {
        Cow::Owned(format!("user:{s}"))
    }
}

