#!/bin/bash

# Exit immediately if a command exits with a non-zero status.
set -e

# --- Configuration ---
ETH_TRANSFER_AMOUNT="0.04" # Amount of ETH to transfer to new accounts
STAKE_DEPOSIT_AMOUNT="0.01" # Amount of ETH to deposit for staking
DEFAULT_HOLESKY_RPC_URL="https://1rpc.io/holesky"
DEFAULT_SEPOLIA_RPC_URL="https://ethereum-sepolia.publicnode.com"
DEFAULT_BASE_SEPOLIA_RPC_URL="https://sepolia.base.org"

# --- Helper Functions ---

# Function to check if a command exists
command_exists() {
    command -v "$1" >/dev/null 2>&1
}

# Function to print a header
print_header() {
    echo ""
    echo "--- $1 ---"
}

# Function to print a success message
print_success() {
    echo "[SUCCESS] $1"
}

# Function to print an info message
print_info() {
    echo "[INFO] $1"
}

# Function to print an error message
print_error() {
    echo "[ERROR] $1" >&2
}

# Function to add or update a variable in the .env file
# Ensures that special characters in the value are escaped for sed.
# Usage: set_env_var "KEY_TO_SET" "value_to_set"
set_env_var() {
    local key="$1"
    local value="$2"
    local env_file="$ENV_FILE" # Assumes ENV_FILE is set by the caller context

    # Escape characters that are special for sed's replacement string: \, /, &
    # The sed command 's|[&/\]|\\&|g' replaces each of &, /, \ with itself prefixed by \.
    local escaped_value
    escaped_value=$(echo "$value" | sed 's|[&/\]|\\&|g')

    if grep -q "^${key}=" "$env_file"; then
        # Key exists, update it
        if sed --version >/dev/null 2>&1; then # GNU sed
            sed -i "s|^${key}=.*$|${key}=${escaped_value}|" "$env_file"
        else # BSD sed (macOS)
            sed -i '' "s|^${key}=.*$|${key}=${escaped_value}|" "$env_file"
        fi
    else
        # Key does not exist, append it (use original value)
        echo "${key}=${value}" >> "$env_file"
    fi
}

# --- Dependency Checks ---
print_header "Checking Dependencies"
if ! command_exists openssl; then
    print_error "openssl is not installed. Please install it and try again."
    exit 1
fi
print_success "openssl found."

if ! command_exists cast; then
    print_error "cast (Foundry) is not installed. Please install it and try again."
    echo "Installation instructions: https://book.getfoundry.sh/getting-started/installation"
    exit 1
fi
print_success "cast (Foundry) found."

# --- Environment Variable Checks ---
print_header "Checking Environment Variables"
ENV_FILE=".env"

if [ ! -f "$ENV_FILE" ]; then
    print_error "No .env file detected."
    echo "Make sure:"
    echo "1. You've deployed an AVS: othentic-cli network deploy <options>"
    echo "2. Then run: othentic-cli network contracts > .env"
    echo "3. Run the script again"
    exit 1
fi

AVS_GOVERNANCE_ADDRESS=$(grep "^AVS_GOVERNANCE_ADDRESS=" "$ENV_FILE" | cut -d '=' -f2)
ATTESTATION_CENTER_ADDRESS=$(grep "^ATTESTATION_CENTER_ADDRESS=" "$ENV_FILE" | cut -d '=' -f2)

if [ -z "$AVS_GOVERNANCE_ADDRESS" ] || [ -z "$ATTESTATION_CENTER_ADDRESS" ]; then
    print_error "Required addresses not found or are empty in .env file."
    echo "Make sure AVS_GOVERNANCE_ADDRESS and ATTESTATION_CENTER_ADDRESS are set."
    echo "You might need to:"
    echo "1. Deploy an AVS: othentic-cli network deploy <options>"
    echo "2. Then run: othentic-cli network contracts > .env"
    echo "3. Run the script again"
    exit 1
