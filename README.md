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
- Public destination hostnames are allowed, except domains matched by `block_hosts`.
- UDP, direct-IP destinations, loopback, and non-global IP destinations are disabled.
- IPv6 destination resolution is disabled so Epoxy uses IPv4 upstream connections; this avoids a known class of IPv6 egress/routing failures on Fly Machines.
- This endpoint has no authentication; do not advertise it as a public shared proxy.

The TCP blocklist is enforced for normal destination connections. The server is still experimental and has no authentication; add Wisp authentication before exposing it beyond NERO's intended use.

### Deploy with Fly.io

1. Create/sign in to a Fly.io account. Fly's Free plan currently includes $5/month of usage, but requires a credit card.
2. Install `flyctl` and sign in: `fly auth login`.
3. Clone this repository and run `fly launch --no-deploy` from the repository root. If the configured app name is unavailable, choose another unique name and update `app` in `fly.toml`.
4. Review the app and billing estimate, then run `fly deploy`.
5. Check `fly status` and `fly logs`. With the current `fly.toml` app name, the Wisp endpoint is `wss://nero-wisp-fly-beans-jusfine.fly.dev/wisp/`.

Do not change the NERO DEV or production Wisp URL yet. Test the Fly endpoint independently first.

## Cloudflare Workers (earlier experiment)

The `src/` Rust Worker implementation and `wrangler.toml` remain as the separate Cloudflare experiment. It is TCP-only, rejects UDP, and has Cloudflare platform connection limits. Configure a narrow `allowed_host_regex` Worker variable before testing; if it is missing or invalid, outbound connections are blocked.

## Status

The server is configured for IPv4 upstream connections and the Epoxy source revision is pinned for reproducible builds. This repository change does not deploy the Fly Machine; deploy it with `fly deploy`, then test HTTPS destinations through the Wisp tunnel before adding it to NERO DEV.
