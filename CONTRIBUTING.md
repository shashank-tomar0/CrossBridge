# Contributing to CrossBridge

## Development Setup

### Prerequisites
- Rust 1.75+ with cargo
- Node.js 18+ (for desktop app)
- Android Studio (for mobile app)

### Building the Core Library
```bash
cd crates/core
cargo build
cargo test
```

### Building the Desktop App
```bash
cd desktop
npm install
npm run tauri dev
```

### Building the Android App
```bash
cd android
./gradlew assembleDebug
```

## Code Style
- Rust: `cargo fmt` and `cargo clippy`
- TypeScript: Prettier + ESLint
- Kotlin: ktlint

## Testing
All new features must include unit tests. Integration tests should cover the full protocol flow.

## Architecture Decisions
Before making significant changes, please:
1. Open an issue describing the problem
2. Discuss the proposed solution
3. Submit a PR with tests

## Security
See `SECURITY.md` for vulnerability reporting process.