# dotCub — CubeScript Interpreter

A **CubeScript** interpreter written in Rust. Run `.cub` files natively on your machine.

---

## Features

- **Fast** — compiled with Rust for blazing performance
- **Cross-platform** — works on Linux, macOS, and Windows
- **Zero dependencies** — standalone binary after build
- **Easy to use** — simple CLI interface

---

## Installation

Choose any of the methods below. All options **do not require admin/root privileges**.

### Linux / macOS (Bash)

**Using `curl`:**

```bash
curl -fsSL https://raw.githubusercontent.com/vinh-not-real/dotCub-CubeScript-/main/install/install.sh | bash
```

**Using `wget`:**

```bash
wget -qO- https://raw.githubusercontent.com/vinh-not-real/dotCub-CubeScript-/main/install/install.sh | bash
```

### Windows (PowerShell)

```powershell
irm https://raw.githubusercontent.com/vinh-not-real/dotCub-CubeScript-/main/install/install.ps1 | iex
```

### Manual Build

1. **Clone** the repository:

   ```bash
   git clone https://github.com/vinh-not-real/dotCub-CubeScript-.git
   cd dotCub-CubeScript-
   ```

2. **Install prerequisites:**
   - [Git](https://git-scm.com/)
   - [Rust](https://rustup.rs/)

3. **Build from source:**

   ```bash
   cargo build --release
   ```

   > Ensure `rustc` and `cargo` are available in your `PATH` before building.

---

## Usage

Run a `.cub` file directly:

```bash
dotcub PATH/TO/FILE.cub
```

Or run via Cargo during development:

```bash
cargo run -- PATH/TO/FILE.cub
```

>[!WARNING]
>This run as an normal code so you can be get virus from an file on internet

---

## Project Structure

```
dotCub-CubeScript-/
├── install/           # One-click install scripts
│   ├── install.sh     # Bash installer (Linux/macOS)
│   └── install.ps1    # PowerShell installer (Windows)
├── src/               # Source code
├── Cargo.toml         # Rust manifest
└── README.md          # This file
```

---
## Coding with .cub

if you want to code with .cub, we will have an new wiki soon, now just open de source and find function in there

---
## Building & Developing

| Action            | Command                                |
| ----------------- | -------------------------------------- |
| Quick compile     | `cargo build`                          |
| Release build     | `cargo build --release`                |
| Check code        | `cargo check`                          |
| Run tests         | `cargo test`                           |
| Format code       | `cargo fmt`                            |
| Lint              | `cargo clippy`                         |

---

## Contributing

Contributions are welcome! Here's how you can help:

- Report bugs via [Issues](https://github.com/vinh-not-real/dotCub-CubeScript-/issues)
- Suggest new features
- Improve documentation
- Submit pull requests

---

## License

[MIT License](https://raw.githubusercontent.com/vinh-not-real/dotCub-CubeScript-/refs/heads/main/LICENSE)

Copyright (c) 2026 Vinh_not_real

Permission is hereby granted, free of charge, to any person obtaining a copy
of this software and associated documentation files (the "Software"), to deal
in the Software without restriction, including without limitation the rights
to use, copy, modify, merge, publish, distribute, sublicense, and/or sell
copies of the Software, and to permit persons to whom the Software is
furnished to do so, subject to the following conditions:

The above copyright notice and this permission notice shall be included in all
copies or substantial portions of the Software.

THE SOFTWARE IS PROVIDED "AS IS", WITHOUT WARRANTY OF ANY KIND, EXPRESS OR
IMPLIED, INCLUDING BUT NOT LIMITED TO THE WARRANTIES OF MERCHANTABILITY,
FITNESS FOR A PARTICULAR PURPOSE AND NONINFRINGEMENT. IN NO EVENT SHALL THE
AUTHORS OR COPYRIGHT HOLDERS BE LIABLE FOR ANY CLAIM, DAMAGES OR OTHER
LIABILITY, WHETHER IN AN ACTION OF CONTRACT, TORT OR OTHERWISE, ARISING FROM,
OUT OF OR IN CONNECTION WITH THE SOFTWARE OR THE USE OR OTHER DEALINGS IN THE
SOFTWARE.

---

*Built with [Rust](https://www.rust-lang.org/)*
