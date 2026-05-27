mod forza_udp;

use crate::forza_udp::PACKET_SIZE;
use std::io;
use tokio::net::UdpSocket;

#[tokio::main]
async fn main() -> io::Result<()> {
    //should make this configurable later
    //and likewise use tracing/log 
    let sock = UdpSocket::bind("0.0.0.0:8080").await?;
    println!("Listening for Forza telemetry on port 8080...");
    let mut input_buf = vec![0; PACKET_SIZE];
    loop {
        let (len, addr) = sock.recv_from(&mut input_buf).await?;
        println!("{:?} bytes received from {:?}", len, addr);

    }
}
