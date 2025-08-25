// SPDX-License-Identifier: UNLICENSED
pragma solidity ^0.8.13;

import {Ownable2StepUpgradeable} from
    "../lib/openzeppelin-contracts-upgradeable/contracts/access/Ownable2StepUpgradeable.sol";
import {Initializable} from "../lib/openzeppelin-contracts-upgradeable/contracts/proxy/utils/Initializable.sol";
import {UUPSUpgradeable} from "../lib/openzeppelin-contracts-upgradeable/contracts/proxy/utils/UUPSUpgradeable.sol";
import {PausableUpgradeable} from "../lib/openzeppelin-contracts-upgradeable/contracts/utils/PausableUpgradeable.sol";

error CandidateExists(); //0x68f8dfbf
error WinnerIsNotSetYet(); //0x1d8ac247
error NoCandidatesToWin(); //0x60d360d5
error CandidateIdxNotExist(); //0x31b2214a
error AlreadyVoted(); //0x7c9a1cf9

struct Settings {
    uint256 royaltyPercentage;
    address signer;
    address platform;
    string baseUri;
}

/**
 * @title Voting
 * @author Bogdan Kazakov
 * https://www.linkedin.com/in/bogdan-kazakov-aa33b2204/
 *
 * Contract is implemented with 2 steps ownership transfer,
 * is pausable and upgradeable
 */
contract Voting is Initializable, UUPSUpgradeable, PausableUpgradeable, Ownable2StepUpgradeable {
    /////// Structs ////////

    struct Candidate {
        string name;
        uint256 voteCount;
    }

    struct CandidateVotes {
        uint256 voteCount;
        bool isSet;
    }

    /////// Globals ////////

    mapping(string => CandidateVotes) candidatesVotes;
    mapping(address => bool) voters;
    string[] candidatesNames;
    Candidate winner;

    /////// METHODS ////////

    function initialize(address _ownerAddress) public virtual initializer {
        __Ownable_init(msg.sender);
        __UUPSUpgradeable_init();
        __Pausable_init();

        _transferOwnership(_ownerAddress);
    }

    function _authorizeUpgrade(address) internal override onlyOwner {}

    function addCandidate(string memory _name) external onlyOwner {
        CandidateVotes memory voteCount = candidatesVotes[_name];

        if (voteCount.isSet) revert CandidateExists();

        candidatesVotes[_name].isSet = true;
        candidatesNames.push(_name);
    }

    function getCandidates() external view returns (Candidate[] memory) {
        Candidate[] memory all = new Candidate[](candidatesNames.length);
        for (uint256 i = 0; i < candidatesNames.length; i++) {
            all[i] = Candidate(candidatesNames[i], candidatesVotes[candidatesNames[i]].voteCount);
        }

        return all;
    }

    function getWinner() external view returns (string memory name) {
        if (bytes(winner.name).length == 0) revert WinnerIsNotSetYet();
        return winner.name;
    }

    // Added setWinner method to:
    // - to make a clear distinction between setting winner and getting it
    // - stop voting (if not => the winner will be constantly changing)
    // - caching winner (if not => winner will be calculated on every getWinner call)
    function setWinner() external onlyOwner returns (string memory name) {
        if (candidatesNames.length == 0) revert NoCandidatesToWin();

        Candidate memory w;
        Candidate memory candidate;

        for (uint256 i = 0; i < candidatesNames.length; i++) {
            string memory candidateName = candidatesNames[i];
            uint256 voteCount = candidatesVotes[candidateName].voteCount;
            candidate = Candidate(candidateName, voteCount);

            if (i == 0) {
                w = candidate;
                continue;
            }
            if (candidate.voteCount > w.voteCount) {
                w = candidate;
            }
        }

        winner = w;
        return w.name;
    }

    function vote(address voter, uint256 _candidateIndex) external onlyOwner {
        if (_candidateIndex >= candidatesNames.length) {
            revert CandidateIdxNotExist();
        }
        if (voters[voter] == true) {
            revert AlreadyVoted();
        }

        candidatesVotes[candidatesNames[_candidateIndex]].voteCount++;

        voters[voter] = true;
    }
}
