package main

import (
	"crypto/md5"
	"crypto/sha256"
	"encoding/hex"
	"fmt"
	"os"
	"path/filepath"
	"time"
    "math"

	pb "context-sync-go/pb"
	"google.golang.org/protobuf/proto"
)

type MasterNode struct {
	blockchain    *pb.Blockchain
	difficulty    int
	masterContext string
}

func NewMasterNode() *MasterNode {
	m := &MasterNode{
		blockchain:    &pb.Blockchain{},
		difficulty:    4,
		masterContext: "This is the current master context of the organization. Keep agents updated.",
	}
	
	genesis := &pb.Block{
		Index:        0,
		PreviousHash: "0",
		Timestamp:    time.Now().Unix(),
		Miner:        "Master",
		Nonce:        0,
		Stake:        100.0,
	}
	genesis.Hash = m.calculateHash(genesis)
	genesis.RewardContext = m.masterContext
	m.blockchain.Blocks = append(m.blockchain.Blocks, genesis)
	return m
}

func (m *MasterNode) calculateHash(block *pb.Block) string {
	content := fmt.Sprintf("%d%s%d%s%d%f", block.Index, block.PreviousHash, block.Timestamp, block.Miner, block.Nonce, block.Stake)
	for _, mod := range block.Modifications {
		content += mod.FilePath + mod.DiffHash
	}
	hash := sha256.Sum256([]byte(content))
	return hex.EncodeToString(hash[:])
}

func (m *MasterNode) ValidateAndAddBlock(block *pb.Block) (bool, string, float64) {
    t0 := time.Now()
	if block.Index != int64(len(m.blockchain.Blocks)) {
		return false, "Invalid index", time.Since(t0).Seconds()
	}
	
	if block.PreviousHash != m.blockchain.Blocks[len(m.blockchain.Blocks)-1].Hash {
		return false, "Invalid previous hash", time.Since(t0).Seconds()
	}
	
	calculated := m.calculateHash(block)
	if block.Hash != calculated {
		return false, "Invalid hash", time.Since(t0).Seconds()
	}
	
	prefix := ""
	for i := 0; i < m.difficulty; i++ {
		prefix += "0"
	}
	
	if block.Hash[:m.difficulty] != prefix {
		return false, "PoW not satisfied", time.Since(t0).Seconds()
	}
	
	block.RewardContext = m.masterContext
	m.blockchain.Blocks = append(m.blockchain.Blocks, block)
	return true, "Block added successfully", time.Since(t0).Seconds()
}

func (m *MasterNode) SaveChain(path string) (float64, error) {
    t0 := time.Now()
	out, err := proto.Marshal(m.blockchain)
	if err != nil {
		return time.Since(t0).Seconds(), err
	}
	err = os.WriteFile(path, out, 0644)
	return time.Since(t0).Seconds(), err
}

type AgentNode struct {
	agentName string
	agentDir  string
	baseStake float64
}

func NewAgentNode(name, dir string, stake float64) *AgentNode {
	return &AgentNode{
		agentName: name,
		agentDir:  dir,
		baseStake: stake,
	}
}

func (a *AgentNode) readContext() ([]*pb.FileModification, float64, error) {
    t0 := time.Now()
	var mods []*pb.FileModification
	files, err := filepath.Glob(filepath.Join(a.agentDir, "*.md"))
	if err != nil {
		return nil, time.Since(t0).Seconds(), err
	}
	
	for _, file := range files {
		content, err := os.ReadFile(file)
		if err != nil {
			continue
		}
		
		hash := md5.Sum(content)
		mod := &pb.FileModification{
			FilePath: filepath.Base(file),
			Content:  string(content),
			DiffHash: hex.EncodeToString(hash[:]),
		}
		mods = append(mods, mod)
	}
	return mods, time.Since(t0).Seconds(), nil
}

func (a *AgentNode) MineBlock(prevHash string, currentIndex int64, difficulty int) (*pb.Block, float64, float64) {
	block := &pb.Block{
		Index:        currentIndex,
		PreviousHash: prevHash,
		Timestamp:    time.Now().Unix(),
		Miner:        a.agentName,
		Stake:        a.baseStake,
	}
	
	mods, readTime, _ := a.readContext()
	block.Modifications = mods
	
	prefix := ""
	for i := 0; i < difficulty; i++ {
		prefix += "0"
	}
	
    t0 := time.Now()
	for {
		hashAttempt := a.calculateHash(block)
		if hashAttempt[:difficulty] == prefix {
			block.Hash = hashAttempt
			break
		}
		block.Nonce++
	}
    powTime := time.Since(t0).Seconds()
	
	return block, readTime, powTime
}

func (a *AgentNode) calculateHash(block *pb.Block) string {
	content := fmt.Sprintf("%d%s%d%s%d%f", block.Index, block.PreviousHash, block.Timestamp, block.Miner, block.Nonce, block.Stake)
	for _, mod := range block.Modifications {
		content += mod.FilePath + mod.DiffHash
	}
	hash := sha256.Sum256([]byte(content))
	return hex.EncodeToString(hash[:])
}

func main() {
	fmt.Println("--- Go POC Granular Benchmark ---")
	master := NewMasterNode()
	
	agentsInfo := []struct {
		name  string
		stake float64
	}{
		{"alice", 50.0},
		{"bob", 60.0},
		{"charlie", 40.0},
		{"dave", 70.0},
		{"eve", 90.0},
	}
	
	var agents []*AgentNode
	baseDir := "../../experiments/simulated-network"
	
	for _, info := range agentsInfo {
		agentDir := filepath.Join(baseDir, "dev-"+info.name)
		agents = append(agents, NewAgentNode(info.name, agentDir, info.stake))
	}
	
	totalReadTime := 0.0
	totalPowTime := 0.0
	totalValidateTime := 0.0
	
	startTime := time.Now()
	
	for _, agent := range agents {
		prevBlock := master.blockchain.Blocks[len(master.blockchain.Blocks)-1]
		adjustedDiff := int(math.Max(1, float64(master.difficulty)-float64(int(agent.baseStake/50))))
		
		newBlock, readT, powT := agent.MineBlock(prevBlock.Hash, prevBlock.Index+1, adjustedDiff)
		_, _, valT := master.ValidateAndAddBlock(newBlock)
		
		totalReadTime += readT
		totalPowTime += powT
		totalValidateTime += valT
	}
	
	elapsed := time.Since(startTime).Seconds()
	chainPath := "blockchain.dat"
	ioTime, _ := master.SaveChain(chainPath)
	
	info, _ := os.Stat(chainPath)
	
	fmt.Printf("Agent FS Read & Diff Hash: %.4fs\n", totalReadTime)
	fmt.Printf("Agent PoW Mining:          %.4fs\n", totalPowTime)
	fmt.Printf("Master Node Validation:    %.4fs\n", totalValidateTime)
	fmt.Printf("Protobuf Serialize & I/O:  %.4fs\n", ioTime)
	fmt.Printf("Total sync loop time:      %.4fs\n", elapsed)
	if info != nil {
	    fmt.Printf("Blockchain storage size:   %d bytes\n", info.Size())
	}
}
