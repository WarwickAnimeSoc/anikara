pub mod backend;

use config::{Config, File};
use futures_util::FutureExt;
use rust_socketio::{
    Payload,
    asynchronous::{Client, ClientBuilder},
};
use serde::Deserialize;
use tokio;

#[derive(Debug, Deserialize)]
pub struct MoeConfig {
    pub moe_server: String,
    pub moe_api: String,
    pub username: String,
    pub password: String,
}

#[derive(Debug, Deserialize)]
pub struct USConfig {
    pub us_server: String,
    pub song_dir: String,
}

#[derive(Debug, Deserialize)]
pub struct KaraConfig {
    pub karaokemugen: MoeConfig,
    pub vocaluxe: USConfig,
}

#[derive(Debug, Deserialize)]
pub struct Context {
    pub username: String,
    pub auth_token: String,
}

impl Context {
    fn new() -> Context {
        Context {
            username: String::new(),
            auth_token: String::new(),
        }
    }
}

fn load_config() -> Result<KaraConfig, config::ConfigError> {
    let settings = Config::builder()
        .add_source(File::with_name("config/default"))
        .build()?;

    settings.try_deserialize()
}

#[tokio::main]
async fn main() {
    let client = reqwest::Client::new();
    let mut ctx: Context = Context::new();
    let config = load_config().unwrap();

    let socket = ClientBuilder::new(config.karaokemugen.moe_server.to_owned())
        .namespace("/")
        .on("error", |err, _| {
            async move { eprintln!("Error: {:#?}", err) }.boxed()
        })
        .connect()
        .await
        .expect("Connection Failed");

    println!("{:?}", config);
    let auth_res = backend::networking::moe::auth(&socket, &config).await;
    println!("{:#?}", auth_res);
    match auth_res {
        Ok(res) => {
            ctx.auth_token = res[0].to_owned();
            ctx.username = res[1].to_owned();
        }
        Err(e) => eprintln!("Error: {:?}", e),
    }
    let search_res =
        backend::networking::moe::server_search("Cosmic Princess Kaguya", &config, &client)
            .await
            .unwrap()
            .content;

    println!("{:#?}", search_res);

    let response = backend::networking::moe::client_play(
        &config,
        &ctx,
        "043a11c0-e0d4-4344-bb2b-194e02b1cc60".to_string(),
    )
    .await;

    println!("{:#?}", response);

    backend::networking::moe::toggle_aot(&config, &ctx).await;
}
