# Movie Snob

## Development

1. Copy `.env.example` to `.env` and set `TMDB_TOKEN`.

2. On a fresh copy, install the frontend packages, generate `APP_KEY` and create the tables:

    ```bash
    docker compose -f compose-dev.yaml run --rm app pnpm install
    docker compose -f compose-dev.yaml run --rm app cargo run -- key:generate
    docker compose -f compose-dev.yaml run --rm app cargo run -- migrate
    ```

3. Start it:

    ```bash
    docker compose -f compose-dev.yaml up -d
    ```

Run `migrate` again whenever new migrations appear.

## Production

`compose.yaml` runs the app image from GHCR and Postgres. Each start runs pending migrations before the server starts.

1. Create `.env` next to `compose.yaml`:

    ```ini
    DB_PASSWORD=a-long-random-password
    TMDB_TOKEN=your-tmdb-read-access-token
    # APP_URL=https://snob.example.com
    # APP_PORT=8000
    # RESEND_API_KEY=re_your-key
    # MAIL_FROM_ADDRESS=noreply@example.com
    ```

    `DB_PASSWORD` goes into the database URL as is, so keep it to letters, digits, `-` and `_`.

2. Start it:

    ```bash
    docker compose up -d
    ```

On first start the app generates `APP_KEY` and saves it to `storage/app/.app_key` in the `storage` volume. It encrypts cookies and sessions, so back the volume up. If the key is lost, everyone has to log in again. To use your own key, set `APP_KEY` in the `app` service's `environment`.

The app listens on `APP_PORT` (8000 by default) over plain HTTP. Put a reverse proxy with HTTPS in front of it, such as Caddy or nginx. The app trusts `X-Forwarded-*` headers only from private networks (`src/app.rs`), so a proxy on the same host or Docker network works without changes.

Sessions and cache are stored in Postgres, and queued jobs run inline. The `Dockerfile` sets these defaults.

### Mail

The app sends password reset links by email. Without `RESEND_API_KEY`, mail is only written to the container log, so users don't get the links, and anyone who can read the log can use them.

To send real mail through [Resend](https://resend.com):

1. Verify your domain in Resend and create an API key.
2. Set `RESEND_API_KEY` and `MAIL_FROM_ADDRESS` (an address on that domain) in `.env`.
3. Run `docker compose up -d` again.

### Administrators

Administrators can delete any rating or comment. The role is granted only from the console:

```bash
docker compose run --rm app users:admin user@example.com
```

Add `--revoke` to take it away.

### Publishing an image

Pushing a `v*` tag to GitHub builds the image and publishes it to `ghcr.io/akasiek/movie-snob` (`.github/workflows/docker-publish.yml`).
