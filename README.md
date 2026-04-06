🗳️ Decentralized Voting System (Soroban Smart Contract)

A Decentralized Voting System built using Stellar Soroban Smart Contracts that allows users to create proposals and vote securely on the blockchain. This system eliminates centralized control and ensures transparency, fairness, and immutability of voting results.

📌 Project Description

Traditional voting systems rely on centralized authorities, which may lead to manipulation, lack of transparency, and trust issues. This project solves these problems by implementing a decentralized voting system using Soroban smart contracts on the Stellar blockchain.

The smart contract allows users to:

Create proposals
Vote securely
Prevent duplicate voting
Store results permanently on blockchain
Retrieve voting results transparently

This project demonstrates the real-world application of blockchain technology in governance, DAO voting, student elections, and community decision-making.

⚙️ What It Does

The smart contract provides the following functionality:

Initialize voting contract
Create proposals
Vote on proposals
Prevent double voting
Get proposal details
Get total proposals count

Each wallet address can vote only once, ensuring fairness and integrity.

✨ Features

🔐 Decentralized Voting
📊 Transparent Vote Counting
🚫 Prevent Double Voting
⚡ Fast & Low Transaction Cost
🧩 Simple Proposal Creation
📡 On-Chain Vote Storage
🛡️ Secure Smart Contract Logic

🛠️ Built With
Rust
Soroban SDK
Stellar Blockchain
Smart Contracts
📂 Project Structure
decentralized-voting/
│
├── src/
│   └── lib.rs
│
├── Cargo.toml
├── README.md
🚀 Smart Contract Functions
Initialize Contract
initialize()

Initializes the voting contract.

Create Proposal
create_proposal(name)

Creates a new proposal for voting.

Vote
vote(voter, proposal_id)

Allows users to vote for a proposal.

Get Proposal
get_proposal(proposal_id)

Returns proposal details.

Get Proposal Count
get_proposal_count()

Returns total number of proposals.

📡 Deployed Smart Contract

Decentralized Voting System Contract:

Coming Soon (After Deployment)

After deployment, replace with:

https://stellar.expert/explorer/testnet/contract/YOUR_CONTRACT_ID
🔧 Installation & Setup
Prerequisites
Rust Installed
Soroban CLI
Stellar Testnet Account
Install Soroban CLI
cargo install soroban-cli
Build Smart Contract
cargo build --target wasm32-unknown-unknown --release
Deploy Contract
soroban contract deploy \
--wasm target/wasm32-unknown-unknown/release/decentralized_voting.wasm \
--network testnet
📈 Future Improvements
Voting Deadline
Multiple Elections
Token-based Voting
Admin Controls
Frontend UI
Result Analytics Dashboard
💡 Use Cases
DAO Governance
Student Elections
Community Polls
Organization Voting
Decentralized Decision Making
👨‍💻 Author

Aditya Kumar Sharma
Computer Science Student
Blockchain & Smart Contract Developer

📜 License

MIT License

⭐ Contributing

Contributions are welcome!

Fork the repository
Create a new branch
Commit your changes
Push to your branch
Create Pull Request
🌟 Show Your Support

If you like this project:

⭐ Star the repository
🍴 Fork the project
🚀 Share with others

1. Contract address:  CBWICEJDK2LPJKOCOHON6PKU63J23HX7HPKM23VU7OA4J3ENXSFKT63R
	2. Wallet address:  GAT4BGSWJPQIYY7AUEEBYLWF6ZIGBG3MKAM2HEVU4HTBUN4XZN2BKHK3
	3. Image:  <img width="1366" height="768" alt="image" src="https://github.com/user-attachments/assets/72d4ae01-ba6b-49c8-a023-9e7d13e15583" />

Link:  https://stellar.expert/explorer/testnet/contract/CBWICEJDK2LPJKOCOHON6PKU63J23HX7HPKM23VU7OA4J3ENXSFKT63R
