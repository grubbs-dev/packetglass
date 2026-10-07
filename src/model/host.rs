use serde::Serialize;
#[derive(Clone, Debug, Default, Serialize, PartialEq, Eq)]
pub struct Host {
    pub address: String,
    pub connections: u32,
    pub bytes: u64,
    pub tcp: u32,
    pub udp: u32,
    pub common_port: String,
    pub first_seen: String,
    pub last_seen: String,
}
