use std::borrow::Cow;

use cow_demo::{normalize, string_api, cow_api::strip_prefix_or_add};

fn main() {
    let clean = "alice";
    let dirty = " Alice ";

    let a = normalize::normalize_username_with_cow(Cow::Borrowed(clean));
    let b = normalize::normalize_username_with_cow(Cow::Borrowed(dirty));

    println!("Cow clean  -> '{a}' (borrowed? {})", matches!(a, Cow::Borrowed(_)));
    println!("Cow dirty  -> '{b}' (owned?    {})", matches!(b, Cow::Owned(_)));

    let s1 = "user:alice";
    let s2 = "bob";

    let r1 = strip_prefix_or_add(s1);
    let r2 = strip_prefix_or_add(s2);

    println!("Cow strip '{s1}' -> '{r1}'");
    println!("Cow add  '{s2}' -> '{r2}'");

    println!(
        "NoCow strip '{s1}' -> '{}'",
        string_api::strip_prefix_or_add_no_cow(s1)
    );
    println!(
        "NoCow add  '{s2}' -> '{}'",
        string_api::strip_prefix_or_add_no_cow(s2)
    );
}
