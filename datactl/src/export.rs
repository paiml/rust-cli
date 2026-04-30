use crate::reader::Dataset;
use anyhow::Result;
use std::io::Write;
use std::path::Path;

pub fn to_csv(dataset: &Dataset, output: Option<&Path>) -> Result<()> {
    let mut writer: Box<dyn Write> = match output {
        Some(path) => Box::new(
            std::fs::File::create(path)
                .map_err(|e| anyhow::anyhow!("Cannot create {}: {e}", path.display()))?,
        ),
        None => Box::new(std::io::stdout()),
    };

    let mut wtr = csv::Writer::from_writer(&mut *writer);
    wtr.write_record(&dataset.headers)?;
    for row in &dataset.rows {
        wtr.write_record(row)?;
    }
    wtr.flush()?;

    Ok(())
}

pub fn to_json(dataset: &Dataset, output: Option<&Path>) -> Result<()> {
    let records: Vec<serde_json::Value> = dataset
        .rows
        .iter()
        .map(|row| {
            let obj: serde_json::Map<String, serde_json::Value> = dataset
                .headers
                .iter()
                .zip(row.iter())
                .map(|(h, v)| (h.clone(), serde_json::Value::String(v.clone())))
                .collect();
            serde_json::Value::Object(obj)
        })
        .collect();

    let json = serde_json::to_string_pretty(&records)?;

    match output {
        Some(path) => std::fs::write(path, &json)
            .map_err(|e| anyhow::anyhow!("Cannot write {}: {e}", path.display()))?,
        None => println!("{json}"),
    }

    Ok(())
}
