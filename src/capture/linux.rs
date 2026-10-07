use crate::model::{Connection, Interface};
use std::{fs, io};

#[derive(Clone, Debug, Default)]
pub struct Snapshot {
    pub interfaces: Vec<Interface>,
    pub connections: Vec<Connection>,
}
pub struct Collector;
impl Collector {
    pub fn collect() -> io::Result<Snapshot> {
        Ok(Snapshot {
            interfaces: interfaces()?,
            connections: connections(),
        })
    }
}
fn interfaces() -> io::Result<Vec<Interface>> {
    let text = fs::read_to_string("/proc/net/dev")?;
    let mut values = Vec::new();
    for line in text.lines().skip(2) {
        if let Some((name, data)) = line.split_once(':') {
            let fields: Vec<&str> = data.split_whitespace().collect();
            if fields.len() >= 16 {
                values.push(Interface {
                    name: name.trim().to_string(),
                    rx_bytes: fields[0].parse().unwrap_or(0),
                    rx_packets: fields[1].parse().unwrap_or(0),
                    tx_bytes: fields[8].parse().unwrap_or(0),
                    tx_packets: fields[9].parse().unwrap_or(0),
                    rx_rate: 0,
                    tx_rate: 0,
                    is_up: fs::read_to_string(format!("/sys/class/net/{}/operstate", name.trim()))
                        .map(|v| v.trim() == "up")
                        .unwrap_or(false),
                });
            }
        }
    }
    Ok(values)
}
fn connections() -> Vec<Connection> {
    ["tcp", "tcp6", "udp", "udp6"]
        .into_iter()
        .flat_map(table)
        .collect()
}
fn table(kind: &str) -> Vec<Connection> {
    let Ok(text) = fs::read_to_string(format!("/proc/net/{kind}")) else {
        return Vec::new();
    };
    text.lines()
        .skip(1)
        .filter_map(|line| {
            let f: Vec<&str> = line.split_whitespace().collect();
            if f.len() < 10 {
                return None;
            };
            let local = endpoint(f[1], kind.contains('6'))?;
            let remote = endpoint(f[2], kind.contains('6'))?;
            let state = if kind.starts_with("tcp") {
                crate::model::connection::TcpState::from_hex(f[3])
                    .label()
                    .to_string()
            } else {
                "UNCONN".into()
            };
            Some(Connection {
                protocol: kind.to_uppercase(),
                local,
                remote,
                state,
                inode: f[9].parse().unwrap_or(0),
            })
        })
        .collect()
}
fn endpoint(value: &str, ipv6: bool) -> Option<String> {
    let (address, port) = value.split_once(':')?;
    let port = u16::from_str_radix(port, 16).ok()?;
    if ipv6 {
        Some(format!("[{}]:{port}", address))
    } else {
        Some(format!(
            "{}:{port}",
            crate::model::connection::decode_ipv4(address)?
        ))
    }
}