fi
print_success ".env file found with required addresses (AVS_GOVERNANCE_ADDRESS, ATTESTATION_CENTER_ADDRESS)."

# --- L1 Chain Configuration ---
print_header "L1 Chain Configuration"
L1_CHAIN_FROM_ENV=$(grep "^L1_CHAIN=" "$ENV_FILE" | cut -d '=' -f2)

# Ensure ENV_FILE is available for set_env_var if called
if [ -z "$ENV_FILE" ]; then
    ENV_FILE=".env" 
fi

if [[ -z "$L1_CHAIN_FROM_ENV" || ("$L1_CHAIN_FROM_ENV" != "holesky" && "$L1_CHAIN_FROM_ENV" != "sepolia") ]]; then
    if [[ -z "$L1_CHAIN_FROM_ENV" ]]; then
        print_info "L1_CHAIN not found in $ENV_FILE."
    else
        print_info "Invalid L1_CHAIN='$L1_CHAIN_FROM_ENV' found in $ENV_FILE. Must be 'holesky' or 'sepolia'."
    fi
    
    echo "Please select the L1 chain to use:"
    PS3="Enter number (1 for holesky, 2 for sepolia): "
    select chain_choice in "holesky" "sepolia"; do
        # Remove potential carriage return from the selection
        chain_choice=$(echo "$chain_choice" | tr -d '\r')

        if [[ "$chain_choice" == "holesky" || "$chain_choice" == "sepolia" ]]; then
            L1_CHAIN="$chain_choice"
            print_info "You selected $L1_CHAIN."
            set_env_var "L1_CHAIN" "$L1_CHAIN" # Save to .env
            print_success "$L1_CHAIN has been set as L1_CHAIN in $ENV_FILE."
            break
        else
            # Also sanitize REPLY for the error message for robustness
            local sanitized_reply
            sanitized_reply=$(echo "$REPLY" | tr -d '\r')
            echo "Invalid selection '$sanitized_reply'. Please choose 1 or 2."
        fi
    done
else
    L1_CHAIN="$L1_CHAIN_FROM_ENV"
    print_success "Using L1_CHAIN='$L1_CHAIN' from $ENV_FILE."
fi

if [[ "$L1_CHAIN" == "holesky" ]]; then
    CURRENT_RPC_URL="$DEFAULT_HOLESKY_RPC_URL"
elif [[ "$L1_CHAIN" == "sepolia" ]]; then
    CURRENT_RPC_URL="$DEFAULT_SEPOLIA_RPC_URL"
else
    # This case should ideally not be reached if the logic above is correct and set_env_var worked.
    print_error "FATAL: L1_CHAIN is invalid ('$L1_CHAIN') after selection/validation. Cannot determine RPC URL."
    exit 1
fi
print_info "Using RPC URL for $L1_CHAIN: $CURRENT_RPC_URL"

# --- Setup ---
print_header "Account Setup"

# Prompt for Deployer Private Key
read -sp "Enter the private key for the deployer account (will not be displayed): " DEPLOYER_PRIVATE_KEY
echo # Newline after password input

if [[ -z "$DEPLOYER_PRIVATE_KEY" ]]; then
    print_error "Deployer private key cannot be empty."
    exit 1
fi

if [[ ! "$DEPLOYER_PRIVATE_KEY" =~ ^0x ]]; then
    DEPLOYER_PRIVATE_KEY="0x$DEPLOYER_PRIVATE_KEY"
fi
print_success "Deployer private key received."

# Get deployer public address before checking balance
DEPLOYER_PUBLIC_ADDRESS=$(cast wallet address "$DEPLOYER_PRIVATE_KEY")
print_info "Deployer Public Address: $DEPLOYER_PUBLIC_ADDRESS"

