use crate::internal::core::domain::{Candidate, CandidateName, Vote};
use async_trait::async_trait;

#[async_trait]
pub trait VotingContractRepository {
    async fn get_candidates(&self) -> anyhow::Result<Vec<Candidate>>;
    async fn get_winner(&self) -> anyhow::Result<Candidate>;
    async fn vote(&self, vote: Vote) -> anyhow::Result<()>;
    async fn add_candidate(&self, name: CandidateName) -> anyhow::Result<()>;
}
