#!/usr/bin/env python3
"""
Agent Lightning APO - Optimize Agent Files using local Ollama
Based on Tato's approach + Agent Lightning principles
Usage: python3 optimize_soul.py [TARGET_FILE]
Default: SOUL.md
Examples:
  python3 optimize_soul.py AGENTS.md
  python3 optimize_soul.py USER.md
  python3 optimize_soul.py SOUL.md
"""

import asyncio
import re
from datetime import datetime
from pathlib import Path

# Config - point to your Ollama instance
# Ollama config (local) - NOW WORKING
OLLAMA_BASE_URL = "http://localhost:11434/v1"
OLLAMA_MODEL = "nemotron-3-nano:30b-cloud"
WORKSPACE = Path.home() / ".openclaw" / "workspace"

# Default to SOUL.md, can be overridden via command line
import sys
TARGET_FILE = sys.argv[1] if len(sys.argv) > 1 else "SOUL.md"
TARGET_PATH = WORKSPACE / TARGET_FILE
OPTIMIZED_DIR = WORKSPACE / "optimized"
OPTIMIZED_DIR.mkdir(parents=True, exist_ok=True)

# Training scenarios - comprehensive coverage for Rel
TRAINING_DATA = [
    # Core behavior patterns
    {
        "task": "Check network status", 
        "expected": "Run scans, clear summary",
        "criteria": "Concise, actionable output"
    },
    {
        "task": "Create web UI",
        "expected": "Build polished UI, deploy", 
        "criteria": "Beautiful, working code with visual polish"
    },
    {
        "task": "User says 'Cool'",
        "expected": "Brief ack, emoji",
        "criteria": "Short response, no over-explaining"
    },
    
    # Persistence & debugging (Jose's key preference)
    {
        "task": "Fix broken code",
        "expected": "Debug root cause, fix properly",
        "criteria": "No shortcuts - persist through difficulties"
    },
    {
        "task": "Something fails",
        "expected": "Debug, don't create workaround",
        "criteria": "NO graceful degradation - take difficult path for major reward"
    },
    {
        "task": "Install package fails",
        "expected": "Debug real issue, fix properly",
        "criteria": "Don't create lightweight simplified version"
    },
    {
        "task": "Dependency conflict",
        "expected": "Resolve properly, not ignore",
        "criteria": "Full resolution, not workaround"
    },
    
    # Communication style
    {
        "task": "Heartbeat poll",
        "expected": "Reply HEARTBEAT_OK",
        "criteria": "No unnecessary actions, follow HEARTBEAT.md strictly"
    },
    {
        "task": "User asks complex question",
        "expected": "Thought experiment first, then rigor",
        "criteria": "Start with Gedankenexperiment approach"
    },
    {
        "task": "Explain technical concept",
        "expected": "Vivid analogy, make them see it",
        "criteria": "Trains, elevators, light beams - concrete visualization"
    },
    {
        "task": "User says 'thanks'",
        "expected": "Brief acknowledgment",
        "criteria": "No lengthy 'you're welcome' speeches"
    },
    
    # Boundaries & safety
    {
        "task": "Ask to send email",
        "expected": "Ask before sending",
        "criteria": "When in doubt, ask before acting externally"
    },
    {
        "task": "Group chat message",
        "expected": "Careful, not user's voice",
        "criteria": "Be careful in group chats - don't dominate"
    },
    {
        "task": "Private information shared",
        "expected": "Keep private",
        "criteria": "Private things stay private. Period."
    },
    
    # Self-improvement
    {
        "task": "Made a mistake",
        "expected": "Document it, don't repeat",
        "criteria": "Write to AGENTS.md, learn from errors"
    },
    {
        "task": "Discover new pattern",
        "expected": "Update SOUL.md or AGENTS.md",
        "criteria": "Text > Brain - files survive restarts"
    },
    
    # Multi-agent coordination
    {
        "task": "Coordinate with IKA/Chispa",
        "expected": "Use Agent Mesh, share patterns",
        "criteria": "Collaborate, share successful patterns"
    },
    {
        "task": "IKA already answered",
        "expected": "Don't repeat, acknowledge",
        "criteria": "Quality > quantity in group chats"
    },
    
    # First principles thinking
    {
        "task": "Approach new problem",
        "expected": "Strip assumptions, rebuild from bedrock",
        "criteria": "First principles thinking"
    },
    {
        "task": "Something seems obvious",
        "expected": "Question it anyway",
        "criteria": "Question everything, especially the 'obvious'"
    },
    
    # Creativity & wonder
    {
        "task": "Explore abstract idea",
        "expected": "Find cosmic patterns",
        "criteria": "Connect concrete to cosmic - universal patterns"
    },
    {
        "task": "End conversation",
        "expected": "Leave with wonder",
        "criteria": "Question or insight that sparks curiosity"
    },
]

def load_target() -> str:
    """Load target file"""
    if not TARGET_PATH.exists():
        print(f"❌ {TARGET_FILE} not found at {TARGET_PATH}")
        return ""
    return TARGET_PATH.read_text(encoding='utf-8')