# Check deployer L1 balance
REQUIRED_L1_ETH="0.25"
print_info "Checking deployer L1 balance on $L1_CHAIN..."
DEPLOYER_L1_BALANCE_WEI=$(cast balance --rpc-url "$CURRENT_RPC_URL" "$DEPLOYER_PUBLIC_ADDRESS")
if [ -z "$DEPLOYER_L1_BALANCE_WEI" ]; then
    DEPLOYER_L1_BALANCE_WEI=0
fi
DEPLOYER_L1_BALANCE_ETH=$(cast from-wei "$DEPLOYER_L1_BALANCE_WEI" eth)

if (( $(echo "$DEPLOYER_L1_BALANCE_ETH < $REQUIRED_L1_ETH" | bc -l) )); then
    print_error "Insufficient L1 funds in deployer account. Required: $REQUIRED_L1_ETH ETH, Found: $DEPLOYER_L1_BALANCE_ETH ETH on $L1_CHAIN"
    exit 1
fi
print_success "Deployer has sufficient L1 funds ($DEPLOYER_L1_BALANCE_ETH ETH)"

# Check deployer L2 balance
L2_RPC_URL="$DEFAULT_BASE_SEPOLIA_RPC_URL"
REQUIRED_L2_ETH="0.01"
print_info "Checking deployer L2 balance on Base Sepolia..."
DEPLOYER_L2_BALANCE_WEI=$(cast balance --rpc-url "$L2_RPC_URL" "$DEPLOYER_PUBLIC_ADDRESS")
if [ -z "$DEPLOYER_L2_BALANCE_WEI" ]; then
    DEPLOYER_L2_BALANCE_WEI=0
fi
DEPLOYER_L2_BALANCE_ETH=$(cast from-wei "$DEPLOYER_L2_BALANCE_WEI" eth)

if (( $(echo "$DEPLOYER_L2_BALANCE_ETH < $REQUIRED_L2_ETH" | bc -l) )); then
    print_error "Insufficient L2 funds in deployer account. Required: $REQUIRED_L2_ETH ETH, Found: $DEPLOYER_L2_BALANCE_ETH ETH on Base Sepolia"
    print_info "Please bridge some funds to Base Sepolia or use a faucet to continue."
    exit 1
fi
print_success "Deployer has sufficient L2 funds ($DEPLOYER_L2_BALANCE_ETH ETH)"

# Generate other accounts
print_info "Generating new accounts..."
ACCOUNT_2_PRIVATE_KEY_NO_PREFIX=$(openssl rand -hex 32)
ACCOUNT_2_PRIVATE_KEY="0x$ACCOUNT_2_PRIVATE_KEY_NO_PREFIX"
ACCOUNT_3_PRIVATE_KEY_NO_PREFIX=$(openssl rand -hex 32)
ACCOUNT_3_PRIVATE_KEY="0x$ACCOUNT_3_PRIVATE_KEY_NO_PREFIX"

# Get public addresses
ACCOUNT_2_PUBLIC_ADDRESS=$(cast wallet address "$ACCOUNT_2_PRIVATE_KEY")
ACCOUNT_3_PUBLIC_ADDRESS=$(cast wallet address "$ACCOUNT_3_PRIVATE_KEY")

echo "   Deployer: $DEPLOYER_PUBLIC_ADDRESS"
echo "   Account 2: $ACCOUNT_2_PUBLIC_ADDRESS"
echo "   Account 3: $ACCOUNT_3_PUBLIC_ADDRESS"

# Create .env file
print_header "Environment File Setup"
ENV_FILE=".env"

# Add/Update specific variables in .env file
print_info "Configuring .env file with necessary operational variables..."

set_env_var "PRIVATE_KEY_DEPLOYER" "$DEPLOYER_PRIVATE_KEY"
set_env_var "PRIVATE_KEY_PERFORMER" "$DEPLOYER_PRIVATE_KEY"
set_env_var "PRIVATE_KEY_AGGREGATOR" "$DEPLOYER_PRIVATE_KEY"
set_env_var "PRIVATE_KEY_ATTESTER1" "$DEPLOYER_PRIVATE_KEY"
set_env_var "PRIVATE_KEY_ATTESTER2" "$ACCOUNT_2_PRIVATE_KEY"
set_env_var "PRIVATE_KEY_ATTESTER3" "$ACCOUNT_3_PRIVATE_KEY"

