VNA is a microservice for authorization.
Implemented in Rust. Works as middleware for authorization checks before requests to the main service.

## Endpoints

- Authorization
- Registration
- Password change
- Session/token check

### Microservice trust

How to ensure the main service trusts the microservice?

### Stack

- Core with libraries: Rust
	- Engine: [tokio](https://docs.rs/tokio/latest/tokio)
	- Http-server: [axum](https://docs.rs/axum/latest/axum)(base), [axum-server](https://docs.rs/axum-server/latest/axum_server)(TLS)
	- Cryptography: [argon2](https://docs.rs/argon2/latest/argon2), [uuid](https://docs.rs/uuid/latest/uuid)
	- Data types: [serde_json](https://docs.rs/serde_json/latest/serde_json)
	- Logging: [tracing](https://docs.rs/tracing/latest/tracing) *Possible to implement by self?*
	- Settings: [rust-ini](https://docs.rs/rust-ini/latest/ini)
- DB
	- Caching: [memcached](https://github.com/memcached/memcached)
	- Storage: [mongodb](https://github.com/mongodb/mongo)

### Test stack

- Core libraries
	- Http-client: [ureq](https://docs.rs/ureq/latest/ureq)