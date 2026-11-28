# NERO Wisp on Cloudflare Workers (experimental)

An experimental Wisp-over-WebSocket server based on
[MercuryWorkshop/wisp-server-workers](https://github.com/MercuryWorkshop/wisp-server-workers).

**This is not a production NERO proxy endpoint yet.** Cloudflare Workers have outbound
connection limits, and this implementation intentionally caps each WebSocket to six
active TCP streams. It rejects UDP. Some sites and proxy workloads will not work reliably.
Do not replace the current NERO Wisp URL until this endpoint has passed browser testing.

## Deploy

1. Sign in to the Cloudflare dashboard with the account that owns the zone.
2. Open **Workers & Pages** and create a Worker from this GitHub repository.
3. Use the repository root as the project root.
4. Configure the build:
   - Build command: use the command in `wrangler.toml` (it installs Rust, adds the WASM target, then builds).
   - Deploy command: `npx wrangler deploy`
   - Root directory: `/`
5. Deploy the Worker. The generated endpoint will be a `workers.dev` URL.
6. Test it with a Wisp client by connecting to the Worker URL using `wss://` (append a path only if you configure one).

The build environment must allow downloading the Rust toolchain from `sh.rustup.rs`.
If your Cloudflare build setup overrides the command from `wrangler.toml`, copy the
full command from that file into the dashboard's Build command field.

## Configuration and safety

A valid `allowed_host_regex` Worker variable is **required** for outbound TCP streams.
If it is missing or invalid, outbound streams are rejected. Configure a narrow hostname
allowlist in the Cloudflare dashboard before testing. Do not expose an unrestricted
open proxy.

Example regex for a deliberately limited test:

```text
^(example\\.com|api\\.example\\.com)$
```

## Current constraints

- TCP only; UDP is rejected.
- Up to six active streams per WebSocket in this prototype.
- A second stream to the same host and port on one WebSocket is rejected.
- Cloudflare applies its own outbound socket and runtime limits as well.
- No authentication layer is included yet. Keep the Worker private or add access controls before public use.
- No Durable Object is used; adding one does not remove platform outbound socket limits.

## Next steps

Build and test the Worker first, then validate WebSocket upgrade, Wisp handshake, a small
number of TCP connections, disconnect cleanup, and sustained sessions. Only after those
tests should NERO DEV be configured to use it.
