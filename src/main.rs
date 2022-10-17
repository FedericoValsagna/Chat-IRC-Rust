use krusty_krab::{client, server};

fn main() -> Result<(), ()> {
    let _client = client::Client::new()?;
    let _server = server::Server::new()?;
    Ok(())
}