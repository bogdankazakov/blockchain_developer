// SPDX-License-Identifier: UNLICENSED
pragma solidity ^0.8.13;

import {Voting} from "src/Voting.sol";
import {Upgrades} from "@openzeppelin-foundry-upgrades/Upgrades.sol";
import {CommonBase} from "forge-std/Base.sol";
import {Script} from "forge-std/Script.sol";
import {StdChains} from "forge-std/StdChains.sol";
import {StdCheatsSafe} from "forge-std/StdCheats.sol";
import {StdUtils} from "forge-std/StdUtils.sol";
import {console} from "forge-std/console.sol";

contract DeployScript is Script {

    function deployVoting() external {
        uint256 deployerPrivateKey = vm.envUint("DEPLOYER_PRIVATE_KEY");
        address payable deployerAddress = payable(vm.addr(deployerPrivateKey));

        vm.startBroadcast(deployerPrivateKey);

        address _proxyAddress = Upgrades.deployUUPSProxy("Voting.sol", abi.encodeCall(Voting.initialize, (vm.addr(deployerPrivateKey))));

        address _implementationAddress = Upgrades.getImplementationAddress(_proxyAddress);

        console.log("VOTING DEPLOY: deployerAddress", deployerAddress);
        console.log("VOTING DEPLOY: proxyAddress", _proxyAddress);
        console.log("VOTING DEPLOY: implementationAddress", _implementationAddress);

        vm.stopBroadcast();
    }
}