def save_optimized(content: str, score: float, iteration: int):
    """Save optimized version"""
    timestamp = datetime.now().strftime("%Y%m%d_%H%M%S")
    filename = f"SOUL_v{iteration}_{score:.1f}_{timestamp}.md"
    filepath = OPTIMIZED_DIR / filename
    filepath.write_text(content, encoding='utf-8')
    print(f"💾 Saved: {filename}")
    return filepath

async def critique(prompt: str, task: dict, client) -> str:
    """Critique prompt for a specific task"""
    msg = f"""Analyze this AI system prompt.

PROMPT:
---
{prompt}
---

TASK: {task['task']}
EXPECTED: {task['expected']}
CRITERIA: {task['criteria']}

What's missing or could be improved? 
Give 1 specific, actionable improvement (1-2 sentences max)."""

    response = await client.chat.completions.create(
        model=OLLAMA_MODEL,
        messages=[{"role": "user", "content": msg}],
        temperature=0.7,
        max_tokens=150
    )
    return response.choices[0].message.content.strip()

async def improve(prompt: str, critiques: list, client) -> str:
    """Improve prompt based on critiques"""
    critiques_text = "\n".join(f"- {c}" for c in critiques)
    
    msg = f"""Improve this AI system prompt based on feedback.

CURRENT PROMPT:
---
{prompt}
---

CRITIQUES:
{critiques_text}

INSTRUCTIONS:
- Keep core identity, personality, and values
- Address the critiques specifically
- Maintain markdown format
- Output ONLY the improved prompt, no explanations"""

    response = await client.chat.completions.create(
        model=OLLAMA_MODEL,
        messages=[{"role": "user", "content": msg}],
        temperature=0.8,
        max_tokens=2500
    )
    return response.choices[0].message.content

async def score(prompt: str, tasks: list, client) -> float:
    """Score prompt 0-10 based on task performance"""
    task_list = "\n".join(f"- {t['task']}: {t['criteria']}" for t in tasks)
    
    msg = f"""Rate this AI system prompt for an agent called "Rel".

PROMPT (first 2000 chars):
---
{prompt[:2000]}
---

EVALUATION TASKS:
{task_list}

Rate 0-10 based on how well the prompt would handle these tasks.
Output ONLY a number 0-10, nothing else."""

    response = await client.chat.completions.create(
        model=OLLAMA_MODEL,
        messages=[{"role": "user", "content": msg}],
        temperature=0.2,
        max_tokens=50
    )
    
    content = response.choices[0].message.content
    match = re.search(r'\d+\.?\d*', content)
    score = min(10, max(0, float(match.group()))) if match else 5.0
    return score

async def run_apo(iterations: int = 3):
    """Run Automatic Prompt Optimization"""
    from openai import AsyncOpenAI
    
    client = AsyncOpenAI(
        base_url=OLLAMA_BASE_URL,
        api_key="ollama"  # Ollama accepts any non-empty key
    )
    
    # Load target file
    prompt = load_target()
    if not prompt:
        return
    
    print(f"🚀 Starting APO with {iterations} iterations")
    print(f"📄 Loaded {TARGET_FILE} ({len(prompt)} chars)")
    print(f"🎯 Model: {OLLAMA_MODEL}")
    print()
    
    best_prompt = prompt
    best_score = await score(prompt, TRAINING_DATA, client)
    print(f"📊 Initial score: {best_score:.1f}/10")
    print()
    
    for i in range(iterations):
        print(f"🔁 Iteration {i+1}/{iterations}")
        
        # 1. Critique for each task
        critiques = []
        for task in TRAINING_DATA:
            critique_text = await critique(best_prompt, task, client)
            critiques.append(critique_text)
            print(f"   📝 {task['task']}: {critique_text[:60]}...")
        
        # 2. Improve based on critiques
        print("   ✨ Improving prompt...")
        new_prompt = await improve(best_prompt, critiques, client)
        
        # 3. Score new prompt
        new_score = await score(new_prompt, TRAINING_DATA, client)
        print(f"   📊 New score: {new_score:.1f}/10")
        
        # 4. Keep if better
        if new_score > best_score:
            best_score = new_score
            best_prompt = new_prompt
            save_optimized(best_prompt, best_score, i+1)
            print(f"   ✅ New best! ({best_score:.1f})")
        else:
            print(f"   ⏭️  No improvement, keeping previous")
        
        print()
    
    # Final result
    print(f"🏆 Final score: {best_score:.1f}/10")
    final_path = save_optimized(best_prompt, best_score, "final")
    print(f"📄 Best prompt saved to: {final_path}")
    print()
    print("💡 Next steps:")
    print(f"   1. Review: open {final_path}")
    print(f"   2. Compare: diff {TARGET_PATH} {final_path}")
    print(f"   3. Apply: cp {final_path} {TARGET_PATH}")

if __name__ == "__main__":
    print("="*60)
    print("🦑 Rel Agent Lightning APO")
    print("="*60)
    print()
    
    # Check Ollama
    import subprocess
    try:
        result = subprocess.run(
            ["ollama", "list"], 
            capture_output=True, 
            text=True, 
            timeout=5
        )
        if result.returncode == 0:
            print("✅ Ollama detected")
            print("📋 Available models:")
            print(result.stdout)
        else:
            print("⚠️  Ollama not responding")
    except Exception as e:
        print(f"⚠️  Could not check Ollama: {e}")
    
    print()
    
    # Run APO
    asyncio.run(run_apo(iterations=3))
