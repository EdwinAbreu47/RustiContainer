use crossterm::{
    event::{self, Event, KeyCode, KeyEventKind},
    execute,
    terminal::{disable_raw_mode, enable_raw_mode, EnterAlternateScreen, LeaveAlternateScreen},
};
use ratatui::{
    backend::CrosstermBackend,
    layout::{Constraint, Direction, Layout, Rect},
    style::{Color, Modifier, Style},
    text::{Line, Span},
    widgets::{Block, Borders, Clear, List, ListItem, Paragraph, Row, Table, TableState},
    Frame, Terminal,
};
use reqwest::blocking::Client;
use serde_json::{json, Value};
use std::io;
use std::time::{Duration, Instant};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ActivePanel {
    Containers,
    Images,
    Volumes,
    Networks,
}

impl ActivePanel {
    pub fn next(self) -> Self {
        match self {
            Self::Containers => Self::Images,
            Self::Images => Self::Volumes,
            Self::Volumes => Self::Networks,
            Self::Networks => Self::Containers,
        }
    }
}

#[derive(Debug, Clone)]
pub struct CreateModal {
    pub open: bool,
    pub field_idx: usize,
    pub name: String,
    pub image: String,
    pub command: String,
    pub cpu: String,
    pub memory_mb: String,
}

impl Default for CreateModal {
    fn default() -> Self {
        Self {
            open: false,
            field_idx: 0,
            name: String::new(),
            image: "alpine:latest".to_string(),
            command: "sleep 60".to_string(),
            cpu: "0.5".to_string(),
            memory_mb: "128".to_string(),
        }
    }
}

pub struct TuiApp {
    pub base_url: String,
    pub client: Client,
    pub panel: ActivePanel,
    pub containers: Vec<Value>,
    pub images: Vec<Value>,
    pub volumes: Vec<Value>,
    pub hosts: Vec<Value>,
    pub sandboxes: Vec<Value>,
    pub logs: Vec<String>,
    pub stats: Value,
    pub c_state: TableState,
    pub i_state: TableState,
    pub v_state: TableState,
    pub n_state: TableState,
    pub modal: CreateModal,
    pub status_msg: String,
}

impl TuiApp {
    pub fn new(base_url: String, client: Client) -> Self {
        let mut app = Self {
            base_url,
            client,
            panel: ActivePanel::Containers,
            containers: Vec::new(),
            images: Vec::new(),
            volumes: Vec::new(),
            hosts: Vec::new(),
            sandboxes: Vec::new(),
            logs: Vec::new(),
            stats: Value::Null,
            c_state: TableState::default(),
            i_state: TableState::default(),
            v_state: TableState::default(),
            n_state: TableState::default(),
            modal: CreateModal::default(),
            status_msg: "Conectado".to_string(),
        };
        app.c_state.select(Some(0));
        app.i_state.select(Some(0));
        app.v_state.select(Some(0));
        app.n_state.select(Some(0));
        app
    }

    fn fetch_json(&self, path: &str) -> Option<Value> {
        let url = format!("{}{}", self.base_url, path);
        let resp: Value = self.client.get(&url).send().ok()?.json().ok()?;
        Some(resp.get("data").cloned().unwrap_or(resp))
    }

    pub fn refresh(&mut self) {
        if let Some(v) = self.fetch_json("/api/v1/system/stats") {
            self.stats = v;
        }
        if let Some(Value::Array(arr)) = self.fetch_json("/api/v1/containers?per_page=100") {
            self.containers = arr;
        }
        if let Some(Value::Array(arr)) = self.fetch_json("/api/v1/images?per_page=100") {
            self.images = arr;
        }
        if let Some(Value::Array(arr)) = self.fetch_json("/api/v1/volumes?per_page=100") {
            self.volumes = arr;
        }
        if let Some(Value::Array(arr)) = self.fetch_json("/api/v1/network/hosts") {
            self.hosts = arr;
        }
        if let Some(Value::Array(arr)) = self.fetch_json("/api/v1/sandboxes?per_page=50") {
            self.sandboxes = arr;
        }
        self.refresh_selected_logs();
    }

