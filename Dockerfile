# The program alone, in an image with nothing else: no shell, no libraries, no package manager.
#
# FEATURES is the list for Cargo, such as "stdio,tools". Empty means the default ones.

FROM --platform=$BUILDPLATFORM rust:1.100.0-alpine@sha256:8d0e82abfdf9a38071e07cabc5afba4ddbe077631a80e4e742a760c38beadc33 AS build
ARG TARGETARCH
ARG FEATURES=""
WORKDIR /src
COPY . .
# Rust's own linker and C library, so that one computer can build for both processors.
ENV RUSTFLAGS="-C linker=rust-lld -C link-self-contained=yes -C target-feature=+crt-static"
RUN --mount=type=cache,target=/usr/local/cargo/registry \
    --mount=type=cache,target=/src/target,id=target-$TARGETARCH \
    set -eu; \
    case "$TARGETARCH" in \
        amd64) target=x86_64-unknown-linux-musl ;; \
        arm64) target=aarch64-unknown-linux-musl ;; \
        *) echo "no build for $TARGETARCH; use amd64 or arm64" >&2; exit 1 ;; \
    esac; \
    rustup target add "$target"; \
    if [ -n "$FEATURES" ]; then set -- --no-default-features --features "$FEATURES"; else set --; fi; \
    cargo build --release --locked --target "$target" -p mcpref-server "$@"; \
    cp "target/$target/release/mcpref" /server

FROM scratch
COPY --from=build /server /server
# A number, because the image has no list of users. Nothing in the image belongs to this one.
USER 65532:65532
ENTRYPOINT ["/server"]
CMD ["stdio"]
