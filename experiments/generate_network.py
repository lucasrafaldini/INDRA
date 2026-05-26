import os
import random

agents = ["alice", "bob", "charlie", "dave", "eve"]
skills = [
    "python", "go", "rust", "logging", "problem-definition", 
    "documentation", "testing", "git", "ci-cd", "refactoring"
]

base_dir = "/Users/outis/Desktop/Indra/context-sync/experiments/simulated-network"
os.makedirs(base_dir, exist_ok=True)

for agent in agents:
    agent_dir = os.path.join(base_dir, f"dev-{agent}")
    os.makedirs(agent_dir, exist_ok=True)
    
    # Create agent.md
    with open(os.path.join(agent_dir, "agent.md"), "w") as f:
        f.write(f"# Agent: {agent.capitalize()}\n\n")
        f.write(f"This is the identity file for developer {agent}. They possess unique stake and mining capabilities.\n")
        f.write(f"Base stake: {random.randint(10, 100)}\n")
        
    # Create skills
    for skill in skills:
        with open(os.path.join(agent_dir, f"skill-{skill}.md"), "w") as f:
            f.write(f"# Skill: {skill.capitalize()}\n\n")
            f.write(f"Context updated by {agent}.\n")
            
            # Add some random lines to simulate variation
            variation = random.randint(3, 10)
            for i in range(variation):
                f.write(f"- Concept {i}: {random.choice(['Mastered', 'Learning', 'Stale'])}\n")
            
            f.write("\n## Notes\n")
            f.write("Important details about how this skill is applied in our repositories.\n")
