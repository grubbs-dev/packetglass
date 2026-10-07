use super::ExportError;
use crate::state::Observations;
use std::io::Write;
pub fn write(out: impl Write, data: &Observations) -> Result<(), ExportError> {
    let mut w = ::csv::Writer::from_writer(out);
    w.write_record(["kind", "name", "value", "detail"])?;
    for i in &data.interfaces {
        w.write_record([
            "interface",
            &i.name,
            &i.rx_bytes.to_string(),
            &format!("tx_bytes={}", i.tx_bytes),
        ])?;
    }
    for c in &data.connections {
        w.write_record([
            "connection",
            &c.protocol,
            &c.state,
            &format!("{} -> {}", c.local, c.remote),
        ])?;
    }
    w.flush()?;
    Ok(())
}
