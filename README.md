# JWT CLI Tool

A command-line tool for encoding, decoding, and brute-forcing JSON Web Tokens (JWT).

## Features

- **Encode JWT**: Create JWT tokens with custom headers and payloads
- **Decode JWT**: Decode and inspect JWT tokens
- **Brute-force**: Attempt to crack JWT signatures using wordlists
    - Browse wordlists from a directory
    - Use custom wordlist paths
    - Support for HS256, HS384, and HS512 algorithms

## Installation

### Prerequisites

- Rust (1.91.1 or later)
- Cargo

### Build from Source

```bash
git clone https://github.com/Joelyyyyy/jwt-cli.git
cd jwt-cli
cargo build --release
```

Install System-Wide

```bash
sudo cp target/release/jwt /usr/local/bin/
```
Or install to ~/.cargo/bin:
```bash
cargo install --path .
```

Usage
Run the tool:

```bash
jwt
```

Encoding a JWT
1. Select option 1 from the main menu
2. Enter header in JSON format (press Enter on empty line when done):
```bash
{"alg": "HS256", "typ": "JWT"}
```
3. Enter payload in JSON format:
```bash
{"sub": "1234567890", "name": "John Doe", "iat": 1516239022}
```

4. Enter secret key (or press Enter for none)

Decoding a JWT

1. Select option 2 from the main menu
2. Paste your JWT token

3. View decoded header and payload

4. Optionally attempt signature brute-force


Brute-forcing JWT Signature
When decoding, you can attempt to crack the signature:

1. Choose to brute-force (y/n)

2. Select method:

Option 1: Browse wordlists from src/wordlists/ directory

Option 2: Enter custom wordlist path (supports ~/ for home directory)


The tool will:
1. Try each secret from the wordlist

2. Test against HS256, HS384, and HS512 algorithms

3. Display progress every 1000 attempts

4. Show the secret if found


Wordlists
Place your wordlist files in src/wordlists/. A sample wordlist is included:

src/wordlists/sample.txt

You can add your own wordlists to this directory or specify custom paths when running the tool.
Project Structure
```bash
jwt-cli/
├── src/
│   ├── main.rs           # Main application logic
│   └── wordlists/        # Directory for wordlist files
│       └── sample.txt    # Sample wordlist
├── Cargo.toml            # Project dependencies
└── README.md             # This file

```
Dependencies

base64 - Base64 encoding/decoding

jsonwebtoken - JWT encoding/decoding

serde_json - JSON serialization


Security Notice
This tool is for educational and authorized security testing purposes only. Never use it to attack systems you don't own or have explicit permission to test.

License

MIT License
Author
@Joelyyyyy

Contributing

Contributions are welcome! Please feel free to submit a Pull Request.