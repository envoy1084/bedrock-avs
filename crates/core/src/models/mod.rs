use alloy_sol_types::sol;
use risc0_steel::Commitment;

sol! {
    enum BedrockOperationType {
        AccountInfo
    }

    struct BedrockRequest {
        uint8 version;
        BedrockOperationType requestType;
        bytes data;
    }

    struct AccountInfoRequest {
        address userAddress;
        uint256 chainId;
    }

    struct BedrockResponse {
        uint8 version;
        BedrockOperationType responseType;
        bytes journal;
        bytes seal;
    }

    struct Journal {
        Commitment commitment;
        bytes data; // Encoded Data based on BedrockOperationType
    }

    struct AccountInfo {
        address userAddress;
        uint64 nonce;
        uint256 balance;
        bytes32 codeHash;
        bytes32 storageRoot;
        bytes code;
    }
}
