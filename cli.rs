use crate::wallet::WACMWallet;
use crate::network::SierpinskiNode;
use crate::Block;
use crate::transaction::{WACMTransaction, TransactionInput, TransactionOutput};
use crate::utxo::UTXOSet;
use std::io::{self, Write};
use std::path::Path;
use crate::security::{secure_storage, wallet_restore};
use crate::greetings::{display_welcome, display_quickstart, display_easter_egg, display_mining_start, display_block_found};
use crate::consensus::{mine_fractal_hash, calculate_block_reward};
use crate::mining_tui::run_mining_tui;
use crossterm::{terminal, ExecutableCommand};
use std::time::Duration;
use tokio::time::sleep;

pub async fn run_cli() -> Result<(), Box<dyn std::error::Error>> {
    let mut wallet: Option<WACMWallet> = None;
    let mut node: Option<SierpinskiNode> = None;
    let mut utxo_set = UTXOSet::new();
    let mut parent_nodes_mined: u64 = 0;

    display_welcome();

    loop {
        print!("\nSierpinski> ");
        io::stdout().flush()?;

        let mut command = String::new();
        io::stdin().read_line(&mut command)?;
        let command = command.trim();

        let parts: Vec<&str> = command.split_whitespace().collect();

        match parts.get(0) {
            Some(&"create_wallet") => {
                let new_wallet = WACMWallet::new()?;
                println!("Wallet created with public key: {}", new_wallet.get_public_key());
                wallet = Some(new_wallet);
            },
            Some(&"load_wallet") => {
                if parts.len() < 3 {
                    println!("Usage: load_wallet <file_path> <password>");
                    continue;
                }
                let file_path = Path::new(parts[1]);
                let password = parts[2];
                match wallet_restore(file_path, password) {
                    Ok(key_pair) => {
                        let loaded_wallet = WACMWallet::from_key_pair(key_pair);
                        println!("Wallet loaded with public key: {}", loaded_wallet.get_public_key());
                        wallet = Some(loaded_wallet);
                    },
                    Err(e) => println!("Failed to load wallet: {}", e),
                }
            },
            Some(&"save_wallet") => {
                if let Some(w) = &wallet {
                    if parts.len() < 3 {
                        println!("Usage: save_wallet <file_path> <password>");
                        continue;
                    }
                    let file_path = Path::new(parts[1]);
                    let password = parts[2];
                    match secure_storage(w.key_pair.pkcs8_bytes(), password, file_path) {
                        Ok(_) => println!("Wallet saved to {}", file_path.display()),
                        Err(e) => println!("Failed to save wallet: {}", e),
                    }
                } else {
                    println!("No wallet created yet. Use \'create_wallet\' first.");
                }
            },
            Some(&"get_balance") => {
                if let Some(w) = &wallet {
                    println!("Current balance: {}", utxo_set.get_balance(w.get_public_key()));
                } else {
                    println!("No wallet created yet. Use \'create_wallet\' first.");
                }
            },
            Some(&"send_wacm") => {
                if let Some(w) = &mut wallet {
                    if parts.len() < 4 {
                        println!("Usage: send_wacm <recipient_public_key> <amount> <fee>");
                        continue;
                    }
                    let recipient = parts[1].to_string();
                    let amount: f64 = parts[2].parse().unwrap_or(0.0);
                    let fee: f64 = parts[3].parse().unwrap_or(0.0);

                    // Simplified UTXO selection for demonstration
                    let available_utxos: Vec<&UTXO> = utxo_set.unspent_outputs.values()
                        .filter(|utxo| utxo.recipient == w.get_public_key())
                        .collect();

                    let mut inputs: Vec<TransactionInput> = Vec::new();
                    let mut input_sum = 0.0;

                    for utxo in available_utxos {
                        inputs.push(TransactionInput { utxo_id: format!("{}:{}", utxo.transaction_id, utxo.output_index), signature: String::new() });
                        input_sum += utxo.amount;
                        if input_sum >= amount + fee {
                            break;
                        }
                    }

                    if input_sum < amount + fee {
                        println!("Insufficient balance to cover amount and fee.");
                        continue;
                    }

                    let mut outputs: Vec<TransactionOutput> = Vec::new();
                    outputs.push(TransactionOutput { amount, recipient: recipient.clone() });

                    // Return change if any
                    if input_sum > amount + fee {
                        outputs.push(TransactionOutput { amount: input_sum - amount - fee, recipient: w.get_public_key().to_string() });
                    }

                    let mut transaction = WACMTransaction::new(inputs, outputs, fee);
                    w.sign_transaction(&mut transaction);

                    if let Some(n) = &mut node {
                        if n.add_transaction_to_pool(transaction.clone()) {
                            println!("Transaction added to pool: {}", transaction.id);
                            // In a real scenario, remove spent UTXOs from the set
                            for input in &transaction.inputs {
                                let parts: Vec<&str> = input.utxo_id.split(":").collect();
                                if parts.len() == 2 {
                                    let tx_id = parts[0];
                                    let out_idx: u32 = parts[1].parse().unwrap_or(0);
                                    utxo_set.remove_utxo(tx_id, out_idx);
                                }
                            }
                            // Add new UTXOs from outputs
                            for (i, output) in transaction.outputs.iter().enumerate() {
                                utxo_set.add_utxo(UTXO { transaction_id: transaction.id.clone(), output_index: i as u32, amount: output.amount, recipient: output.recipient.clone() });
                            }
                        } else {
                            println!("Transaction validation failed.");
                        }
                    } else {
                        println!("Node not running. Start node first.");
                    }
                } else {
                    println!("No wallet created yet. Use \'create_wallet\' first.");
                }
            },
            Some(&"start_node") => {
                if node.is_none() {
                    match SierpinskiNode::new().await {
                        Ok(n) => {
                            node = Some(n);
                            println!("Sierpinski Node started.");
                            // In a real application, you\'d run the node in a separate task
                            // tokio::spawn(async move { node.unwrap().run().await });
                        },
                        Err(e) => println!("Failed to start node: {}", e),
                    }
                } else {
                    println!("Node is already running.");
                }
            },
            Some(&"view_ledger") => {
                if let Some(n) = &node {
                    if n.ledger.is_empty() {
                        println!("Ledger is empty.");
                    } else {
                        println!("\n--- Current Ledger ---");
                        for block in &n.ledger {
                            println!("Block Hash: {}", block.hash);
                            println!("  Parent: {:?}", block.parent_hash);
                            println!("  Transactions: {}", block.transactions.len());
                            println!("----------------------");
                        }
                        println!("--- End of Ledger ---\n");
                    }
                } else {
                    println!("Node not running. Start node first.");
                }
            },
            Some(&"mine") => {
                if let Some(n) = &mut node {
                    if n.ledger.is_empty() {
                        println!("Cannot mine without a genesis block. Create one first.");
                        continue;
                    }
                    display_mining_start();
                    let last_block = n.ledger.last().unwrap();
                    let difficulty = "00"; // Example difficulty
                    let child_merkle_roots = [
                        "root1".to_string(),
                        "root2".to_string(),
                        "root3".to_string(),
                    ]; // Placeholder

                    let (nonce, hash) = mine_fractal_hash(&last_block.hash, &child_merkle_roots, difficulty);
                    display_block_found(&hash, nonce);
                    parent_nodes_mined += 1;
                    let reward = calculate_block_reward(parent_nodes_mined);
                    println!("Block reward: {}", reward);

                    // Simplified: Add a new block to the ledger
                    let new_block = Block::new(vec![], Some(last_block.hash.clone()));
                    n.ledger.push(new_block);

                } else {
                    println!("Node not running. Start node first.");
                }
            },
            Some(&"quickstart") => {
                display_quickstart();
            },
            Some(&"easter_egg") => {
                display_easter_egg();
                // Wait for user to press a key
                let _ = io::stdin().read_line(&mut String::new());
                terminal::Clear(terminal::ClearType::All).execute(io::stdout())?;
                display_welcome(); // Redisplay welcome after easter egg
            },
            Some(&"mine_tui") => {
                run_mining_tui().await?;
                terminal::Clear(terminal::ClearType::All).execute(io::stdout())?;
                display_welcome(); // Redisplay welcome after TUI
            },
            Some(&"help") => {
                println!("\nAvailable commands:");
                println!("  create_wallet       - Create a new Waclainium wallet.");
                println!("  load_wallet <file_path> <password> - Load a wallet from an encrypted file.");
                println!("  save_wallet <file_path> <password> - Save the current wallet to an encrypted file.");
                println!("  get_balance         - Display the current Waclainium balance.");
                println!("  send_wacm <recipient_public_key> <amount> <fee> - Send Waclainium to another address.");
                println!("  start_node          - Start the Sierpinski network node.");
                println!("  view_ledger         - View the current state of the blockchain ledger.");
                println!("  mine                - Start mining for new blocks (simplified).");
                println!("  mine_tui            - Launch the interactive mining TUI.");
                println!("  quickstart          - Display a quick start guide.");
                println!("  easter_egg          - Discover a hidden surprise!");
                println!("  help                - Display this help message.");
                println!("  exit                - Exit the Sierpinski CLI.");
            },
            Some(&"exit") => {
                println!("Exiting Sierpinski CLI.");
                break;
            },
            _ => println!("Unknown command. Type \'help\' or \'quickstart\' for available commands."),
        }
    }

    Ok(())
}