    pub fn selected_container_id(&self) -> Option<i64> {
        let idx = self.c_state.selected()?;
        self.containers.get(idx)?.get("id")?.as_i64()
    }

    pub fn refresh_selected_logs(&mut self) {
        if let Some(cid) = self.selected_container_id() {
            if let Some(Value::Array(lines)) =
                self.fetch_json(&format!("/api/v1/containers/{cid}/logs/live"))
            {
                self.logs = lines
                    .into_iter()
                    .filter_map(|v| v.as_str().map(|s| s.to_string()))
                    .collect();
                return;
            }
        }
        self.logs.clear();
    }

    pub fn move_selection(&mut self, delta: isize) {
        let (state, len) = match self.panel {
            ActivePanel::Containers => (&mut self.c_state, self.containers.len()),
            ActivePanel::Images => (&mut self.i_state, self.images.len()),
            ActivePanel::Volumes => (&mut self.v_state, self.volumes.len()),
            ActivePanel::Networks => (&mut self.n_state, self.hosts.len().max(self.sandboxes.len())),
        };
        if len == 0 {
            state.select(None);
            return;
        }
        let cur = state.selected().unwrap_or(0) as isize;
        let next = (cur + delta).clamp(0, (len as isize) - 1) as usize;
        state.select(Some(next));
        if self.panel == ActivePanel::Containers {
            self.refresh_selected_logs();
        }
    }

    fn container_action(&mut self, action: &str) {
        if let Some(cid) = self.selected_container_id() {
            let res = if action == "delete" {
                self.client
                    .delete(format!("{}/api/v1/containers/{cid}", self.base_url))
                    .send()
            } else {
                self.client
                    .post(format!("{}/api/v1/containers/{cid}/{action}", self.base_url))
                    .send()
            };
            match res {
                Ok(r) if r.status().is_success() => {
                    self.status_msg = format!("Contenedor #{cid}: {action} OK");
                    self.refresh();
                }
                Ok(r) => self.status_msg = format!("Error HTTP {}", r.status()),
                Err(e) => self.status_msg = format!("Error: {e}"),
            }
        }
    }

    fn submit_create_modal(&mut self) {
        let cpu = self.modal.cpu.parse::<f64>().unwrap_or(0.5);
        let mem = self.modal.memory_mb.parse::<i64>().unwrap_or(128);
        let body = json!({
            "name": self.modal.name.trim(),
            "image": self.modal.image.trim(),
            "command": if self.modal.command.trim().is_empty() { Value::Null } else { json!(self.modal.command.trim()) },
            "cpu_limit": cpu,
            "memory_limit_mb": mem,
        });
        match self
            .client
            .post(format!("{}/api/v1/containers", self.base_url))
            .json(&body)
            .send()
        {
            Ok(r) if r.status().is_success() => {
                self.status_msg = format!("Contenedor '{}' creado", self.modal.name);
                self.modal.open = false;
                self.modal.name.clear();
                self.refresh();
            }
            Ok(r) => self.status_msg = format!("Error creando: HTTP {}", r.status()),
            Err(e) => self.status_msg = format!("Error: {e}"),
        }
    }
}

fn border_style(active: bool) -> Style {
    if active {
        Style::default().fg(Color::Rgb(249, 115, 22))
    } else {
        Style::default().fg(Color::DarkGray)
    }
}

