use tokio::net::TcpStream;
use tokio::net::tcp::OwnedWriteHalf;
use tokio::io::{AsyncReadExt, AsyncWriteExt, BufReader, AsyncBufReadExt};
use std::io::{self, Write};

async fn connect(ip_addr: &str, port: i32) {
    // Se connecter au serveur
    let stream = TcpStream::connect(format!("{}:{}", ip_addr, port)).await;
    match stream {
        Ok(stream) => {
            // Lancer la fonction pour communiquer avec le serveur
            communicate(stream).await;
        }
        Err(error) => {
            eprintln!("ERREUR : {error}");
        }
    }
}

async fn communicate(stream: TcpStream) {
    // Split de la partie lecture et de la partie écriture du stream
    let (mut stream_read_half, mut stream_write_half) = stream.into_split();
    
    // Boucle pour envoyer des messages au serveur
    tokio::spawn(
        async move {
            loop {
                let message_to_send = input().await;
                send_message(&mut stream_write_half, message_to_send).await;
            }
        }
    );
    
    // Tampon mémoire pour lire les messages du sreveur
    let mut buffer = [0; 1024];
    
    // Boucle de lecture des messages clients
    loop {
        // Réception du message
        match stream_read_half.read(&mut buffer).await {
            // Coupure "prévue" du serveur
            Ok(0) => {
                println!("Le serveur a coupé la connexion");
                break;
            }
            // Lecture du message
            Ok(n) => {
                let message = String::from_utf8_lossy(&buffer[..n]);
                println!("Réponse reçue : {message}");
                io::stdout().flush().expect("Impossible de vider le tampon stdout");
            }
            Err(error) => {
                eprintln!("ERREUR : {}", error);
                break;
            }
        }
    }
}

async fn input() -> String {
    let stdin = tokio::io::stdin();
    let mut reader = BufReader::new(stdin);
    let mut message_to_send = String::new();

    print!("> ");
    io::stdout().flush().expect("Impossible de vider le tampon stdout");
    reader.read_line(&mut message_to_send).await.expect("Erreur de la lecture du message");

    message_to_send.trim().to_string()
}

async fn send_message(stream_write_half: &mut OwnedWriteHalf, message_to_send: String) {
    // Envoi d'un message
    match stream_write_half.write(message_to_send.as_bytes()).await {
        Ok(_) => {
            println!("Message envoyé !");
        }
        Err(error) => {
            eprintln!("ERREUR : {}", error);
        }
    }
}

#[tokio::main]
async fn main() {
    connect("127.0.0.1", 8080).await;
}