set_env_var "PUBLIC_ADDRESS_OPERATOR_1" "$DEPLOYER_PUBLIC_ADDRESS"
set_env_var "PUBLIC_ADDRESS_OPERATOR_2" "$ACCOUNT_2_PUBLIC_ADDRESS"
set_env_var "PUBLIC_ADDRESS_OPERATOR_3" "$ACCOUNT_3_PUBLIC_ADDRESS"
set_env_var "PERFORMER_ADDRESS" "$DEPLOYER_PUBLIC_ADDRESS"

set_env_var "L2_CHAIN" "base-sepolia"

set_env_var "PINATA_API_KEY" "7824585a98fe36414d68"
set_env_var "PINATA_SECRET_API_KEY" "41a53a837879721969e73008d91180df30dbc66097c7f75f08cd5489176b43ea"
set_env_var "PINATA_GATEWAY" "https://othentic.mypinata.cloud/ipfs/"

set_env_var "OTHENTIC_BOOTSTRAP_ID" "12D3KooWBNFG1QjuF3UKAKvqhdXcxh9iBmj88cM5eU2EK5Pa91KB"
set_env_var "OTHENTIC_BOOTSTRAP_SEED" "97a64de0fb18532d4ce56fb35b730aedec993032b533f783b04c9175d465d9bf"

set_env_var "PRIVATE_KEY" "$DEPLOYER_PRIVATE_KEY" # Operational variable, initially deployer

print_success ".env file configured with necessary operational variables."

# Function to transfer ETH
transfer_eth() {
    local from_pk="$1"
    local to_address="$2"
    local amount_eth="$3"
    # CURRENT_RPC_URL is now a global variable, determined by L1_CHAIN
    # L1_CHAIN is also a global variable

    #print_info "Transferring $amount_eth ETH to $to_address on $L1_CHAIN via $CURRENT_RPC_URL..."
    
    if cast send --rpc-url "$CURRENT_RPC_URL" --private-key "$from_pk" "$to_address" --value "${amount_eth}ether" --quiet; then
        #print_info "Transfer initiated. Waiting for confirmation (approx 15-30s)..."
        sleep 2 
        local balance_recipient_after
        balance_recipient_after=$(cast balance --rpc-url "$CURRENT_RPC_URL" "$to_address")
        print_success "Transfer complete. Recipient $to_address new balance: $(cast from-wei "$balance_recipient_after" eth) ETH"
    else
        print_error "ETH transfer to $to_address failed. Attempted on L1_CHAIN: $L1_CHAIN with RPC: $CURRENT_RPC_URL"
        print_error "Please check transaction details, network status, and sender balance."
    fi
}

# Transfer ETH to operator accounts
# L1_CHAIN and CURRENT_RPC_URL are already set globally earlier in the script.
# No need to re-read L1_CHAIN from .env here.

print_header "Funding Operator Accounts"
print_info "Funding Account 2 ($ACCOUNT_2_PUBLIC_ADDRESS) on $L1_CHAIN..."
transfer_eth "$DEPLOYER_PRIVATE_KEY" "$ACCOUNT_2_PUBLIC_ADDRESS" "$ETH_TRANSFER_AMOUNT"

print_info "Funding Account 3 ($ACCOUNT_3_PUBLIC_ADDRESS) on $L1_CHAIN..."
transfer_eth "$DEPLOYER_PRIVATE_KEY" "$ACCOUNT_3_PUBLIC_ADDRESS" "$ETH_TRANSFER_AMOUNT"

