import os
import time
import sys
from master_node import MasterNode
from agent_node import AgentNode

def main():
    print("--- Python POC Granular Benchmark ---")
    master = MasterNode()
    
    agents_info = [
        ("alice", 50.0),
        ("bob", 60.0),
        ("charlie", 40.0),
        ("dave", 70.0),
        ("eve", 90.0)
    ]
    
    agents = []
    base_dir = "../../experiments/simulated-network"
    for name, stake in agents_info:
        agent_dir = os.path.join(os.path.dirname(__file__), base_dir, f"dev-{name}")
        agents.append(AgentNode(name, agent_dir, stake))
        
    total_read_time = 0
    total_pow_time = 0
    total_validate_time = 0
    
    start_time = time.time()
    for agent in agents:
        prev_block = master.blockchain.blocks[-1]
        adjusted_difficulty = max(1, master.difficulty - int(agent.base_stake / 50))
        
        new_block, read_t, pow_t = agent.mine_block(prev_block.hash, prev_block.index + 1, difficulty=adjusted_difficulty)
        success, msg, val_t = master.validate_and_add_block(new_block)
        
        total_read_time += read_t
        total_pow_time += pow_t
        total_validate_time += val_t
        
    end_time = time.time()
    
    chain_path = os.path.join(os.path.dirname(__file__), "blockchain.dat")
    io_time = master.save_chain(chain_path)
    file_size = os.path.getsize(chain_path)
    
    print(f"Agent FS Read & Diff Hash: {total_read_time:.4f}s")
    print(f"Agent PoW Mining:          {total_pow_time:.4f}s")
    print(f"Master Node Validation:    {total_validate_time:.4f}s")
    print(f"Protobuf Serialize & I/O:  {io_time:.4f}s")
    print(f"Total sync loop time:      {end_time - start_time:.4f}s")
    print(f"Blockchain storage size:   {file_size} bytes")

if __name__ == "__main__":
    main()
