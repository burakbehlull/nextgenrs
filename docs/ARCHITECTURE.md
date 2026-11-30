# nextgenrs Architecture

## 🏗️ Project Structure

```
nextgenrs/
├── src/
│   ├── lib.rs              # Library entry point, re-exports
│   ├── error.rs            # Error types
│   ├── client/
│   │   └── mod.rs          # App struct (main client)
│   ├── gateway/
│   │   └── mod.rs          # WebSocket connection to Discord
│   ├── rest/
│   │   └── mod.rs          # REST API client
│   ├── structures/
│   │   ├── mod.rs
│   │   ├── user.rs         # User entity
│   │   ├── guild.rs        # Guild (server) entity
│   │   ├── channel.rs      # Channel entity
│   │   ├── message.rs      # Message entity
│   │   ├── interaction.rs  # Interaction entity
│   │   └── context.rs      # Unified context wrapper
│   ├── builders/
│   │   ├── mod.rs
│   │   ├── slash_command.rs  # Slash command builder
│   │   ├── embed.rs          # Embed builder
│   │   └── button.rs         # Button builder
│   ├── handlers/
│   │   ├── mod.rs
│   │   ├── command.rs      # Slash/Hybrid command traits
│   │   ├── prefix.rs       # Prefix command trait
│   │   └── button.rs       # Button handler trait
│   ├── utils/
│   │   ├── mod.rs
│   │   ├── logger.rs       # Logging utility
│   │   └── cooldown.rs     # Cooldown manager
│   └── types/
│       ├── mod.rs
│       ├── intents.rs      # Gateway intents bitflags
│       ├── permission.rs   # Permission bitflags
│       └── raw.rs          # Raw Discord API types
├── examples/
│   ├── basic_bot.rs        # Simple bot example
│   └── slash_commands.rs   # Slash commands example
├── Cargo.toml              # Package manifest
├── README.md               # Main documentation
├── GETTING_STARTED.md      # Quick start guide
└── LICENSE-MIT / LICENSE-APACHE
```

## 📦 Module Overview

### `lib.rs`
- Entry point for the library
- Re-exports public API
- Defines the `prelude` module for convenient imports

### `error.rs`
- Custom error types using `thiserror`
- `Result<T>` type alias
- Error variants for different failure modes

### `client/`
**Purpose**: Main application client

**Key Components**:
- `App`: Main bot client
  - Manages gateway connection
  - Handles REST API calls
  - Stores bot state (guilds, channels, users)
  - Event dispatcher

**Usage**:
```rust
let mut app = App::new()
    .intents(Intents::all());
app.run(&token).await?;
```

### `gateway/`
**Purpose**: WebSocket connection to Discord Gateway

**Key Components**:
- `Gateway`: WebSocket manager
- `GatewayOpcode`: Gateway operation codes
- `GatewayPayload`: Message format
- `GatewayEvent`: Dispatched events

**Features**:
- Auto-reconnection
- Heartbeat management
- Resume capability
- Event streaming

### `rest/`
**Purpose**: HTTP client for Discord REST API

**Key Components**:
- `RestClient`: HTTP request manager
- Methods: `get`, `post`, `put`, `patch`, `delete`

**Features**:
- Automatic authorization headers
- JSON serialization/deserialization
- Error handling
- Rate limit handling (future)

### `structures/`
**Purpose**: Type-safe Discord entities

**Components**:
- `User`: Discord user
- `Guild`: Discord server
- `Channel`: Text/voice channels
- `Message`: Text messages
- `Interaction`: Slash commands, buttons, etc.
- `Context`: Unified wrapper for messages & interactions

**Design Pattern**: Builder pattern for fluent API

### `builders/`
**Purpose**: Fluent builders for Discord structures

**Components**:
- `SlashCommandBuilder`: Build slash commands
- `EmbedBuilder`: Build rich embeds
- `ButtonBuilder`: Build interactive buttons

**Example**:
```rust
let command = SlashCommandBuilder::new("ping")
    .description("Pong!")
    .build();
```

### `handlers/`
**Purpose**: Command and interaction handler traits

**Traits**:
- `SlashCommand`: Slash command handler
- `HybridCommand`: Works as both slash and prefix
- `PrefixCommand`: Traditional prefix commands
- `ButtonHandler`: Button click handler

**Design Pattern**: Trait-based for extensibility

### `utils/`
**Purpose**: Utility functions

**Components**:
- `Logger`: Colored logging
- `Cooldown`: Rate limiting

### `types/`
**Purpose**: Discord API type definitions

**Components**:
- `Intents`: Gateway intents (bitflags)
- `Permission`: Permission flags (bitflags)
- `raw`: Raw Discord API structures

## 🔄 Data Flow

```
Discord Gateway (WebSocket)
    ↓
Gateway Module
    ↓
Event Dispatcher
    ↓
App::handle_dispatch()
    ↓
Handlers (Command/Button/etc.)
    ↓
Context → User Code
    ↓
REST Client → Discord API
```

## 🎯 Design Principles

### 1. Type Safety
- Compile-time checks for correctness
- No `unwrap()` in public API
- Result types for error handling

### 2. Async/Await
- Tokio runtime for concurrency
- Non-blocking I/O
- Efficient resource usage

### 3. Builder Pattern
- Fluent API for readability
- Compile-time validation
- Zero-cost abstractions

### 4. Trait-Based
- Extensible architecture
- User-defined handlers
- Plugin system (future)

### 5. Zero-Copy Where Possible
- `Arc<T>` for shared state
- `RwLock` for concurrent access
- Efficient memory usage

## 🔮 Future Architecture

### Phase 1: MVP (v0.1.0) ✅
- Gateway connection
- REST client
- Basic structures
- Intents & permissions

### Phase 2: Commands (v0.2.0)
- Slash command registration
- Prefix command handler
- Hybrid command system
- Command loader from files

### Phase 3: Interactions (v0.3.0)
- Button handlers
- Modal handlers
- Select menus
- Context menus

### Phase 4: Advanced (v0.4.0)
- Voice support
- Caching layer
- Middleware system
- Plugin architecture

### Phase 5: Optimization (v0.5.0)
- Rate limit handling
- Connection pooling
- Performance tuning
- Memory optimization

## 📊 Comparison with TypeScript Version

| Feature | TypeScript (discordjs-nextgen) | Rust (nextgenrs) |
|---------|-------------------------------|------------------|
| **Performance** | ~100 req/s | ~1000+ req/s |
| **Memory** | ~100MB | ~10-20MB |
| **Type Safety** | Runtime | Compile-time |
| **Concurrency** | Event loop | Multi-threaded |
| **Error Handling** | try/catch | Result<T, E> |
| **Package Size** | ~50MB (node_modules) | ~5MB (binary) |
| **Startup Time** | ~1s | ~50ms |

## 🛠️ Development Workflow

1. **Edit Code**: Make changes in `src/`
2. **Check**: `cargo check` for fast validation
3. **Format**: `cargo fmt` for consistent style
4. **Lint**: `cargo clippy` for best practices
5. **Test**: `cargo test` for unit tests
6. **Build**: `cargo build --release` for production
7. **Run**: `cargo run --example basic_bot`

## 📝 Code Style Guide

- Use `snake_case` for functions and variables
- Use `PascalCase` for types and traits
- Use `SCREAMING_SNAKE_CASE` for constants
- Document public APIs with `///` comments
- Keep functions small and focused
- Prefer composition over inheritance
- Use meaningful variable names
- Handle errors explicitly

---

This architecture document is a living document and will be updated as the project evolves.
