use serde::Serialize;
use std::net::IpAddr;

#[derive(Clone, Debug, Serialize, PartialEq, Eq)]
pub struct Connection {
    pub protocol: String,
    pub local: String,
    pub remote: String,
    pub state: String,
    pub inode: u64,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum TcpState {
    Established,
    Listen,
    TimeWait,
    CloseWait,
    SynSent,
    SynRecv,
    FinWait1,
    FinWait2,
    Closing,
    LastAck,
    Closed,
    Unknown,
}
impl TcpState {
    pub fn from_hex(value: &str) -> Self {
        match value {
            "01" => Self::Established,
            "0A" => Self::Listen,
            "06" => Self::TimeWait,
            "08" => Self::CloseWait,
            "02" => Self::SynSent,
            "03" => Self::SynRecv,
            "04" => Self::FinWait1,
            "05" => Self::FinWait2,
            "0B" => Self::Closing,
            "09" => Self::LastAck,
            "07" => Self::Closed,
            _ => Self::Unknown,
        }
    }
    pub fn label(self) -> &'static str {
        match self {
            Self::Established => "ESTABLISHED",
            Self::Listen => "LISTEN",
            Self::TimeWait => "TIME_WAIT",
            Self::CloseWait => "CLOSE_WAIT",
            Self::SynSent => "SYN_SENT",
            Self::SynRecv => "SYN_RECV",
            Self::FinWait1 => "FIN_WAIT1",
            Self::FinWait2 => "FIN_WAIT2",
            Self::Closing => "CLOSING",
            Self::LastAck => "LAST_ACK",
            Self::Closed => "CLOSED",
            Self::Unknown => "UNKNOWN",
        }
    }
}
pub fn decode_ipv4(hex: &str) -> Option<IpAddr> {
    let raw = u32::from_str_radix(hex, 16).ok()?;
    Some(IpAddr::from(raw.to_le_bytes()))
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn decodes_proc_ipv4_and_tcp_state() {
        assert_eq!(decode_ipv4("0100007F").unwrap().to_string(), "127.0.0.1");
        assert_eq!(TcpState::from_hex("01").label(), "ESTABLISHED");
    }
}
