//! The server opens up a TCP port in the assigned port by argv
//! It reads lines received through stdout and sends them through the socket
use krusty_krab::client_handler::handler_client::ClientHandler;
use krusty_krab::db::dbmanager::DatabaseManager;
use krusty_krab::errors::error::Error;
use krusty_krab::parser::parser;
use krusty_krab::threads::thread_pool::ThreadPool;
use krusty_krab::utils::message::PrivateMessage;
use krusty_krab::utils::{ServerMessage, Message};
use std::env::args;
use std::net::{TcpListener, TcpStream};
use std::str;
use std::time::Duration;

static SERVER_ARGS: usize = 2;

// In addition to the nickname, all servers must have the
// following information about all clients: the real name of the host
// that the client is running on, the username of the client on that
// host, and the server to which the client is connected.

pub struct Server {
    nickname: String,
    host_name: String,
    username: String,
    server: String,
}

impl Server {
    pub fn new() -> Result<Self, Error> {
        let argv = args().collect::<Vec<String>>();
        if argv.len() != SERVER_ARGS {
            let message_first_line = String::from("Invalid amount of arguments!");

            let app_name = &argv[0];
            let message_second_line = format!("{:?} <host> <port>", app_name);
            let message = [message_first_line, message_second_line].join("\n");

            return Err(Error {
                name: String::from("InvalidArguments"),
                message,
            });
        }

        let address = "0.0.0.0:".to_owned() + &argv[1];
        match Self::server_run(&address) {
            Ok(()) => {
                return Ok({
                    Server {
                        nickname: "".to_string(),
                        host_name: argv[1].to_owned(),
                        username: "".to_string(),
                        server: "".to_string(),
                    }
                })
            }
            _ => {
                return Err(Error {
                    name: String::from("InvalidPort"),
                    message: String::from("Address couldn't bind. Try a different port!"),
                });
            }
        };
    }

    fn server_run(address: &str) -> std::io::Result<()> {
        // TODO: dbmanager is declared here, we should add a server config
        // and when the server starts all of the config it needs, including
        // this dbmanager, should be instantiated there
        let listener = TcpListener::bind(address)?;
        let pool = ThreadPool::new(10);
        for stream in listener.incoming() {
            println!("New connection received!");
            let connection: TcpStream = stream?;
            // Timeout is used to avoid blocking when writing to client
            connection
                .set_read_timeout(Some(Duration::from_millis(100)))
                .expect("error setting timeout");
            // let client = Client::new(connection.try_clone().unwrap());
            // client_pool.add_client(client);
            // TODO: add multithreading and pass this function to the thread pool
            // Self::handle_client(&mut connection, &mut db_manager, &mut client_pool).unwrap();
            // let mut db_manager = DatabaseManager::new();
            // db_manager.start();
            let mut handler = match ClientHandler::new(connection) {
                Ok(handler) => handler,
                Err(error) => {
                    eprintln!("Could not create handler for client, with error: {error:?}");
                    continue;
                }
            };

            pool.execute(move || {
                println!("Contraseña actual: {:?}", handler.get_password());
                println!("Nickname actual: {:?}", handler.get_nickname());
                loop {
                    let message = parser::message_from(&mut handler.get_stream());
                    match message {
                        Ok(data) => match data {
                            ServerMessage::PrivMsg(data) => {
                                PrivateMessage::send_message(
                                    data.recievers,
                                    data.text,
                                    handler.get_clients(),
                                );
                            }
                            ServerMessage::Pass(data) => {
                                let mut d = data.get_params().to_owned();
  
                                if d.len() != 1 {
                                    let mut error = String::from("ERR_NEEDMOREPARAMS");
                                    error.push('\0');
                                    println!("{}", error);
                                    handler.send_response(error);
                                    break;
                                };
                        
                                let pass = d.pop().unwrap();
                                handler.set_new_pass(pass);
                                println!("Nueva seteada: {:?}", handler.get_password());
                                

                                if let Some(true) = handler.is_registered() {
                                    let mut error = String::from("ERR_ALREADYREGISTRED");
                                    error.push('\0');
                                    println!("{}", error);
                                    handler.send_response(error);
                                    break;
                                    
                                };
                            },
                            ServerMessage::Nick(data) => {
                                let d = data.get_params().to_owned();
                                if d.len() == 0 {
                                    let mut error = String::from("ERR_NONICKNAMEGIVEN");
                                    error.push('\0');
                                    println!("{}", error);
                                    handler.send_response(error);
                                    break;
                                };

                                if let Some(_pass) = handler.get_password() {
                                    let nick = data.get_nickname().to_string();
                                    handler.set_new_nickname(nick);
                                    println!("Nick seteado: {:?}", handler.get_nickname());
                                    let handle_nick = handler.get_nickname().to_owned();
                                    if let Some(nick) = handle_nick {
                                        println!("hice el insert");
                                        let socket = handler.get_stream().try_clone().unwrap();
                                        handler.get_clients().insert(nick.to_owned(), socket);
                                    }
                                } else {
                                    let mut error = String::from("ERR_PASSNEEDEDFIRST");
                                    error.push('\0');
                                    println!("{}", error);
                                    handler.send_response(error);
                                    break;
                                }
                            }
                            _ => {
                                // TODO: add different msg implementations, use PrivMsg as guide
                                // db_manager.write(data);
                                break;
                            }
                        },
                        Err(_) => {
                            continue;
                        }
                    }
                }
            })
        }
        Ok(())
    }
}

fn main() {
    match Server::new() {
        Ok(_) => {}
        Err(e) => {
            println!("Failed starting server: {:?}", e);
        }
    }
}
