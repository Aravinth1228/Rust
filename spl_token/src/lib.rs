use solana_program::{
    account_info::AccountInfo,
    entrypoint,
    entrypoint::ProgramResult,
    msg,
    pubkey::Pubkey,
    program_error::ProgramError,
};

// Token metadata
pub const TOKEN_NAME: &str = "MyToken";
pub const TOKEN_SYMBOL: &str = "MTK";
pub const DECIMALS: u8 = 9;

// Instruction types
#[repr(u8)]
pub enum InstructionType {
    Initialize = 0,
    Mint = 1,
    Burn = 2,
    Transfer = 3,
}

// Token state structure
#[derive(Debug)]
pub struct TokenState {
    pub is_initialized: bool,
    pub mint_authority: Pubkey,
    pub supply: u64,
}

impl TokenState {
    pub fn from_account_data(data: &[u8]) -> Result<Self, ProgramError> {
        if data.len() < 65 {
            return Err(ProgramError::InvalidAccountData);
        }
        
        Ok(TokenState {
            is_initialized: data[0] == 1,
            mint_authority: Pubkey::new_from_array([data[1]; 32]),
            supply: u64::from_le_bytes(data[33..41].try_into().unwrap()),
        })
    }
    
    pub fn to_account_data(&self, data: &mut [u8]) -> Result<(), ProgramError> {
        if data.len() < 65 {
            return Err(ProgramError::InvalidAccountData);
        }
        
        data[0] = if self.is_initialized { 1 } else { 0 };
        data[1..33].copy_from_slice(&self.mint_authority.to_bytes());
        data[33..41].copy_from_slice(&self.supply.to_le_bytes());
        
        Ok(())
    }
}

// Program entrypoint
entrypoint!(process_instruction);

fn process_instruction(
    program_id: &Pubkey,
    accounts: &[AccountInfo],
    instruction_data: &[u8],
) -> ProgramResult {
    msg!("SPL Token Program Started 🚀");
    msg!("Token: {} ({})", TOKEN_NAME, TOKEN_SYMBOL);
    msg!("Decimals: {}", DECIMALS);

    if instruction_data.is_empty() {
        msg!("Error: No instruction data provided");
        return Err(ProgramError::InvalidInstructionData);
    }

    let instruction_type = instruction_data[0];

    match instruction_type {
        0 => initialize_token(program_id, accounts, &instruction_data[1..]),
        1 => mint_tokens(program_id, accounts, &instruction_data[1..]),
        2 => burn_tokens(program_id, accounts, &instruction_data[1..]),
        3 => transfer_tokens(program_id, accounts, &instruction_data[1..]),
        _ => {
            msg!("Error: Unknown instruction type: {}", instruction_type);
            Err(ProgramError::InvalidInstructionData)
        }
    }
}

// Initialize token
fn initialize_token(
    _program_id: &Pubkey,
    accounts: &[AccountInfo],
    instruction_data: &[u8],
) -> ProgramResult {
    msg!("Instruction: Initialize Token");

    if accounts.len() < 2 {
        msg!("Error: Not enough accounts provided");
        return Err(ProgramError::NotEnoughAccountKeys);
    }

    let token_account = &accounts[0];
    let mint_authority = &accounts[1];

    // Check if authority signed
    if !mint_authority.is_signer {
        msg!("Error: Mint authority must sign the transaction");
        return Err(ProgramError::MissingRequiredSignature);
    }

    // Parse mint authority pubkey from instruction
    if instruction_data.len() < 32 {
        msg!("Error: Invalid instruction data length");
        return Err(ProgramError::InvalidInstructionData);
    }

    let authority_pubkey = Pubkey::new_from_array(instruction_data[0..32].try_into().unwrap());

    // Initialize token state
    let mut token_state = TokenState {
        is_initialized: true,
        mint_authority: authority_pubkey,
        supply: 0,
    };

    token_state.to_account_data(&mut token_account.data.borrow_mut())?;

    msg!("Token initialized successfully!");
    msg!("Mint Authority: {}", authority_pubkey);

    Ok(())
}

