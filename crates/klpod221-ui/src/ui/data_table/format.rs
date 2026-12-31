// Copyright (C) 2026 Bùi Thanh Xuân (klpod221)
// SPDX-License-Identifier: MIT

use std::cmp::Ordering;

/// Optional key badge shown in a [`DataColumn`] header.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ColumnKeyKind {
    Primary,
    Foreign,
}

/// Column definition for [`super::DataTable`].
#[derive(Debug, Clone)]
pub struct DataColumn {
    pub id: String,
    pub label: String,
    pub type_label: Option<String>,
    pub key_kind: Option<ColumnKeyKind>,
    pub width: f32,
    pub min_width: f32,
    pub align_right: bool,
    pub sortable: bool,
    pub editable: bool,
    pub visible: bool,
}

impl DataColumn {
    pub fn new(id: impl Into<String>, label: impl Into<String>) -> Self {
        Self {
            id: id.into(),
            label: label.into(),
            type_label: None,
            key_kind: None,
            width: 150.0,
            min_width: 64.0,
            align_right: false,
            sortable: true,
            editable: true,
            visible: true,
        }
    }

    pub fn type_label(mut self, type_label: impl Into<String>) -> Self {
        let t = type_label.into();
        self.type_label = if t.trim().is_empty() { None } else { Some(t) };
        self
    }

    pub fn key_kind(mut self, key_kind: ColumnKeyKind) -> Self {
        self.key_kind = Some(key_kind);
        self
    }

    pub fn width(mut self, width: f32) -> Self {
        self.width = width.max(self.min_width);
        self
    }

    pub fn min_width(mut self, min_width: f32) -> Self {
        self.min_width = min_width.max(40.0);
        self.width = self.width.max(self.min_width);
        self
    }

    pub fn align_right(mut self) -> Self {
        self.align_right = true;
        self
    }

    pub fn sortable(mut self, sortable: bool) -> Self {
        self.sortable = sortable;
        self
    }

    pub fn editable(mut self, editable: bool) -> Self {
        self.editable = editable;
        self
    }
}

/// Cell value stored in [`super::DataTable`].
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum DataCell {
    Text(String),
    Null,
}

impl DataCell {
    pub fn as_tsv_str(&self) -> &str {
        match self {
            Self::Text(s) => s.as_str(),
            Self::Null => "",
        }
    }

    pub fn display_str(&self) -> &str {
        match self {
            Self::Text(s) => s.as_str(),
            Self::Null => "NULL",
        }
    }
}

impl From<String> for DataCell {
    fn from(s: String) -> Self {
        Self::Text(s)
    }
}

impl From<&str> for DataCell {
    fn from(s: &str) -> Self {
        Self::Text(s.to_string())
    }
}

