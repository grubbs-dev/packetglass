use super::ExportError;
use crate::state::Observations;
use serde::Serialize;
use std::io::Write;
#[derive(Serialize)]
struct Snapshot<'a> {
    exported_at: String,
    interfaces: &'a [crate::model::Interface],
    connections: &'a [crate::model::Connection],
    hosts: &'a [crate::model::Host],
    protocols: &'a [crate::model::ProtocolCount],
}
pub fn write(mut out: impl Write, data: &Observations) -> Result<(), ExportError> {
    serde_json::to_writer_pretty(
        &mut out,
        &Snapshot {
            exported_at: chrono::Utc::now().to_rfc3339(),
            interfaces: &data.interfaces,
            connections: &data.connections,
            hosts: &data.hosts,
            protocols: &data.protocols,
        },
    )?;
    Ok(())
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn serializes_snapshot_metadata() {
        let mut output = Vec::new();
        write(&mut output, &Observations::default()).unwrap();
        let value: serde_json::Value = serde_json::from_slice(&output).unwrap();
        assert!(value["exported_at"].is_string());
        assert!(value["interfaces"].is_array());
    }
}
