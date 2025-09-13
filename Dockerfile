FROM rust:latest AS builder

WORKDIR /app
COPY Cargo.toml Cargo.lock ./
COPY src ./src

RUN apt-get update -y && apt-get install musl-tools -y

RUN rustup target add x86_64-unknown-linux-musl
RUN cargo build --release --target=x86_64-unknown-linux-musl


FROM scratch AS runner

WORKDIR /app
COPY certs/ ./certs
COPY --from=builder /app/target/x86_64-unknown-linux-musl/release/vna .

CMD ["/app/vna"]