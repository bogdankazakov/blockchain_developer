pragma solidity ^0.8.28;

import {CommonBase} from "../lib/forge-std/src/Base.sol";
import {StdAssertions} from "../lib/forge-std/src/StdAssertions.sol";
import {StdChains} from "../lib/forge-std/src/StdChains.sol";
import {StdCheats, StdCheatsSafe} from "../lib/forge-std/src/StdCheats.sol";
import {StdUtils} from "../lib/forge-std/src/StdUtils.sol";
import {Test} from "../lib/forge-std/src/Test.sol";
import {MessageHashUtils} from
    "../lib/openzeppelin-contracts-upgradeable/lib/openzeppelin-contracts/contracts/utils/cryptography/MessageHashUtils.sol";
import {Upgrades} from "../lib/openzeppelin-foundry-upgrades/src/Upgrades.sol";
import {Voting} from "../src/Voting.sol";

abstract contract HelperContract is Test {
    uint256 ownerWalletPrivateKey = 0xabc120;
    uint256 userWalletPrivateKey = 0xabc121;
    uint256 user2WalletPrivateKey = 0xabc122;
    uint256 user3WalletPrivateKey = 0xabc123;

    function getOwner() public returns (address owner) {
        owner = vm.addr(ownerWalletPrivateKey);
        if (owner.balance == 0) {
            vm.deal(owner, 1 ether);
        }
    }

    function getUser() public returns (address user) {
        user = vm.addr(userWalletPrivateKey);
        if (user.balance == 0) {
            vm.deal(user, 100 ether);
        }
    }

    function getUser2() public returns (address user) {
        user = vm.addr(user2WalletPrivateKey);
        if (user.balance == 0) {
            vm.deal(user, 100 ether);
        }
    }

function getUser3() public returns (address user) {
    user = vm.addr(user3WalletPrivateKey);
    if (user.balance == 0) {
        vm.deal(user, 100 ether);
    }
}

    function deploy() public returns (address) {
        address _proxyAddress = Upgrades.deployUUPSProxy("Voting.sol", abi.encodeCall(Voting.initialize, (getOwner())));

        return _proxyAddress;
    }
}
