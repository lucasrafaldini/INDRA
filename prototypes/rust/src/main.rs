use prost::Message;
use sha2::{Sha256, Digest};
use std::fs;
use std::path::PathBuf;
use std::time::{SystemTime, UNIX_EPOCH, Instant};
use std::cmp::max;

pub mod contextsync {
    include!(concat!(env!("OUT_DIR"), "/contextsync.rs"));
}
use contextsync::{Block, Blockchain, FileModification};

struct MasterNode {
    blockchain: Blockchain,
    difficulty: usize,
    master_context: String,
}

impl MasterNode {
    fn new() -> Self {
        let master_context = "This is the current master context of the organization. Keep agents updated.".to_string();
        
        let mut genesis = Block {
            index: 0,
            previous_hash: "0".to_string(),
            timestamp: SystemTime::now().duration_since(UNIX_EPOCH).unwrap().as_secs() as i64,
            miner: "Master".to_string(),
            nonce: 0,
            stake: 100.0,
            modifications: vec![],
            hash: "".to_string(),
            reward_context: master_context.clone(),
        };
        genesis.hash = Self::calculate_hash_static(&genesis);
        
        Self {
            blockchain: Blockchain { blocks: vec![genesis] },
            difficulty: 4,
            master_context,
        }
    }

    fn calculate_hash_static(block: &Block) -> String {
        let mut content = format!(
            "{}{}{}{}{}{}",
            block.index, block.previous_hash, block.timestamp, block.miner, block.nonce, block.stake
        );
        for modif in &block.modifications {
            content.push_str(&modif.file_path);
            content.push_str(&modif.diff_hash);
        }
        
        let mut hasher = Sha256::new();
        hasher.update(content.as_bytes());
        let result = hasher.finalize();
        hex::encode(result)
    }

    fn validate_and_add_block(&mut self, mut block: Block) -> (bool, String, f64) {
        let t0 = Instant::now();
        if block.index != self.blockchain.blocks.len() as i64 {
            return (false, "Invalid index".to_string(), t0.elapsed().as_secs_f64());
        }
        
        if block.previous_hash != self.blockchain.blocks.last().unwrap().hash {
            return (false, "Invalid previous hash".to_string(), t0.elapsed().as_secs_f64());
        }
        
        let calculated = Self::calculate_hash_static(&block);
        if block.hash != calculated {
            return (false, "Invalid hash".to_string(), t0.elapsed().as_secs_f64());
        }
        
        let prefix = "0".repeat(self.difficulty);
        if !block.hash.starts_with(&prefix) {
            return (false, "PoW not satisfied".to_string(), t0.elapsed().as_secs_f64());
        }
        
        block.reward_context = self.master_context.clone();
        self.blockchain.blocks.push(block);
        (true, "Block added successfully".to_string(), t0.elapsed().as_secs_f64())
    }

    fn save_chain(&self, path: &str) -> f64 {
        let t0 = Instant::now();
        let mut buf = Vec::new();
        self.blockchain.encode(&mut buf).unwrap();
        fs::write(path, buf).unwrap();
        t0.elapsed().as_secs_f64()
    }
}

struct AgentNode {
    agent_name: String,
    agent_dir: String,
    base_stake: f64,
}

impl AgentNode {
    fn read_context(&self) -> (Vec<FileModification>, f64) {
        let t0 = Instant::now();
        let mut mods = Vec::new();
        
        if let Ok(entries) = fs::read_dir(&self.agent_dir) {
            for entry in entries.flatten() {
                let path = entry.path();
                if path.extension().and_then(|e| e.to_str()) == Some("md") {
                    if let Ok(content) = fs::read_to_string(&path) {
                        let mut hasher = Sha256::new();
                        hasher.update(content.as_bytes());
                        let result = hasher.finalize();
                        let hash = hex::encode(result);
                        
                        mods.push(FileModification {
                            file_path: path.file_name().unwrap().to_str().unwrap().to_string(),
                            content,
                            diff_hash: hash,
                        });
                    }
                }
            }
        }
        (mods, t0.elapsed().as_secs_f64())
    }

    fn mine_block(&self, prev_hash: String, current_index: i64, difficulty: usize) -> (Block, f64, f64) {
        let (mods, read_time) = self.read_context();
        
        let mut block = Block {
            index: current_index,
            previous_hash: prev_hash,
            timestamp: SystemTime::now().duration_since(UNIX_EPOCH).unwrap().as_secs() as i64,
            miner: self.agent_name.clone(),
            nonce: 0,
            stake: self.base_stake,
            modifications: mods,
            hash: "".to_string(),
            reward_context: "".to_string(),
        };
        
        let prefix = "0".repeat(difficulty);
        
        let t0 = Instant::now();
        loop {
            let hash_attempt = MasterNode::calculate_hash_static(&block);
            if hash_attempt.starts_with(&prefix) {
                block.hash = hash_attempt;
                break;
            }
            block.nonce += 1;
        }
        let pow_time = t0.elapsed().as_secs_f64();
        
        (block, read_time, pow_time)
    }
}

fn main() {
    println!("--- Rust POC Granular Benchmark ---");
    let mut master = MasterNode::new();
    
    let agents_info = vec![
        ("alice", 50.0),
        ("bob", 60.0),
        ("charlie", 40.0),
        ("dave", 70.0),
        ("eve", 90.0),
    ];
    
    let base_dir = "../../experiments/simulated-network";
    let mut agents = Vec::new();
    
    for (name, stake) in agents_info {
        let mut dir = PathBuf::from(base_dir);
        dir.push(format!("dev-{}", name));
        agents.push(AgentNode {
            agent_name: name.to_string(),
            agent_dir: dir.to_str().unwrap().to_string(),
            base_stake: stake,
        });
    }
    
    let mut total_read_time = 0.0;
    let mut total_pow_time = 0.0;
    let mut total_validate_time = 0.0;
    
    let start_time = Instant::now();
    
    for agent in agents {
        let prev_block = master.blockchain.blocks.last().unwrap();
        let diff_adjust = agent.base_stake as usize / 50;
        let adjusted_diff = max(1, master.difficulty.saturating_sub(diff_adjust));
        
        let (new_block, read_t, pow_t) = agent.mine_block(prev_block.hash.clone(), prev_block.index + 1, adjusted_diff);
        let (_, _, val_t) = master.validate_and_add_block(new_block);
        
        total_read_time += read_t;
        total_pow_time += pow_t;
        total_validate_time += val_t;
    }
    
    let elapsed = start_time.elapsed().as_secs_f64();
    let chain_path = "blockchain.dat";
    let io_time = master.save_chain(chain_path);
    
    let file_size = fs::metadata(chain_path).map(|m| m.len()).unwrap_or(0);
    
    println!("Agent FS Read & Diff Hash: {:.4}s", total_read_time);
    println!("Agent PoW Mining:          {:.4}s", total_pow_time);
    println!("Master Node Validation:    {:.4}s", total_validate_time);
    println!("Protobuf Serialize & I/O:  {:.4}s", io_time);
    println!("Total sync loop time:      {:.4}s", elapsed);
    println!("Blockchain storage size:   {} bytes", file_size);
}
