use pinocchio::{
    ProgramResult, account_info::AccountInfo, instruction::{Seed, Signer}, msg, pubkey::{find_program_address, log}
};

use crate::state::Escrow;

pub fn process_take_instruction(accounts: &[AccountInfo], _data: &[u8]) -> ProgramResult {
    msg!("Processing Take instruction...");

    let [taker, maker, mint_a, mint_b, taker_ata_a, taker_ata_b, maker_ata_b, escrow_ata, escrow, _token_progra, _system_program] =
        accounts
    else {
        return Err(pinocchio::program_error::ProgramError::NotEnoughAccountKeys);
    };

    let escrow_account = Escrow::from_account_info(escrow)?;

    assert_eq!(&escrow_account.mint_a(), mint_a.key());
    assert_eq!(&escrow_account.mint_b(), mint_b.key());

    let seed = [b"escrow".as_ref(), maker.key().as_slice()];
    let seeds = &seed[..];

    let (escrow_account_pda,bump) = find_program_address(&seeds, &crate::ID);

    log(&escrow_account_pda);
    log(escrow.key());
    assert_eq!(escrow_account_pda, *escrow.key());

    msg!("transferring from taker ata b to maker ata b...");

    pinocchio_token::instructions::Transfer {
        from: taker_ata_b,
        to: maker_ata_b,
        authority: taker,
        amount: escrow_account.amount_to_receive(),
    }
    .invoke()?;

    msg!("complete transferring from taker ata b to maker ata b...");

    let bump = [bump];
    let seed = [
        Seed::from(b"escrow"),
        Seed::from(maker.key()),
        Seed::from(&bump),
    ];
    let seeds = Signer::from(&seed);

    msg!("started transferring from escrow ata to taker ata a...");

    pinocchio_token::instructions::Transfer {
        from: escrow_ata,
        to: taker_ata_a,
        authority: escrow,
        amount: escrow_account.amount_to_give(),
    }
    .invoke_signed(&[seeds.clone()])?;

    msg!("complete transferring from escrow ata  to taker ata a...");

    pinocchio_token::instructions::CloseAccount {
        account: escrow_ata,
        destination: maker,
        authority: escrow,
    }
    .invoke_signed(&[seeds])?;
    msg!("close account finish");

    Ok(())
}
