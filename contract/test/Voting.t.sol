// SPDX-License-Identifier: UNLICENSED
pragma solidity ^0.8.13;

import {CommonBase} from "../lib/forge-std/src/Base.sol";
import {OwnableUpgradeable} from "../lib/openzeppelin-contracts-upgradeable/contracts/access/OwnableUpgradeable.sol";
import {StdAssertions} from "../lib/forge-std/src/StdAssertions.sol";
import {StdChains} from "../lib/forge-std/src/StdChains.sol";
import {StdCheats, StdCheatsSafe} from "../lib/forge-std/src/StdCheats.sol";
import {stdStorage, StdStorage} from "../lib/forge-std/src/StdStorage.sol";
import {StdUtils} from "../lib/forge-std/src/StdUtils.sol";
import {ECDSA} from
    "../lib/openzeppelin-contracts-upgradeable/lib/openzeppelin-contracts/contracts/utils/cryptography/ECDSA.sol";
import {
    Voting,
    CandidateExists,
    CandidateIdxNotExist,
    AlreadyVoted,
    WinnerIsNotSetYet,
    NoCandidatesToWin
} from "../src/Voting.sol";
import {HelperContract} from "./Helpers.sol";

contract VotingTest is HelperContract {
    Voting public voting;

    function setUp() public {
        vm.startPrank(getOwner());

        address _proxyAddress = deploy();

        voting = Voting(_proxyAddress);

        vm.stopPrank();
    }

    function test_AddCandidateNotOwner() public {
        vm.startPrank(getUser());

        vm.expectRevert(abi.encodeWithSelector(OwnableUpgradeable.OwnableUnauthorizedAccount.selector, getUser()));
        voting.addCandidate("testName1");

        vm.stopPrank();
    }

    function test_AddCandidate() public {
        vm.startPrank(getOwner());

        voting.addCandidate("testName1");

        Voting.Candidate[] memory candidates = voting.getCandidates();
        assertEq(candidates.length, 1);
        assertEq(candidates[0].name, "testName1");
        assertEq(candidates[0].voteCount, 0);

        vm.stopPrank();
    }

    function test_AddCandidateAlreadyExists() public {
        vm.startPrank(getOwner());

        voting.addCandidate("testName1");
        vm.expectRevert(CandidateExists.selector);
        voting.addCandidate("testName1");

        vm.stopPrank();
    }

    function test_GetCandidates() public {
        vm.startPrank(getOwner());
        voting.addCandidate("testName1");
        voting.addCandidate("testName2");
        voting.addCandidate("testName3");
        vm.stopPrank();

        vm.startPrank(getUser());
        Voting.Candidate[] memory candidates = voting.getCandidates();
        assertEq(candidates.length, 3);
        assertEq(candidates[0].name, "testName1");
        assertEq(candidates[0].voteCount, 0);
        assertEq(candidates[1].name, "testName2");
        assertEq(candidates[1].voteCount, 0);
        assertEq(candidates[2].name, "testName3");
        assertEq(candidates[2].voteCount, 0);

        vm.stopPrank();
    }

    function test_GetCandidatesEmpty() public {
        vm.startPrank(getUser());
        Voting.Candidate[] memory candidates = voting.getCandidates();
        assertEq(candidates.length, 0);
        vm.stopPrank();
    }

    function test_VoteCandidateNotExist() public {
        vm.startPrank(getOwner());
        voting.addCandidate("testName1");

        vm.expectRevert(CandidateIdxNotExist.selector);
        voting.vote(getUser(), 1);
    }

    function test_VotingTwice() public {
        vm.startPrank(getOwner());
        voting.addCandidate("testName1");
        voting.addCandidate("testName2");

        voting.vote(getUser(), 0);
        vm.expectRevert(AlreadyVoted.selector);
        voting.vote(getUser(), 1);
    }

    function test_Vote() public {
        vm.startPrank(getOwner());
        voting.addCandidate("testName1");
        voting.addCandidate("testName2");

        voting.vote(getUser(), 1);
        voting.vote(getUser2(), 1);

        Voting.Candidate[] memory candidates = voting.getCandidates();
        assertEq(candidates.length, 2);
        assertEq(candidates[0].name, "testName1");
        assertEq(candidates[0].voteCount, 0);
        assertEq(candidates[1].name, "testName2");
        assertEq(candidates[1].voteCount, 2);

        vm.stopPrank();
    }

    function test_GetWinnerNoWinner() public {
        vm.startPrank(getUser());
        vm.expectRevert(WinnerIsNotSetYet.selector);
        voting.getWinner();
        vm.stopPrank();
    }

    function test_SetWinnerNoCandidates() public {
        vm.startPrank(getOwner());
        vm.expectRevert(NoCandidatesToWin.selector);
        voting.setWinner();
        vm.stopPrank();
    }

    function test_SetWinner() public {
        vm.startPrank(getOwner());
        voting.addCandidate("testName1");
        voting.addCandidate("testName2");
        voting.addCandidate("testName3");

        voting.vote(getUser(), 1);
        voting.vote(getUser2(), 2);
        voting.vote(getUser3(), 1);

        voting.setWinner();
        vm.stopPrank();

        vm.startPrank(getUser());
        string memory winner = voting.getWinner();
        assertEq(winner, "testName2");
        vm.stopPrank();
    }
}