fn draw_ui(f: &mut Frame, app: &mut TuiApp) {
    let root = Layout::default()
        .direction(Direction::Vertical)
        .constraints([
            Constraint::Length(3),
            Constraint::Min(10),
            Constraint::Length(2),
        ])
        .split(f.area());

    let driver_mode = app.stats["driver_mode"].as_str().unwrap_or("connecting");
    let os_name = app.stats["os_name"].as_str().unwrap_or("-");
    let header = Paragraph::new(Line::from(vec![
        Span::styled(
            " RustiContainer TUI ",
            Style::default()
                .fg(Color::Rgb(249, 115, 22))
                .add_modifier(Modifier::BOLD),
        ),
        Span::raw(format!(" | {} | Driver: {} ({}) | {}", app.base_url, os_name, driver_mode, app.status_msg)),
    ]))
    .block(Block::default().borders(Borders::ALL).title("Runtime"));
    f.render_widget(header, root[0]);

    let body = Layout::default()
        .direction(Direction::Horizontal)
        .constraints([Constraint::Percentage(62), Constraint::Percentage(38)])
        .split(root[1]);

    let left = Layout::default()
        .direction(Direction::Vertical)
        .constraints([
            Constraint::Percentage(34),
            Constraint::Percentage(22),
            Constraint::Percentage(22),
            Constraint::Percentage(22),
        ])
        .split(body[0]);

    // 1) Containers
    let c_rows: Vec<Row> = app
        .containers
        .iter()
        .map(|c| {
            let st = c["status"].as_str().unwrap_or("-");
            let st_style = if st == "running" {
                Style::default().fg(Color::Green)
            } else {
                Style::default().fg(Color::Gray)
            };
            Row::new(vec![
                format!("#{}", c["id"].as_i64().unwrap_or(0)),
                c["name"].as_str().unwrap_or("-").to_string(),
                c["image"].as_str().unwrap_or("-").to_string(),
                st.to_string(),
            ])
            .style(st_style)
        })
        .collect();
    let c_table = Table::new(
        c_rows,
        [
            Constraint::Length(5),
            Constraint::Percentage(32),
            Constraint::Percentage(40),
            Constraint::Percentage(20),
        ],
    )
    .header(Row::new(["ID", "Name", "Image", "Status"]).style(Style::default().fg(Color::Yellow)))
    .block(
        Block::default()
            .borders(Borders::ALL)
            .border_style(border_style(app.panel == ActivePanel::Containers))
            .title("[1] Containers"),
    )
    .row_highlight_style(Style::default().bg(Color::Rgb(30, 41, 59)).add_modifier(Modifier::BOLD));
    f.render_stateful_widget(c_table, left[0], &mut app.c_state);

    // 2) Images
    let i_rows: Vec<Row> = app
        .images
        .iter()
        .map(|i| {
            Row::new(vec![
                format!("#{}", i["id"].as_i64().unwrap_or(0)),
                i["tag"].as_str().unwrap_or("-").to_string(),
                format!("{:.1} KB", i["size_bytes"].as_f64().unwrap_or(0.0) / 1024.0),
            ])
        })
        .collect();
    let i_table = Table::new(
        i_rows,
        [Constraint::Length(5), Constraint::Percentage(65), Constraint::Percentage(28)],
    )
    .header(Row::new(["ID", "Tag", "Size"]).style(Style::default().fg(Color::Yellow)))
    .block(
        Block::default()
            .borders(Borders::ALL)
            .border_style(border_style(app.panel == ActivePanel::Images))
            .title("[2] Images"),
    )
    .row_highlight_style(Style::default().bg(Color::Rgb(30, 41, 59)));
    f.render_stateful_widget(i_table, left[1], &mut app.i_state);

    // 3) Volumes
    let v_rows: Vec<Row> = app
        .volumes
        .iter()
        .map(|v| {
            Row::new(vec![
                format!("#{}", v["id"].as_i64().unwrap_or(0)),
                v["name"].as_str().unwrap_or("-").to_string(),
                v["mount_path"].as_str().unwrap_or("-").to_string(),
            ])
        })
        .collect();
    let v_table = Table::new(
        v_rows,
        [Constraint::Length(5), Constraint::Percentage(30), Constraint::Percentage(65)],
    )
    .header(Row::new(["ID", "Volume", "Path"]).style(Style::default().fg(Color::Yellow)))
    .block(
        Block::default()
            .borders(Borders::ALL)
            .border_style(border_style(app.panel == ActivePanel::Volumes))
            .title("[3] Volumes"),
    )
    .row_highlight_style(Style::default().bg(Color::Rgb(30, 41, 59)));
    f.render_stateful_widget(v_table, left[2], &mut app.v_state);

    // 4) Networks & Sandboxes
    let n_rows: Vec<Row> = app
        .hosts
        .iter()
        .map(|h| {
            Row::new(vec![
                h["container_name"].as_str().unwrap_or("-").to_string(),
                h["ip_address"].as_str().unwrap_or("-").to_string(),
                h["hostname"].as_str().unwrap_or("-").to_string(),
            ])
        })
        .collect();
    let n_table = Table::new(
        n_rows,
        [Constraint::Percentage(30), Constraint::Percentage(25), Constraint::Percentage(45)],
    )
    .header(Row::new(["Container", "IP", "DNS"]).style(Style::default().fg(Color::Yellow)))
    .block(
        Block::default()
            .borders(Borders::ALL)
            .border_style(border_style(app.panel == ActivePanel::Networks))
            .title(format!("[4] Networks & Sandboxes ({})", app.sandboxes.len())),
    )
    .row_highlight_style(Style::default().bg(Color::Rgb(30, 41, 59)));
    f.render_stateful_widget(n_table, left[3], &mut app.n_state);

    // Right panel: Live Logs
    let log_items: Vec<ListItem> = if app.logs.is_empty() {
        vec![ListItem::new("(Sin logs en el contenedor seleccionado)")]
    } else {
        app.logs.iter().map(|l| ListItem::new(l.as_str())).collect()
    };
    let logs_widget = List::new(log_items).block(
        Block::default()
            .borders(Borders::ALL)
            .title("Live Logs (stdout/stderr)"),
    );
    f.render_widget(logs_widget, body[1]);

    // Footer shortcuts + metrics
    let cpu = app.stats["cpu_usage_percent"].as_f64().unwrap_or(0.0);
    let ram_used = app.stats["memory_used_mb"].as_i64().unwrap_or(0);
    let ram_tot = app.stats["memory_total_mb"].as_i64().unwrap_or(0);
    let footer = Paragraph::new(format!(
        " c: create | s: start | x: stop | r: restart | d: delete | Tab: panel | R: refresh | q: quit   ||   CPU: {:.1}%  RAM: {}/{} MB",
        cpu, ram_used, ram_tot
    ))
    .style(Style::default().fg(Color::Cyan));
    f.render_widget(footer, root[2]);

    // Create Container Modal
    if app.modal.open {
        let area = centered_rect(54, 48, f.area());
        f.render_widget(Clear, area);
        let fields = [
            ("Name", &app.modal.name),
            ("Image", &app.modal.image),
            ("Command", &app.modal.command),
            ("CPU", &app.modal.cpu),
            ("RAM (MB)", &app.modal.memory_mb),
        ];
        let lines: Vec<Line> = fields
            .iter()
            .enumerate()
            .map(|(i, (lbl, val))| {
                let active = i == app.modal.field_idx;
                let prefix = if active { "> " } else { "  " };
                let style = if active {
                    Style::default().fg(Color::Rgb(249, 115, 22)).add_modifier(Modifier::BOLD)
                } else {
                    Style::default()
                };
                Line::from(Span::styled(format!("{prefix}{lbl:<10}: {val}"), style))
            })
            .collect();
        let mut all_lines = lines;
        all_lines.push(Line::from(""));
        all_lines.push(Line::from(Span::styled(
            " [Tab] campo | [Enter] Crear | [Esc] Cancelar",
            Style::default().fg(Color::DarkGray),
        )));
        let modal_p = Paragraph::new(all_lines).block(
            Block::default()
                .borders(Borders::ALL)
                .border_style(Style::default().fg(Color::Rgb(249, 115, 22)))
                .title("Create Container"),
        );
        f.render_widget(modal_p, area);
    }
}

