use std::fs::File;
use std::io::Write;
let data = currents.iter().map(|i| (*i, ohms_law(10.0, *i))).collect::<Vec<(f64, f64)>>();
let json = serde_json::to_string(&data)?;
File::create("ohms_law.json")?.write_all(json.as_bytes())?;