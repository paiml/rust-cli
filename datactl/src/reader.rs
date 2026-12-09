use anyhow::{Context, Result};
use std::path::Path;

pub struct Dataset {
    pub headers: Vec<String>,
    pub rows: Vec<Vec<String>>,
}

impl Dataset {
    pub fn row_count(&self) -> usize {
        self.rows.len()
    }

    pub fn column_index(&self, name: &str) -> Option<usize> {
        self.headers.iter().position(|h| h == name)
    }
}

pub fn load(path: &Path) -> Result<Dataset> {
    let ext = path.extension().and_then(|e| e.to_str()).unwrap_or("");
    match ext {
        "csv" => load_csv(path),
        "json" => load_json(path),
        other => anyhow::bail!("Unsupported file extension: {other:?}. Use .csv or .json"),
    }
}

fn load_csv(path: &Path) -> Result<Dataset> {
    let mut rdr = csv::Reader::from_path(path)
        .with_context(|| format!("Cannot open CSV: {}", path.display()))?;

    let headers: Vec<String> = rdr
        .headers()
        .with_context(|| "Failed to read CSV headers")?
        .iter()
        .map(|s| s.to_string())
        .collect();

    let mut rows = Vec::new();
    for result in rdr.records() {
        let record = result.with_context(|| "Failed to read CSV record")?;
        rows.push(record.iter().map(|s| s.to_string()).collect());
    }

    Ok(Dataset { headers, rows })
}

fn load_json(path: &Path) -> Result<Dataset> {
    let content = std::fs::read_to_string(path)
        .with_context(|| format!("Cannot read JSON: {}", path.display()))?;

    let value: serde_json::Value =
        serde_json::from_str(&content).with_context(|| "Failed to parse JSON")?;

    let array = value
        .as_array()
        .ok_or_else(|| anyhow::anyhow!("JSON must be an array of objects"))?;

    if array.is_empty() {
        return Ok(Dataset {
            headers: vec![],
            rows: vec![],
        });
    }

    let headers: Vec<String> = array[0]
        .as_object()
        .ok_or_else(|| anyhow::anyhow!("JSON array elements must be objects"))?
        .keys()
        .cloned()
        .collect();

    let mut rows = Vec::new();
    for item in array {
        let obj = item
            .as_object()
            .ok_or_else(|| anyhow::anyhow!("JSON array elements must be objects"))?;
        let row: Vec<String> = headers
            .iter()
            .map(|h| match obj.get(h) {
                Some(serde_json::Value::String(s)) => s.clone(),
                Some(v) => v.to_string(),
                None => String::new(),
            })
            .collect();
        rows.push(row);
    }

    Ok(Dataset { headers, rows })
}