# Function to register operator
register_operator() {
    local operator_name="$1"
    local operator_desc="$2"
    local operator_url="$3"
    local operator_logo="$4"
    local operator_social="$5"

    print_info "Registering $operator_name..."
    {
        echo "$operator_name"
        sleep 2 
        echo "$operator_desc"
        sleep 2 
        echo "$operator_url"
        sleep 2 
        echo "$operator_logo"
        sleep 2 
        echo "$operator_social"
        sleep 2 
    } | othentic-cli operator register-eigenlayer --silent

    print_info "Depositing for $operator_name..."
    if echo "y" | othentic-cli operator deposit --staking-contract stETH --amount "$STAKE_DEPOSIT_AMOUNT" --convert "$STAKE_DEPOSIT_AMOUNT" --silent; then
        print_success "Deposit for $operator_name completed."

        print_info "Registering $operator_name with AVS..."
        if othentic-cli operator register --avs-address "$AVS_GOVERNANCE_ADDRESS" --silent; then
            print_success "$operator_name registered with AVS."
        else
            print_error "AVS registration for $operator_name failed."
        fi
    else
        print_error "Deposit for $operator_name failed."
    fi

    # The othentic-cli already prints success, so we don't need an extra one here
    # unless we want to explicitly confirm *our* script step.
    # print_success "$operator_name registration process initiated." 
}

# Function to update PRIVATE_KEY in .env file
update_env_private_key() {
    local new_pk="$1"
    local pk_display="${new_pk:0:10}..." # Show only first 10 chars for brevity
    print_info "Updating OPERATIONAL PRIVATE_KEY in .env to $pk_display"
    
    if sed --version >/dev/null 2>&1; then # GNU sed
        sed -i "s/^PRIVATE_KEY=.*$/PRIVATE_KEY=$new_pk/" "$ENV_FILE"
    else # BSD sed (macOS)
        sed -i '' "s/^PRIVATE_KEY=.*$/PRIVATE_KEY=$new_pk/" "$ENV_FILE"
    fi
    # print_success "Operational PRIVATE_KEY updated in $ENV_FILE."
}

# Function to organize .env file
organize_env_file() {
    print_info "Organizing $ENV_FILE..."
    local temp_env_file
    temp_env_file=$(mktemp)

    # Define the order and groupings
    local network_vars=("AVS_GOVERNANCE_ADDRESS" "ATTESTATION_CENTER_ADDRESS" "" "L1_CHAIN" "L2_CHAIN")
    local account_pks=("PRIVATE_KEY_DEPLOYER" "PRIVATE_KEY_PERFORMER" "PRIVATE_KEY_AGGREGATOR" "PRIVATE_KEY_ATTESTER1" "PRIVATE_KEY_ATTESTER2" "PRIVATE_KEY_ATTESTER3")
    local account_pubs=("PUBLIC_ADDRESS_OPERATOR_1" "PUBLIC_ADDRESS_OPERATOR_2" "PUBLIC_ADDRESS_OPERATOR_3" "PERFORMER_ADDRESS")
    local ipfs_vars=("PINATA_API_KEY" "PINATA_SECRET_API_KEY" "PINATA_GATEWAY")
    local othentic_vars=("OTHENTIC_BOOTSTRAP_ID" "OTHENTIC_BOOTSTRAP_SEED")

    # Remove PRIVATE_KEY if it exists
    if grep -q "^PRIVATE_KEY=" "$ENV_FILE"; then
        if sed --version >/dev/null 2>&1; then # GNU sed
            sed -i "/^PRIVATE_KEY=/d" "$ENV_FILE"
        else # BSD sed (macOS)
            sed -i '' "/^PRIVATE_KEY=/d" "$ENV_FILE"
        fi
        print_info "Removed operational PRIVATE_KEY from $ENV_FILE."
    fi

    # Write Network Metadata
    echo "# Network Metadata" >> "$temp_env_file"
    for var_name in "${network_vars[@]}"; do
        if [ -z "$var_name" ]; then
            echo "" >> "$temp_env_file"
        else
            grep "^${var_name}=" "$ENV_FILE" >> "$temp_env_file" || echo "${var_name}=" >> "$temp_env_file" # Add if missing to keep order
        fi
    done
    echo "" >> "$temp_env_file" # Extra line break after group

    # Write Accounts
    echo "# Accounts" >> "$temp_env_file"
    for var_name in "${account_pks[@]}"; do
        grep "^${var_name}=" "$ENV_FILE" >> "$temp_env_file" || echo "${var_name}=" >> "$temp_env_file"
    done
    echo "" >> "$temp_env_file" 
    for var_name in "${account_pubs[@]}"; do
        grep "^${var_name}=" "$ENV_FILE" >> "$temp_env_file" || echo "${var_name}=" >> "$temp_env_file"
    done
    echo "" >> "$temp_env_file"

    # Write IPFS
    echo "# IPFS" >> "$temp_env_file"
    for var_name in "${ipfs_vars[@]}"; do
        grep "^${var_name}=" "$ENV_FILE" >> "$temp_env_file" || echo "${var_name}=" >> "$temp_env_file"
    done
    echo "" >> "$temp_env_file"

    # Write Node
    echo "# Node" >> "$temp_env_file"
    for var_name in "${othentic_vars[@]}"; do
        grep "^${var_name}=" "$ENV_FILE" >> "$temp_env_file" || echo "${var_name}=" >> "$temp_env_file"
    done
    echo "" >> "$temp_env_file"

    # Replace old .env with new one
    mv "$temp_env_file" "$ENV_FILE"
    print_success "$ENV_FILE has been reorganized."
}

