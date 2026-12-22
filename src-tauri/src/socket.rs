//! CLI の口（ローカルのソケット）を開く。開けなくてもアプリは落とさず、CLI からつなげないことをログに出す。

use std::sync::Arc;

use asterism_core::core::Core;
use asterism_protocol::{
    server::{Server, serve},
    socket_path::socket_path,
};

use crate::socket_handler::handle;

pub fn start(home: &std::path::Path, core: Arc<Core>) -> Option<Server> {
    let path = socket_path(home).map_err(|m| eprintln!("asterism: CLI の口を開きません: {m}")).ok()?;
    serve(&path, Arc::new(move |req| handle(&core, req)))
        .map_err(|e| eprintln!("asterism: CLI の口を開きません: {e}"))
        .ok()
}
