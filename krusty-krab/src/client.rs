//! Se conecta mediante TCP a la dirección asignada por argv.
//! Lee lineas desde stdin y las manda mediante el socket.
mod user;

use crate::user::User;
use std::env::args;
use std::net::TcpStream;

static CLIENT_ARGS: usize = 3;

fn main() -> Result<(), ()> {
    let argv = args().collect::<Vec<String>>();
    if argv.len() != CLIENT_ARGS {
        println!("Cantidad de argumentos inválido");
        let app_name = &argv[0];
        println!("{:?} <host> <puerto>", app_name);
        return Err(());
    }

    let address = argv[1].clone() + ":" + &argv[2];
    println!("Conectándome a {:?}", address);

    client_run(&address).unwrap();
    Ok(())
}

/// Client run recibe una dirección y cualquier cosa "legible"
/// Esto nos da la libertad de pasarle stdin, un archivo, incluso otro socket
fn client_run(address: &str) -> std::io::Result<()> {
    // Vamos a mandar datos crudos
    let mut socket = TcpStream::connect(address)?;
    let user = User {
        nickname: "naza".to_owned(),
        hostname: "hostname".to_owned(),
        username: "naza@gmail.com".to_owned(),
        server: "my_server".to_owned()
    };
    println!("Enviando: {:?}", user);
    user.write_to(&mut socket).unwrap();
    Ok(())
}
