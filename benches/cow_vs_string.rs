use std::borrow::Cow;

use criterion::{black_box, criterion_group, criterion_main, BatchSize, Criterion};

use cow_demo::{cow_api, normalize, string_api};

fn make_users_json(count: usize) -> String {
    // “Simple” JSON (no escapes) -> higher chance for borrowing
    // Note: serde_json may still allocate in some cases; it's still useful to compare the overall trend.
    let mut s = String::from("[");
    for i in 0..count {
        if i > 0 {
            s.push(',');
        }
        s.push_str(&format!(r#"{{"first":"User{0}","last":"Last{0}"}}"#, i));
    }
    s.push(']');
    s
}

fn bench_deserialize(c: &mut Criterion) {
    let json = make_users_json(10_000);

    c.bench_function("deserialize_users_cow_10k", |b| {
        b.iter(|| {
            let users = cow_api::parse_users_cow(black_box(&json)).unwrap();
            black_box(users.len());
        })
    });

    c.bench_function("deserialize_users_string_10k", |b| {
        b.iter(|| {
            let users = string_api::parse_users_string(black_box(&json)).unwrap();
            black_box(users.len());
        })
    });

    // Extra: Cow + convert to owned at the end (simulates “read borrowed, and only if I need to persist, then clone”)
    c.bench_function("deserialize_users_cow_then_into_owned_10k", |b| {
        b.iter(|| {
            let users = cow_api::parse_users_cow(black_box(&json)).unwrap();
            let owned: Vec<_> = users.into_iter().map(|u| u.into_owned()).collect();
            black_box(owned.len());
        })
    });
}

fn bench_normalize(c: &mut Criterion) {
    let clean = "alice";
    let dirty = " Alice ";
    let trim_only = " alice ";

    c.bench_function("normalize_with_cow_clean", |b| {
        b.iter(|| {
            let out = normalize::normalize_username_with_cow(Cow::Borrowed(black_box(clean)));
            black_box(out);
        })
    });

    c.bench_function("normalize_no_cow_clean", |b| {
        b.iter(|| {
            let out = normalize::normalize_username_no_cow(black_box(clean));
            black_box(out);
        })
    });

    c.bench_function("normalize_with_cow_dirty", |b| {
        b.iter(|| {
            let out = normalize::normalize_username_with_cow(Cow::Borrowed(black_box(dirty)));
            black_box(out);
        })
    });

    c.bench_function("normalize_no_cow_dirty", |b| {
        b.iter(|| {
            let out = normalize::normalize_username_no_cow(black_box(dirty));
            black_box(out);
        })
    });

    c.bench_function("normalize_with_cow_trim_only", |b| {
        b.iter(|| {
            let out = normalize::normalize_username_with_cow(Cow::Borrowed(black_box(trim_only)));
            black_box(out);
        })
    });

    c.bench_function("normalize_no_cow_trim_only", |b| {
        b.iter(|| {
            let out = normalize::normalize_username_no_cow(black_box(trim_only));
            black_box(out);
        })
    });
}

fn bench_return_borrowed_or_owned(c: &mut Criterion) {
    let prefixed = "user:alice";
    let not_prefixed = "bob";

    c.bench_function("strip_prefix_or_add_cow_prefixed", |b| {
        b.iter(|| {
            let out = cow_api::strip_prefix_or_add(black_box(prefixed));
            black_box(out);
        })
    });

    c.bench_function("strip_prefix_or_add_no_cow_prefixed", |b| {
        b.iter(|| {
            let out = string_api::strip_prefix_or_add_no_cow(black_box(prefixed));
            black_box(out);
        })
    });

    c.bench_function("strip_prefix_or_add_cow_not_prefixed", |b| {
        b.iter(|| {
            let out = cow_api::strip_prefix_or_add(black_box(not_prefixed));
            black_box(out);
        })
    });

    c.bench_function("strip_prefix_or_add_no_cow_not_prefixed", |b| {
        b.iter(|| {
            let out = string_api::strip_prefix_or_add_no_cow(black_box(not_prefixed));
            black_box(out);
        })
    });
}

criterion_group!(benches, bench_deserialize, bench_normalize, bench_return_borrowed_or_owned);
criterion_main!(benches);

