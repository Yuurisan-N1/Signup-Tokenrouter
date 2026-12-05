<div align="center">

<img width="100%" alt="header" src="https://capsule-render.vercel.app/api?type=waving&height=210&text=Signup%20Tokenrouter%20Bot&fontAlign=50&fontAlignY=36&fontSize=56&desc=Auto%20Signup%20%7C%20OTP%20Verify%20%7C%20API%20Key%20%7C%20Batch%20Create&descAlign=50&descAlignY=58"/>

<img alt="typing" src="https://readme-typing-svg.demolab.com?font=Inter&size=18&duration=3000&pause=650&center=true&vCenter=true&width=900&lines=Auto+Signup+via+Disposable+Inbox;Verification+Solver+%7C+OTP+from+Inbox;DeepSeek+API+Key+%7C+Apikey.txt;Batch+Create+%7C+Probe+%7C+Proxy+Support"/>

<p>
  <img alt="rust" src="https://img.shields.io/badge/Rust-2021-f74c00?logo=rust&logoColor=white"/>
  <img alt="platform" src="https://img.shields.io/badge/Platform-Tokenrouter-111111"/>
  <img alt="build" src="https://github.com/Yuurisan-N1/Signup-Tokenrouter/actions/workflows/build.yml/badge.svg"/>
  <img alt="proxy" src="https://img.shields.io/badge/Proxy-Supported-111111"/>
  <img alt="author" src="https://img.shields.io/badge/by-Yuurisandesu-111111"/>
</p>

<p>
  <b>Signup Tokenrouter Bot</b> is an account automation client for Tokenrouter.<br/>
  It opens a disposable mailbox, signs up a fresh account, passes the verification challenge through the solver, confirms the OTP from the inbox, and creates a DeepSeek API key that is appended to <code>Apikey.txt</code>. Use create mode to register any number of accounts in one run.<br/>
  Built and distributed by <b>Yuurisandesu</b>.
</p>

</div>

---

## Table of Contents