impl From<Option<String>> for DataCell {
    fn from(opt: Option<String>) -> Self {
        match opt {
            Some(s) => Self::Text(s),
            None => Self::Null,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SortDirection {
    Asc,
    Desc,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct SortState {
    pub column: usize,
    pub direction: SortDirection,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CellEdit {
    pub row: usize,
    pub col: usize,
    pub old_value: DataCell,
    pub new_value: DataCell,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DataSourceMode {
    /// Table filters, sorts, and paginates `rows` in memory.
    Local,
    /// Caller supplies only the current page's rows; filter/sort/page changes emit `DataTableAction::QueryChanged`.
    Lazy,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TableQuery {
    pub filter: String,
    pub sort: Option<SortState>,
    pub page: usize,
    pub page_size: usize,
}

/// Compares two cells for sorting (`NULL` always sorts last; numeric when both parse as `f64`).
pub fn compare_cells(a: &DataCell, b: &DataCell, dir: SortDirection) -> Ordering {
    match (a, b) {
        (DataCell::Null, DataCell::Null) => Ordering::Equal,
        (DataCell::Null, _) => Ordering::Greater,
        (_, DataCell::Null) => Ordering::Less,
        (DataCell::Text(sa), DataCell::Text(sb)) => {
            let ord = match (sa.trim().parse::<f64>(), sb.trim().parse::<f64>()) {
                (Ok(na), Ok(nb)) if na.is_finite() && nb.is_finite() => {
                    na.partial_cmp(&nb).unwrap_or(Ordering::Equal)
                }
                _ => sa.to_ascii_lowercase().cmp(&sb.to_ascii_lowercase()),
            };
            match dir {
                SortDirection::Asc => ord,
                SortDirection::Desc => ord.reverse(),
            }
        }
    }
}

/// Case-insensitive substring match across all cells of a row.
pub fn row_matches_filter(row: &[DataCell], query_lower: &str) -> bool {
    if query_lower.is_empty() {
        return true;
    }
    row.iter()
        .any(|cell| cell.display_str().to_ascii_lowercase().contains(query_lower))
}

fn json_escape(s: &str) -> String {
    let mut out = String::with_capacity(s.len() + 2);
    out.push('"');
    for ch in s.chars() {
        match ch {
            '"' => out.push_str("\\\""),
            '\\' => out.push_str("\\\\"),
            '\n' => out.push_str("\\n"),
            '\r' => out.push_str("\\r"),
            '\t' => out.push_str("\\t"),
            c if (c as u32) < 0x20 => out.push_str(&format!("\\u{:04x}", c as u32)),
            c => out.push(c),
        }
    }
    out.push('"');
    out
}

fn csv_escape(s: &str) -> String {
    if s.contains([',', '"', '\n', '\r']) {
        format!("\"{}\"", s.replace('"', "\"\""))
    } else {
        s.to_string()
    }
}

/// Formats a row as tab-separated values.
pub fn format_row_tsv(row: &[DataCell]) -> String {
    row.iter()
        .map(DataCell::as_tsv_str)
        .collect::<Vec<_>>()
        .join("\t")
}

/// Formats a row as RFC 4180 CSV.
pub fn format_row_csv(row: &[DataCell]) -> String {
    row.iter()
        .map(|cell| csv_escape(cell.as_tsv_str()))
        .collect::<Vec<_>>()
        .join(",")
}

/// Formats a row as a pretty-printed JSON object keyed by column labels.
pub fn format_row_json(columns: &[DataColumn], row: &[DataCell]) -> String {
    let mut out = String::from("{\n");
    for (idx, col) in columns.iter().enumerate() {
        let val = match row.get(idx) {
            Some(DataCell::Text(s)) => json_escape(s),
            Some(DataCell::Null) | None => "null".to_string(),
        };
        out.push_str("  ");
        out.push_str(&json_escape(&col.label));
        out.push_str(": ");
        out.push_str(&val);
        if idx + 1 < columns.len() {
            out.push(',');
        }
        out.push('\n');
    }
    out.push('}');
    out
}

/// Formats a row as a SQL `INSERT INTO ... VALUES (...);` statement.
pub fn format_row_sql_insert(table_name: &str, columns: &[DataColumn], row: &[DataCell]) -> String {
    let tbl = table_name.replace('"', "\"\"");
    let cols = columns
        .iter()
        .map(|c| format!("\"{}\"", c.label.replace('"', "\"\"")))
        .collect::<Vec<_>>()
        .join(", ");
    let vals = (0..columns.len())
        .map(|idx| match row.get(idx) {
            Some(DataCell::Text(s)) => format!("'{}'", s.replace('\'', "''")),
            Some(DataCell::Null) | None => "NULL".to_string(),
        })
        .collect::<Vec<_>>()
        .join(", ");
    format!("INSERT INTO \"{tbl}\" ({cols}) VALUES ({vals});")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn compares_numeric_string_and_null_last() {
        assert_eq!(
            compare_cells(&DataCell::from("2"), &DataCell::from("10"), SortDirection::Asc),
            Ordering::Less
        );
        assert_eq!(
            compare_cells(
                &DataCell::from("2"),
                &DataCell::from("10"),
                SortDirection::Desc
            ),
            Ordering::Greater
        );
        assert_eq!(
            compare_cells(
                &DataCell::from("beta"),
                &DataCell::from("Alpha"),
                SortDirection::Asc
            ),
            Ordering::Greater
        );
        assert_eq!(
            compare_cells(&DataCell::Null, &DataCell::from("1"), SortDirection::Asc),
            Ordering::Greater
        );
        assert_eq!(
            compare_cells(&DataCell::Null, &DataCell::from("1"), SortDirection::Desc),
            Ordering::Greater
        );
    }

    #[test]
    fn filters_rows_case_insensitively() {
        let row = vec![DataCell::from("Alice"), DataCell::Null];
        assert!(row_matches_filter(&row, ""));
        assert!(row_matches_filter(&row, "lic"));
        assert!(row_matches_filter(&row, "null"));
        assert!(!row_matches_filter(&row, "bob"));
    }

    #[test]
    fn formats_tsv_csv_json_and_sql_insert() {
        let cols = vec![
            DataColumn::new("id", "id"),
            DataColumn::new("name", "name"),
            DataColumn::new("note", "note"),
        ];
        let row = vec![
            DataCell::from("42"),
            DataCell::from("O'Brien, \"A\""),
            DataCell::Null,
        ];
        assert_eq!(format_row_tsv(&row), "42\tO'Brien, \"A\"\t");
        assert_eq!(format_row_csv(&row), "42,\"O'Brien, \"\"A\"\"\",");
        assert_eq!(
            format_row_json(&cols, &row),
            "{\n  \"id\": \"42\",\n  \"name\": \"O'Brien, \\\"A\\\"\",\n  \"note\": null\n}"
        );
        assert_eq!(
            format_row_sql_insert("users", &cols, &row),
            "INSERT INTO \"users\" (\"id\", \"name\", \"note\") VALUES ('42', 'O''Brien, \"A\"', NULL);"
        );
    }
}