fn centered_rect(percent_x: u16, percent_y: u16, r: Rect) -> Rect {
    let popup_layout = Layout::default()
        .direction(Direction::Vertical)
        .constraints([
            Constraint::Percentage((100 - percent_y) / 2),
            Constraint::Percentage(percent_y),
            Constraint::Percentage((100 - percent_y) / 2),
        ])
        .split(r);
    Layout::default()
        .direction(Direction::Horizontal)
        .constraints([
            Constraint::Percentage((100 - percent_x) / 2),
            Constraint::Percentage(percent_x),
            Constraint::Percentage((100 - percent_x) / 2),
        ])
        .split(popup_layout[1])[1]
}

pub fn run_tui(base_url: String, client: Client) -> Result<(), Box<dyn std::error::Error>> {
    enable_raw_mode()?;
    let mut stdout = io::stdout();
    execute!(stdout, EnterAlternateScreen)?;
    let backend = CrosstermBackend::new(stdout);
    let mut terminal = Terminal::new(backend)?;

    let mut app = TuiApp::new(base_url, client);
    app.refresh();
    let mut last_tick = Instant::now();

    loop {
        terminal.draw(|f| draw_ui(f, &mut app))?;

        if event::poll(Duration::from_millis(200))? {
            if let Event::Key(key) = event::read()? {
                if key.kind != KeyEventKind::Press {
                    continue;
                }
                if app.modal.open {
                    match key.code {
                        KeyCode::Esc => app.modal.open = false,
                        KeyCode::Tab => app.modal.field_idx = (app.modal.field_idx + 1) % 5,
                        KeyCode::Enter => app.submit_create_modal(),
                        KeyCode::Backspace => {
                            let target = match app.modal.field_idx {
                                0 => &mut app.modal.name,
                                1 => &mut app.modal.image,
                                2 => &mut app.modal.command,
                                3 => &mut app.modal.cpu,
                                _ => &mut app.modal.memory_mb,
                            };
                            target.pop();
                        }
                        KeyCode::Char(ch) => {
                            let target = match app.modal.field_idx {
                                0 => &mut app.modal.name,
                                1 => &mut app.modal.image,
                                2 => &mut app.modal.command,
                                3 => &mut app.modal.cpu,
                                _ => &mut app.modal.memory_mb,
                            };
                            target.push(ch);
                        }
                        _ => {}
                    }
                } else {
                    match key.code {
                        KeyCode::Char('q') => break,
                        KeyCode::Tab => app.panel = app.panel.next(),
                        KeyCode::Char('1') => app.panel = ActivePanel::Containers,
                        KeyCode::Char('2') => app.panel = ActivePanel::Images,
                        KeyCode::Char('3') => app.panel = ActivePanel::Volumes,
                        KeyCode::Char('4') => app.panel = ActivePanel::Networks,
                        KeyCode::Down | KeyCode::Char('j') => app.move_selection(1),
                        KeyCode::Up | KeyCode::Char('k') => app.move_selection(-1),
                        KeyCode::Char('c') => {
                            app.modal.open = true;
                            app.modal.field_idx = 0;
                        }
                        KeyCode::Char('s') => app.container_action("start"),
                        KeyCode::Char('x') => app.container_action("stop"),
                        KeyCode::Char('r') => app.container_action("restart"),
                        KeyCode::Char('d') => app.container_action("delete"),
                        KeyCode::Char('R') => app.refresh(),
                        _ => {}
                    }
                }
            }
        }

        if last_tick.elapsed() >= Duration::from_secs(2) {
            app.refresh();
            last_tick = Instant::now();
        }
    }

    disable_raw_mode()?;
    execute!(terminal.backend_mut(), LeaveAlternateScreen)?;
    terminal.show_cursor()?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn tui_panel_cycling_and_selection_work() {
        let mut app = TuiApp::new("http://127.0.0.1:4700".to_string(), Client::new());
        assert_eq!(app.panel, ActivePanel::Containers);
        app.panel = app.panel.next();
        assert_eq!(app.panel, ActivePanel::Images);
        app.panel = app.panel.next();
        assert_eq!(app.panel, ActivePanel::Volumes);
        app.panel = app.panel.next();
        assert_eq!(app.panel, ActivePanel::Networks);
        app.panel = app.panel.next();
        assert_eq!(app.panel, ActivePanel::Containers);

        app.containers = vec![json!({"id": 10, "name": "a"}), json!({"id": 20, "name": "b"})];
        app.c_state.select(Some(0));
        assert_eq!(app.selected_container_id(), Some(10));
        app.move_selection(1);
        assert_eq!(app.selected_container_id(), Some(20));
    }
}
