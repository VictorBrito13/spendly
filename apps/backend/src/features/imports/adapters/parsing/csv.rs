use std::io::Cursor;

use crate::features::imports::application::ports::CsvParser;
use crate::features::imports::domain::{
    CellGrid, CellRow, DatasetKind, ImportError, MAX_COLUMNS, MAX_DATA_ROWS, MAX_UPLOAD_BYTES,
};

use super::mapping_deterministic::score_headers;

pub struct CsvGridParser;

impl CsvParser for CsvGridParser {
    fn parse(&self, bytes: &[u8], dataset: DatasetKind) -> Result<CellGrid, ImportError> {
        parse_csv(bytes, dataset)
    }
}

pub fn parse_csv(bytes: &[u8], dataset: DatasetKind) -> Result<CellGrid, ImportError> {
    if bytes.len() > MAX_UPLOAD_BYTES {
        return Err(ImportError::FileTooLarge);
    }
    let bytes = bytes.strip_prefix(&[0xEF, 0xBB, 0xBF]).unwrap_or(bytes);
    let text = std::str::from_utf8(bytes).map_err(|_| ImportError::Parse {
        code: "parse_error",
        detail: "the file is not valid UTF-8".into(),
    })?;
    let delimiter = detect_delimiter(text);
    let mut reader = csv::ReaderBuilder::new()
        .has_headers(false)
        .flexible(true)
        .delimiter(delimiter)
        .from_reader(Cursor::new(bytes));

    let mut records: Vec<(u32, Vec<String>)> = Vec::new();
    for (index, record) in reader.records().enumerate() {
        let record = record.map_err(|error| ImportError::Parse {
            code: "parse_error",
            detail: format!("could not parse the CSV: {error}"),
        })?;
        let row_number = u32::try_from(index + 1).unwrap_or(u32::MAX);
        let mut cells: Vec<String> = record.iter().map(str::to_string).collect();
        while cells.last().is_some_and(|cell| cell.trim().is_empty()) {
            cells.pop();
        }
        if cells.iter().all(|cell| cell.trim().is_empty()) {
            continue;
        }
        records.push((row_number, cells));
        if records.len() > MAX_DATA_ROWS + 10 {
            return Err(ImportError::TooManyRows);
        }
    }

    if records.is_empty() {
        return Err(ImportError::Parse {
            code: "parse_error",
            detail: "the file has no rows".into(),
        });
    }

    let header_position = detect_header_position(dataset, &records);
    let header_row = records[header_position].0;
    let header_cells = records[header_position].1.clone();
    if header_cells.len() > MAX_COLUMNS {
        return Err(ImportError::Parse {
            code: "parse_error",
            detail: format!("the header row has more than {MAX_COLUMNS} columns"),
        });
    }
    let headers: Vec<String> = header_cells
        .iter()
        .map(|cell| cell.trim().to_string())
        .collect();

    let mut rows = Vec::new();
    for (row_number, cells) in records.into_iter().skip(header_position + 1) {
        let too_long = cells.iter().filter(|cell| !cell.trim().is_empty()).count() > MAX_COLUMNS;
        let cells: Vec<String> = cells.into_iter().take(MAX_COLUMNS).collect();
        rows.push(CellRow {
            row_number,
            cells,
            too_long,
        });
        if rows.len() > MAX_DATA_ROWS {
            return Err(ImportError::TooManyRows);
        }
    }

    Ok(CellGrid {
        header_row,
        headers,
        rows,
    })
}

fn detect_header_position(dataset: DatasetKind, records: &[(u32, Vec<String>)]) -> usize {
    let candidates = records.len().min(10);
    let mut best = (0usize, 0usize, 0usize);
    for (index, (_, cells)) in records.iter().take(candidates).enumerate() {
        let headers: Vec<String> = cells.iter().map(|cell| cell.trim().to_string()).collect();
        let alias_score = score_headers(dataset, &headers);
        let non_empty = headers.iter().filter(|cell| !cell.is_empty()).count();
        let score = (alias_score, non_empty, usize::MAX - index);
        if index == 0 || score > (best.0, best.1, usize::MAX - best.2) {
            best = (alias_score, non_empty, index);
        }
    }
    if best.0 > 0 {
        return best.2;
    }
    records
        .iter()
        .take(candidates)
        .position(|(_, cells)| cells.iter().filter(|cell| !cell.trim().is_empty()).count() >= 2)
        .unwrap_or(0)
}

fn detect_delimiter(text: &str) -> u8 {
    let line = text
        .lines()
        .find(|line| !line.trim().is_empty())
        .unwrap_or_default();
    let mut best = (b',', 0usize);
    for &delimiter in b",;\t" {
        let count = count_unquoted(line.as_bytes(), delimiter);
        if count > best.1 {
            best = (delimiter, count);
        }
    }
    best.0
}

fn count_unquoted(line: &[u8], delimiter: u8) -> usize {
    let mut count = 0;
    let mut quoted = false;
    for byte in line {
        match byte {
            b'"' => quoted = !quoted,
            value if *value == delimiter && !quoted => count += 1,
            _ => {}
        }
    }
    count
}
