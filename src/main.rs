use std::{path::PathBuf};
use anyhow::Result;
use lapce_plugin::{
    psp_types::{
        lsp_types::{request::Initialize, DocumentFilter, InitializeParams, MessageType, Url},
        Request,
    },
    register_plugin, Http, LapcePlugin, PLUGIN_RPC,
};

use lapce_wasi_experimental_http::Response;
use serde::{Deserialize, Serialize};
use serde_json::Value;

#[derive(Default)]
struct State {}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PluginInfo {
    arch: String,
    os: String,
    configuration: Configuration,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Configuration {
    language_id: String,
    options: Option<Value>,
}

register_plugin!(State);

pub fn get_follow(url: &str, max_hops: usize) -> Result<Response> {
    let mut current = url.to_string();
    for _ in 0..=max_hops {
        let resp = Http::get(&current)?;
        match resp.status_code.as_u16() {
            301 | 302 | 303 | 307 | 308 => {
                let loc = resp.header_get("location".to_string())?;
                current = Url::parse(&current)?.join(&loc)?.to_string();
                eprintln!("redirect -> {current}");
            }
            _ => return Ok(resp),
        }
    }
    Err(anyhow::anyhow!("Too many redirects starting from {url}"))
}

fn initialize(params: InitializeParams) -> Result<()> {
    let server_path = params
        .initialization_options
        .as_ref()
        .and_then(|options| options.get("serverPath"))
        .and_then(|server_path| server_path.as_str())
        .and_then(|server_path| {
            if !server_path.is_empty() {
                Some(server_path)
            } else {
                None
            }
        });

    let document_filter = vec![
        DocumentFilter {
            language: Some("jinja2".to_string()),
            scheme: Some("file".to_string()),
            pattern: Some("**/**.jinja".to_string()),
        },
        DocumentFilter {
            language: Some("jinja2".to_string()),
            scheme: Some("file".to_string()),
            pattern: Some("**/**.j2".to_string()),
        },
    ];

    if let Some(server_path) = server_path {
        // TODO: once nightly is released, update plugin api to use request version of start lsp
        // that will inform us of the error
        PLUGIN_RPC.start_lsp(
            Url::parse(&format!("urn:{}", server_path))?,
            Vec::new(),
            document_filter,
            params.initialization_options,
        );
        return Ok(());
    }

    let arch = match std::env::var("VOLT_ARCH").as_deref() {
        Ok("x86_64") => "x86_64",
        Ok("aarch64") => "aarch64",
        _ => return Ok(()),
    };
    let os = match std::env::var("VOLT_OS").as_deref() {
        Ok("linux") => "unknown-linux-gnu",
        Ok("macos") => "apple-darwin",
        Ok("windows") => "pc-windows-msvc",

        _ => return Ok(()),
    };
    let file_name = format!("jinja-lsp-{}-{}", arch, os);
    let file_path = PathBuf::from(&file_name);
    // let binary_path = PathBuf::from(file_name.clone());
    if !file_path.exists() {
        let result: Result<()> = ( || {
            let url:String = format!(
                "https://github.com/uros-5/jinja-lsp/releases/download/v0.2.3/{file_name}",
            );
            
            let mut resp = get_follow(&url, 10)?;
            let status = resp.status_code.as_u16();
            
            if (!200..300).contains(&status) {
                PLUGIN_RPC.window_show_message(
                    MessageType::ERROR,
                    format!("Failed to download jinja-lsp ({status}), please use server path in the settings."),
                );
                return Err(anyhow::anyhow!("jinja-lsp download failed: HTTP {status} for {url}"));
            }
            let body = resp.body_read_all()?;
            std::fs::write(&file_path, &body)?;
            PLUGIN_RPC.window_show_message(
                MessageType::INFO,
                "jinja-lsp downloaded successfully!.".to_string(),
            );
            Ok(())
        })();
        
        if result.is_err() {
            PLUGIN_RPC.window_show_message(
                MessageType::ERROR,
                "Failed to download jinja-lsp, please use server path in the settings.".to_string(),
            );
            return Ok(());
        }
    }
    
    let volt_uri = std::env::var("VOLT_URI")?;
    let server_path = Url::parse(&volt_uri)?.join(&file_name)?;
    PLUGIN_RPC.start_lsp(
        server_path,
        Vec::new(),
        document_filter,
        params.initialization_options,
    );
    Ok(())
}

impl LapcePlugin for State {
    fn handle_request(&mut self, _id: u64, method: String, params: Value) {
        #[allow(clippy::single_match)]
        match method.as_str() {
            Initialize::METHOD => {
                let params: InitializeParams = serde_json::from_value(params).unwrap();
                if let Err(e) = initialize(params) {
                    PLUGIN_RPC.stderr(&format!("plugin returned with error: {e}"))
                }
            }
            _ => {}
        }
    }
}


