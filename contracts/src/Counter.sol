// SPDX-License-Identifier: MIT
pragma solidity ^0.8.26;

contract Counter {
    enum BedrockOperationType {
        AccountInfo
    }

    struct AccountInfoRequest {
        address userAddress;
        uint256 chainId;
    }

    struct BedrockRequest {
        uint8 version;
        BedrockOperationType requestType;
        bytes data;
    }

    struct BedrockResponse {
        uint8 version;
        BedrockOperationType responseType;
        bytes data;
    }

    uint256 public number;

    function setNumber(uint256 newNumber) public {
        number = newNumber;
    }

    function increment() public {
        number++;
    }
}
