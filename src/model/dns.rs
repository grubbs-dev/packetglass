use serde::Serialize;
#[derive(Clone, Debug, Serialize)]
pub struct DnsActivity {
    pub detail: String,
    pub observed: bool,
}
