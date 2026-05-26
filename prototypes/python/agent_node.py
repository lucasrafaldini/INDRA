import os
import time
import hashlib
import glob
import context_sync_pb2

class AgentNode:
    def __init__(self, agent_name, agent_dir, base_stake):
        self.agent_name = agent_name
        self.agent_dir = agent_dir
        self.base_stake = base_stake
        
    def read_context(self):
        t0 = time.time()
        modifications = []
        md_files = glob.glob(os.path.join(self.agent_dir, "*.md"))
        for file_path in md_files:
            with open(file_path, "r") as f:
                content = f.read()
                mod = context_sync_pb2.FileModification()
                mod.file_path = os.path.basename(file_path)
                mod.content = content
                mod.diff_hash = hashlib.md5(content.encode()).hexdigest()
                modifications.append(mod)
        t1 = time.time()
        return modifications, t1 - t0

    def mine_block(self, previous_block_hash, current_index, difficulty=4):
        block = context_sync_pb2.Block()
        block.index = current_index
        block.previous_hash = previous_block_hash
        block.timestamp = int(time.time())
        block.miner = self.agent_name
        block.stake = self.base_stake
        
        mods, read_time = self.read_context()
        block.modifications.extend(mods)
        
        t0 = time.time()
        # PoW Loop
        prefix = '0' * difficulty
        block.nonce = 0
        while True:
            hash_attempt = self.calculate_hash(block)
            if hash_attempt.startswith(prefix):
                block.hash = hash_attempt
                break
            block.nonce += 1
        t1 = time.time()
            
        return block, read_time, t1 - t0

    def calculate_hash(self, block):
        content = f"{block.index}{block.previous_hash}{block.timestamp}{block.miner}{block.nonce}{block.stake}"
        for mod in block.modifications:
            content += f"{mod.file_path}{mod.diff_hash}"
        return hashlib.sha256(content.encode()).hexdigest()
