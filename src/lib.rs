use std::sync::Arc;

use futures_util::lock::Mutex;
use regex::Regex;
use tokio_util::compat::FuturesAsyncReadCompatExt;
use wisp_mux::{
    packet::{CloseReason, ConnectPacket, StreamType},
    stream::MuxStream,
    ws::TransportWrite,
    ServerMux, WispError,
};
use worker::{
    console_log, console_warn, event, wasm_bindgen_futures::spawn_local,
    worker_sys::web_sys::WebSocket, Context, Env, Error, Headers, Request, Response,
    Result, Socket, WebSocketPair,
};
use ws_wrapper::WebSocketWrapper;

mod ws_wrapper;

fn to_worker(err: WispError) -> Error {
    Error::RustError(err.to_string())
}

async fn stream_handler(
    packet: ConnectPacket,
    stream: MuxStream<impl TransportWrite>,
) -> Result<()> {
    match packet.stream_type {
        StreamType::Tcp => {
            let mut socket = Socket::builder().connect(packet.host, packet.port)?;
            let mut wisp_socket = stream.into_async_rw().compat();
            tokio::io::copy_bidirectional(&mut socket, &mut wisp_socket).await?;
        }
        StreamType::Udp | StreamType::Other(_) => {
            stream.close(CloseReason::ServerStreamInvalidInfo).await.map_err(to_worker)?;
        }
    }
    Ok(())
}

async fn ws_handler(ws: WebSocket, env: Env) -> Result<()> {
    let (tx, rx) = WebSocketWrapper::connect(ws);
    console_log!("Accepted Wisp websocket");

    let (server, fut) = ServerMux::new(rx.into_read(), tx.into_write(), 128, None)
        .await
        .map_err(to_worker)?
        .with_no_required_extensions();

    spawn_local(async move {
        console_warn!("Wisp mux ended: {:?}", fut.await);
    });

    // Allow concurrent streams to the same destination: sites such as Discord
    // open several connections to the same gateway and asset hosts. Keep a
    // bounded per-WebSocket limit to avoid unbounded outbound connections.
    const MAX_ACTIVE_STREAMS: usize = 32;
    let active = Arc::new(Mutex::new(Vec::<(String, u16)>::new()));
    let allowed_host_regex = env.var("allowed_host_regex").ok().and_then(|value| {
        match Regex::try_from(value.to_string()) {
            Ok(regex) => Some(regex),
            Err(_) => {
                console_warn!("allowed_host_regex is invalid; all outbound streams will be blocked");
                None
            }
        }
    });

    while let Some((packet, stream)) = server.wait_for_stream().await {
        let active = active.clone();
        let key = (packet.host.clone(), packet.port);
        let mut locked = active.lock().await;

        if locked.len() >= MAX_ACTIVE_STREAMS {
            stream.close(CloseReason::ServerStreamThrottled).await.map_err(to_worker)?;
            continue;
        }

        // Fail closed: no configured allowlist means no outbound destinations.
        if !allowed_host_regex.as_ref().is_some_and(|regex| regex.is_match(&packet.host)) {
            stream.close(CloseReason::ServerStreamBlockedAddress).await.map_err(to_worker)?;
            continue;
        }

        locked.push(key.clone());
        drop(locked);

        spawn_local(async move {
            let result = stream_handler(packet, stream).await;
            if let Err(err) = result {
                console_warn!("Wisp TCP stream failed: {:?}", err);
            }
            let mut active = active.lock().await;
            if let Some(index) = active.iter().position(|item| *item == key) {
                active.swap_remove(index);
            }
        });
    }

    Ok(())
}

#[event(fetch)]
async fn main(req: Request, env: Env, _ctx: Context) -> Result<Response> {
    if req.headers().get("Upgrade")?.unwrap_or_default().to_lowercase() != "websocket" {
        return Response::error("NERO Wisp endpoint. Connect using a Wisp WebSocket client.", 426);
    }

    let pair = WebSocketPair::new()?;
    pair.server.accept()?;
    let server = pair.server;

    spawn_local(async move {
        if let Err(err) = ws_handler(server.as_ref().clone(), env).await {
            console_warn!("Wisp websocket handler failed: {:?}", err);
        }
    });

    Response::from_websocket(pair.client)
}
