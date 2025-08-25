use crate::internal::core::domain::{Candidate, CandidateName, Vote};
use crate::internal::core::interfaces::outer;
use crate::internal::core::value_objects::address;

use alloy::{
    network::{EthereumWallet},
    primitives::Address,
    primitives::U256,
    providers::{
        fillers::{
            BlobGasFiller, ChainIdFiller, FillProvider, GasFiller, JoinFill, NonceFiller,
            WalletFiller,
        },
        ProviderBuilder, RootProvider,
    },
    signers::local::PrivateKeySigner,
    sol,
};
use async_trait::async_trait;
use std::sync::Arc;

sol!(
    #[sol(rpc)]
    Voting,
    "src/internal/adapters/repositories/contracts/Voting.json"
);

pub struct VotingContract {
    pub contract_address: Address,
    provider: FillProvider<
        JoinFill<
            JoinFill<
                alloy::providers::Identity,
                JoinFill<GasFiller, JoinFill<BlobGasFiller, JoinFill<NonceFiller, ChainIdFiller>>>,
            >,
            WalletFiller<EthereumWallet>,
        >,
        RootProvider,
    >,
}

impl VotingContract {
    pub async fn new(
        rpc_url: String,
        contract_address: address::Address,
        private_key: String,
    ) -> anyhow::Result<Arc<Self>> {
        let addr = Address::parse_checksummed(contract_address.address(), None)?;
        let signer: PrivateKeySigner = private_key.parse()?;
        let wallet = EthereumWallet::new(signer);
        let provider = ProviderBuilder::new()
            .wallet(wallet)
            .connect(&rpc_url)
            .await?;
        Ok(Arc::new(Self {
            contract_address: addr,
            provider,
        }))
    }
}

#[async_trait]
impl outer::VotingContractRepository for VotingContract {
    async fn get_candidates(&self) -> anyhow::Result<Vec<Candidate>> {
        let contract = Voting::new(self.contract_address, self.provider.clone());
        let candidates = contract.getCandidates().call().await?;

        let mut resp: Vec<Candidate> = vec![];
        for c in candidates {
            resp.push(Candidate {
                name: CandidateName::from(c.name),
                vote_count: c.voteCount.to_string().parse::<u64>()?,
            });
        }

        Ok(resp)
    }

    async fn add_candidate(&self, name: CandidateName) -> anyhow::Result<()> {
        let contract = Voting::new(self.contract_address, self.provider.clone());
        contract
            .addCandidate(name.to_string())
            .send()
            .await?
            .watch()
            .await?;

        Ok(())
    }

    async fn get_winner(&self) -> anyhow::Result<Candidate> {
        let contract = Voting::new(self.contract_address, self.provider.clone());
        let name = contract.getWinner().call().await?;

        Ok(Candidate {
            name: CandidateName::from(name),
            vote_count: 0,
        })
    }

    async fn vote(&self, vote: Vote) -> anyhow::Result<()> {
        let addr = Address::parse_checksummed(vote.address.address(), None)?;
        let contract = Voting::new(self.contract_address, self.provider.clone());
        contract
            .vote(addr, U256::from(vote.candidate_idx))
            .send()
            .await?
            .watch()
            .await?;

        Ok(())
    }
}
