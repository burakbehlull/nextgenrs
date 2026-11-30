# Changelog

All notable changes to this project will be documented in this file.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.0.0/),
and this project adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## [Unreleased]

### Planned
- Slash command registration and handling
- Prefix command system
- Hybrid commands (prefix + slash)
- Button handlers
- Modal handlers
- Select menu handlers
- File-based command loader
- Middleware system
- Caching layer
- Voice support

## [0.1.0] - 2024-11-30

### Added
- Initial release of nextgenrs 🦀
- Gateway (WebSocket) connection to Discord
- REST API client with full HTTP method support
- Basic Discord structures (User, Guild, Channel, Message, Interaction)
- Context API for unified message/interaction handling
- Gateway intents system with bitflags
- Permission system with bitflags
- Builder patterns for slash commands, embeds, and buttons
- Event system for dispatching Discord events
- Error handling with custom error types
- Logger utility with colored output
- Cooldown utility for rate limiting
- Async/await support with Tokio runtime
- Example bots (basic, slash commands)
- Comprehensive documentation
- MIT and Apache-2.0 dual licensing

### Features
- **Gateway**: WebSocket connection with auto-reconnect and heartbeat
- **REST**: HTTP client for Discord API v10
- **Structures**: Type-safe Discord entities
- **Builders**: Fluent API for creating Discord objects
- **Intents**: Gateway intents with bitflag operations
- **Permissions**: Permission flags for access control
- **Events**: Event-driven architecture
- **Async**: Full async/await support
- **Error Handling**: Comprehensive error types
- **Logging**: Colored console logging

### Documentation
- README with quick start guide
- GETTING_STARTED guide for new users
- ARCHITECTURE document explaining design
- API documentation via rustdoc
- Example projects

### Technical Details
- Rust Edition: 2021
- Minimum Rust Version: 1.70
- Dependencies:
  - tokio 1.35 (async runtime)
  - tokio-tungstenite 0.21 (WebSocket)
  - reqwest 0.11 (HTTP client)
  - serde 1.0 (serialization)
  - thiserror 1.0 (error handling)
  - tracing 0.1 (logging)

[Unreleased]: https://github.com/burakbehlull/nextgenrs/compare/v0.1.0...HEAD
[0.1.0]: https://github.com/burakbehlull/nextgenrs/releases/tag/v0.1.0
