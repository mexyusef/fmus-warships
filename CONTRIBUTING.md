# Contributing to FMUS Warships

Thank you for your interest in contributing to the FMUS Warships project! This document provides guidelines and information for contributors.

## Table of Contents

- [Code of Conduct](#code-of-conduct)
- [Getting Started](#getting-started)
- [Development Setup](#development-setup)
- [Contributing Guidelines](#contributing-guidelines)
- [Pull Request Process](#pull-request-process)
- [Coding Standards](#coding-standards)
- [Testing](#testing)
- [Documentation](#documentation)
- [Issue Reporting](#issue-reporting)

## Code of Conduct

This project adheres to a code of conduct that we expect all contributors to follow. Please be respectful and professional in all interactions.

## Getting Started

1. Fork the repository on GitHub
2. Clone your fork locally
3. Set up the development environment
4. Create a feature branch for your changes
5. Make your changes and test them
6. Submit a pull request

## Development Setup

### Prerequisites

- Rust 1.70 or later
- Git
- A text editor or IDE with Rust support

### Setup Instructions

```bash
# Clone your fork
git clone https://github.com/mexyusef/fmus-warships.git
cd fmus-warships

# Build the project
cargo build

# Run tests
cargo test

# Run examples
cargo run --example basic_simulation
```

### Optional Dependencies

For full functionality, you may want to install:

- SQLite for database features
- Additional tools for documentation generation

## Contributing Guidelines

### Types of Contributions

We welcome several types of contributions:

- **Bug fixes**: Fix issues in existing code
- **Feature additions**: Add new warship types, systems, or capabilities
- **Documentation**: Improve or add documentation
- **Examples**: Create new examples demonstrating library usage
- **Tests**: Add or improve test coverage
- **Performance improvements**: Optimize existing code

### Before You Start

1. Check existing issues to see if your idea is already being worked on
2. For major changes, open an issue first to discuss the approach
3. Make sure you understand the project's architecture and goals

## Pull Request Process

1. **Create a feature branch** from `main`:
   ```bash
   git checkout -b feature/your-feature-name
   ```

2. **Make your changes** following the coding standards

3. **Add tests** for new functionality

4. **Update documentation** as needed

5. **Run the test suite**:
   ```bash
   cargo test
   cargo clippy
   cargo fmt --check
   ```

6. **Commit your changes** with clear, descriptive messages:
   ```bash
   git commit -m "Add support for new destroyer class"
   ```

7. **Push to your fork** and create a pull request

8. **Respond to feedback** during the review process

### Pull Request Requirements

- All tests must pass
- Code must be formatted with `cargo fmt`
- No clippy warnings (run `cargo clippy`)
- Include appropriate documentation
- Add tests for new functionality
- Update CHANGELOG.md if applicable

## Coding Standards

### Rust Style

- Follow the official Rust style guide
- Use `cargo fmt` to format code
- Address all `cargo clippy` warnings
- Use meaningful variable and function names
- Add documentation comments for public APIs

### Code Organization

- Keep modules focused and cohesive
- Use appropriate visibility modifiers
- Follow the existing project structure
- Separate concerns appropriately

### Documentation

- Document all public APIs with `///` comments
- Include examples in documentation when helpful
- Keep documentation up to date with code changes
- Use clear, concise language

### Error Handling

- Use the project's error types consistently
- Provide meaningful error messages
- Handle errors appropriately at each level
- Don't panic in library code

## Testing

### Test Requirements

- Unit tests for all new functionality
- Integration tests for complex features
- Examples that demonstrate usage
- Performance tests for critical paths

### Running Tests

```bash
# Run all tests
cargo test

# Run specific test
cargo test test_name

# Run tests with output
cargo test -- --nocapture

# Run integration tests
cargo test --test integration_tests
```

### Test Guidelines

- Test both success and failure cases
- Use descriptive test names
- Keep tests focused and independent
- Mock external dependencies when appropriate

## Documentation

### Types of Documentation

1. **API Documentation**: Generated from code comments
2. **User Guide**: High-level usage documentation
3. **Examples**: Practical demonstrations
4. **Architecture**: Design and implementation details

### Building Documentation

```bash
# Generate API documentation
cargo doc --open

# Build user documentation (if applicable)
mdbook build docs
```

## Issue Reporting

### Bug Reports

When reporting bugs, please include:

- Rust version and target platform
- Steps to reproduce the issue
- Expected vs. actual behavior
- Minimal code example if possible
- Error messages or stack traces

### Feature Requests

For feature requests, please provide:

- Clear description of the proposed feature
- Use cases and motivation
- Possible implementation approach
- Any relevant examples or references

### Issue Labels

We use labels to categorize issues:

- `bug`: Something isn't working
- `enhancement`: New feature or improvement
- `documentation`: Documentation improvements
- `good first issue`: Good for newcomers
- `help wanted`: Extra attention needed

## Development Workflow

### Branch Naming

Use descriptive branch names:
- `feature/add-submarine-class`
- `fix/sensor-range-calculation`
- `docs/update-api-examples`

### Commit Messages

Write clear commit messages:
- Use present tense ("Add feature" not "Added feature")
- Keep first line under 50 characters
- Include detailed description if needed

### Code Review

All contributions go through code review:
- Be open to feedback and suggestions
- Respond promptly to review comments
- Make requested changes in additional commits
- Squash commits before merging if requested

## Getting Help

If you need help:

1. Check the documentation and examples
2. Search existing issues
3. Ask questions in issues or discussions
4. Reach out to maintainers

Thank you for contributing to FMUS Warships!
