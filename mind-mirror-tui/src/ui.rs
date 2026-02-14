use ratatui::{
    backend::Backend,
    layout::{Alignment, Constraint, Direction, Layout, Rect},
    style::{Color, Modifier, Style},
    text::{Line, Span},
    widgets::{
        Block, Borders, Cell, Paragraph, Row, Table, Wrap,
    },
    Frame,
};

use crate::app::{App, ToolStatus};

pub fn draw(f: &mut Frame, app: &App) {
    let chunks = Layout::default()
        .direction(Direction::Vertical)
        .margin(1)
        .constraints([
            Constraint::Length(3),
            Constraint::Min(10),
            Constraint::Length(12),
            Constraint::Length(1),
        ])
        .split(f.size());

    draw_header(f, app, chunks[0]);
    draw_main_content(f, app, chunks[1]);
    draw_tool_stream(f, app, chunks[2]);
    draw_status_bar(f, app, chunks[3]);
}

fn draw_header(f: &mut Frame, _app: &App, area: Rect) {
    let header = Paragraph::new("🔭 Rel's Mind Mirror")
        .style(Style::default().fg(Color::Cyan).add_modifier(Modifier::BOLD))
        .alignment(Alignment::Center)
        .block(Block::default().borders(Borders::ALL).border_style(Style::default().fg(Color::Cyan)));
    f.render_widget(header, area);
}

fn draw_main_content(f: &mut Frame, app: &App, area: Rect) {
    let chunks = Layout::default()
        .direction(Direction::Horizontal)
        .constraints([Constraint::Percentage(25), Constraint::Percentage(75)])
        .split(area);

    draw_agents_panel(f, app, chunks[0]);
    draw_workflow_canvas(f, app, chunks[1]);
}

fn draw_agents_panel(f: &mut Frame, app: &App, area: Rect) {
    let block = Block::default()
        .title(" Agents ")
        .borders(Borders::ALL)
        .border_style(Style::default().fg(Color::Blue));

    let agents: Vec<Line> = app
        .agents
        .iter()
        .map(|agent| {
            let status_color = if agent.online { Color::Green } else { Color::Red };
            let status = if agent.online { "●" } else { "○" };
            
            Line::from(vec![
                Span::styled(format!("{} ", agent.emoji), Style::default()),
                Span::styled(format!("{:<10}", agent.name), Style::default().add_modifier(Modifier::BOLD)),
                Span::styled(format!(" {} ", status), Style::default().fg(status_color)),
                Span::styled(format!("{}", agent.last_seen), Style::default().fg(Color::Gray)),
            ])
        })
        .collect();

    let agents_paragraph = Paragraph::new(agents)
        .block(block)
        .wrap(Wrap { trim: true });
    
    f.render_widget(agents_paragraph, area);
}

fn draw_workflow_canvas(f: &mut Frame, app: &App, area: Rect) {
    let block = Block::default()
        .title(" Workflow Canvas ")
        .borders(Borders::ALL)
        .border_style(Style::default().fg(Color::Magenta));

    let recent_tools = app.tools.iter().rev().take(8).collect::<Vec<_>>();
    
    let mut workflow_text = vec![
        Line::from(""),
        Line::from(vec![
            Span::styled("Start", Style::default().fg(Color::Green).add_modifier(Modifier::BOLD)),
            Span::raw(" → "),
        ]),
    ];

    for (i, tool) in recent_tools.iter().enumerate() {
        let color = match tool.tool.as_str() {
            "web_search" | "web_fetch" => Color::Blue,
            "read" | "write" => Color::Green,
            "exec" => Color::Magenta,
            _ => Color::Gray,
        };
        
        let status = match tool.status {
            ToolStatus::Running => " ◐",
            ToolStatus::Completed => " ✓",
            ToolStatus::Error => " ✗",
        };
        
        workflow_text.push(Line::from(vec![
            Span::styled(format!("[{}]", tool.tool), Style::default().fg(color)),
            Span::styled(status, Style::default().fg(Color::Yellow)),
            Span::raw(if i < recent_tools.len() - 1 { " → " } else { "" }),
        ]));
    }

    let workflow = Paragraph::new(workflow_text)
        .block(block)
        .alignment(Alignment::Center)
        .wrap(Wrap { trim: true });
    
    f.render_widget(workflow, area);
}

fn draw_tool_stream(f: &mut Frame, app: &App, area: Rect) {
    let block = Block::default()
        .title(" Recent Tools ")
        .borders(Borders::ALL)
        .border_style(Style::default().fg(Color::Yellow));

    let tools: Vec<Row> = app
        .tools
        .iter()
        .rev()
        .take(10)
        .map(|tool| {
            let color = match tool.tool.as_str() {
                "web_search" | "web_fetch" => Color::Blue,
                "read" | "write" => Color::Green,
                "exec" => Color::Magenta,
                "memory_search" => Color::Cyan,
                _ => Color::Gray,
            };

            let status = match tool.status {
                ToolStatus::Running => ("◐", Color::Yellow),
                ToolStatus::Completed => ("✓", Color::Green),
                ToolStatus::Error => ("✗", Color::Red),
            };

            let duration = tool
                .duration
                .map(|d| format!("{}ms", d.as_millis()))
                .unwrap_or_else(|| "-".to_string());

            Row::new(vec![
                Cell::from(Span::styled(format!(" {}", tool.tool), Style::default().fg(color))),
                Cell::from(tool.description.clone()),
                Cell::from(Span::styled(duration, Style::default().fg(Color::Gray))),
                Cell::from(Span::styled(status.0.to_string(), Style::default().fg(status.1))),
            ])
        })
        .collect();

    let table = Table::new(tools)
        .block(block)
        .header(
            Row::new(vec!["Tool", "Description", "Time", ""])
                .style(Style::default().add_modifier(Modifier::BOLD))
                .bottom_margin(1),
        )
        .widths(&[
            Constraint::Length(16),
            Constraint::Percentage(70),
            Constraint::Length(10),
            Constraint::Length(4),
        ]);

    f.render_widget(table, area);
}

fn draw_status_bar(f: &mut Frame, app: &App, area: Rect) {
    let uptime = app.uptime();
    let mins = uptime.as_secs() / 60;
    let secs = uptime.as_secs() % 60;
    
    let status = if app.paused { 
        "⏸ PAUSED" 
    } else { 
        "▶ RUNNING" 
    };

    let status_text = format!(
        " {} │ Tools: {} │ Uptime: {:02}:{:02} │ Press 'q' to quit, SPACE to pause ",
        status,
        app.tools.len(),
        mins,
        secs
    );

    let status_bar = Paragraph::new(status_text)
        .style(Style::default().fg(Color::White).bg(Color::Blue));
    
    f.render_widget(status_bar, area);
}
