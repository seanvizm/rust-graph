# Contributing to Rust Cassandra Graph API

First off, thank you for considering contributing to the Rust Cassandra Graph API! It's people like you that make this project better for everyone.

## Table of Contents

- [Code of Conduct](#code-of-conduct)
- [Getting Started](#getting-started)
- [Development Process](#development-process)
- [How Can I Contribute?](#how-can-i-contribute)
- [Style Guidelines](#style-guidelines)
- [Commit Guidelines](#commit-guidelines)
- [Testing Guidelines](#testing-guidelines)
- [Pull Request Process](#pull-request-process)

## Code of Conduct

This project and everyone participating in it is governed by a code of mutual respect and professionalism. By participating, you are expected to uphold this code. Please report unacceptable behavior to [vizmara@gmail.com](mailto:vizmara@gmail.com).

## Getting Started

### Prerequisites

- Rust 1.70 or higher
- Docker and Docker Compose
- Git
- A GitHub account

### Setting Up Your Development Environment

1. **Fork the repository** on GitHub

2. **Clone your fork** locally:
   ```bash
   git clone https://github.com/YOUR_USERNAME/rust-graph.git
   cd rust-graph
   ```

3. **Add the upstream repository**:
   ```bash
   git remote add upstream https://github.com/seanvizm/rust-graph.git
   ```

4. **Create your environment file**:
   ```bash
   cp .env.example .env
   ```
   
5. **Set a secure API key**:
   ```bash
   # Generate a secure key
   openssl rand -hex 32
   # Add it to your .env file
   ```

6. **Start Cassandra**:
   ```bash
   docker-compose up -d cassandra
   ```

7. **Run the development server**:
   ```bash
   ./dev.sh
   ```

8. **Verify everything works**:
   - Visit http://localhost:3000/health
   - Check Swagger UI at http://localhost:3000/swagger-ui

## Development Process

### Branching Strategy

- `main` - Production-ready code
- `develop` - Integration branch for features (if it exists)
- `feature/your-feature-name` - Feature branches
- `bugfix/issue-description` - Bug fix branches
- `hotfix/critical-fix` - Critical production fixes

### Creating a Feature Branch

```bash
# Make sure you're on main and up to date
git checkout main
git pull upstream main

# Create your feature branch
git checkout -b feature/amazing-new-feature
```

## How Can I Contribute?

### Reporting Bugs

Before creating bug reports, please check the existing issues to avoid duplicates. When you create a bug report, include as many details as possible:

- **Use a clear and descriptive title**
- **Describe the exact steps to reproduce the problem**
- **Provide specific examples** (code snippets, curl commands, etc.)
- **Describe the behavior you observed** and what you expected
- **Include logs and error messages**
- **Specify your environment** (Rust version, OS, Docker version)

**Bug Report Template:**

```markdown
**Description:**
A clear description of the bug.

**Steps to Reproduce:**
1. Step 1
2. Step 2
3. ...

**Expected Behavior:**
What you expected to happen.

**Actual Behavior:**
What actually happened.

**Environment:**
- Rust version: 
- OS: 
- Docker version:

**Logs/Screenshots:**
```

### Suggesting Enhancements

Enhancement suggestions are tracked as GitHub issues. When creating an enhancement suggestion:

- **Use a clear and descriptive title**
- **Provide a detailed description** of the suggested enhancement
- **Explain why this enhancement would be useful**
- **List alternatives you've considered**
- **Include code examples** if applicable

### Your First Code Contribution

Unsure where to begin? Look for issues labeled:

- `good first issue` - Good for newcomers
- `help wanted` - Extra attention needed
- `documentation` - Documentation improvements

### Pull Requests

1. **Follow the style guidelines** (see below)
2. **Write tests** for new features
3. **Update documentation** as needed
4. **Ensure all tests pass**
5. **Keep commits clean and atomic**

## Style Guidelines

### Rust Code Style

We follow the official Rust style guide and use `rustfmt` for formatting:

```bash
# Format your code
cargo fmt

# Check formatting without making changes
cargo fmt -- --check
```

**Key points:**

- Use 4 spaces for indentation (not tabs)
- Maximum line length: 100 characters
- Use meaningful variable and function names
- Add documentation comments for public APIs
- Prefer explicit types over `auto` when clarity is improved

### Code Organization

- Keep functions small and focused (Single Responsibility Principle)
- Use meaningful module organization
- Separate concerns (handlers, models, database, etc.)
- Avoid deep nesting - extract complex logic into separate functions

### Documentation

- Add doc comments (`///`) for all public functions, structs, and modules
- Include examples in doc comments where appropriate
- Keep README.md up to date with new features
- Update API documentation in Swagger/OpenAPI specs

**Example:**

```rust
/// Creates a new node in the graph database.
///
/// # Arguments
///
/// * `state` - Application state containing database connection
/// * `payload` - The node creation request containing label and properties
///
/// # Returns
///
/// Returns a `GraphResponse<Node>` containing the created node with generated UUID.
///
/// # Errors
///
/// Returns `ApiError::ValidationError` if the label is empty.
///
/// # Example
///
/// ```
/// let request = CreateNodeRequest {
///     label: "Person".to_string(),
///     properties: Some(HashMap::from([("name".to_string(), "John".to_string())])),
/// };
/// ```
pub async fn create_node(
    State(state): State<AppState>,
    Json(payload): Json<CreateNodeRequest>,
) -> ApiResult<Json<GraphResponse<Node>>> {
    // Implementation
}
```

### Error Handling

- Use `Result<T, E>` for operations that can fail
- Create custom error types for domain-specific errors
- Provide meaningful error messages
- Log errors appropriately (use `tracing`)

### Testing

- Write unit tests for individual functions
- Write integration tests for API endpoints
- Aim for meaningful test coverage (not just high percentages)
- Use descriptive test names that explain what is being tested

## Commit Guidelines

We follow the [Conventional Commits](https://www.conventionalcommits.org/) specification:

```
<type>(<scope>): <subject>

<body>

<footer>
```

### Commit Types

- `feat`: A new feature
- `fix`: A bug fix
- `docs`: Documentation changes
- `style`: Code style changes (formatting, missing semicolons, etc.)
- `refactor`: Code refactoring without changing functionality
- `perf`: Performance improvements
- `test`: Adding or updating tests
- `chore`: Maintenance tasks, dependency updates, etc.
- `ci`: CI/CD configuration changes

### Examples

```bash
feat(nodes): add support for bulk node creation

- Add bulk_create_nodes endpoint
- Update database layer to support batch inserts
- Add tests for bulk operations

Closes #123
```

```bash
fix(auth): resolve API key validation issue

The middleware was not properly handling multiple API keys
from the API_KEYS environment variable.

Fixes #456
```

```bash
docs(readme): update authentication section

- Add Swagger UI authorization instructions
- Include examples for both auth methods
- Fix typos in API endpoint descriptions
```

## Testing Guidelines

### Running Tests

```bash
# Run all tests
cargo test

# Run tests with output
cargo test -- --nocapied

# Run specific test
cargo test test_name

# Run tests for a specific module
cargo test database::

# Run authentication tests
./test-auth.sh
```

### Writing Tests

**Unit Tests:**

```rust
#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_is_valid_key_single() {
        assert!(is_valid_key("test-key", "test-key"));
        assert!(!is_valid_key("wrong-key", "test-key"));
    }

    #[test]
    fn test_node_validation() {
        let node = CreateNodeRequest {
            label: "".to_string(),
            properties: None,
        };
        // Test validation logic
    }
}
```

**Integration Tests:**

```rust
#[tokio::test]
async fn test_create_node_endpoint() {
    // Setup test database
    // Make request
    // Assert response
    // Cleanup
}
```

### Test Requirements

- All new features must include tests
- Bug fixes should include a test that would have caught the bug
- Tests should be deterministic and not depend on external state
- Clean up test data after tests run

## Pull Request Process

### Before Submitting

1. **Update your branch** with the latest upstream changes:
   ```bash
   git fetch upstream
   git rebase upstream/main
   ```

2. **Run all checks**:
   ```bash
   # Format code
   cargo fmt
   
   # Run linter
   cargo clippy -- -D warnings
   
   # Run tests
   cargo test
   
   # Build release
   cargo build --release
   ```

3. **Update documentation** if needed

4. **Update CHANGELOG.md** if applicable

### Submitting the Pull Request

1. **Push your branch** to your fork:
   ```bash
   git push origin feature/your-feature-name
   ```

2. **Create a Pull Request** on GitHub

3. **Fill out the PR template** completely:

```markdown
## Description
Brief description of changes

## Type of Change
- [ ] Bug fix (non-breaking change which fixes an issue)
- [ ] New feature (non-breaking change which adds functionality)
- [ ] Breaking change (fix or feature that would cause existing functionality to change)
- [ ] Documentation update

## How Has This Been Tested?
Describe the tests you ran

## Checklist
- [ ] My code follows the style guidelines
- [ ] I have performed a self-review
- [ ] I have commented my code where necessary
- [ ] I have updated the documentation
- [ ] My changes generate no new warnings
- [ ] I have added tests that prove my fix/feature works
- [ ] New and existing tests pass locally
- [ ] Any dependent changes have been merged

## Related Issues
Closes #(issue number)
```

### After Submitting

- **Respond to feedback** promptly
- **Make requested changes** in new commits (don't force push)
- **Keep the PR focused** - one feature/fix per PR
- **Be patient** - maintainers may take time to review

## Code Review Process

### For Contributors

- Be open to feedback
- Don't take criticism personally
- Ask questions if feedback is unclear
- Update your PR based on feedback

### Review Criteria

Reviewers will check for:

- Code quality and style
- Test coverage
- Documentation completeness
- Performance implications
- Security considerations
- Breaking changes

## Development Tips

### Hot Reload

Use the development script for automatic reloading:

```bash
./dev.sh
```

Or manually with cargo-watch:

```bash
cargo watch -c -x run
```

### Debugging

Enable detailed logging:

```bash
RUST_LOG=debug cargo run
```

### Database Queries

Use the Cassandra Web UI for debugging:

```bash
docker-compose up -d cassandra-web
# Visit http://localhost:3001
```

### API Testing

- Use Swagger UI for interactive testing: http://localhost:3000/swagger-ui
- Use the test script: `./test-auth.sh`
- Use curl for scripted tests

## Questions?

If you have questions:

1. Check the [README.md](README.md)
2. Search existing [GitHub Issues](https://github.com/seanvizm/rust-graph/issues)
3. Create a new issue with the `question` label
4. Reach out to maintainers

## Recognition

Contributors will be recognized in:

- The project's README.md
- Release notes for their contributions
- GitHub's contributor graph

Thank you for contributing! 🎉
