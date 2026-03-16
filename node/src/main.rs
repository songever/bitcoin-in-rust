mod handler;
mod util;

use std::path::Path;

use anyhow::Result;
use argh::FromArgs;
use btclib::types::Blockchain;

use dashmap::DashMap;
use static_init::dynamic;
use tokio::{net::{TcpListener, TcpStream}, sync::RwLock};

#[dynamic]
pub static BLOCKCHAIN: RwLock<Blockchain> = RwLock::new(Blockchain::new());
#[dynamic]
pub static NODES: DashMap<String, TcpStream> = DashMap::new();

#[derive(FromArgs)]
/// A toy blockchain node
struct Args {
    /// the port to listen on
    #[argh(option, default = "9000")]
    port: u16,
    #[argh(option, default = "String::from(\"./blockchain.cbor\")")]
    /// blockchain file location
    blockchain_file: String,
    #[argh(positional)]
    /// addresses of initial nodes
    nodes: Vec<String>,
}

#[tokio::main]
async fn main() -> Result<()> {
    let args: Args = argh::from_env();
    let port = args.port;
    let blockchain_file = args.blockchain_file;
    let nodes = args.nodes;
    
    if Path::new(&blockchain_file).exists() {
        util::load_blockchain(&blockchain_file).await?;
    } else {
        util::populate_connections(&nodes).await?;
        println!("total amount of known nodes: {}", NODES.len());
        if nodes.is_empty() {
            println!("no initial nodes provided, starting as a seed node")
        } else {
            let (longest_name, longest_count) = util::find_longest_blockchain_node().await?;
            util::download_blockchain(&longest_name, longest_count).await?;
            println!("blockchain downloaded from {}", longest_name);
            {
                let mut blockchain = BLOCKCHAIN.write().await;
                blockchain.rebuild_utxos();
            }
            {
                let mut blockchain = BLOCKCHAIN.write().await; 
                blockchain.try_adjust_target();
            }
        }
    }

    let addr = format!("0.0.0.0:{port}");
    let listener = TcpListener::bind(&addr).await?;
    tokio::spawn(util::cleanup());
    tokio::spawn(util::save(blockchain_file.clone()));
    println!("Listening on {addr}");
    loop {
        let (socket, _) = listener.accept().await?;
        tokio::spawn(handler::handle_connection(socket));
    }
}   
