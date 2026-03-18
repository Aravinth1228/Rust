# SPL Token Program (ERC20-like on Solana)

A Rust-based Solana program for creating and managing fungible tokens (similar to ERC20).

## Features

- ✅ **Initialize Token** - Create a new token with mint authority
- ✅ **Mint Tokens** - Mint new tokens (only mint authority)
- ✅ **Burn Tokens** - Burn tokens from supply
- ✅ **Transfer Tokens** - Transfer tokens between accounts

## Token Details

| Property | Value |
|----------|-------|
| Name | MyToken |
| Symbol | MTK |
| Decimals | 9 |

## Project Structure

```
spl_token/
├── Cargo.toml          # Dependencies
├── src/
│   ├── lib.rs          # Main program logic
│   └── main.rs         # Placeholder binary
└── README.md           # This file
```

## Build Instructions

### 1. Install Solana Toolchain

```powershell
sh -c "$(curl -sSfL https://release.anza.xyz/stable/install)"
```

### 2. Build the Program

```powershell
cd spl_token
cargo build-bpf
```

Output will be in `target/deploy/spl_token.so`

## Instruction Format

### Initialize Token (Instruction: 0)
```
[0] + [32 bytes: mint_authority_pubkey]
```

### Mint Tokens (Instruction: 1)
```
[1] + [8 bytes: amount (u64 little-endian)]
```

### Burn Tokens (Instruction: 2)
```
[2] + [8 bytes: amount (u64 little-endian)]
```

### Transfer Tokens (Instruction: 3)
```
[3] + [8 bytes: amount (u64 little-endian)]
```

## Accounts Required

| Instruction | Accounts |
|-------------|----------|
| Initialize | token_account, mint_authority (signer) |
| Mint | token_account, mint_authority (signer) |
| Burn | token_account, authority (signer) |
| Transfer | from_account, to_account, authority (signer) |

## Usage Example (JavaScript/TypeScript)

```typescript
import { Connection, Keypair, Transaction } from '@solana/web3.js';

// Initialize token
const instructionData = Buffer.from([
    0, // Initialize instruction
    ...mintAuthorityPubkey.toBytes()
]);

const transaction = new Transaction().add(
    new TransactionInstruction({
        keys: [
            { pubkey: tokenAccount, isSigner: false, isWritable: true },
            { pubkey: mintAuthority, isSigner: true, isWritable: false }
        ],
        data: instructionData,
        programId: PROGRAM_ID
    })
);
```

## Important Notes

⚠️ **This is a simplified example** - For production, use the official SPL Token program:
- GitHub: https://github.com/solana-labs/solana-program-library/tree/master/token/program
- Docs: https://spl.solana.com/token

## License

MIT
