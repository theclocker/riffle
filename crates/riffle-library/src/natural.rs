//! Natural ("human") ordering of names: `page 2` sorts before `page 10`.

use std::cmp::Ordering;

/// Compares two names case-insensitively, treating runs of ASCII digits as
/// numbers. Ties fall back to a plain comparison so the order is total.
#[must_use]
pub fn compare(left: &str, right: &str) -> Ordering {
    let mut a = left.chars().peekable();
    let mut b = right.chars().peekable();
    loop {
        match (a.peek().copied(), b.peek().copied()) {
            (None, None) => return left.cmp(right),
            (None, Some(_)) => return Ordering::Less,
            (Some(_), None) => return Ordering::Greater,
            (Some(x), Some(y)) if x.is_ascii_digit() && y.is_ascii_digit() => {
                let ordering = compare_numbers(&take_digits(&mut a), &take_digits(&mut b));
                if ordering != Ordering::Equal {
                    return ordering;
                }
            }
            (Some(x), Some(y)) => {
                let ordering = x.to_lowercase().cmp(y.to_lowercase());
                if ordering != Ordering::Equal {
                    return ordering;
                }
                a.next();
                b.next();
            }
        }
    }
}

fn take_digits(chars: &mut std::iter::Peekable<std::str::Chars<'_>>) -> String {
    let mut digits = String::new();
    while let Some(digit) = chars.next_if(char::is_ascii_digit) {
        digits.push(digit);
    }
    digits
}

/// Compares digit strings by numeric value without parsing (no overflow).
fn compare_numbers(left: &str, right: &str) -> Ordering {
    let left = left.trim_start_matches('0');
    let right = right.trim_start_matches('0');
    left.len().cmp(&right.len()).then_with(|| left.cmp(right))
}

#[cfg(test)]
mod tests {
    use super::compare;
    use std::cmp::Ordering;

    #[test]
    fn numbers_sort_by_value() {
        let mut names = vec![
            "page 10",
            "page 2",
            "Page 1",
            "page 02b",
            "page 100000000000000000001",
        ];
        names.sort_by(|a, b| compare(a, b));
        assert_eq!(
            names,
            [
                "Page 1",
                "page 2",
                "page 02b",
                "page 10",
                "page 100000000000000000001"
            ]
        );
    }

    #[test]
    fn is_case_insensitive_but_total() {
        assert_eq!(compare("abc", "ABD"), Ordering::Less);
        assert_ne!(compare("abc", "ABC"), Ordering::Equal);
        assert_eq!(compare("same", "same"), Ordering::Equal);
    }
}
