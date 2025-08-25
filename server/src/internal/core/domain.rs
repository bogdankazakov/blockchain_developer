use crate::internal::core::value_objects;
use serde::Serialize;

#[derive(Serialize, Default, Debug, Clone)]
pub struct CandidateName(String);

impl From<String> for CandidateName {
    fn from(s: String) -> Self {
        CandidateName(s)
    }
}
impl std::fmt::Display for CandidateName {
    fn fmt(&self, fmt: &mut std::fmt::Formatter<'_>) -> Result<(), std::fmt::Error> {
        write!(fmt, "{}", self.0)
    }
}

#[derive(Serialize, Default, Debug, Clone)]
pub struct Candidate {
    pub name: CandidateName,
    pub vote_count: u64,
}

#[derive(Serialize, Default, Debug, Clone)]
pub struct Vote {
    pub address: value_objects::address::Address,
    pub candidate_idx: u32,
}
