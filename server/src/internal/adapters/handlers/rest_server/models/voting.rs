use crate::internal::core::domain::{Candidate, Vote};
use crate::internal::core::value_objects::address::Address;
use crate::internal::core::value_objects::blockchain::Blockchain;
use serde::{Deserialize, Serialize};
use utoipa::ToSchema;

#[derive(Deserialize, ToSchema)]
pub struct AddCandidateBody {
    pub name: String,
}

#[derive(Serialize, ToSchema)]
pub struct CandidateResponse {
    pub name: String,
    pub vote_count: u64,
}
impl From<Candidate> for CandidateResponse {
    fn from(c: Candidate) -> Self {
        Self {
            name: c.name.to_string(),
            vote_count: c.vote_count,
        }
    }
}

#[derive(Serialize, ToSchema)]
pub struct WinnerResponse {
    pub name: String,
}
impl From<Candidate> for WinnerResponse {
    fn from(c: Candidate) -> Self {
        Self {
            name: c.name.to_string(),
        }
    }
}

#[derive(Deserialize, ToSchema)]
pub struct VoteBody {
    pub voter: String,
    pub candidate_idx: u32,
}
impl From<Vote> for VoteBody {
    fn from(c: Vote) -> Self {
        Self {
            voter: c.address.to_string(),
            candidate_idx: c.candidate_idx,
        }
    }
}
impl Into<Vote> for VoteBody {
    fn into(self) -> Vote {
        Vote {
            address: Address::new(self.voter, Blockchain::ETHEREUM.to_string()),
            candidate_idx: self.candidate_idx,
        }
    }
}
