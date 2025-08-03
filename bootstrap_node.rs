use libp2p::{Multiaddr, PeerId};
use libp2p::swarm::SwarmEvent;
use libp2p::futures::StreamExt;
use crate::network::SierpinskiNode;

pub async fn run_bootstrap_node(listen_addr: Multiaddr) -> Result<(), Box<dyn std::error::Error>> {
    println!("Starting Sierpinski Bootstrap Node...");
    println!("Listening on: {}", listen_addr);

    let mut node = SierpinskiNode::new().await?;
    node.swarm.listen_on(listen_addr.clone())?;

    loop {
        match node.swarm.select_next_some().await {
            SwarmEvent::NewListenAddr { address, .. } => {
                println!("Local node listening on {:?}", address);
            }
            SwarmEvent::ConnectionEstablished { peer_id, .. } => {
                println!("Connection established with peer: {:?}", peer_id);
            }
            SwarmEvent::ConnectionClosed { peer_id, .. } => {
                println!("Connection closed with peer: {:?}", peer_id);
            }
            SwarmEvent::IncomingConnection { .. } => {
                // println!("Incoming connection");
            }
            SwarmEvent::OutgoingConnectionError { peer_id, error } => {
                eprintln!("Outgoing connection error to {:?}: {:?}", peer_id, error);
            }
            SwarmEvent::ListenerError { error } => {
                eprintln!("Listener error: {:?}", error);
            }
            SwarmEvent::Dialing { peer_id, .. } => {
                // println!("Dialing peer: {:?}", peer_id);
            }
            _ => {}
        }
    }
}

pub fn get_bootstrap_peer_id(addr: &Multiaddr) -> Result<PeerId, Box<dyn std::error::Error>> {
    let peer_id = addr.iter().find_map(|p| {
        if let libp2p::multiaddr::Protocol::P2p(hash) = p {
            PeerId::from_multihash(hash).ok()
        } else {
            None
        }
    }).ok_or("No PeerId found in Multiaddr")?;
    Ok(peer_id)
}


