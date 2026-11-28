# NERO Wisp hosting experiments

This repository keeps two separate experiments. Neither endpoint should replace the current NERO Wisp URL until it passes browser and login testing.

## Fly.io (recommended experiment)

The Fly deployment uses the standalone Rust **Epoxy Server** from [MercuryWorkshop/epoxy-tls](https://github.com/MercuryWorkshop/epoxy-tls), rather than the Cloudflare Workers adapter in this repository. The Dockerfile builds that server and runs it behind Fly's HTTPS/WebSocket proxy.

Files:
- `Dockerfile` — builds the upstream Rust server.
- `fly.toml` — Fly app configuration (Miami region, 256 MB shared CPU machine).
- `epoxy.toml` — Wisp server configuration.

### Safety limits for the first test

The initial config is deliberately restrictive:
- Only `example.com` and `cloudflare.com` are allowed.
- Only destination ports 80 and 443 are allowed.
- UDP, direct-IP destinations, loopback, and non-global IP destinations are disabled.
- Do not remove the host/port restrictions or expose this as an unrestricted public proxy.

The host allowlist is only for confirming that the server builds, starts, upgrades WebSockets, and carries a basic Wisp TCP stream. It is not yet a usable general-purpose NERO proxy. Expand the allowlist only after the first connection test, and add authentication before broadening it.

### Deploy with Fly.io

1. Create/sign in to a Fly.io account. Fly's Free plan currently includes $5/month of usage, but requires a credit card.
2. Install `flyctl` and sign in: `fly auth login`.
3. Clone this repository and run `fly launch --no-deploy` from the repository root. If the configured app name is unavailable, choose another unique name and update `app` in `fly.toml`.
4. Review the app and billing estimate, then run `fly deploy`.
5. Check `fly status` and `fly logs`. The Wisp endpoint will be `wss://APP-NAME.fly.dev/`.

Do not change the NERO DEV or production Wisp URL yet. Test the Fly endpoint independently first.

## Cloudflare Workers (earlier experiment)

The `src/` Rust Worker implementation and `wrangler.toml` remain as the separate Cloudflare experiment. It is TCP-only, rejects UDP, and has Cloudflare platform connection limits. Configure a narrow `allowed_host_regex` Worker variable before testing; if it is missing or invalid, outbound connections are blocked.

## Status

Experimental only. The Fly configuration has not been deployed or tested yet.
