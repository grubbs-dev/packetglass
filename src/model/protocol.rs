use serde::Serialize;
#[derive(Clone, Copy, Debug, Serialize, PartialEq, Eq, Ord, PartialOrd)]
pub enum Protocol {
    Tcp,
    Udp,
    Other,
}
impl Protocol {
    pub fn from_name(name: &str) -> Self {
        match name {
            "tcp" | "tcp6" => Self::Tcp,
            "udp" | "udp6" => Self::Udp,
            _ => Self::Other,
        }
    }
    pub fn label(self) -> &'static str {
        match self {
            Self::Tcp => "TCP",
            Self::Udp => "UDP",
            Self::Other => "OTHER",
        }
    }
}
#[derive(Clone, Debug, Serialize)]
pub struct ProtocolCount {
    pub protocol: String,
    pub flows: u32,
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn classifies_kernel_protocol_names() {
        assert_eq!(Protocol::from_name("tcp6"), Protocol::Tcp);
        assert_eq!(Protocol::from_name("udp"), Protocol::Udp);
        assert_eq!(Protocol::from_name("raw"), Protocol::Other);
    }
}