// Mint tokens
fn mint_tokens(
    _program_id: &Pubkey,
    accounts: &[AccountInfo],
    instruction_data: &[u8],
) -> ProgramResult {
    msg!("Instruction: Mint Tokens");

    if accounts.len() < 2 {
        msg!("Error: Not enough accounts provided");
        return Err(ProgramError::NotEnoughAccountKeys);
    }

    let token_account = &accounts[0];
    let mint_authority = &accounts[1];

    // Check authority
    if !mint_authority.is_signer {
        msg!("Error: Mint authority must sign");
        return Err(ProgramError::MissingRequiredSignature);
    }

    // Get token state
    let token_state = TokenState::from_account_data(&token_account.data.borrow())?;

    if !token_state.is_initialized {
        msg!("Error: Token not initialized");
        return Err(ProgramError::UninitializedAccount);
    }

    // Parse amount from instruction (u64)
    if instruction_data.len() < 8 {
        msg!("Error: Invalid instruction data");
        return Err(ProgramError::InvalidInstructionData);
    }

    let amount = u64::from_le_bytes(instruction_data[0..8].try_into().unwrap());

    // Update supply
    let new_supply = token_state.supply.checked_add(amount).ok_or(ProgramError::ArithmeticOverflow)?;
    
    let mut new_token_state = TokenState {
        is_initialized: true,
        mint_authority: token_state.mint_authority,
        supply: new_supply,
    };

    new_token_state.to_account_data(&mut token_account.data.borrow_mut())?;

    msg!("Minted {} tokens", amount);
    msg!("New Supply: {}", new_supply);

    Ok(())
}

// Burn tokens
fn burn_tokens(
    _program_id: &Pubkey,
    accounts: &[AccountInfo],
    instruction_data: &[u8],
) -> ProgramResult {
    msg!("Instruction: Burn Tokens");

    if accounts.len() < 2 {
        msg!("Error: Not enough accounts");
        return Err(ProgramError::NotEnoughAccountKeys);
    }

    let token_account = &accounts[0];
    let authority = &accounts[1];

    if !authority.is_signer {
        msg!("Error: Authority must sign");
        return Err(ProgramError::MissingRequiredSignature);
    }

    let token_state = TokenState::from_account_data(&token_account.data.borrow())?;

    if instruction_data.len() < 8 {
        msg!("Error: Invalid instruction data");
        return Err(ProgramError::InvalidInstructionData);
    }

    let amount = u64::from_le_bytes(instruction_data[0..8].try_into().unwrap());

    if amount > token_state.supply {
        msg!("Error: Insufficient supply");
        return Err(ProgramError::InsufficientFunds);
    }

    let new_supply = token_state.supply - amount;
    
    let mut new_token_state = TokenState {
        is_initialized: true,
        mint_authority: token_state.mint_authority,
        supply: new_supply,
    };

    new_token_state.to_account_data(&mut token_account.data.borrow_mut())?;

    msg!("Burned {} tokens", amount);
    msg!("New Supply: {}", new_supply);

    Ok(())
}

// Transfer tokens
fn transfer_tokens(
    _program_id: &Pubkey,
    accounts: &[AccountInfo],
    instruction_data: &[u8],
) -> ProgramResult {
    msg!("Instruction: Transfer Tokens");

    if accounts.len() < 3 {
        msg!("Error: Not enough accounts");
        return Err(ProgramError::NotEnoughAccountKeys);
    }

    let from_account = &accounts[0];
    let to_account = &accounts[1];
    let authority = &accounts[2];

    if !authority.is_signer {
        msg!("Error: Authority must sign");
        return Err(ProgramError::MissingRequiredSignature);
    }

    let from_state = TokenState::from_account_data(&from_account.data.borrow())?;
    let mut to_state = TokenState::from_account_data(&to_account.data.borrow())?;

    if instruction_data.len() < 8 {
        msg!("Error: Invalid instruction data");
        return Err(ProgramError::InvalidInstructionData);
    }

    let amount = u64::from_le_bytes(instruction_data[0..8].try_into().unwrap());

    if amount > from_state.supply {
        msg!("Error: Insufficient balance");
        return Err(ProgramError::InsufficientFunds);
    }

    // Update balances
    let new_from_supply = from_state.supply - amount;
    let new_to_supply = to_state.supply.checked_add(amount).ok_or(ProgramError::ArithmeticOverflow)?;

    let mut new_from_state = TokenState {
        is_initialized: true,
        mint_authority: from_state.mint_authority,
        supply: new_from_supply,
    };

    new_from_state.to_account_data(&mut from_account.data.borrow_mut())?;

    to_state.supply = new_to_supply;
    to_state.to_account_data(&mut to_account.data.borrow_mut())?;

    msg!("Transferred {} tokens", amount);

    Ok(())
}
