FROM rust:slim AS build
WORKDIR /src
COPY Cargo.toml Cargo.lock ./
COPY src ./src
RUN cargo build --release && strip target/release/mizan-mcp
FROM debian:bookworm-slim
COPY --from=build /src/target/release/mizan-mcp /usr/local/bin/mizan-mcp
ENTRYPOINT ["mizan-mcp"]
