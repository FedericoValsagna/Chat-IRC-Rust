# IRC Chat in Rust

An IRC server and graphical chat client written in Rust, following the [RFC 1459](https://www.rfc-editor.org/rfc/rfc1459) protocol, with Direct Client-to-Client (DCC) extensions for peer-to-peer chat and file transfer.

Final project for *Taller de Programación I* (Faculty of Engineering, University of Buenos Aires — FIUBA), second semester 2022. Originally developed as team "Don Cangrejo" in [taller-1-fiuba-rust/22C2-Don-Cangrejo](https://github.com/taller-1-fiuba-rust/22C2-Don-Cangrejo).

## Tech Stack

- **Rust** (2021 edition), using only the standard library for networking and concurrency (`std::net` TCP sockets and threads)
- **GTK 3** via [gtk-rs](https://gtk-rs.org/) for the client's graphical interface
- [`zip`](https://crates.io/crates/zip) crate for file compression

## Team Members

- Santiago Ronchi
- Ernesto Dainesi
- Nazarena Rueda
- Federico Valsagna

## Starting Server

To start our server you must run:

```shell
cargo run --bin server <SERVERIP> <SERVERPORT> <ROOTFLAG> <ROOTIP> <ROOTPORT>
```
Where ROOTFLAG is a string which must be "ROOT" if the server to initialize is a root server. In case the server is ROOT, the flag is the last parameter,<ROOTIP> and <ROOTPORT> should not be added to the command.

<SERVERIP> is the ip address in which the server is hosted, should be the own computer IP
<SERVERPORT> is the port in which the server will be opened
<ROOTIP> is the ip address of the root server
<ROOTPORT> is the port of the root server

## Starting Client

To start the client you must run:

```shell
cargo run --bin app
```

## Basic Usage

### Login and Registration to application

Once the client is running, you should see the login/registration screen:  

![welcome](./assets/login_page.png)

If you are already registered in the database, you should be able to input your nickname, password, address and hostname and enter to the application.

After pressing the login button you should see the main screen.

If you are a new user to the application you need to register first. After clicking the register button, you should see this view:

![login](./assets/registration_page.png)

- The first 3 fields are the nickname, username and realname like the IRC fields.
- Hostname refers to the own ipv4.
- Servers refers to the ipv4 in which the server is located. It should be the same as the <SERVERIP> of the server to be connected.
- Port is the port in which the server is located. It should be the same as the <SERVERPORT> of the server to be connected.
- Password is the password like the IRC field.

### Main screen

This is the screen of the application.  
![app](./assets/main-chatroom-empty.png)

At the left we see the list of the channels that we joined and 2 buttons, one to see the list of the channels that we can join and the other to create a new channel. At the right we see a list of user's nicknames and a refresh button (When a new client connects to the server you need to refresh the client list in order to see them).

### Sending a private message  

We can select a user from the list by clicking on the nickname, then write on the center textbox, click the send button and that will send a private message to them.

![privmsg_presend](./assets/privmsg-presend.png)
![privmsg_possend](./assets/privmsg-possend.png)

### Creating a channel  

To create a channel we have the '+' button on the left. Once clicked, this window will open.

![channel_creation](./assets/channel-creation.png)

Here we can set the channel name, some key and topic if needed and set the toggles of different channel modes.

Once the channel is created, it will appear on the left side of the list.

![pos_channel_creation](./assets/pos-channel-creation.png)

### Join a channel

To join a channel we have the 'Join?' button at the bottom. Once clicked it will replace the channel list from the channels that we are part of to the list of joinable channels. To join
you have to click on it. If a key is required another window will pop up asking for it.

![joining_channel](./assets/joining-channel.png)  

When seeing the available channels the 'Join?' button will turn into an arrow button, which sends you back to the previous state (In which you see which channels you are joined)

![channel_key](./assets/channel-key.png)

Sending a private message in a channel it's the same procedure as sending a private message to a user. You need to be on the channel and just use the textbox.


### Commands

You can perform commands in the textbox by inputting first the '/' character and then the command like this:

![command-mode](./assets/command-mode.png)

### Messages

*Connection and Registration:*

- Password message [4.1.1](https://www.rfc-editor.org/rfc/rfc1459#section-4.1.1)
- Nickname message [4.1.2](https://www.rfc-editor.org/rfc/rfc1459#section-4.1.2)
- User message [4.1.3](https://www.rfc-editor.org/rfc/rfc1459#section-4.1.3)
- Operator message [4.1.5](https://www.rfc-editor.org/rfc/rfc1459#section-4.1.5)
- Quit message [4.1.6](https://www.rfc-editor.org/rfc/rfc1459#section-4.1.6)
- Server message [4.1.4](https://www.rfc-editor.org/rfc/rfc1459#section-4.1.4)
- Server Quit message [4.1.7](https://www.rfc-editor.org/rfc/rfc1459#section-4.1.7)

*Message exchange:*

- Private messages [4.4.1](https://www.rfc-editor.org/rfc/rfc1459#section-4.4.1)
- Notice messages [4.4.2](https://www.rfc-editor.org/rfc/rfc1459#section-4.4.2)

*Channels:*

- Join message [4.2.1](https://www.rfc-editor.org/rfc/rfc1459#section-4.2.1)
- Part message [4.2.2](https://www.rfc-editor.org/rfc/rfc1459#section-4.2.2)
- Names message [4.2.5](https://www.rfc-editor.org/rfc/rfc1459#section-4.2.5)
- List message [4.2.6](https://www.rfc-editor.org/rfc/rfc1459#section-4.2.6)
- Invite message [4.2.7](https://www.rfc-editor.org/rfc/rfc1459#section-4.2.7)
- Mode message [4.2.3](https://www.rfc-editor.org/rfc/rfc1459#section-4.2.3)
- Topic message [4.2.4](https://www.rfc-editor.org/rfc/rfc1459#section-4.2.4)
- Kick message [4.2.8](https://www.rfc-editor.org/rfc/rfc1459#section-4.2.8)

*User Information:*
- Who query [4.5.1](https://www.rfc-editor.org/rfc/rfc1459#section-4.5.1)
- Whois query [4.5.2](https://www.rfc-editor.org/rfc/rfc1459#section-4.5.2)

*Other Features:*
- Away message [5.1](https://www.rfc-editor.org/rfc/rfc1459#section-5.1)

### Extended Functionality

We have extended IRC protocol to use Direct Client-to-Client ([DCC](https://www.irchelp.org/protocol/dccspec.html)). This means that we are supporting safe and secure conversations between clients and P2P file sending.

#### DCC CHAT

If we want to start a secure peer to peer connection between clients, we need to click on "Private Chat". After doing that, we will need to fill in the port to be able to connect to the client. You should see this view:


 ![port_input](./assets/port_input.jpeg)
 
 The other client will receive a notification. They can either accept it or reject it.
 
 ![notification](./assets/accept_connection.jpeg)
 
 
 If they opt for accepting it, they will be able to start chatting. The following view should be seen afterwards:
 
  ![peer_chat](./assets/peer_chat.jpeg)
  
  
  #### File compression & DCC SEND
  
  You can also send files through peer to peer connections. 
  
   Lets suppose you want to send a file named filename.txt located in the Downloads folder. You should enter the whole path: (/home/username/Downloads/filename.txt).
  
  If you click the "Upload" button, you should be able to see the following view:
 
  
   ![file_sending](./assets/file-sending.jpeg)
  
 The receiver of the file can choose where they want to save the incoming file (choose path). They will see this view:
 
 ![file_receiver](./assets/save_file.jpeg)
 
 Remember that even though you need to input the absolute path to the file, you don't need to input the extension of the file.
 
 
  If you want to zip files you can click on the "zip" button to compress a file. We have used an external [crate](https://crates.io/crates/zip) for this ability.
 
 #### DCC RESUME
 
 If the file cannot be totally processed due to a disconnection or problem in the application, the upload can be resumed from the last point processed.
 
 
 ![download_percentage](./assets/downloading_percentage.jpeg)
 
 ![resume_download](./assets/resume_download.jpeg)
 
 Upon clicking Accept, the file processing will continue from given position onwards.
 
 #### DCC CLOSE
 
 To close the peer connection it will just be enough to close the window. This will kill the DCC connection.
 
 
