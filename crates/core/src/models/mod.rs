use alloy_sol_types::sol;
use serde::{Deserialize, Serialize};

sol! {
    #[derive(Serialize, Deserialize, Debug)]
    enum BedrockOperationType {
        AccountInfo
    }

    #[derive(Serialize, Deserialize, Debug)]
    struct BedrockRequest {
        uint8 version;
        BedrockOperationType requestType;
        uint256 chainId;
        bytes data;
    }

    #[derive(Serialize, Deserialize, Debug)]
    struct AccountInfoRequest {
        address userAddress;
        uint256 chainId;
    }

    #[derive(Serialize, Deserialize, Debug)]
    struct BedrockResponse {
        uint8 version;
        BedrockOperationType responseType;
        bytes journal;
        bytes seal;
    }

    #[derive(Serialize, Deserialize, Debug)]
    struct ProofOfTask {
        BedrockResponse response;
        bytes32 imageId;
    }

    #[derive(Serialize, Deserialize, Debug)]
    struct Commitment {
        uint256 id;
        bytes32 digest;
        bytes32 configID;
    }

    #[derive(Serialize, Deserialize, Debug)]
    struct Journal {
        Commitment commitment;
        bytes data; // Encoded Data based on BedrockOperationType
    }

    #[derive(Serialize, Deserialize, Debug)]
    struct AccountInfo {
        address userAddress;
        uint64 nonce;
        uint256 balance;
        bytes32 codeHash;
        bytes32 storageRoot;
        bytes code;
    }
}
