FROM rust:1.98.1-trixie AS builder
WORKDIR /build

COPY Cargo.toml Cargo.lock ./
COPY src/ ./src/
RUN cargo build --locked --release

FROM gcr.io/distroless/cc-debian13:nonroot
WORKDIR /app
COPY --from=builder /build/target/release/ephemeria-service /app/ephemeria-service

EXPOSE 3000
ENTRYPOINT ["/app/ephemeria-service"]
