use crate::internal::core::domain::{self, Vote};
use crate::internal::core::interfaces::inner;
use crate::internal::core::interfaces::outer::VotingContractRepository;
use async_trait::async_trait;
use std::sync::Arc;

pub struct VotingService {
    voting_contract_repo: Arc<dyn VotingContractRepository + Send + Sync>,
}

impl VotingService {
    pub fn new(voting_contract_repo: Arc<dyn VotingContractRepository + Send + Sync>) -> Self {
        Self {
            voting_contract_repo,
        }
    }
}

#[async_trait]
impl<'a> inner::VotingService for VotingService {
    async fn add_candidate(&self, name: domain::CandidateName) -> Result<(), anyhow::Error> {
        self.voting_contract_repo.add_candidate(name).await?;
        return Ok(());
    }
    async fn get_candidates(&self) -> Result<Vec<domain::Candidate>, anyhow::Error> {
        let candidates = self.voting_contract_repo.get_candidates().await?;
        return Ok(candidates);
    }
    async fn vote(&self, vote: Vote) -> Result<(), anyhow::Error> {
        self.voting_contract_repo.vote(vote).await?;
        return Ok(());
    }
    async fn get_winner(&self) -> Result<domain::Candidate, anyhow::Error> {
        let winner = self.voting_contract_repo.get_winner().await?;
        return Ok(winner);
    }
}
