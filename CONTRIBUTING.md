# Contributing to FMUS Submersible

Thank you for your interest in contributing to the FMUS Submersible project! This document provides guidelines for contributing to this underwater vessel simulation library.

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

This project adheres to a code of conduct that we expect all contributors to follow. Please be respectful and constructive in all interactions.

## Getting Started

1. Fork the repository on GitHub
2. Clone your fork locally
3. Set up the development environment
4. Create a feature branch for your changes
5. Make your changes and test them
6. Submit a pull request

## Development Setup

### Setup Instructions

```bash
# Clone your fork
git clone https://github.com/mexyusef/fmus-submersible.git
cd fmus-submersible

# Build the project
cargo build

# Run tests
cargo test

# Run examples
cargo run --example basic_simulation
```

## Contributing Guidelines

### Types of Contributions

We welcome several types of contributions:

- **Bug fixes**: Fix issues in existing code
- **New features**: Add new vessel types, physics models, or simulation capabilities
- **Documentation**: Improve existing documentation or add new guides
- **Examples**: Create examples demonstrating library usage
- **Performance improvements**: Optimize existing code
- **Test coverage**: Add tests for existing functionality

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

4. **Update documentation** if needed

5. **Run the test suite**:
   ```bash
   cargo test
   cargo clippy
   cargo fmt --check
   ```

6. **Commit your changes** with clear, descriptive messages:
   ```bash
   git commit -m "Add support for new submarine class"
   ```

7. **Push to your fork** and create a pull request

8. **Respond to feedback** during the review process

### Pull Request Requirements

- All tests must pass
- Code must be formatted with `cargo fmt`
- No clippy warnings (run `cargo clippy`)
- Include tests for new functionality
- Update documentation for public APIs
- Provide a clear description of changes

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
- Add new features in logical locations

### Documentation

- Document all public APIs with `///` comments
- Include examples in documentation when helpful
- Keep README.md up to date
- Add inline comments for complex logic

### Error Handling

- Use `Result` types for fallible operations
- Provide meaningful error messages
- Use appropriate error types
- Don't panic in library code

## Testing

### Test Requirements

- Unit tests for all new functionality
- Integration tests for complex features
- Benchmark tests for performance-critical code
- Examples that demonstrate usage

### Running Tests

```bash
# Run all tests
cargo test

# Run specific test
cargo test test_name

# Run tests with output
cargo test -- --nocapture

# Run benchmarks
cargo bench
```

### Test Guidelines

- Test both success and failure cases
- Use descriptive test names
- Keep tests focused and independent
- Mock external dependencies when appropriate

## Documentation

### Types of Documentation

1. **API Documentation**: Rust doc comments for public APIs
2. **User Guide**: High-level usage documentation
3. **Examples**: Practical usage examples
4. **Technical Specs**: Detailed technical documentation

### Documentation Standards

- Use clear, concise language
- Include code examples
- Keep documentation up to date with code changes
- Use proper Markdown formatting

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
- Any relevant research or references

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
- `feature/submarine-stealth-modeling`
- `fix/torpedo-guidance-bug`
- `docs/api-documentation-update`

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
3. Ask questions in new issues
4. Join community discussions

## Recognition

Contributors will be recognized in:
- CHANGELOG.md for significant contributions
- README.md contributors section
- Release notes for major features

Thank you for contributing to FMUS Submersible!
