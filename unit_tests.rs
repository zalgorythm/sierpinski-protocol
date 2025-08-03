use sierpinski_protocol_rust::wallet::WACMWallet;
use sierpinski_protocol_rust::transaction::{WACMTransaction, TransactionInput, TransactionOutput};
use sierpinski_protocol_rust::utxo::{UTXO, UTXOSet};
use sierpinski_protocol_rust::security::{check_double_spend, secure_storage, wallet_restore};
use sierpinski_protocol_rust::consensus::{calculate_fractal_hash, mine_fractal_hash, adjust_difficulty, calculate_block_reward, resolve_fork, calculate_transaction_fee};
use sierpinski_protocol_rust::Block;
use sierpinski_protocol_rust::merkle_tree::MerkleTree;
use sierpinski_protocol_rust::smart_contract::{SmartContract, SmartContractType};
use sierpinski_protocol_rust::bridge::BridgeTransfer;
use sierpinski_protocol_rust::sharding::{Shard, ShardManager};
use sierpinski_protocol_rust::zkp::ZeroKnowledgeProof;
use sierpinski_protocol_rust::state_channel::StateChannel;
use sierpinski_protocol_rust::finality::{check_finality, get_immutable_blocks};
use sierpinski_protocol_rust::data_storage::{CompressedBlock, store_compressed_block, load_compressed_block};
use sierpinski_protocol_rust::dos_prevention::RateLimiter;

use std::path::Path;
use std::fs;

#[test]
fn test_wallet_creation() {
    let wallet = WACMWallet::new().unwrap();
    assert!(!wallet.get_public_key().is_empty());
}

#[test]
fn test_transaction_signing_and_verification() {
    let wallet = WACMWallet::new().unwrap();
    let mut tx = WACMTransaction::new(vec![], vec![TransactionOutput { amount: 10.0, recipient: "recipient_pk".to_string() }], 0.0);
    tx.sign_transaction(&wallet.key_pair);
    assert!(tx.verify_signature(&wallet.key_pair.public_key().as_ref()));
}

#[test]
fn test_utxo_set() {
    let mut utxo_set = UTXOSet::new();
    let utxo1 = UTXO { transaction_id: "tx1".to_string(), output_index: 0, amount: 50.0, recipient: "addr1".to_string() };
    let utxo2 = UTXO { transaction_id: "tx2".to_string(), output_index: 0, amount: 30.0, recipient: "addr2".to_string() };

    utxo_set.add_utxo(utxo1.clone());
    utxo_set.add_utxo(utxo2.clone());

    assert_eq!(utxo_set.get_balance("addr1"), 50.0);
    assert_eq!(utxo_set.get_balance("addr2"), 30.0);

    utxo_set.remove_utxo("tx1", 0);
    assert_eq!(utxo_set.get_balance("addr1"), 0.0);
}

#[test]
fn test_double_spend_check() {
    let mut utxo_set = UTXOSet::new();
    let utxo1 = UTXO { transaction_id: "tx1".to_string(), output_index: 0, amount: 50.0, recipient: "addr1".to_string() };
    utxo_set.add_utxo(utxo1.clone());

    let tx_input = TransactionInput { utxo_id: "tx1:0".to_string(), signature: String::new() };
    let tx = WACMTransaction::new(vec![tx_input.clone()], vec![TransactionOutput { amount: 10.0, recipient: "addr2".to_string() }], 0.0);
    assert!(check_double_spend(&tx, &utxo_set));

    let tx_double_spend = WACMTransaction::new(vec![tx_input.clone(), tx_input.clone()], vec![TransactionOutput { amount: 10.0, recipient: "addr2".to_string() }], 0.0);
    assert!(!check_double_spend(&tx_double_spend, &utxo_set));
}

#[test]
fn test_secure_storage_and_restore() {
    let wallet = WACMWallet::new().unwrap();
    let file_path = Path::new("test_wallet.bin");
    let password = "test_password";

    secure_storage(wallet.key_pair.pkcs8_bytes(), password, file_path).unwrap();
    let restored_wallet = wallet_restore(file_path, password).unwrap();

    assert_eq!(wallet.get_public_key(), restored_wallet.get_public_key());
    fs::remove_file(file_path).unwrap();
}

