# syntax=docker/dockerfile:1
FROM rust:1.100.1-alpine@sha256:68c96a48cf7f805dc474b7f73379b03b79753d9894bf35d2fbdfa5c59b06e8b0 AS build
RUN apk add --no-cache build-base ca-certificates
WORKDIR /app
COPY Cargo.toml Cargo.lock ./
COPY apps/api/ apps/api/
COPY apps/mcp/ apps/mcp/
COPY packages/database/ packages/database/
RUN --mount=type=cache,target=/usr/local/cargo/registry \
    --mount=type=cache,target=/app/target \
    rust_target="$(rustc -vV | sed -n 's/^host: //p')" \
    && RUSTFLAGS="-C target-feature=+crt-static" cargo build --release --locked --target "$rust_target" -p kuotes-api \
    && cp "target/$rust_target/release/kuotes-api" /server \
    && readelf -l -d /server > /server.elf \
    && ! grep -Eq 'INTERP|NEEDED' /server.elf \
    && mkdir /data && chown 10001:10001 /data

FROM scratch
COPY --from=build --chmod=0555 /server /server
COPY --from=build /etc/ssl/certs/ca-certificates.crt /etc/ssl/certs/ca-certificates.crt
COPY --from=build --chown=10001:10001 /data /data
USER 10001:10001
ENV KUOTES_BIND=0.0.0.0:3000 KUOTES_JSON_PATH=/data/quotes.json
EXPOSE 3000
ENTRYPOINT ["/server"]
