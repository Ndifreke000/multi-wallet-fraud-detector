# Contributing to Sybil Detection Engine

Thank you for your interest in contributing! This document provides guidelines for contributing to the project.

## Development Setup

1. **Install Rust**
   ```bash
   curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh
   ```

2. **Install Redis**
   ```bash
   # Ubuntu/Debian
   sudo apt install redis-server
   
   # macOS
   brew install redis
   ```

3. **Clone and Build**
   ```bash
   git clone <repository>
   cd sybil-detection-engine
   cargo build
   ```

4. **Run Tests**
   ```bash
   cargo test
   ```

## Code Style

- Follow Rust standard formatting: `cargo fmt`
- Run clippy for lints: `cargo clippy`
- Write tests for new features
- Document public APIs with doc comments

## Project Structure

```
src/
├── lib.rs           # Library root
├── models.rs        # Data models
├── db.rs            # Database layer
├── features.rs      # Feature engineering
├── graph.rs         # Graph analysis
├── ml.rs            # Machine learning
├── scoring.rs       # Risk scoring
├── ingest.rs        # Data ingestion
├── cache.rs         # Caching layer
├── api.rs           # API endpoints
├── config.rs        # Configuration
└── bin/
    ├── api_server.rs  # API server binary
    ├── ingest.rs      # Ingestion binary
    └── analyze.rs     # Analysis binary
```

## Adding New Features

### 1. New Behavioral Feature

Add to `src/features.rs`:

```rust
impl FeatureEngine {
    pub fn compute_new_feature(data: &[Transaction]) -> f64 {
        // Implementation
    }
}
```

Update `WalletFeatures` in `src/models.rs`:

```rust
pub struct WalletFeatures {
    // ... existing fields
    pub new_feature: f64,
}
```

### 2. New API Endpoint

Add to `src/api.rs`:

```rust
async fn new_endpoint(
    State(state): State<AppState>,
    Path(param): Path<String>,
) -> Result<Json<Response>, AppError> {
    // Implementation
}
```

Register in router:

```rust
pub fn create_router(state: AppState) -> Router {
    Router::new()
        // ... existing routes
        .route("/new-endpoint/:param", get(new_endpoint))
        .with_state(state)
}
```

### 3. New Data Source

Add to `src/ingest.rs`:

```rust
impl DataIngester {
    pub fn ingest_from_new_source(&self, config: &Config) -> Result<Vec<WalletActivity>> {
        // Implementation
    }
}
```

## Testing

### Unit Tests

```rust
#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_feature_computation() {
        let result = compute_feature(&test_data);
        assert_eq!(result, expected);
    }
}
```

### Integration Tests

Create in `tests/` directory:

```rust
#[tokio::test]
async fn test_api_endpoint() {
    let app = create_test_app();
    let response = app
        .oneshot(Request::builder().uri("/test").body(Body::empty()).unwrap())
        .await
        .unwrap();
    assert_eq!(response.status(), StatusCode::OK);
}
```

## Documentation

- Add doc comments for public APIs
- Update relevant docs in `docs/` directory
- Include examples in doc comments

```rust
/// Computes transaction timing entropy
///
/// # Arguments
/// * `timestamps` - Vector of transaction timestamps
///
/// # Returns
/// Entropy value between 0.0 and 5.0
///
/// # Example
/// ```
/// let timestamps = vec![t1, t2, t3];
/// let entropy = compute_entropy(&timestamps);
/// ```
pub fn compute_entropy(timestamps: &[DateTime<Utc>]) -> f64 {
    // Implementation
}
```

## Pull Request Process

1. **Fork the repository**
2. **Create a feature branch**
   ```bash
   git checkout -b feature/your-feature-name
   ```

3. **Make your changes**
   - Write code
   - Add tests
   - Update documentation

4. **Run checks**
   ```bash
   cargo fmt
   cargo clippy
   cargo test
   ```

5. **Commit with clear messages**
   ```bash
   git commit -m "feat: add new behavioral feature"
   ```

6. **Push and create PR**
   ```bash
   git push origin feature/your-feature-name
   ```

## Commit Message Convention

Follow conventional commits:

- `feat:` New feature
- `fix:` Bug fix
- `docs:` Documentation changes
- `test:` Test additions/changes
- `refactor:` Code refactoring
- `perf:` Performance improvements
- `chore:` Maintenance tasks

Examples:
```
feat: add bridge pattern detection
fix: correct entropy calculation for edge case
docs: update API documentation
test: add tests for graph clustering
```

## Performance Considerations

- Profile before optimizing: `cargo flamegraph`
- Use parallel processing where appropriate (Rayon)
- Minimize allocations in hot paths
- Consider memory usage for large datasets
- Benchmark critical paths

## Security

- Never commit sensitive data (API keys, passwords)
- Validate all user inputs
- Use parameterized queries for database
- Follow Rust security best practices

## Questions?

- Open an issue for bugs or feature requests
- Start a discussion for questions
- Check existing issues before creating new ones

## License

By contributing, you agree that your contributions will be licensed under the same license as the project.
