mod error;
mod request_part;

use std::{
    collections::BTreeMap,
    fs::{File, read_dir},
    path::{Path, PathBuf},
};

use csv::{Reader, Writer};
use serde::{Deserialize, Serialize};
use tracing::{debug, error, info, warn};

use crate::error::Error;

#[derive(Serialize)]
struct PartData {
    pub part_ipn: String,
    pub quantity_by_module: BTreeMap<String, u32>,
    pub in_stock: f32,
    pub ordering: f32,
    pub minimum_stock: f32,
    pub inventree_pk: u32,
}
impl PartData {
    pub fn new(part_ipn: String, module_name: &str, quantity: u32) -> Self {
        let mut quantity_by_module = BTreeMap::new();
        quantity_by_module.insert(module_name.to_string(), quantity);
        Self {
            part_ipn,
            quantity_by_module,
            in_stock: 0.0,
            ordering: 0.0,
            minimum_stock: 0.0,
            inventree_pk: 0,
        }
    }
}

fn main() {
    tracing_subscriber::fmt().init();

    let dir = Path::new("../pcb");

    let res = visit_dirs(dir);

    if let Err(e) = res {
        error!("Error: {}", e);
    }

    info!("Успешное завершение")
}

fn visit_dirs(dir: &Path) -> Result<(), Error> {
    // let mut all_parts: BTreeMap<String, Vec<(String, u32)>> = BTreeMap::new();
    let mut all_parts: BTreeMap<String, PartData> = BTreeMap::new();

    if !dir.is_dir() {
        warn!("Not directory");
        return Ok(());
    }

    for entry in read_dir(dir).map_err(|e| Error::ReadDir { source: e })? {
        let entry = entry.map_err(|e| Error::ReadDir { source: e })?;

        let file_name = entry.file_name().into_string().unwrap();
        let parts = file_name.split("-").collect::<Vec<_>>();
        if parts.len() != 3 {
            continue;
        }

        let module_name = format!("{}-{}", parts[0], parts[1]);
        let version = parts[2].to_string();

        let path = entry.path();

        let bom_path = path_to_bom_file(&path, &module_name, &version);

        debug!("bom_path: {:?}", bom_path);
        let module_parts = read_module_bom(&bom_path)?;

        for ReadCsvItem { part_ipn, quantity } in module_parts {
            all_parts
                .entry(part_ipn.clone())
                .and_modify(|pd| {
                    pd.quantity_by_module
                        .entry(module_name.clone())
                        .and_modify(|q| *q += quantity)
                        .or_insert(quantity);
                })
                .or_insert(PartData::new(part_ipn, &module_name, quantity));
        }
    }

    // Запрашиваем данные для всех деталей из Inventree
    let client = reqwest::blocking::Client::new();

    all_parts.iter_mut().for_each(|(part_ipn, pd)| {
        let data = request_part::req_part(
            &client,
            part_ipn,
            "Token inv-41bf74942ff22d236887c95ed06ce5c05dfe4284-20260606",
            "http://inventree.network/api",
        )
        .unwrap();

        if let Some(data) = data {
            pd.in_stock = data.in_stock;
            pd.ordering = data.ordering;
            pd.minimum_stock = data.minimum_stock;
            pd.inventree_pk = data.pk;
        }
    });

    let mut wtr =
        Writer::from_path("all_parts.csv").map_err(|e| Error::WriteToCsv { source: e })?;

    wtr.write_record([
        "IPN",
        "На складе",
        "В заказе",
        "Минимальный склад",
        "URL",
        "Количество по модулям",
    ])
    .map_err(|e| Error::WriteToCsv { source: e })?;

    for (part_ipn, pd) in all_parts {
        let quantity_by_module = pd
            .quantity_by_module
            .iter()
            .map(|(module_name, quantity)| format!("{module_name}: {quantity}"))
            .collect::<Vec<_>>()
            .join("; ");

        let url = format!(
            "http://inventree.network/web/part/{}/details",
            pd.inventree_pk
        );

        wtr.write_record(&[
            part_ipn,
            pd.in_stock.to_string(),
            pd.ordering.to_string(),
            pd.minimum_stock.to_string(),
            url,
            quantity_by_module,
        ])
        .map_err(|e| Error::WriteToCsv { source: e })?;
    }

    Ok(())
}

/// Путь к файлу BOM для заданного модуля
fn path_to_bom_file(current_path: &Path, module_name: &str, version: &str) -> PathBuf {
    let path = format!("export/{version}/{module_name}.BOM.csv");
    let path = Path::new(&path).to_path_buf();

    current_path.join(path)
}

fn read_module_bom(bom_file: &Path) -> Result<Vec<ReadCsvItem>, Error> {
    let file = File::open(bom_file).map_err(|e| Error::OpenBomFile {
        source: e,
        file_path: bom_file.to_string_lossy().into_owned(),
    })?;
    let mut rdr: Reader<File> = csv::Reader::from_reader(file);

    let mut records = vec![];

    for result in rdr.deserialize() {
        let record: ReadCsvItem = result.map_err(Error::CsvDeser)?;
        records.push(record);
    }

    Ok(records)
}

#[derive(Debug, Deserialize)]
struct ReadCsvItem {
    part_ipn: String,
    quantity: u32,
}
