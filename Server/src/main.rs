use std::net::SocketAddr;
use tokio::net::{TcpListener};
use tokio::io::{AsyncReadExt, AsyncWriteExt};

async fn listen(ip_addr: &str, port: i32) {
    // Ecoute du serveur
    let listener = TcpListener::bind(format!("{}:{}", ip_addr, port)).await;
    match listener {
        Ok(listener) => {
            loop {
                // Accepter la connexion
                match listener.accept().await {
                    Ok((mut stream, addr)) => {
                        println!("Connexion reçue : {}", addr);

                        // Créer une tâche asynchrone, qui gère la communication avec un client
                        tokio::spawn(
                            async move {
                                communicate(&mut stream, addr).await;
                            }
                        );
                    }
                    Err(error) => {
                        eprintln!("ERREUR : {error}");
                    }
                }
            }
        }
        Err(error) => {
            eprintln!("ERREUR : {error}");
        }
    }
}

async fn communicate(stream: &mut tokio::net::TcpStream, addr: SocketAddr) {
    // Tampon Mémoire pour recevoir les messages du client
    let mut buffer = [0; 1024];
    loop {
        // Recevoir les messages du client
        match stream.read(&mut buffer).await {
            Ok(0) => {
                println!("Client déconnecté");
                break;
            }
            Ok(n) => {
                // Lire le message du client
                let message = String::from_utf8_lossy(&buffer[..n]);
                println!("{} : Message reçu : {}", addr, message);

                // Définir et envoyer la réponse
                let response = format!("Message reçu : \"{}\"", message);
                match stream.write(response.as_bytes()).await {
                    Ok(_) => {
                        println!("Message envoyé !");
                    }
                    Err(error) => {
                        eprintln!("ERREUR : {error}");
                        break;
                    }
                };
            }
            Err(error) => {
                // Erreur en cas de coupure du signal
                println!("Erreur : {}", error);
                break;
            }
        }
    }
}

#[tokio::main]
async fn main() {
    // Lancer le serveur
    tokio::join!(listen("127.0.0.1", 8080));
}
