# Contributing to nextgenrs

Thank you for your interest in contributing to nextgenrs! 🦀

## Getting Started

1. **Fork the repository**
2. **Clone your fork**
   ```bash
   git clone https://github.com/YOUR_USERNAME/nextgenrs.git
   cd nextgenrs
   ```
3. **Create a branch**
   ```bash
   git checkout -b feature/my-feature
   ```

## Development Setup

### Prerequisites
- Rust 1.70 or higher
- Git
- A Discord bot token (for testing)

### Build the Project
```bash
cargo build
```

### Run Tests
```bash
cargo test
```

### Run Examples
```bash
cargo run --example basic_bot
```

## Code Style

We follow the standard Rust style guide:

- **Format code**: `cargo fmt`
- **Lint code**: `cargo clippy`
- **Check compilation**: `cargo check`

### Code Style Rules
- Use `snake_case` for functions and variables
- Use `PascalCase` for types and traits
- Use `SCREAMING_SNAKE_CASE` for constants
- Document public APIs with `///` comments
- Keep functions small and focused
- Write meaningful variable names

## Testing

### Unit Tests
Write unit tests in the same file as the code:

```rust
#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_something() {
        assert_eq!(2 + 2, 4);
    }
}
```

### Integration Tests
Add integration tests in `tests/`:

```rust
#[tokio::test]
async fn test_integration() {
    // Test code
}
```

### Test Coverage
Aim for 80%+ test coverage for new code.

## Documentation

### Code Documentation
- Document all public functions, structs, and traits
- Include examples in documentation
- Use `cargo doc --open` to view documentation locally

### Example
```rust
/// Create a new User from raw data
///
/// # Examples
///
/// ```
/// use nextgenrs::User;
///
/// let user = User::new("123".to_string(), "TestUser".to_string());
/// assert_eq!(user.id, "123");
/// ```
pub fn new(id: String, username: String) -> Self {
    // Implementation
}
```

## Commit Messages

Follow the [Conventional Commits](https://www.conventionalcommits.org/) specification:

- `feat:` New feature
- `fix:` Bug fix
- `docs:` Documentation changes
- `style:` Code style changes (formatting, etc.)
- `refactor:` Code refactoring
- `test:` Adding or updating tests
- `chore:` Maintenance tasks

### Examples
```
feat: add slash command registration
fix: gateway reconnection issue
docs: update README with examples
test: add tests for Context API
```

## Pull Request Process

1. **Update documentation** if needed
2. **Add tests** for new features
3. **Run tests**: `cargo test`
4. **Format code**: `cargo fmt`
5. **Lint code**: `cargo clippy`
6. **Update CHANGELOG.md** with your changes
7. **Create pull request** with a clear description

### PR Title Format
```
feat: Add slash command system
fix: Gateway reconnection bug
docs: Improve API documentation
```

### PR Description Template
```markdown
## Description
Brief description of changes

## Changes
- Change 1
- Change 2

## Testing
- Test case 1
- Test case 2

## Related Issues
Fixes #123
```

## Priority Areas

### High Priority
- [ ] Command system (slash, prefix, hybrid)
- [ ] Interaction handlers (buttons, modals, selects)
- [ ] File-based command loading
- [ ] Test coverage
- [ ] Documentation examples

### Medium Priority
- [ ] Caching layer
- [ ] Middleware system
- [ ] Rate limit handling
- [ ] Voice support

### Low Priority
- [ ] Advanced Discord features
- [ ] Performance optimization
- [ ] Procedural macros

## Code Review

All submissions require review. We'll review:
- Code quality and style
- Test coverage
- Documentation
- Performance implications
- API design

## Questions?

- Open an issue for discussion
- Join our Discord (coming soon)
- Check existing issues and PRs

## Code of Conduct

- Be respectful and inclusive
- Welcome newcomers
- Focus on constructive feedback
- Help others learn

## License

By contributing, you agree that your contributions will be licensed under MIT or Apache-2.0.

## Recognition

Contributors will be:
- Listed in CHANGELOG.md
- Mentioned in release notes
- Added to contributors list

Thank you for contributing to nextgenrs! 🦀❤️
