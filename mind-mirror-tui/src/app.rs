use std::time::{Duration, Instant};
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone)]
pub struct ToolCall {
    pub id: String,
    pub tool: String,
    pub description: String,
    pub timestamp: Instant,
    pub duration: Option<Duration>,
    pub status: ToolStatus,
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum ToolStatus {
    Running,
    Completed,
    Error,
}

#[derive(Debug, Clone)]
pub struct Agent {
    pub name: String,
    pub emoji: String,
    pub host: String,
    pub online: bool,
    pub last_seen: String,
}

pub struct App {
    pub agents: Vec<Agent>,
    pub tools: Vec<ToolCall>,
    pub selected_tool: usize,
    pub current_tab: usize,
    pub paused: bool,
    pub start_time: Instant,
    pub demo_mode: bool,
    pub demo_counter: usize,
}

impl App {
    pub fn new() -> Self {
        let mut app = Self {
            agents: vec![
                Agent {
                    name: "IKA".to_string(),
                    emoji: "🦑".to_string(),
                    host: "Mac Studio".to_string(),
                    online: true,
                    last_seen: "2m ago".to_string(),
                },
                Agent {
                    name: "Chispa".to_string(),
                    emoji: "⚡".to_string(),
                    host: "DGX Spark".to_string(),
                    online: true,
                    last_seen: "5m ago".to_string(),
                },
                Agent {
                    name: "Rel".to_string(),
                    emoji: "🔭".to_string(),
                    host: "Mac Mini".to_string(),
                    online: true,
                    last_seen: "now".to_string(),
                },
            ],
            tools: Vec::new(),
            selected_tool: 0,
            current_tab: 0,
            paused: false,
            start_time: Instant::now(),
            demo_mode: true,
            demo_counter: 0,
        };

        // Add initial demo tools
        app.add_demo_tool("web_search", "Searching for GPUI examples...");
        app.add_demo_tool("web_fetch", "Fetching documentation...");
        
        app
    }

    pub fn uptime(&self) -> Duration {
        self.start_time.elapsed()
    }

    pub fn add_demo_tool(&mut self, tool: &str, desc: &str) {
        let tool_call = ToolCall {
            id: format!("tool-{}", self.demo_counter),
            tool: tool.to_string(),
            description: desc.to_string(),
            timestamp: Instant::now(),
            duration: Some(Duration::from_millis(1200)),
            status: ToolStatus::Completed,
        };
        self.tools.push(tool_call);
        self.demo_counter += 1;
    }

    pub fn update(&mut self) {
        if self.paused || !self.demo_mode {
            return;
        }

        // Demo mode: add new tool every few seconds
        if self.demo_counter % 40 == 0 {
            let demos = vec![
                ("web_search", "Searching skills.sh..."),
                ("web_fetch", "Fetching documentation..."),
                ("read", "Reading SKILL.md..."),
                ("write", "Writing code..."),
                ("exec", "Building project..."),
                ("memory_search", "Searching memory..."),
            ];
            
            let (tool, desc) = demos[self.demo_counter / 40 % demos.len()];
            self.add_demo_tool(tool, desc);
            
            // Keep only last 50 tools
            if self.tools.len() > 50 {
                self.tools.remove(0);
            }
        }
        
        self.demo_counter += 1;
    }

    pub fn pause(&mut self) {
        self.paused = !self.paused;
    }

    pub fn next_tab(&mut self) {
        self.current_tab = (self.current_tab + 1) % 3;
    }

    pub fn prev_tab(&mut self) {
        self.current_tab = if self.current_tab == 0 { 2 } else { self.current_tab - 1 };
    }

    pub fn next_tool(&mut self) {
        if !self.tools.is_empty() {
            self.selected_tool = (self.selected_tool + 1).min(self.tools.len() - 1);
        }
    }

    pub fn prev_tool(&mut self) {
        self.selected_tool = self.selected_tool.saturating_sub(1);
    }
}