#[test]
fn test_fractal_hash_mining() {
    let parent_hash = "some_parent_hash";
    let child_merkle_roots = [
        "root1".to_string(),
        "root2".to_string(),
        "root3".to_string(),
    ];
    let difficulty = "00";

    let (nonce, hash) = mine_fractal_hash(parent_hash, &child_merkle_roots, difficulty);
    assert!(hash.starts_with(difficulty));
    assert!(nonce > 0);
}

#[test]
fn test_difficulty_adjustment() {
    let timestamps = vec![100, 110, 120, 130, 140]; // 10 seconds per block
    let target_time = 10;
    let current_difficulty = "00".to_string();
    let new_difficulty = adjust_difficulty(&timestamps, target_time, &current_difficulty);
    assert_eq!(new_difficulty, "00"); // Should remain same

    let timestamps_fast = vec![100, 101, 102, 103, 104]; // 1 second per block
    let new_difficulty_fast = adjust_difficulty(&timestamps_fast, target_time, &current_difficulty);
    assert_eq!(new_difficulty_fast, "000"); // Should increase difficulty

    let timestamps_slow = vec![100, 130, 160, 190, 220]; // 30 seconds per block
    let current_difficulty_slow = "000".to_string();
    let new_difficulty_slow = adjust_difficulty(&timestamps_slow, target_time, &current_difficulty_slow);
    assert_eq!(new_difficulty_slow, "00"); // Should decrease difficulty
}

#[test]
fn test_block_reward_halving() {
    assert_eq!(calculate_block_reward(0), 50.0);
    assert_eq!(calculate_block_reward(209999), 50.0);
    assert_eq!(calculate_block_reward(210000), 25.0);
    assert_eq!(calculate_block_reward(419999), 25.0);
    assert_eq!(calculate_block_reward(420000), 12.5);
}

#[test]
fn test_fork_resolution() {
    let block1 = Block::new(vec!["tx1".to_string()], None);
    let block2 = Block::new(vec!["tx2".to_string()], Some(block1.hash.clone()));
    let block3 = Block::new(vec!["tx3".to_string()], Some(block2.hash.clone()));

    let branch_a = vec![block1.clone(), block2.clone(), block3.clone()];

    let block2_b = Block::new(vec!["tx2_b".to_string(), "tx2_c".to_string()], Some(block1.hash.clone()));
    let branch_b = vec![block1.clone(), block2_b.clone()];

    // Branch A is longer
    let resolved = resolve_fork(&branch_a, &branch_b);
    assert_eq!(resolved.len(), branch_a.len());

    // Equal length, branch B has more transactions
    let block3_b = Block::new(vec!["tx3_b".to_string(), "tx3_c".to_string(), "tx3_d".to_string()], Some(block2_b.hash.clone()));
    let branch_b_longer = vec![block1.clone(), block2_b.clone(), block3_b.clone()];
    let resolved_equal_len = resolve_fork(&branch_a, &branch_b_longer);
    assert_eq!(resolved_equal_len.len(), branch_b_longer.len());
}

#[test]
fn test_merkle_tree() {
    let transactions = vec!["tx1".to_string(), "tx2".to_string(), "tx3".to_string()];
    let merkle_tree = MerkleTree::new(transactions);
    assert!(!merkle_tree.root.is_empty());
}

#[test]
fn test_smart_contract_governance() {
    let mut contract = SmartContract::new(SmartContractType::Governance, "vote_contract".to_string());
    let mut args = std::collections::HashMap::new();
    args.insert("proposal_id".to_string(), "prop1".to_string());
    args.insert("voter_id".to_string(), "voter1".to_string());
    args.insert("vote_value".to_string(), "1".to_string());

    let result = contract.execute("vote", args).unwrap();
    assert!(result.contains("Vote recorded"));
    assert_eq!(contract.state.get("prop1").unwrap(), "1");
}

#[test]
fn test_bridge_transfer() {
    let transfer = BridgeTransfer::new(
        100.0,
        "chainA".to_string(),
        "chainB".to_string(),
        "recipient_addr".to_string(),
        "tx_hash_123".to_string(),
    );
    assert!(transfer.initiate_transfer().is_ok());
    assert!(transfer.complete_transfer().is_ok());
}

