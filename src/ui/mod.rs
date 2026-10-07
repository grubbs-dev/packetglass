pub mod theme;
use crate::{app::App, state::aggregation::percentage};
use ratatui::{
    layout::{Constraint, Direction, Layout, Rect},
    prelude::*,
    widgets::{Block, Borders, Cell, Clear, Paragraph, Row, Sparkline, Table},
};
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum View {
    Overview,
    Connections,
    Hosts,
    Dns,
    Interfaces,
    Protocols,
    Help,
}
impl View {
    pub fn from_number(n: char) -> Self {
        match n {
            '1' => Self::Overview,
            '2' => Self::Connections,
            '3' => Self::Hosts,
            '4' => Self::Dns,
            '5' => Self::Interfaces,
            _ => Self::Protocols,
        }
    }
    pub fn title(self) -> &'static str {
        match self {
            Self::Overview => "OVERVIEW",
            Self::Connections => "CONNECTIONS",
            Self::Hosts => "HOSTS",
            Self::Dns => "DNS",
            Self::Interfaces => "INTERFACES",
            Self::Protocols => "PROTOCOLS",
            Self::Help => "HELP",
        }
    }
}
pub fn render(f: &mut Frame, app: &App) {
    let area = f.area();
    if area.width < 40 || area.height < 10 {
        f.render_widget(
            Paragraph::new(
                "PacketGlass needs at least 40 x 10\nResize terminal or press q to quit.",
            )
            .block(Block::default().borders(Borders::ALL)),
            area,
        );
        return;
    }
    let parts = Layout::default()
        .direction(Direction::Vertical)
        .constraints([
            Constraint::Length(3),
            Constraint::Min(5),
            Constraint::Length(2),
        ])
        .split(area);
    header(f, parts[0], app);
    match app.view() {
        View::Overview => overview(f, parts[1], app),
        View::Connections => connections(f, parts[1], app),
        View::Hosts => hosts(f, parts[1], app),
        View::Dns => dns(f, parts[1], app),
        View::Interfaces => interfaces(f, parts[1], app),
        View::Protocols => protocols(f, parts[1], app),
        View::Help => overview(f, parts[1], app),
    }
    status(f, parts[2], app);
    if app.view() == View::Help {
        help(f, area);
    }
}
fn header(f: &mut Frame, a: Rect, app: &App) {
    let iface = app.selected().unwrap_or("ALL INTERFACES");
    let right = format!(
        "{}  [{}] {}",
        iface,
        app.view().title(),
        if app.capability().enhanced {
            "ENHANCED"
        } else {
            "BASIC"
        }
    );
    let line = Line::from(vec![
        Span::styled("PACKETGLASS", theme::brand()),
        Span::styled(" // LIVE NETWORK OBSERVABILITY", theme::muted()),
        Span::raw(" ".repeat(a.width.saturating_sub(38 + right.len() as u16) as usize)),
        Span::styled(right, theme::header()),
    ]);
    f.render_widget(
        Paragraph::new(line).block(Block::default().borders(Borders::BOTTOM)),
        a,
    )
}
fn status(f: &mut Frame, a: Rect, app: &App) {
    let mode = if app.paused() {
        Span::styled(" PAUSED ", theme::warn())
    } else {
        Span::styled(" LIVE ", theme::good())
    };
    let text = Line::from(vec![
        mode,
        Span::styled(
            format!(
                "  {}ms  [1-6] Views  [/] Filter  [p] Pause  [r] Reset  [e] Export  [?] Help  [q] Quit",
                app.refresh().as_millis()
            ),
            theme::muted(),
        ),
        Span::raw(format!("  {}", app.status())),
    ]);
    f.render_widget(Paragraph::new(text), a)
}
fn overview(f: &mut Frame, a: Rect, app: &App) {
    let rows = if a.height >= 29 {
        [
            Constraint::Length(5),
            Constraint::Length(10),
            Constraint::Length(8),
            Constraint::Min(4),
        ]
    } else {
        [
            Constraint::Length(5),
            Constraint::Length(8),
            Constraint::Min(5),
            Constraint::Length(0),
        ]
    };
    let grid = Layout::default()
        .direction(Direction::Vertical)
        .constraints(rows)
        .split(a);
    cards(f, grid[0], app);
    let middle = Layout::default()
        .direction(Direction::Horizontal)
        .constraints(if a.width >= 100 {
            [Constraint::Percentage(62), Constraint::Percentage(38)]
        } else {
            [Constraint::Percentage(55), Constraint::Percentage(45)]
        })
        .split(grid[1]);
    connections_table(f, middle[0], app, " TOP CONNECTIONS ", true);
    hosts_table(f, middle[1], app, " TOP HOSTS ", true);
    let lower = Layout::default()
        .direction(Direction::Horizontal)
        .constraints([Constraint::Percentage(50), Constraint::Percentage(50)])
        .split(grid[2]);
    protocol_panel(f, lower[0], app);
    interfaces_table(f, lower[1], app, " INTERFACES ", true);
    if grid[3].height > 2 {
        activity(f, grid[3], app);
    }
}
fn cards(f: &mut Frame, a: Rect, app: &App) {
    let s = app.state();
    let values = [
        ("RX RATE", format!("{}/s", bytes(s.rx_rate))),
        ("TX RATE", format!("{}/s", bytes(s.tx_rate))),
        (
            "TOTAL RX",
            bytes(s.interfaces.iter().map(|i| i.rx_bytes).sum()),
        ),
        (
            "TOTAL TX",
            bytes(s.interfaces.iter().map(|i| i.tx_bytes).sum()),
        ),
        ("TCP", s.tcp.to_string()),
        ("UDP", s.udp.to_string()),
        ("INTERFACE", app.selected().unwrap_or("all").into()),
        ("UPTIME", duration(s.uptime())),
    ];
    let n = if a.width >= 120 {
        8
    } else if a.width >= 80 {
        4
    } else {
        2
    };
    let widths = vec![Constraint::Ratio(1, n); n as usize];
    let chunks = Layout::default()
        .direction(Direction::Horizontal)
        .constraints(widths)
        .split(a);
    for (chunk, (label, value)) in chunks.iter().zip(values.iter()) {
        f.render_widget(
            Paragraph::new(vec![
                Line::styled(*label, theme::muted()),
                Line::styled(value, theme::value()),
            ])
            .block(Block::default().borders(Borders::BOTTOM)),
            *chunk,
        );
    }
}
fn connections(f: &mut Frame, a: Rect, app: &App) {
    connections_table(f, a, app, " CONNECTIONS ", false)
}
fn connections_table(f: &mut Frame, a: Rect, app: &App, title: &str, compact: bool) {
    let data: Vec<_> = app
        .state()
        .connections
        .iter()
        .filter(|c| {
            matches_filter(
                app.filter(),
                &format!("{} {} {} {}", c.protocol, c.local, c.remote, c.state),
            )
        })
        .collect();
    let heads = if compact || a.width < 100 {
        vec!["PROTO", "LOCAL", "REMOTE", "STATE"]
    } else {
        vec!["PROTO", "LOCAL ADDRESS", "REMOTE ADDRESS", "STATE", "INODE"]
    };
    let rows = data
        .iter()
        .map(|c| {
            if heads.len() == 4 {
                vec![
                    c.protocol.clone(),
                    c.local.clone(),
                    c.remote.clone(),
                    c.state.clone(),
                ]
            } else {
                vec![
                    c.protocol.clone(),
                    c.local.clone(),
                    c.remote.clone(),
                    c.state.clone(),
                    c.inode.to_string(),
                ]
            }
        })
        .collect();
    table(f, a, title, heads, rows, app.selected_row())
}
fn hosts(f: &mut Frame, a: Rect, app: &App) {
    hosts_table(f, a, app, " REMOTE HOSTS ", false)
}
fn hosts_table(f: &mut Frame, a: Rect, app: &App, title: &str, compact: bool) {
    let heads = if compact || a.width < 100 {
        vec!["REMOTE HOST", "FLOWS", "PROTO", "PORT"]
    } else {
        vec![
            "HOST / IP",
            "FLOWS",
            "TCP",
            "UDP",
            "COMMON PORT",
            "FIRST",
            "LAST",
        ]
    };
    let rows = app
        .state()
        .hosts
        .iter()
        .filter(|h| matches_filter(app.filter(), &h.address))
        .map(|h| {
            if heads.len() == 4 {
                vec![
                    h.address.clone(),
                    h.connections.to_string(),
                    format!("{}/{}", h.tcp, h.udp),
                    h.common_port.clone(),
                ]
            } else {
                vec![
                    h.address.clone(),
                    h.connections.to_string(),
                    h.tcp.to_string(),
                    h.udp.to_string(),
                    h.common_port.clone(),
                    h.first_seen.clone(),
                    h.last_seen.clone(),
                ]
            }
        })
        .collect();
    table(f, a, title, heads, rows, app.selected_row())
}
fn interfaces(f: &mut Frame, a: Rect, app: &App) {
    interfaces_table(f, a, app, " INTERFACES ", false)
}
fn interfaces_table(f: &mut Frame, a: Rect, app: &App, title: &str, compact: bool) {
    let heads = if compact || a.width < 95 {
        vec!["NAME", "STATE", "RX BYTES", "TX BYTES"]
    } else {
        vec![
            "NAME", "STATE", "RX RATE", "TX RATE", "RX BYTES", "TX BYTES", "RX PKTS", "TX PKTS",
        ]
    };
    let rows = app
        .state()
        .interfaces
        .iter()
        .map(|i| {
            if heads.len() == 4 {
                vec![
                    i.name.clone(),
                    if i.is_up { "UP" } else { "DOWN" }.into(),
                    bytes(i.rx_bytes),
                    bytes(i.tx_bytes),
                ]
            } else {
                vec![
                    i.name.clone(),
                    if i.is_up { "UP" } else { "DOWN" }.into(),
                    format!("{}/s", bytes(i.rx_rate)),
                    format!("{}/s", bytes(i.tx_rate)),
                    bytes(i.rx_bytes),
                    bytes(i.tx_bytes),
                    i.rx_packets.to_string(),
                    i.tx_packets.to_string(),
                ]
            }
        })
        .collect();
    table(f, a, title, heads, rows, app.selected_row())
}
fn protocols(f: &mut Frame, a: Rect, app: &App) {
    protocol_panel(f, a, app)
}
fn protocol_panel(f: &mut Frame, a: Rect, app: &App) {
    let total = app.state().protocols.iter().map(|p| p.flows).sum();
    let width = a.width.saturating_sub(28) as usize;
    let mut lines = vec![Line::styled(
        "PROTOCOL       FLOWS   SHARE",
        theme::header(),
    )];
    for p in &app.state().protocols {
        let pct = percentage(p.flows, total);
        let bar = "█".repeat((width * pct as usize / 100).max(if p.flows > 0 { 1 } else { 0 }));
        lines.push(Line::from(vec![
            Span::styled(
                format!("{:<14} {:>5}  {:>3}%  ", p.protocol, p.flows, pct),
                theme::value(),
            ),
            Span::styled(bar, theme::good()),
        ]));
    }
    if lines.len() == 1 {
        lines.push(Line::styled(
            "No kernel socket flows observed yet.",
            theme::muted(),
        ));
    }
    let histories = Layout::default()
        .direction(Direction::Vertical)
        .constraints([
            Constraint::Min(3),
            Constraint::Length(2),
            Constraint::Length(2),
        ])
        .split(a);
    f.render_widget(
        Paragraph::new(lines).block(Block::default().title(" PROTOCOLS ").borders(Borders::ALL)),
        histories[0],
    );
    f.render_widget(
        Sparkline::default()
            .data(app.state().rx_history.values())
            .style(theme::good())
            .block(
                Block::default()
                    .title(" RX HISTORY ")
                    .borders(Borders::BOTTOM),
            ),
        histories[1],
    );
    f.render_widget(
        Sparkline::default()
            .data(app.state().tx_history.values())
            .style(theme::header())
            .block(
                Block::default()
                    .title(" TX HISTORY ")
                    .borders(Borders::BOTTOM),
            ),
        histories[2],
    );
}
fn activity(f: &mut Frame, a: Rect, app: &App) {
    let mut lines = vec![];
    for e in app
        .state()
        .activity
        .iter()
        .rev()
        .take(a.height.saturating_sub(2) as usize)
        .rev()
    {
        lines.push(Line::from(vec![
            Span::styled(format!("{} {:<7} ", e.timestamp, e.kind), theme::muted()),
            Span::raw(&e.description),
        ]));
    }
    if lines.is_empty() {
        lines.push(Line::styled(
            "Waiting for a deterministic change in kernel socket or interface state.",
            theme::muted(),
        ));
    }
    f.render_widget(
        Paragraph::new(lines).block(
            Block::default()
                .title(" RECENT ACTIVITY ")
                .borders(Borders::TOP),
        ),
        a,
    )
}
fn dns(f: &mut Frame, a: Rect, _: &App) {
    f.render_widget(Paragraph::new(vec![Line::styled("DNS OBSERVATION UNAVAILABLE IN BASIC MODE",theme::warn()),Line::raw(""),Line::styled("PacketGlass reads kernel interface counters and socket tables without inspecting packet payloads.",theme::muted()),Line::styled("Enhanced capture support is required for DNS query observation.",theme::muted())]).block(Block::default().title(" DNS ").borders(Borders::ALL)),a)
}
fn help(f: &mut Frame, area: Rect) {
    let w = area.width.min(72);
    let h = area.height.min(16);
    let rect = Rect {
        x: area.x + (area.width - w) / 2,
        y: area.y + (area.height - h) / 2,
        width: w,
        height: h,
    };
    f.render_widget(Clear, rect);
    f.render_widget(Paragraph::new("NAVIGATION\n  1-6 switch views     Up/Down select rows\n  / type a table filter Esc clears it\n\nCONTROLS\n  p pause   r reset counters   e export JSON   q quit\n\nPacketGlass is observation-only. No network settings are modified.\n\nPress 1-6 or Esc to close.").block(Block::default().title(" PACKETGLASS HELP ").borders(Borders::ALL)),rect)
}
fn table(
    f: &mut Frame,
    a: Rect,
    title: &str,
    heads: Vec<&str>,
    rows: Vec<Vec<String>>,
    selected: usize,
) {
    let count = heads.len() as u16;
    let header =
        Row::new(heads.iter().map(|x| Cell::from(*x)).collect::<Vec<_>>()).style(theme::header());
    let rows = rows.into_iter().enumerate().map(|(i, r)| {
        Row::new(r).style(if i == selected {
            theme::selected()
        } else {
            Style::default()
        })
    });
    let widths = vec![Constraint::Percentage(100 / count); count as usize];
    f.render_widget(
        Table::new(rows, widths)
            .header(header)
            .row_highlight_style(theme::selected())
            .block(Block::default().title(title).borders(Borders::ALL)),
        a,
    )
}
fn matches_filter(filter: &str, value: &str) -> bool {
    filter.is_empty() || value.to_lowercase().contains(&filter.to_lowercase())
}
fn bytes(v: u64) -> String {
    const U: &[&str] = &["B", "KiB", "MiB", "GiB"];
    let mut n = v as f64;
    let mut i = 0;
    while n >= 1024. && i < 3 {
        n /= 1024.;
        i += 1;
    }
    format!("{n:.1} {}", U[i])
}
fn duration(d: std::time::Duration) -> String {
    format!(
        "{:02}:{:02}:{:02}",
        d.as_secs() / 3600,
        (d.as_secs() / 60) % 60,
        d.as_secs() % 60
    )
}
