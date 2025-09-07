# 🛡️ Guardian - File Integrity Monitor

A robust File Integrity Monitoring (FIM) tool built in **Rust**. Guardian creates cryptographic baselines of critical directories and detects unauthorized changes, additions, or deletions in real-time—essential for cybersecurity and system integrity.

## ✨ Features

- **🔍 Baseline Creation**: Generates SHA-256 hashes for all files in a target directory.
- **🚨 Real-Time Monitoring**: Detects and alerts on file changes, additions, and deletions.
- **🔐 Cryptographic Security**: Uses industry-standard SHA-256 hashing for integrity verification.
- **📁 JSON Storage**: Saves baselines in JSON format for easy auditing and versioning.
- **⏰ Timestamping**: Logs all events with precise timestamps for forensic analysis.
- **🛡️ Permission Awareness**: Handles system file permissions gracefully.

## 🚀 Getting Started

### Prerequisites

- Rust and Cargo installed on your system.

### Installation

1. Clone the repository:
```bash
git clone https://github.com/Osinemem1/guardian.git
cd guardian
