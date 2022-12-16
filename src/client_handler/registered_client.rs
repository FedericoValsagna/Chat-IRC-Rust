#[derive(Debug)]
pub struct RegisteredClient {
    // nickname,hostname,username,realname,password,server,isRegistred,isOperator
    pub nickname: String,
    pub hostname: String,
    pub username: String,
    pub realname: String,
    pub password: String,
    pub server: String,
    pub is_registered: bool,
    pub is_operator: bool,

}