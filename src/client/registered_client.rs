// #[derive(Debug, Clone)]
// pub struct RegisteredClient {
//     // nickname,hostname,username,realname,password,server,isRegistred,isOperator
//     pub nickname: String,
//     pub hostname: String,
//     pub username: String,
//     pub realname: String,
//     pub password: String,
//     pub server: String,
//     pub is_registered: bool,
//     pub is_operator: bool,
// }

// impl RegisteredClient {
//     pub fn client_data_as_str(client: &RegisteredClient) -> String {
//         let mut res = String::new();
//         let nick = format!("NICK: {},", client.nickname);
//         res.push_str(&nick);
//         let name = format!("REALNAME: {},", client.realname);
//         res.push_str(&name);
//         res.pop();
//         res
//     }
// }
