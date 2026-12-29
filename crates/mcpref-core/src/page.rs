//! Pages of a list.

use rmcp::ErrorData;

/// One page of a list, and where the next one starts.
#[derive(Debug, Clone, PartialEq, Eq)]
#[non_exhaustive]
pub struct Page<T> {
    /// The items on this page.
    pub items: Vec<T>,
    /// The cursor of the next page, or `None` on the last one.
    pub next: Option<String>,
}

/// Cuts one page out of a list that does not change while the server runs.
///
/// A cursor that this function did not make is refused with `-32602`.
pub fn page<T>(items: Vec<T>, cursor: Option<&str>, size: usize) -> Result<Page<T>, ErrorData> {
    let size = size.max(1);
    let start = match cursor {
        None => 0,
        Some(cursor) => cursor
            .parse::<usize>()
            .ok()
            .filter(|start| *start > 0 && *start < items.len() && start.is_multiple_of(size))
            .filter(|start| start.to_string() == cursor)
            .ok_or_else(|| {
                ErrorData::invalid_params("unknown cursor; start again without one", None)
            })?,
    };
    let end = start.saturating_add(size);
    let next = (end < items.len()).then(|| end.to_string());
    Ok(Page {
        items: items.into_iter().skip(start).take(size).collect(),
        next,
    })
}
