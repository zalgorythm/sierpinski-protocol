use libp2p::{
    identify, mdns, noise, swarm::SwarmEvent, tcp, yamux, Multiaddr, PeerId, Swarm, Transport,
};
use libp2p::swarm::{NetworkBehaviour, Swarm as LibP2PSwarm};
use std::collections::HashMap;
use std::error::Error;
use tokio::sync::mpsc;
use serde::{Serialize, Deserialize};
use crate::{Block, WACMTransaction};

#[derive(NetworkBehaviour)]
#[behaviour(out_event = "SierpinskiEvent")]
pub struct SierpinskiBehaviour {
    pub mdns: mdns::Behaviour,
    pub identify: identify::Behaviour,
}

#[derive(Debug)]
pub enum SierpinskiEvent {
    Mdns(mdns::Event),
    Identify(identify::Event),
}

impl From<mdns::Event> for SierpinskiEvent {
    fn from(event: mdns::Event) -> Self {
        SierpinskiEvent::Mdns(event)
    }
}

impl From<identify::Event> for SierpinskiEvent {
    fn from(event: identify::Event) -> Self {
        SierpinskiEvent::Identify(event)
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum NetworkMessage {
    RequestLedger,
    LedgerResponse(Vec<Block>),
    NewBlock(Block),
    NewTransaction(WACMTransaction),
    BroadcastBlocks(Vec<Block>),
}

pub struct SierpinskiNode {
    pub swarm: LibP2PSwarm<SierpinskiBehaviour>,
    pub peers: HashMap<PeerId, Multiaddr>,
    pub ledger: Vec<Block>,
    pub transaction_pool: HashMap<String, WACMTransaction>,
}

impl SierpinskiNode {
    pub async fn new() -> Result<Self, Box<dyn Error>> {
        let local_key = libp2p::identity::Keypair::generate_ed25519();
        let local_peer_id = PeerId::from(local_key.public());
        println!("Local peer id: {:?}", local_peer_id);

        let transport = tcp::tokio::Transport::new(tcp::Config::default().nodelay(true))
            .upgrade(libp2p::core::upgrade::Version::V1)
            .authenticate(noise::NoiseAuthenticated::xx(&local_key)?)
            .multiplex(yamux::YamuxConfig::default())
            .boxed();

        let behaviour = SierpinskiBehaviour {
            mdns: mdns::Behaviour::new(mdns::Config::default(), local_peer_id)?,
            identify: identify::Behaviour::new(identify::Config::new(
                "/sierpinski/1.0.0".to_string(),
                local_key.public(),
            )),
        };

        let mut swarm = LibP2PSwarm::with_tokio_executor(transport, behaviour, local_peer_id);

        swarm.listen_on("/ip4/0.0.0.0/tcp/0".parse()?)?;

        Ok(SierpinskiNode {
            swarm,
            peers: HashMap::new(),
            ledger: Vec::new(),
            transaction_pool: HashMap::new(),
        })
    }

    pub fn add_peer(&mut self, peer_id: PeerId, addr: Multiaddr) {
        self.peers.insert(peer_id, addr.clone());
        self.swarm.dial(addr).ok();
    }

    pub fn add_transaction_to_pool(&mut self, transaction: WACMTransaction) -> bool {
        if self.validate_transaction(&transaction) {
            self.transaction_pool.insert(transaction.transaction_id.clone(), transaction);
            true
        } else {
            false
        }
    }

    pub fn validate_transaction(&self, transaction: &WACMTransaction) -> bool {
        // 1. Check for valid signature
        // In a real implementation, this would require the sender\'s public key
        // For now, we\'ll assume the signature is valid if it exists.
        if transaction.signature.is_none() {
            println!("Transaction validation failed: Missing signature.");
            return false;
        }

        // 2. Ensure sender has enough Waclainium (simplified for now)
        // This would typically involve checking UTXOs or account balances on the ledger.
        // For this phase, we\'ll just return true if signature exists.
        true
    }

    pub fn sync_protocol(&mut self, peer_id: PeerId) {
        // In a real implementation, this would send a NetworkMessage::RequestLedger
        // to the peer and handle the LedgerResponse.
        println!("Syncing with peer: {:?}", peer_id);
        // For demonstration, let's assume we receive a ledger and update ours
        // In a real scenario, this would involve more complex logic to resolve conflicts
        // and ensure the longest chain is adopted.
        // self.ledger = received_ledger;
    }

    pub fn broadcast_node(&mut self, blocks: Vec<Block>) {
        // In a real implementation, this would send a NetworkMessage::BroadcastBlocks
        // to all connected peers.
        println!("Broadcasting {} blocks to {} peers", blocks.len(), self.peers.len());
        for block in blocks {
            self.ledger.push(block);
        }
    }

    pub async fn run(&mut self) -> Result<(), Box<dyn Error>> {
        loop {
            match self.swarm.select_next_some().await {
                SwarmEvent::NewListenAddr { address, .. } => {
                    println!("Listening on {:?}", address);
                }
                SwarmEvent::Behaviour(SierpinskiEvent::Mdns(mdns::Event::Discovered(list))) => {
                    for (peer_id, multiaddr) in list {
                        println!("Discovered peer: {:?} at {:?}", peer_id, multiaddr);
                        self.add_peer(peer_id, multiaddr);
                    }
                }
                SwarmEvent::Behaviour(SierpinskiEvent::Mdns(mdns::Event::Expired(list))) => {
                    for (peer_id, _multiaddr) in list {
                        println!("Peer expired: {:?}", peer_id);
                        self.peers.remove(&peer_id);
                    }
                }
                SwarmEvent::Behaviour(SierpinskiEvent::Identify(identify::Event::Received {
                    peer_id,
                    info,
                })) => {
                    println!("Identified peer: {:?} with info: {:?}", peer_id, info);
                }
                _ => {}
            }
        }
    }
}

