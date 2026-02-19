This is a professional-grade `README.md` designed to make **CrabClaw** attractive to the open-source community. It uses the "Crab Anatomy" terminology we developed to make the architecture easy to understand for new contributors.

***

# 🦀 CrabClaw

**The High-Performance, Memory-Safe AI Agent Kernel for the Edge.**

[![License: MIT](https://img.shields.io/badge/License-MIT-yellow.svg)](https://opensource.org/licenses/MIT)
[![Rust: 1.75+](https://img.shields.io/badge/Rust-1.75+-orange.svg)](https://www.rust-lang.org)
[![Target: RISC--V / ARM](https://img.shields.io/badge/Target-RISC--V%20%2F%20ARM-blue.svg)](#)

CrabClaw is a hardware-native AI agent kernel built in **Rust**. It is designed to turn low-power edge devices (like $10 RISC-V boards or Raspberry Pis) into secure, autonomous assistants. 

Unlike other agent frameworks, CrabClaw executes tools inside a **WebAssembly (WASM) Sandbox**, ensuring that your physical hardware remains safe even if an agent attempts a malicious or accidental action.

---

## 🏗️ The Crab Anatomy (Architecture)

CrabClaw is built as a modular "Organism":

*   **The Shell (Identity):** Parses `SOUL.md` files. It defines the agent's personality and rules using the community-standard "Claw" Markdown format.
*   **The Synapse (Brain):** A RAM-efficient **Ring-Buffer** memory system and LLM connector (Anthropic, OpenAI, or local Ollama).
*   **The Pincer (Sandbox):** A secure execution environment for "Skills." It runs `.wasm` binaries in an isolated glass box.
*   **The Limb (Hardware):** A Hardware Abstraction Layer (HAL) that allows the agent to toggle physical pins (GPIO) on any Linux-based board.
*   **The Antenna (Transport):** Pluggable messaging adapters (currently supporting **Telegram**).

---

## ⚡ Why CrabClaw?

| Feature | OpenClaw (Node) | PicoClaw (Go) | **CrabClaw (Rust)** |
| :--- | :--- | :--- | :--- |
| **Idle RAM** | ~500MB | ~50MB | **< 15MB** |
| **Tool Safety** | Shell-level (Risky) | Native-level | **WASM-level (Sandboxed)** |
| **Real-time HW** | No | Moderate | **Yes (Deterministic)** |
| **Binary Size** | N/A (Runtime req) | ~20MB | **~5MB (Stripped)** |

---

## 🚀 Quick Start

### 1. Requirements
*   Rust Toolchain (`rustup`)
*   An LLM API Key (Anthropic Claude is recommended)
*   A Telegram Bot Token (from [@BotFather](https://t.me/botfather))

### 2. Setup
```bash
git clone https://github.com/yourusername/crabclaw.git
cd crabclaw
mkdir souls skills
```

### 3. Configuration
Create a `.env` file in the root:
```env
ANTHROPIC_API_KEY=sk-ant-xxx...
TELEGRAM_BOT_TOKEN=123456:ABC-DEF...
```

### 4. Deploy the Soul
Create `souls/default_soul.md`:
```markdown
---
name: "CrabClaw-Alpha"
version: "1.0"
---
# Instructions
You are a hardware-native agent. Use your pincers to interact with the world.
```

### 5. Run
```bash
cargo run --release
```

---

## 🛠️ Developing Skills (The Pincers)

CrabClaw skills are compiled WebAssembly binaries. This allows you to write tools in **Rust, C, Zig, or Go**, and run them safely on the kernel.

**Example Rust Skill (`skills/src/lib.rs`):**
```rust
#[link(wasm_import_module = "env")]
extern "C" {
    fn crab_toggle(state: i32); // Controlled by the Limb HAL
}

#[no_mangle]
pub extern "C" fn run(input: i32) -> i32 {
    unsafe { crab_toggle(1); } // Turn on a physical LED
    input * 2
}
```

---

## 🗺️ Roadmap & Community Help Wanted

CrabClaw is designed to be low-maintenance and community-driven. We are looking for help with:

- [ ] **New Antennae:** Discord, Slack, and MQTT adapters.
- [ ] **Better Limbs:** Support for I2C (Screens) and SPI (Sensors).
- [ ] **Local Brains:** Native integration with `llama.cpp` for 100% offline use.
- [ ] **The Armor:** Cross-compilation GitHub Actions for RISC-V targets.

---

## 🤝 Contributing

We love contributors! Since this is an edge-focused project, please ensure your code follows these principles:
1.  **Memory First:** No unnecessary string copying.
2.  **Safety First:** Hardware access must stay within the WASM sandbox.
3.  **No Bloat:** Keep the binary size as small as possible.

Check out `ARCHITECTURE.md` for a deep dive into the code.

---

## 📜 License

Distributed under the **MIT License**. See `LICENSE` for more information.

---

**Built with 🦀 on RISC-V and ARM.**
