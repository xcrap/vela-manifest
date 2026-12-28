use serde::de::{Deserialize, Deserializer, IgnoredAny, MapAccess, Visitor};
use serde_json::Value;
use std::{env, fmt, fs, process::ExitCode};

#[derive(Default)]
struct Manifest {
    name: Value,
    version: Value,
}

// Visit the top-level object once. Keep only the final value of each requested key.
impl<'de> Deserialize<'de> for Manifest {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        struct Fields;
        impl<'de> Visitor<'de> for Fields {
            type Value = Manifest;

            fn expecting(&self, out: &mut fmt::Formatter<'_>) -> fmt::Result {
                out.write_str("a JSON object")
            }

            fn visit_map<A: MapAccess<'de>>(self, mut map: A) -> Result<Self::Value, A::Error> {
                let mut fields = Manifest::default();
                while let Some(key) = map.next_key::<String>()? {
                    match key.as_str() {
                        "name" => fields.name = map.next_value()?,
                        "version" => fields.version = map.next_value()?,
                        _ => {
                            map.next_value::<IgnoredAny>()?;
                        }
                    }
                }
                Ok(fields)
            }
        }
        deserializer.deserialize_map(Fields)
    }
}

fn run() -> Result<(), String> {
    let path = env::args()
        .nth(1)
        .filter(|_| env::args().len() == 2)
        .ok_or("usage: manifest PATH")?;
    let data = fs::read_to_string(path).map_err(|e| e.to_string())?;
    let manifest: Manifest = serde_json::from_str(&data).map_err(|e| e.to_string())?;
    let name = manifest.name.as_str().ok_or("expected a name string")?;
    let version = manifest
        .version
        .as_str()
        .ok_or("expected a version string")?;
    if name.contains('\0') || version.contains('\0') {
        return Err("expected strings without NUL bytes".into());
    }
    println!("{name}@{version}");
    Ok(())
}

fn main() -> ExitCode {
    match run() {
        Ok(()) => ExitCode::SUCCESS,
        Err(message) => {
            eprintln!("{message}");
            ExitCode::FAILURE
        }
    }
}
