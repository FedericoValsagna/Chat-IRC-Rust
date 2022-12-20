# 22C2-Don-Cangrejo

## Team Members

- Santiago Ronchi
- Ernesto Dainesi
- Nazarena Rueda
- Federico Valsagna

## Starting server

To start our server you must run:

```shell
cargo run --bin server <SERVERIP> <SERVERPORT> <ROOTFLAG> <ROOTIP> <ROOTPORT>
```
Where ROOTFLAG is a string which must be "ROOT" if the server to initialize is a root server. In case the server is ROOT, the flag is the last parameter,<ROOTIP> and <ROOTPORT> should not be added to the command.

<SERVERIP> is the ip address in which the server is hosted, should be the own computer IP
<SERVERPORT> is the port in which the server will be opened
<ROOTIP> is the ip address of the root server
<ROOTPORT> is the port of the root server

## Starting the UI

To start the UI run:

```shell
cargo run --bin app
```

## Basic Usage

### Welcome and login screens

Once running the client, you should see this welcome screen:  
![welcome](./assets/welcome-screen.png)

After pressing the connect button you should see this screen:  
![login](./assets/login-screen.png)

- The first 3 fields are the nickname, username and realname like the IRS fields.
- Hostname refers to the own ipv4.
- Servers refers to the ipv4 in which the server is located. It should be the same as the <SERVERIP> of the server to be connected.
- Port is the port in which the server is located. It should be the same as the <SERVERPORT> of the server to be connected.
- Password is the password like the IRS field.

### Main screen

This is the screen of the application.  
![app](./assets/main-chatroom-empty.png)

At the left we see the list of the channels that we joined and 2 buttons, one to see the list of the channels that we can join and the other to create a new channel. At the right we see a list of the user's nicknames and a refresh button (When a new client connects to the server you need to refresh the client list in order to see them).

### Sending a private message  

We can select a user from the list by clicking on the nickname, then write on the center textbox, click the send button and that will send a private message to them.

![privmsg_presend](./assets/privmsg-presend.png)
![privmsg_possend](./assets/privmsg-possend.png)

### Creating a channel  

To create a channel we have the '+' button on the left. Once clicked this window will open.

![channel_creation](./assets/channel-creation.png)

Here we can set the channel name, some key and topic if needed and set the toggles of different channel modes.

Once created the channel will appear on the left list.

![pos_channel_creation](./assets/pos-channel-creation.png)

### Join a channel

To join a channel we have the 'Join?' button at the bottom. Once clicked it will replace the channel list from the channels that we are part of to the list of joinable channels. To join
you have to click on it. If a key is required another window will pop up asking for it.

![joining_channel](./assets/joining-channel.png)  

When seeing the available channels the 'Join?' button will turn into an arrow button, which sends you back to the previous state (In which you see which channels you are joined)

![channel_key](./assets/channel-key.png)

Sending a private message in a channel it's the same procedure as sending a private message to a user. You need to be on the channel and just use the textbox.


### Commands

You can perform commands in the textbox by inputting first the '/' character and then the command like this
![command-mode](./assets/command-mode.png)

Some available commands are:
 - Oper
 - Mode
 - Quit
 - Notice
 - Part
 - Invite
 - Kick
 - Away
 - List
 - Topic
 - Whois
 - Server
 - Squit