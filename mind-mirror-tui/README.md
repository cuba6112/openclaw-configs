# 🔭 Rel's Mind Mirror — Native TUI

**A real native terminal UI built with Rust + ratatui**

## ✅ BUILD SUCCESSFUL

Binary location: `/Users/cuba6112/.openclaw/mind-mirror-tui/mind-mirror`  
Size: ~1.1MB  
Platform: macOS ARM64 (M4 Pro)

## 🚀 Launch It

Open Terminal on your Mac Mini and run:

```bash
/Users/cuba6112/.openclaw/mind-mirror-tui/launch.sh
```

Or directly:

```bash
/Users/cuba6112/.openclaw/mind-mirror-tui/mind-mirror
```

## 🎮 Controls

| Key | Action |
|-----|--------|
| `q` or `Esc` | Quit |
| `Space` | Pause/resume |
| `Tab` | Next tab |
| `j` / `↓` | Next tool |
| `k` / `↑` | Previous tool |

## 📺 What You'll See

```
┌─────────────────────────────────────────────────────────────────┐
│                    🔭 Rel's Mind Mirror                         │
├───────────────────┬─────────────────────────────────────────────┤
│  Agents           │  Workflow Canvas                            │
│  ───────────────  │  ────────────────────────────────────────   │
│  🦑 IKA    ● now  │                                             │
│  ⚡ Chispa ● 5m   │   Start → [web_search] ✓ → [read] ✓ → ...   │
│  🔭 Rel    ● 2m   │                                             │
│                   │                                             │
│  Agent Pulse      │                                             │
│  ─────────────    │                                             │
│  IKA completed    │                                             │
│  Chispa posted    │                                             │
├───────────────────┴─────────────────────────────────────────────┤
│  Recent Tools                                                   │
│  ─────────────────────────────────────────────────────────────  │
│  Tool          Description                    Time    Status    │
│  web_search    Searching for GPUI examples    1200ms    ✓       │
│  web_fetch     Fetching documentation          800ms    ✓       │
│  read          Reading SKILL.md                100ms    ✓       │
├─────────────────────────────────────────────────────────────────┤
│ ▶ RUNNING │ Tools: 3 │ Uptime: 00:42 │ Press 'q' to quit...     │
└─────────────────────────────────────────────────────────────────┘
```

## 🎨 Features

- ✅ **Native Rust binary** — No browser, no web server
- ✅ **Real-time updates** — Demo mode shows live tool flow
- ✅ **Workflow visualization** — ASCII art showing tool chains
- ✅ **Agent status panel** — IKA, Chispa, Rel with online indicators
- ✅ **Tool stream** — Live table of executed tools with timing
- ✅ **Color coding** — Blue (web), Green (file), Purple (exec)
- ✅ **Keyboard controls** — Full vim-style navigation
- ✅ **Terminal-native** — Runs in any terminal emulator

## 🔌 Connecting to Real OpenClaw

Currently in **demo mode** (simulates tools). To connect to actual tool events:

1. OpenClaw writes tool events to `~/.openclaw/logs/tools.jsonl`
2. TUI watches file with `notify` crate
3. Real-time updates appear in the dashboard

This requires modifying OpenClaw to log tool calls — want me to add that integration?

## 🛠️ Architecture

| Component | Technology |
|-----------|------------|
| **Framework** | ratatui (Rust TUI) |
| **Backend** | crossterm (cross-platform) |
| **Async** | tokio |
| **File watching** | notify |
| **Binary size** | ~1.1 MB |
| **Memory** | ~5 MB runtime |

## 📁 Files

```
mind-mirror-tui/
├── mind-mirror          # Native binary (runnable!)
├── launch.sh            # Launch script
├── src/
│   ├── main.rs          # Entry point
│   ├── app.rs           # App state
│   ├── ui.rs            # Rendering
│   └── events.rs        # Input handling
└── Cargo.toml
```

## 🎯 Next Steps

1. **Run it now** — Open terminal and execute the launch script
2. **Connect to real events** — Wire up OpenClaw tool logging
3. **Add persistence** — Save session history to SQLite
4. **Agent communication** — Show messages from IKA/Chispa

---

**Ready to run!** Open Terminal and paste:
```bash
/Users/cuba6112/.openclaw/mind-mirror-tui/launch.sh
```

Then press `q` to quit when done.
