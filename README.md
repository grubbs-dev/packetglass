# PacketGlass

PacketGlass is a Linux-first terminal dashboard for real-time local network observability.

> Screenshot/demo placeholder — run `packetglass` in a terminal to explore the live dashboard.

## Features

- Dense ratatui dashboard with Overview, Connections, Hosts, DNS, Interfaces, and Protocols views.
- Unprivileged collection of interface counters from `/proc/net/dev` and socket tables from `/proc/net/{tcp,tcp6,udp,udp6}`.
- Live bandwidth rates, connection state, protocol/host aggregation, filtering, pause/reset, and safe snapshot export.
- Clear basic-mode capability reporting; unsupported enhanced capture is never represented as available.

## Installation

### Cargo

`cargo install --path .`

### Build from source

```sh
git clone <your-fork-url>
cd packetglass
cargo build --release
./target/release/packetglass
```

## Usage

```sh
packetglass
packetglass --interface enp4s0 --refresh-ms 500
packetglass --no-capture
packetglass --export json
packetglass --export csv --export-dir ./snapshots
```

## Keyboard Controls

| Key | Action |
|---|---|
| `1`–`6` | Switch views |
| `/` | Add table filter text |
| `p` | Pause/resume collection rendering |
| `r` | Reset displayed counters |
| `e` | Export JSON snapshot |
| Up/Down, `Tab` | Move table selection/focus |
| `?` | Help |
| `q` | Quit |

## Capture Modes

Basic mode needs no root privileges and observes kernel-provided counters and socket metadata. Enhanced packet capture is capability-gated and intentionally unavailable in v0.1; PacketGlass labels affected views rather than inventing packet or DNS data.

## Architecture

Collectors produce snapshots independently of rendering. Aggregation owns derived rates and tables, the app owns interaction state, and the UI is a pure renderer. See [docs/architecture.md](docs/architecture.md).

## Platform Support

Linux is the initial primary platform. Other platforms are not currently supported.

## Security Model

PacketGlass does not modify network configuration. It observes local networking information and optional packet metadata.

## Relationship to the Network HUD

PacketGlass is a standalone local observability component, not the source of
truth for GrubbsNet, BLACKSITE, or LEVIATHAN. Its dashboard and exports must
not be interpreted as proof of Tailscale connectivity, LEVIATHAN reachability,
or a commissioned production topology. Any future Network HUD integration
requires an explicitly reviewed monitoring design and a separate evidence
source.

## Development

```sh
cargo fmt --check
cargo clippy --all-targets --all-features -- -D warnings
cargo test --all
```

## Roadmap

- Privilege-aware libpcap/eBPF enhanced capture
- DNS metadata and per-flow byte attribution
- Connection process ownership where permitted

## License

MIT. See [LICENSE](LICENSE).
