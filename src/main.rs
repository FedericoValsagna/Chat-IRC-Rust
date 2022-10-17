use std::{env::args, io::{self, BufRead, Stdin}};
use crate::client::Client;
use crate::utils:Utils;
static CLIENT_ARGS: usize = 3;

fn main() -> Result<(), ()> {
    let argv = args().collect::<Vec<String>>();
    if argv.len() != CLIENT_ARGS {
        println!("Invalid amount of arguments!");
        let app_name = &argv[0];
        println!("{:?} <host> <port>", app_name);
        return Err(());
    }

    let address = argv[1].clone() + ":" + &argv[2];
    println!("Connecting to {:?}", address);

    let stdin:Stdin = io::stdin();
    let _client = Client::new(&address, &stdin);
    Ok(())
}