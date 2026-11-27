//! `rwall://add/theme/<id>` and `rwall://add/widget/<id>`.

use crate::catalog::{valid_id, Kind};

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Link {
    pub kind: Kind,
    pub id: String,
}

/// Read an add link. Accepts exactly `rwall://add/theme/<id>` or `rwall://add/widget/<id>`
/// (one optional trailing `/`, scheme/`add`/kind in any letter case, id `[a-z0-9-]{1,64}`).
/// Anything else is `None`: queries, fragments, extra parts, `%` escapes, spaces, long input.
/// The link never carries a URL: look the id up in the catalog.
pub fn parse_link(s: &str) -> Option<Link> {
    if s.len() > 128 {
        return None;
    }
    let (scheme, rest) = s.split_at_checked(8)?;
    if !scheme.eq_ignore_ascii_case("rwall://") {
        return None;
    }
    let rest = rest.strip_suffix('/').unwrap_or(rest);
    let mut parts = rest.split('/');
    let (add, kind, id) = (parts.next()?, parts.next()?, parts.next()?);
    if parts.next().is_some() || !add.eq_ignore_ascii_case("add") || !valid_id(id) {
        return None;
    }
    let kind = if kind.eq_ignore_ascii_case("theme") {
        Kind::Theme
    } else if kind.eq_ignore_ascii_case("widget") {
        Kind::Widget
    } else {
        return None;
    };
    Some(Link { kind, id: id.to_string() })
}
