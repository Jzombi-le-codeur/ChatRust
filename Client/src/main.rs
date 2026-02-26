use tokio::net::TcpStream;
use tokio::io::{AsyncReadExt, AsyncWriteExt};
use std::env;

async fn communicate(stream: &mut TcpStream, message_to_send: &str) {
    let mut buffer = [0; 1024];
    loop {
        // Envoi d'un message
        match stream.write(message_to_send.as_bytes()).await {
            Ok(_) => {
                println!("Message envoyé !");
            }
            Err(error) => {
                eprintln!("ERREUR : {}", error);
            }
        }

        // Réception du message
        match stream.read(&mut buffer).await {
            // Coupure "prévue" du serveur
            Ok(0) => {
                println!("Le serveur a coupé la connexion");
                break;
            }
            // Lecture du message
            Ok(n) => {
                let message = String::from_utf8_lossy(&buffer[..n]);
                println!("Réponse reçue : {message}");
            }
            Err(error) => {
                eprintln!("ERREUR : {}", error);
                break;
            }
        }
    }
}
async fn connect(ip_addr: &str, port: i32, message_to_send: &str) {
    // Se connecter au serveur
    let stream = TcpStream::connect(format!("{}:{}", ip_addr, port)).await;
    match stream {
        Ok(mut stream) => {
            // Lancer la fonction pour communiquer avec le serveur
            communicate(&mut stream, &message_to_send).await;
        }
        Err(error) => {
            eprintln!("ERREUR : {error}");
        }
    }
}

#[tokio::main]
async fn main() {
    // Lancer le client, avec un message spécifique qui sera renvoyé, récupéré en argument
    let args: Vec<String> = env::args().collect();
    if args.len() > 1 {
        let message_to_send = &args[1];
        tokio::join!(connect("127.0.0.1", 8080, &message_to_send));
    } else {
        println!("Veuillez donner le message à envoyer en argument !")
    }
}