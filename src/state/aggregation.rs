use crate::{
    capture::Snapshot,
    model::{Host, Protocol, ProtocolCount},
};
use chrono::Local;
use std::{
    collections::{BTreeMap, BTreeSet},
    time::{Duration, Instant},
};

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Activity {
    pub timestamp: String,
    pub kind: String,
    pub description: String,
}

#[derive(Debug)]
pub struct Observations {
    pub interfaces: Vec<crate::model::Interface>,
    pub connections: Vec<crate::model::Connection>,
    pub hosts: Vec<Host>,
    pub protocols: Vec<ProtocolCount>,
    pub rx_rate: u64,
    pub tx_rate: u64,
    pub total_bytes: u64,
    pub total_packets: u64,
    pub tcp: u32,
    pub udp: u32,
    pub rx_history: crate::state::history::History,
    pub tx_history: crate::state::history::History,
    pub activity: Vec<Activity>,
    pub samples: u64,
    started: Instant,
    last_bytes: Option<(u64, u64, Instant)>,
    last_interface_bytes: BTreeMap<String, (u64, u64)>,
    host_seen: BTreeMap<String, (String, String)>,
    previous_connections: BTreeSet<String>,
    previous_interfaces: BTreeMap<String, bool>,
}
impl Default for Observations {
    fn default() -> Self {
        Self {
            interfaces: vec![],
            connections: vec![],
            hosts: vec![],
            protocols: vec![],
            rx_rate: 0,
            tx_rate: 0,
            total_bytes: 0,
            total_packets: 0,
            tcp: 0,
            udp: 0,
            rx_history: crate::state::history::History::new(60),
            tx_history: crate::state::history::History::new(60),
            activity: vec![],
            samples: 0,
            started: Instant::now(),
            last_bytes: None,
            last_interface_bytes: BTreeMap::new(),
            host_seen: BTreeMap::new(),
            previous_connections: BTreeSet::new(),
            previous_interfaces: BTreeMap::new(),
        }
    }
}
impl Observations {
    pub fn apply(&mut self, mut snap: Snapshot) {
        let rx: u64 = snap.interfaces.iter().map(|i| i.rx_bytes).sum();
        let tx: u64 = snap.interfaces.iter().map(|i| i.tx_bytes).sum();
        if let Some((old_rx, old_tx, when)) = self.last_bytes {
            let elapsed = when.elapsed();
            for interface in &mut snap.interfaces {
                if let Some((old_rx, old_tx)) = self.last_interface_bytes.get(&interface.name) {
                    interface.rx_rate = rate(interface.rx_bytes.saturating_sub(*old_rx), elapsed);
                    interface.tx_rate = rate(interface.tx_bytes.saturating_sub(*old_tx), elapsed);
                }
            }
            self.rx_rate = rate(rx.saturating_sub(old_rx), when.elapsed());
            self.tx_rate = rate(tx.saturating_sub(old_tx), when.elapsed());
            self.rx_history.push(self.rx_rate);
            self.tx_history.push(self.tx_rate);
            if self.rx_rate > 0 && self.rx_rate > self.tx_rate.saturating_mul(4) {
                self.event("TRAFFIC", format!("RX traffic spike: {}/s", self.rx_rate));
            }
        }
        self.detect_changes(&snap);
        self.last_interface_bytes = snap
            .interfaces
            .iter()
            .map(|i| (i.name.clone(), (i.rx_bytes, i.tx_bytes)))
            .collect();
        self.last_bytes = Some((rx, tx, Instant::now()));
        self.total_bytes = rx + tx;
        self.total_packets = snap
            .interfaces
            .iter()
            .map(|i| i.rx_packets + i.tx_packets)
            .sum();
        self.samples += 1;
        self.tcp = snap
            .connections
            .iter()
            .filter(|c| Protocol::from_name(&c.protocol.to_lowercase()) == Protocol::Tcp)
            .count() as u32;
        self.udp = snap
            .connections
            .iter()
            .filter(|c| Protocol::from_name(&c.protocol.to_lowercase()) == Protocol::Udp)
            .count() as u32;
        self.hosts = self.hosts(&snap.connections);
        self.protocols = protocol_counts(&snap.connections);
        self.interfaces = snap.interfaces;
        self.connections = snap.connections;
    }
    fn detect_changes(&mut self, snap: &Snapshot) {
        let now = clock();
        let current: BTreeSet<_> = snap.connections.iter().map(connection_key).collect();
        let opened: Vec<_> = current
            .difference(&self.previous_connections)
            .cloned()
            .collect();
        for key in opened {
            if !self.previous_connections.is_empty() {
                self.event_at(&now, "OPEN", format!("new connection {key}"));
            }
        }
        for key in self
            .previous_connections
            .difference(&current)
            .cloned()
            .collect::<Vec<_>>()
        {
            self.event_at(&now, "CLOSE", format!("connection closed {key}"));
        }
        let states: BTreeMap<_, _> = snap
            .interfaces
            .iter()
            .map(|i| (i.name.clone(), i.is_up))
            .collect();
        for (name, up) in &states {
            if let Some(old) = self.previous_interfaces.get(name)
                && old != up
            {
                self.event_at(
                    &now,
                    "LINK",
                    format!("{name} is now {}", if *up { "UP" } else { "DOWN" }),
                );
            }
        }
        self.previous_connections = current;
        self.previous_interfaces = states;
    }
    fn event(&mut self, kind: &str, description: String) {
        self.event_at(&clock(), kind, description)
    }
    fn event_at(&mut self, timestamp: &str, kind: &str, description: String) {
        self.activity.push(Activity {
            timestamp: timestamp.into(),
            kind: kind.into(),
            description,
        });
        if self.activity.len() > 50 {
            self.activity.remove(0);
        }
    }
    fn hosts(&mut self, connections: &[crate::model::Connection]) -> Vec<Host> {
        let now = clock();
        let mut groups: BTreeMap<String, Vec<&crate::model::Connection>> = BTreeMap::new();
        for c in connections {
            groups.entry(c.remote.clone()).or_default().push(c);
        }
        let mut out = vec![];
        for (address, flows) in groups {
            let seen = self
                .host_seen
                .entry(address.clone())
                .or_insert_with(|| (now.clone(), now.clone()));
            seen.1 = now.clone();
            let tcp = flows
                .iter()
                .filter(|c| Protocol::from_name(&c.protocol.to_lowercase()) == Protocol::Tcp)
                .count() as u32;
            let mut ports: BTreeMap<String, u32> = BTreeMap::new();
            for c in &flows {
                if let Some(port) = c.remote.rsplit(':').next() {
                    *ports.entry(port.trim_end_matches(']').into()).or_default() += 1;
                }
            }
            let common_port = ports
                .into_iter()
                .max_by_key(|(_, n)| *n)
                .map(|(p, _)| p)
                .unwrap_or_else(|| "-".into());
            out.push(Host {
                address,
                connections: flows.len() as u32,
                bytes: 0,
                tcp,
                udp: flows.len() as u32 - tcp,
                common_port,
                first_seen: seen.0.clone(),
                last_seen: seen.1.clone(),
            });
        }
        out.sort_by(|a, b| {
            b.connections
                .cmp(&a.connections)
                .then_with(|| a.address.cmp(&b.address))
        });
        out
    }
    pub fn uptime(&self) -> Duration {
        self.started.elapsed()
    }
    pub fn reset(&mut self) {
        self.rx_rate = 0;
        self.tx_rate = 0;
        self.total_bytes = 0;
        self.total_packets = 0;
        self.last_bytes = None;
        self.activity.clear();
        self.rx_history = crate::state::history::History::new(60);
        self.tx_history = crate::state::history::History::new(60);
    }
}
fn clock() -> String {
    Local::now().format("%H:%M:%S").to_string()
}
fn connection_key(c: &crate::model::Connection) -> String {
    format!("{} {} -> {}", c.protocol, c.local, c.remote)
}
fn protocol_counts(connections: &[crate::model::Connection]) -> Vec<ProtocolCount> {
    let mut m: BTreeMap<String, u32> = BTreeMap::new();
    for c in connections {
        *m.entry(
            Protocol::from_name(&c.protocol.to_lowercase())
                .label()
                .into(),
        )
        .or_default() += 1;
    }
    m.into_iter()
        .map(|(protocol, flows)| ProtocolCount { protocol, flows })
        .collect()
}
pub fn rate(delta: u64, elapsed: Duration) -> u64 {
    (delta as f64 / elapsed.as_secs_f64().max(0.001)) as u64
}
pub fn percentage(value: u32, total: u32) -> u16 {
    value.saturating_mul(100).checked_div(total).unwrap_or(0) as u16
}
#[cfg(test)]
mod tests {
    use super::*;
    fn c(remote: &str) -> crate::model::Connection {
        crate::model::Connection {
            protocol: "TCP".into(),
            local: "a:1".into(),
            remote: remote.into(),
            state: "ESTABLISHED".into(),
            inode: 0,
        }
    }
    #[test]
    fn rate_is_bytes_per_second() {
        assert_eq!(rate(1000, Duration::from_millis(500)), 2000)
    }
    #[test]
    fn emits_connection_and_link_changes() {
        let mut s = Observations::default();
        s.apply(Snapshot {
            interfaces: vec![crate::model::Interface {
                name: "eth0".into(),
                is_up: true,
                ..Default::default()
            }],
            connections: vec![c("b:443")],
        });
        s.apply(Snapshot {
            interfaces: vec![crate::model::Interface {
                name: "eth0".into(),
                is_up: false,
                ..Default::default()
            }],
            connections: vec![],
        });
        assert!(s.activity.iter().any(|e| e.kind == "CLOSE"));
        assert!(s.activity.iter().any(|e| e.kind == "LINK"));
    }
    #[test]
    fn host_seen_is_retained() {
        let mut s = Observations::default();
        s.apply(Snapshot {
            interfaces: vec![],
            connections: vec![c("b:443")],
        });
        let first = s.hosts[0].first_seen.clone();
        s.apply(Snapshot {
            interfaces: vec![],
            connections: vec![c("b:443")],
        });
        assert_eq!(s.hosts[0].first_seen, first)
    }
    #[test]
    fn percentage_handles_empty() {
        assert_eq!(percentage(2, 8), 25);
        assert_eq!(percentage(2, 0), 0)
    }
}
