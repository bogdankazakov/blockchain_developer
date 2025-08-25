default:
  @just --choose

import "http.just"

server:
    cd server; cargo run --bin server

blockchain:
    anvil

test:
    forge clean; forge test

deploy:
    cd contract; forge clean; forge script \
    script/DeployTestnet.s.sol:DeployScript  --sig 'deployVoting()' \
    --rpc-url localnet \
    --private-key $DEPLOYER_PRIVATE_KEY \
    --sender $DEPLOYER_ADDRESS \
    --broadcast 

set_winner:
    #!/usr/bin/env nu
    (cd contract; cast send  
    --rpc-url localnet
    --private-key $env.DEPLOYER_PRIVATE_KEY
    0xe7f1725E7734CE288F8367e1Bb143E90bb3F0512
    "setWinner()")
