FROM rust:1.96 AS builder
WORKDIR /build

COPY Cargo.toml Cargo.lock ./
RUN mkdir src && echo "fn main() {}" > src/main.rs
RUN cargo build --locked --release
RUN rm -rf src

COPY src ./src
RUN touch src/main.rs
RUN cargo build --locked --release

FROM gcr.io/distroless/cc-debian12:nonroot
WORKDIR /app
COPY --from=builder /build/target/release/ephemeria-service /app/ephemeria-service
COPY --chown=nonroot:nonroot config.toml /app/config.toml
USER nonroot:nonroot
EXPOSE 3000
CMD ["/app/ephemeria-service"]
