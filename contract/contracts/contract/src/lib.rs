#![no_std]

use soroban_sdk::{
    contract, contractimpl, contracttype, symbol_short, Address, Env, Symbol,
};

// Proposal Structure
#[contracttype]
#[derive(Clone)]
pub struct Proposal {
    pub id: u32,
    pub name: Symbol,
    pub vote_count: u32,
}

// Storage Keys
#[contracttype]
pub enum DataKey {
    Proposal(u32),
    ProposalCount,
    Voter(Address),
}

// Contract Definition
#[contract]
pub struct VotingContract;

#[contractimpl]
impl VotingContract {

    // Initialize Contract
    pub fn initialize(env: Env) {
        env.storage().instance().set(&DataKey::ProposalCount, &0u32);
    }

    // Create Proposal
    pub fn create_proposal(env: Env, name: Symbol) {

        let mut proposal_count: u32 = env
            .storage()
            .instance()
            .get(&DataKey::ProposalCount)
            .unwrap_or(0);

        proposal_count += 1;

        let proposal = Proposal {
            id: proposal_count,
            name,
            vote_count: 0,
        };

        env.storage()
            .instance()
            .set(&DataKey::Proposal(proposal_count), &proposal);

        env.storage()
            .instance()
            .set(&DataKey::ProposalCount, &proposal_count);
    }

    // Vote for Proposal
    pub fn vote(env: Env, voter: Address, proposal_id: u32) {

        // Prevent double voting
        if env.storage().instance().has(&DataKey::Voter(voter.clone())) {
            panic!("Already voted");
        }

        let mut proposal: Proposal = env
            .storage()
            .instance()
            .get(&DataKey::Proposal(proposal_id))
            .unwrap();

        proposal.vote_count += 1;

        env.storage()
            .instance()
            .set(&DataKey::Proposal(proposal_id), &proposal);

        env.storage()
            .instance()
            .set(&DataKey::Voter(voter), &true);
    }

    // Get Proposal
    pub fn get_proposal(env: Env, proposal_id: u32) -> Proposal {
        env.storage()
            .instance()
            .get(&DataKey::Proposal(proposal_id))
            .unwrap()
    }

    // Get Proposal Count
    pub fn get_proposal_count(env: Env) -> u32 {
        env.storage()
            .instance()
            .get(&DataKey::ProposalCount)
            .unwrap_or(0)
    }
}