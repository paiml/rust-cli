use crate::reader::Dataset;
use anyhow::Result;

pub fn print_summary(dataset: &Dataset) -> Result<()> {
    println!(
        "{:<20} {:>8} {:>12} {:>12}",
        "column", "count", "min", "max"
    );
    println!("{}", "-".repeat(56));

    for (col_idx, header) in dataset.headers.iter().enumerate() {
        let values: Vec<&str> = dataset
            .rows
            .iter()
            .map(|row| row.get(col_idx).map(|s| s.as_str()).unwrap_or(""))
            .filter(|v| !v.is_empty())
            .collect();

        let count = values.len();

        // Try numeric summary first
        let nums: Vec<f64> = values.iter().filter_map(|v| v.parse().ok()).collect();
        if !nums.is_empty() && nums.len() == count {
            let min = nums.iter().cloned().fold(f64::INFINITY, f64::min);
            let max = nums.iter().cloned().fold(f64::NEG_INFINITY, f64::max);
            println!("{:<20} {:>8} {:>12.2} {:>12.2}", header, count, min, max);
        } else {
            let mut sorted = values.clone();
            sorted.sort_unstable();
            let min = sorted.first().copied().unwrap_or("-");
            let max = sorted.last().copied().unwrap_or("-");
            println!("{:<20} {:>8} {:>12} {:>12}", header, count, min, max);
        }
    }

    Ok(())
}

pub fn filter_rows<'a>(
    dataset: &'a Dataset,
    column: &str,
    value: &str,
) -> Result<Vec<&'a Vec<String>>> {
    let idx = dataset.column_index(column).ok_or_else(|| {
        let available = dataset.headers.join(", ");
        anyhow::anyhow!("Column '{column}' not found. Available columns: {available}")
    })?;

    let matches: Vec<&Vec<String>> = dataset
        .rows
        .iter()
        .filter(|row| row.get(idx).map(|v| v == value).unwrap_or(false))
        .collect();

    Ok(matches)
}