#[test]
fn test_sharding() {
    let mut shard_manager = ShardManager::new(4);
    let address = "some_address";
    let shard = shard_manager.get_shard_for_address(address).unwrap();
    assert!(shard.id.starts_with("shard_"));

    let block = Block::new(vec!["tx_to_some_address".to_string()], None);
    // This test is simplified, as actual sharding would involve transaction parsing
    // and block distribution based on recipient addresses.
    // For now, just ensure the manager can be created and addresses map to shards.
}

#[test]
fn test_zero_knowledge_proof() {
    let data = "secret_data";
    let proof = ZeroKnowledgeProof::new(data);
    assert!(proof.verify(data));

    let owner_pk = "owner_private_key";
    let asset_id = "asset_123";
    let ownership_proof = ZeroKnowledgeProof::prove_ownership(asset_id, owner_pk);
    assert!(ZeroKnowledgeProof::verify_ownership(&ownership_proof, asset_id));
}

#[test]
fn test_state_channel() {
    let participants = vec!["p1".to_string(), "p2".to_string()];
    let mut channel = StateChannel::new(participants, "initial_state".to_string());

    assert!(channel.update_state("new_state_1".to_string(), 1).is_ok());
    assert_eq!(channel.state, "new_state_1");
    assert!(channel.update_state("new_state_2".to_string(), 0).is_err()); // Lower nonce
    assert!(channel.close_channel().contains("closed"));
}

#[test]
fn test_finality_mechanism() {
    let mut ledger: Vec<Block> = Vec::new();
    let genesis = Block::new(vec![], None);
    ledger.push(genesis.clone());

    for i in 0..10 {
        let new_block = Block::new(vec![], Some(ledger.last().unwrap().hash.clone()));
        ledger.push(new_block);
    }

    let confirmation_depth = 6;
    assert!(!check_finality(&ledger, &genesis.hash, confirmation_depth)); // Not enough confirmations yet

    // Simulate more blocks to make genesis final
    for i in 0..10 {
        let new_block = Block::new(vec![], Some(ledger.last().unwrap().hash.clone()));
        ledger.push(new_block);
    }

    assert!(check_finality(&ledger, &genesis.hash, confirmation_depth));

    let immutable_blocks = get_immutable_blocks(&ledger, confirmation_depth);
    assert!(!immutable_blocks.is_empty());
    assert!(immutable_blocks.contains(&genesis));
}

#[test]
fn test_data_storage_compression() {
    let block = Block::new(vec!["tx1".to_string(), "tx2".to_string()], None);
    let compressed_block = CompressedBlock::new(&block).unwrap();
    let decompressed_block = compressed_block.decompress().unwrap();
    assert_eq!(block.hash, decompressed_block.hash);

    let storage_path = Path::new("test_storage");
    fs::create_dir_all(storage_path).unwrap();
    store_compressed_block(&block, storage_path).unwrap();
    let loaded_block = load_compressed_block(&block.hash, storage_path).unwrap();
    assert_eq!(block.hash, loaded_block.hash);
    fs::remove_dir_all(storage_path).unwrap();
}

#[test]
fn test_dos_prevention_rate_limiter() {
    let mut rate_limiter = RateLimiter::new(3, 5); // 3 requests per 5 seconds
    let ip = "192.168.1.1".to_string();

    assert!(rate_limiter.allow_request(ip.clone()));
    assert!(rate_limiter.allow_request(ip.clone()));
    assert!(rate_limiter.allow_request(ip.clone()));
    assert!(!rate_limiter.allow_request(ip.clone())); // Should be denied

    std::thread::sleep(Duration::from_secs(6)); // Wait for window to pass
    assert!(rate_limiter.allow_request(ip.clone())); // Should be allowed again
}

#[test]
fn test_transaction_fee_calculation() {
    let pending_tx_count = 100;
    let congestion_factor = 1.5;
    let fee = calculate_transaction_fee(pending_tx_count, congestion_factor);
    assert!(fee > 0.0);
}


