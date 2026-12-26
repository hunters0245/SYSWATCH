
use ratatui::{
    Frame,
    layout::{Constraint, Direction, Layout, Rect},
    style::{Color, Modifier, Style},
    widgets::{
        Block, Borders, Gauge, Paragraph, Row, Table,
    },
    text::Line,
};

use crate::app::App;

fn format_bytes(bytes: u64) -> String {
    let gb = bytes as f64 / 1024.0 / 1024.0 / 1024.0;

    if gb >= 1.0 {
        format!("{:.2} GB", gb)
    } else {
        format!("{:.2} MB", bytes as f64 / 1024.0 / 1024.0)
    }
}

fn uptime_text(seconds: u64) -> String {
    let days = seconds / 86400;
    let hours = (seconds % 86400) / 3600;
    let minutes = (seconds % 3600) / 60;

    format!("{}d {}h {}m", days, hours, minutes)
}

fn percentage(value: f32) -> u16 {
    value.clamp(0.0, 100.0) as u16
}

pub fn draw(frame: &mut Frame, app: &App) {
    let size = frame.area();

    let main_layout = Layout::default()
        .direction(Direction::Vertical)
        .constraints([
            Constraint::Length(3),
            Constraint::Length(4),
            Constraint::Length(7),
            Constraint::Min(8),
            Constraint::Length(2),
        ])
        .split(size);

    // HEADER
    let header = Paragraph::new(Line::from(vec![
        ratatui::text::Span::styled(
            " SYSWATCH ",
            Style::default()
                .fg(Color::Black)
                .bg(Color::Cyan)
                .add_modifier(Modifier::BOLD),
        ),
        ratatui::text::Span::styled(
            "  REAL-TIME SYSTEM MONITOR",
            Style::default()
                .fg(Color::Green)
                .add_modifier(Modifier::BOLD),
        ),
    ]))
    .block(Block::default().borders(Borders::ALL));

    frame.render_widget(header, main_layout[0]);

    // SYSTEM INFORMATION
    let info = Paragraph::new(vec![
        Line::from(format!(
            " Host: {}   OS: {} {}",
            app.data.hostname,
            app.data.os_name,
            app.data.os_version
        )),
        Line::from(format!(
            " Uptime: {}",
            uptime_text(app.data.uptime)
        )),
    ])
    .block(
        Block::default()
            .title(" SYSTEM INFORMATION ")
            .borders(Borders::ALL),
    );

    frame.render_widget(info, main_layout[1]);

    // CPU AND RAM
    let stats = Layout::default()
        .direction(Direction::Horizontal)
        .constraints([
            Constraint::Percentage(50),
            Constraint::Percentage(50),
        ])
        .split(main_layout[2]);

    let cpu = Gauge::default()
        .block(
            Block::default()
                .title(" CPU USAGE ")
                .borders(Borders::ALL),
        )
        .gauge_style(
            Style::default()
                .fg(Color::Green)
                .bg(Color::DarkGray),
        )
        .percent(percentage(app.data.cpu_usage))
        .label(format!("{:.1}%", app.data.cpu_usage));

    frame.render_widget(cpu, stats[0]);

    let ram_percent = if app.data.total_memory > 0 {
        (app.data.used_memory as f64
            / app.data.total_memory as f64
            * 100.0) as f32
    } else {
        0.0
    };

    let ram = Gauge::default()
        .block(
            Block::default()
                .title(" RAM USAGE ")
                .borders(Borders::ALL),
        )
        .gauge_style(
            Style::default()
                .fg(Color::Cyan)
                .bg(Color::DarkGray),
        )
        .percent(percentage(ram_percent))
        .label(format!(
            "{} / {}",
            format_bytes(app.data.used_memory),
            format_bytes(app.data.total_memory)
        ));

    frame.render_widget(ram, stats[1]);

    // DISK INFORMATION
    let disk_area = Layout::default()
        .direction(Direction::Horizontal)
        .constraints([
            Constraint::Percentage(100),
        ])
        .split(main_layout[3]);

    let disk_rows: Vec<Row> = app.data.disks
        .iter()
        .map(|disk| {
            let used = disk.total.saturating_sub(disk.available);

            Row::new(vec![
                disk.name.clone(),
                format_bytes(disk.total),
                format_bytes(used),
                format_bytes(disk.available),
            ])
        })
        .collect();

    let disk_table = Table::new(
        disk_rows,
        [
            Constraint::Percentage(30),
            Constraint::Percentage(25),
            Constraint::Percentage(25),
            Constraint::Percentage(20),
        ],
    )
    .header(
        Row::new(vec![
            "Mount",
            "Total",
            "Used",
            "Available",
        ])
        .style(
            Style::default()
                .fg(Color::Yellow)
                .add_modifier(Modifier::BOLD),
        ),
    )
    .block(
        Block::default()
            .title(" DISK MONITOR ")
            .borders(Borders::ALL),
    );

    frame.render_widget(disk_table, disk_area[0]);

    // PROCESS MONITOR
    let process_area = Rect {
        x: size.x,
        y: main_layout[3].y + main_layout[3].height,
        width: size.width,
        height: 0,
    };

    let _ = process_area;

    let process_rows: Vec<Row> = app.data.processes
        .iter()
        .map(|process| {
            Row::new(vec![
                process.pid.clone(),
                process.name.chars().take(25).collect::<String>(),
                format!("{:.1}%", process.cpu),
                format_bytes(process.memory),
            ])
        })
        .collect();

    let process_table = Table::new(
        process_rows,
        [
            Constraint::Length(10),
            Constraint::Percentage(50),
            Constraint::Percentage(20),
            Constraint::Percentage(20),
        ],
    )
    .header(
        Row::new(vec![
            "PID",
            "PROCESS",
            "CPU",
            "MEMORY",
        ])
        .style(
            Style::default()
                .fg(Color::Yellow)
                .add_modifier(Modifier::BOLD),
        ),
    )
    .block(
        Block::default()
            .title(" TOP PROCESSES ")
            .borders(Borders::ALL),
    );

    frame.render_widget(process_table, main_layout[3]);

    // FOOTER
    let footer = Paragraph::new(
        " Q: Quit  |  Auto refresh: 1 second  |  Built with Rust"
    )
    .style(
        Style::default()
            .fg(Color::Green)
            .add_modifier(Modifier::BOLD),
    );

    frame.render_widget(footer, main_layout[4]);
}
