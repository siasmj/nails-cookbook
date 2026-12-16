# Nails Cookbook

Nails Cookbook is a small Rust app for saving, categorizing, and searching recipes. It uses the [Nails framework](https://github.com/wesleygrimes/nails), SQLite, Turbo, and Simple.css, and it is based on the [Cooking With Ruby On Rails](https://napcs.com/resources/rails/cookbook/) book.

## Getting Started

Install Rust 1.100 or newer and your platform's C build tools. Cargo fetches the pinned Nails revision from GitHub on the first build. Run the app from the repository root.

```sh
cargo run --locked -- db:prepare
cargo run --locked -- server
```

Open <http://localhost:3000>. The prepare command creates the local SQLite database, runs migrations, and adds sample recipes.

If you have the [Nails CLI](https://github.com/wesleygrimes/nails#quick-start) installed, `nails db:prepare` and `nails server` work too.

## Testing

```sh
cargo test --locked --test test
cargo test --locked --test system
```

The system tests use headless Chrome or Chromium. Set `CHROME_PATH` if the browser executable is outside your `PATH`.

If you have the [Nails CLI](https://github.com/wesleygrimes/nails#quick-start) installed, `nails test` and `nails test:system` work too.

## Contributing

Make changes on a branch, run the tests, and open a pull request with a short summary and what you verified. Include a regression test for bug fixes where practical.

## Releasing for Production

### Docker Compose and Cloudflare Tunnel

The Compose project runs the cookbook and `cloudflared`. The site is public, and visitors can create, edit, and delete recipes.

1. [Create a Cloudflare Tunnel](https://developers.cloudflare.com/tunnel/get-started/) and copy the connector token.
2. On the VPS, create `.env` from `.env.example`. Set `APP_HOST` to your hostname, such as `recipes.example.com`, `TUNNEL_TOKEN` to the connector token, and `SECRET_KEY_BASE` to the output of `openssl rand -hex 64`.
3. Run `docker compose up -d --build`. Use the same command after pulling updates. The app runs pending migrations on startup and keeps SQLite data across deploys.
4. In the tunnel settings, publish the hostname you set in `APP_HOST` with service URL `http://cookbook:3000`, then open the site over HTTPS.

To reset production to the sample recipes, run the following from the checkout. This deletes the current SQLite database and all recipe changes.

```sh
docker compose down -v && \
  docker compose run --rm --no-deps cookbook cookbook db:prepare && \
  docker compose up -d
```

### Running the Binary Directly

Run the tests and build from the revision you want to release. If you build on another machine, deploy the binary with the project files. Run it from the project root so Nails can find the views, configuration, and public assets.

For a private deployment, put an HTTPS reverse proxy on the same host and forward requests to `127.0.0.1:3000`. Configure the proxy to restrict access and set `X-Forwarded-Proto: https`. Set `APP_HOST` to your hostname and store a randomly generated `SECRET_KEY_BASE` in your service's secret configuration so it persists across releases.

Keep `storage/production.sqlite3` on persistent, writable storage and back it up before upgrading. The migration command also writes `db/schema.sql`.

```sh
cargo build --release --locked
NAILS_ENV=production ./target/release/cookbook db:create
NAILS_ENV=production ./target/release/cookbook db:migrate
NAILS_ENV=production ./target/release/cookbook server
```

Check `/up` and load `/recipes` through the proxy after starting the release.
