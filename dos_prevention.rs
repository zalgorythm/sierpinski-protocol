use std::collections::HashMap;
use std::time::{Instant, Duration};

// Simple rate limiting structure
pub struct RateLimiter {
    pub requests: HashMap<String, Vec<Instant>>,
    pub limit: usize,
    pub window: Duration,
}

impl RateLimiter {
    pub fn new(limit: usize, window_seconds: u64) -> Self {
        RateLimiter {
            requests: HashMap::new(),
            limit,
            window: Duration::from_secs(window_seconds),
        }
    }

    pub fn allow_request(&mut self, ip_address: String) -> bool {
        let now = Instant::now();
        let entry = self.requests.entry(ip_address).or_insert_with(Vec::new);

        // Remove old requests outside the window
        entry.retain(|&time| now.duration_since(time) < self.window);

        if entry.len() < self.limit {
            entry.push(now);
            true
        } else {
            false
        }
    }
}

// Placeholder for more advanced DoS prevention strategies
pub fn detect_unusual_activity(peer_id: &str, activity_score: u32) -> bool {
    // In a real system, this would involve analyzing network traffic patterns,
    // connection rates, message sizes, and other heuristics.
    // For demonstration, a simple threshold.
    if activity_score > 100 {
        println!("Detected unusual activity from peer {}: score {}", peer_id, activity_score);
        true
    } else {
        false
    }
}

pub fn implement_firewall_rules(ip_address: &str, action: &str) {
    // This would interact with the host system's firewall (e.g., iptables on Linux)
    // to block or rate-limit traffic from a specific IP address.
    println!("Implementing firewall rule for {}: {}", ip_address, action);
}


