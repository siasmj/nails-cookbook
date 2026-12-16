FROM rust:1.100.1-trixie AS build

RUN apt-get update && apt-get install -y --no-install-recommends cmake \
    && rm -rf /var/lib/apt/lists/*
WORKDIR /build
COPY Cargo.toml Cargo.lock ./
COPY src/ src/
COPY app/ app/
COPY config/ config/
COPY db/ db/
RUN cargo build --release --locked --bin cookbook

FROM debian:trixie-slim

RUN apt-get update && apt-get install -y --no-install-recommends ca-certificates curl \
    && rm -rf /var/lib/apt/lists/* \
    && useradd --system --user-group --no-create-home cookbook

WORKDIR /app
COPY --from=build /build/target/release/cookbook /usr/local/bin/cookbook
COPY app/views/ app/views/
COPY config/database.yml config/cable.yml config/
COPY --chown=cookbook:cookbook db/schema.sql db/schema.sql
COPY public/ public/
RUN mkdir -p storage log tmp && chown cookbook:cookbook storage log tmp db

USER cookbook
EXPOSE 3000
CMD ["sh", "-c", "cookbook db:migrate && exec cookbook server --binding 0.0.0.0"]