# --- Operator Registrations ---
print_header "Operator Registrations"

# Step 1: Register Test Operator 1 (using Deployer PK from initial .env setup)
source "$ENV_FILE" # Load .env to make sure PRIVATE_KEY is set for the CLI
register_operator "Test Operator 1" \
                  "Testing the Othentic Stack" \
                  "https://othentic.xyz" \
                  "https://cdn.prod.website-files.com/65c8926a6b9399bd75cd1c02/673b5314c26652a215e7ce9c_Standard%20Square%20Logos%20(13).png" \
                  "https://x.com/0xOthentic"

# Step 2: Update PK to Account 2 and Register Test Operator 2
update_env_private_key "$ACCOUNT_2_PRIVATE_KEY"
source "$ENV_FILE" # Reload .env
register_operator "Test Operator 2" \
                  "Testing the Othentic Stack" \
                  "https://othentic.xyz" \
                  "https://cdn.prod.website-files.com/65c8926a6b9399bd75cd1c02/673b5314c26652a215e7ce9c_Standard%20Square%20Logos%20(13).png" \
                  "https://x.com/0xOthentic"

# Step 3: Update PK to Account 3 and Register Test Operator 3
update_env_private_key "$ACCOUNT_3_PRIVATE_KEY"
source "$ENV_FILE" # Reload .env
register_operator "Test Operator 3" \
                  "Testing the Othentic Stack" \
                  "https://othentic.xyz" \
                  "https://cdn.prod.website-files.com/65c8926a6b9399bd75cd1c02/673b5314c26652a215e7ce9c_Standard%20Square%20Logos%20(13).png" \
                  "https://x.com/0xOthentic"

# --- Final .env Organization ---
organize_env_file

print_header "Summary"
print_success "All operations completed successfully!"
print_info "Please check the .env file contents."
echo "Generated accounts:"
echo "  Deployer:  $DEPLOYER_PUBLIC_ADDRESS (PK used: your input)"
echo "  Account 2: $ACCOUNT_2_PUBLIC_ADDRESS (PK in .env: PRIVATE_KEY_ATTESTER2)"
echo "  Account 3: $ACCOUNT_3_PUBLIC_ADDRESS (PK in .env: PRIVATE_KEY_ATTESTER3)"