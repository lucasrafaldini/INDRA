import hashlib
import time
import os
import context_sync_pb2

class MasterNode:
    def __init__(self):
        self.blockchain = context_sync_pb2.Blockchain()
        self.difficulty = 4 # PoW difficulty (number of leading zeros)
        self.master_context = "This is the current master context of the organization. Keep agents updated."
        
        # Genesis block
        genesis = self.blockchain.blocks.add()
        genesis.index = 0
        genesis.previous_hash = "0"
        genesis.timestamp = int(time.time())
        genesis.miner = "Master"
        genesis.nonce = 0
        genesis.stake = 100.0
        genesis.hash = self.calculate_hash(genesis)
        genesis.reward_context = self.master_context

    def calculate_hash(self, block):
        content = f"{block.index}{block.previous_hash}{block.timestamp}{block.miner}{block.nonce}{block.stake}"
        for mod in block.modifications:
            content += f"{mod.file_path}{mod.diff_hash}"
        return hashlib.sha256(content.encode()).hexdigest()
        
    def validate_and_add_block(self, block):
        t0 = time.time()
        if block.index != len(self.blockchain.blocks):
            return False, "Invalid index", time.time() - t0
        
        if block.previous_hash != self.blockchain.blocks[-1].hash:
            return False, "Invalid previous hash", time.time() - t0
            
        calculated = self.calculate_hash(block)
        if block.hash != calculated:
            return False, "Invalid hash", time.time() - t0
            
        if not calculated.startswith('0' * self.difficulty):
            return False, "PoW not satisfied", time.time() - t0
            
        # Add block
        new_block = self.blockchain.blocks.add()
        new_block.CopyFrom(block)
        
        # Reward
        new_block.reward_context = self.master_context
        t1 = time.time()
        return True, "Block added successfully", t1 - t0
        
    def save_chain(self, path):
        t0 = time.time()
        with open(path, "wb") as f:
            f.write(self.blockchain.SerializeToString())
        return time.time() - t0
