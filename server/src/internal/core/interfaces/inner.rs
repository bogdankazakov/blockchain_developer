use crate::internal::core::domain::{self, Vote};
use async_trait::async_trait;

#[async_trait]
pub trait VotingService {
    async fn add_candidate(&self, name: domain::CandidateName) -> Result<(), anyhow::Error>;
    async fn get_candidates(&self) -> Result<Vec<domain::Candidate>, anyhow::Error>;
    async fn vote(&self,vote : Vote) -> Result<(), anyhow::Error>;
    async fn get_winner(&self) -> Result<domain::Candidate, anyhow::Error>;
}
