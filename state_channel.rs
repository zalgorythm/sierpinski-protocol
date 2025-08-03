use serde::{Serialize, Deserialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct StateChannel {
    pub id: String,
    pub participants: Vec<String>,
    pub state: String,
    pub latest_nonce: u64,
}

impl StateChannel {
    pub fn new(participants: Vec<String>, initial_state: String) -> Self {
        StateChannel {
            id: uuid::Uuid::new_v4().to_string(),
            participants,
            state: initial_state,
            latest_nonce: 0,
        }
    }

    pub fn update_state(&mut self, new_state: String, new_nonce: u64) -> Result<(), String> {
        if new_nonce > self.latest_nonce {
            self.state = new_state;
            self.latest_nonce = new_nonce;
            Ok(())
        } else {
            Err("Nonce must be greater than current nonce.".to_string())
        }
    }

    pub fn close_channel(&self) -> String {
        // This is a placeholder for closing the channel and settling the final state on-chain.
        // In a real implementation, this would involve broadcasting the final state
        // and potentially a multi-signature transaction to the main chain.
        format!("State channel {} closed with final state: {}", self.id, self.state)
    }
}