- [Requirements](#requirements)
- [Installation](#installation)
- [Configuration](#configuration)
- [Running the Bot](#running-the-bot)
- [Run Modes](#run-modes)
- [Features](#features)
- [File Structure](#file-structure)
- [Disclaimer](#disclaimer)

---

## Requirements

- Git
- A supported platform: Linux x86_64, Windows x86_64, or macOS Apple Silicon

No compiler or runtime is needed. The bot ships as a prebuilt binary.

---

## Installation

**Clone the repository:**

```bash
git clone https://github.com/Yuurisan-N1/Signup-Tokenrouter.git
cd Signup-Tokenrouter
```

**Download the binary for your platform from the latest release:**

https://github.com/Yuurisan-N1/Signup-Tokenrouter/releases/latest

| File | Platform | Link |
|---|---|---|
| `tokenrouter-bot-linux-x86_64` | Linux x86_64 | [Download](https://github.com/Yuurisan-N1/Signup-Tokenrouter/releases/latest/download/tokenrouter-bot-linux-x86_64) |
| `tokenrouter-bot-macos-aarch64` | macOS Apple Silicon | [Download](https://github.com/Yuurisan-N1/Signup-Tokenrouter/releases/latest/download/tokenrouter-bot-macos-aarch64) |
| `tokenrouter-bot-windows-x86_64` | Windows x86_64 | [Download](https://github.com/Yuurisan-N1/Signup-Tokenrouter/releases/latest/download/tokenrouter-bot-windows-x86_64) |

Place the downloaded binary in the same folder as `proxy.txt`, `config.json`, and `solver/solver.yaml`.

**Linux / macOS — mark executable:**

```bash
chmod +x tokenrouter-bot-linux-x86_64
```

---

## Configuration

### 1. Proxy (proxy.txt)

Fill `proxy.txt` with proxies, one per line (optional, leave empty to connect directly):

```
http://user:pass@host:port
socks5://user:pass@host:port
```

Proxies are assigned to accounts by index in round-robin order. Credentials are masked before logging.

### 2. Bot Settings (config.json)

`sleep_seconds` controls how many seconds the bot waits between cycles in run mode. The value is clamped between 60 and 86400 seconds. The default is 3600 (one hour). If `config.json` is missing it is created automatically.

### 3. Solver (solver/solver.yaml)

`solver/solver.yaml` holds the verification solver endpoint used during signup. The default URL is already set:

```yaml
solver:
  url: https://explorer-til-qld-agenda.trycloudflare.com
```

---

## Running the Bot

Make `run.sh` executable first (Linux / macOS):

```bash
chmod +x run.sh
```

Then choose a mode:

```bash
./run.sh create <n>     # sign up n accounts and append every key to Apikey.txt
./run.sh run            # run one cycle in foreground
./run.sh bg             # run in background, logs to tokenrouter-bot.log
./run.sh screen         # run in a detached screen session
./run.sh stop           # stop the background or screen session
./run.sh probe          # check stored keys and every proxy without signing up
./run.sh captcha        # test the solver endpoint and report the result
./run.sh selftest       # offline checks, no network
./run.sh build          # build from source (requires full Rust toolchain)
```

For background mode, tail the log anytime:

```bash
tail -f tokenrouter-bot.log
```

For screen mode, attach anytime:

```bash
screen -r tokenrouter-bot
```

Press `Ctrl+C` once to stop the bot cleanly when running in foreground.

### Manual run

```bash
# Linux / macOS
./tokenrouter-bot-linux-x86_64 create 5

# Windows
.\tokenrouter-bot-windows-x86_64.exe create 5
```

---

## Run Modes

| Mode | Command | Description |
|---|---|---|
| create | `./run.sh create <n>` | Sign up n accounts and append every key to Apikey.txt |
| run | `./run.sh run` | Run one cycle in foreground |
| bg | `./run.sh bg` | Same as run but in background with log file |
| screen | `./run.sh screen` | Same as run in a detached screen session |
| probe | `./run.sh probe` | Check stored keys and every proxy without signing up |
| captcha | `./run.sh captcha` | Test the solver endpoint and report the result |
| selftest | `./run.sh selftest` | Offline checks, no network |
| stop | `./run.sh stop` | Stop background or screen session |

---

## Features

### Auto Signup via Disposable Mailbox
The bot opens a disposable mailbox automatically for each new account and generates a random address to register with.

### Verification Solver
The signup form requires passing a verification challenge. The bot sends the challenge to the solver endpoint in `solver/solver.yaml` and completes it automatically without any manual step.

### OTP Verification
After the challenge passes the bot polls the disposable inbox until the verification code arrives and submits it to confirm the account.

### API Key Creation
After signup the bot creates a DeepSeek API key under the account and appends it to `Apikey.txt`. The key is logged in masked form. The account email, password, and key details are saved to `session.json`.

### Batch Create
Running `create <n>` signs up exactly n accounts one by one, writing each key to `Apikey.txt` as it completes. Each account uses its own proxy slot from `proxy.txt`.

### Probe Mode
Probe reads every stored account from `session.json` and checks whether its API key still reaches the server. The exit country of every proxy in `proxy.txt` is logged alongside each account.

### Captcha Test
Captcha mode runs the solver against the live challenge endpoint and reports the result. Use it to verify the solver URL is working before a batch create run.

### Proxy Support
Proxies are loaded from `proxy.txt` and assigned to accounts by position in round-robin order. Running without proxies is fully supported.

### Auto Countdown
After each cycle completes the bot shows a live `HH:MM:SS` countdown until the next cycle starts.

---

## File Structure

```text
Signup-Tokenrouter/
├── .github/
│   └── workflows/
│       └── build.yml                    # CI: 3-platform matrix build and test
├── assets/
│   ├── icon.ico                         # Windows binary icon
│   └── icon.png                         # App icon
├── solver/
│   └── solver.yaml                      # Verification solver endpoint URL
├── src/
│   ├── config/
│   │   ├── egress.rs                    # Proxy loader, picker, and masked display
│   │   ├── endpoints.rs                 # Base URLs and API path constants (distributed separately)
│   │   ├── mod.rs
│   │   ├── oracle.rs                    # Solver config loader
│   │   └── settings.rs                  # Config schema and sleep setting
│   ├── entry/
│   │   ├── args.rs                      # CLI mode selector
│   │   ├── banner.rs                    # ASCII banner and terminal title
│   │   ├── mod.rs
│   │   └── title.rs                     # Terminal title setter
│   ├── record/
│   │   ├── apikey.rs                    # Apikey.txt append and read
│   │   ├── mod.rs
│   │   └── session.rs                   # session.json load, add, and stamp
│   ├── runner/
│   │   ├── cycle.rs                     # Run and create mode loops, proxy reader
│   │   ├── flow.rs                      # Per-account signup flow (distributed separately)
│   │   └── mod.rs
│   ├── shared/
│   │   ├── faults/                      # Error types and result alias
│   │   ├── log/                         # Colored log helpers, countdown, masking
│   │   └── mod.rs
│   ├── site/
│   │   ├── graph/                       # GraphQL registration and OTP send
│   │   ├── keys.rs                      # API key creation request
│   │   ├── mailbox/                     # Disposable mailbox and inbox poller (distributed separately)
│   │   ├── mod.rs
│   │   └── profile.rs                   # Browser device profile builder
│   ├── solver/
│   │   ├── cap.rs                       # Verification challenge handler (distributed separately)
│   │   ├── mod.rs
│   │   ├── puzzle.rs                    # Slide puzzle solver
│   │   └── seal/                        # Solver secure channel (distributed separately)
│   └── main.rs                          # Entry point, Ctrl+C handler, mode dispatch
├── .gitignore
├── build.rs                             # Build script: embeds icon into Windows binary
├── Cargo.lock
├── Cargo.toml                           # Project manifest and dependencies
├── config.json                          # Sleep duration setting
├── HOWTO.txt                            # Quick start guide
├── LICENSE                              # GNU AGPL v3.0
├── Makefile                             # make targets: build, release, run, start, clean, size
├── proxy.txt                            # Proxy list (optional)
├── README.md                            # This file
├── run.sh                               # Run helper: create, run, bg, screen, probe, captcha, selftest, stop
├── Apikey.txt                           # Collected API keys, one per line (auto-generated)
└── session.json                         # Account credentials and key cache (auto-generated)
```

---

## Disclaimer

This tool is built for educational and technical exploration purposes. Use it wisely and at your own responsibility.

---

<div align="center">
<img width="100%" alt="footer" src="https://capsule-render.vercel.app/api?type=waving&height=120&section=footer"/>
</div>