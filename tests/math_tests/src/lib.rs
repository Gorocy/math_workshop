use litesvm::LiteSVM;
use sha2::{Digest, Sha256};
use solana_sdk::{
    account::Account,
    instruction::{AccountMeta, Instruction},
    pubkey::Pubkey,
    signature::Keypair,
    signer::Signer,
    system_program,
    transaction::Transaction,
};

fn program_id() -> Pubkey {
    "546mDLs7epLdiRVjffQyg2LF7rnr8ARmUvYQ5646As9X"
        .parse()
        .unwrap()
}

fn anchor_discriminator(name: &str) -> Vec<u8> {
    let hash = Sha256::digest(format!("global:{}", name).as_bytes());
    hash[..8].to_vec()
}

fn vault_pda() -> (Pubkey, u8) {
    Pubkey::find_program_address(&[b"vault_state"], &program_id())
}

fn build_ix(name: &str, args_bytes: &[u8], accounts: Vec<AccountMeta>) -> Instruction {
    let mut data = anchor_discriminator(name);
    data.extend_from_slice(args_bytes);
    Instruction::new_with_bytes(program_id(), &data, accounts)
}

fn setup() -> (LiteSVM, Pubkey) {
    let mut svm = LiteSVM::new();
    let so_path = format!(
        "{}/../../target/deploy/math_workshop.so",
        env!("CARGO_MANIFEST_DIR")
    );
    let program_bytes = std::fs::read(&so_path).expect("Build the program first: anchor build");
    svm.add_program(program_id(), &program_bytes);

    let (vault, _) = vault_pda();
    (svm, vault)
}

fn init_vault(svm: &mut LiteSVM, authority: &Keypair, vault: &Pubkey, deposit: u64) {
    let ix = build_ix(
        "initialize_vault",
        &deposit.to_le_bytes(),
        vec![
            AccountMeta::new(authority.pubkey(), true),
            AccountMeta::new(*vault, false),
            AccountMeta::new_readonly(system_program::id(), false),
        ],
    );
    let tx = Transaction::new_signed_with_payer(
        &[ix],
        Some(&authority.pubkey()),
        &[authority],
        svm.latest_blockhash(),
    );
    svm.send_transaction(tx).unwrap();
}

// ============================================================
// multiply_reward: user deposits amount, gets amount * 16 back
// ============================================================

#[test]
fn multiply_reward_works_with_small_amount() {
    let (mut svm, vault) = setup();

    let authority = Keypair::new();
    svm.airdrop(&authority.pubkey(), 200_000_000_000).unwrap();
    init_vault(&mut svm, &authority, &vault, 100_000_000_000);

    let user = Keypair::new();
    svm.airdrop(&user.pubkey(), 10_000_000_000).unwrap();

    let amount: u64 = 1_000_000_000; // 1 SOL
    let balance_before = svm.get_balance(&user.pubkey()).unwrap();

    let ix = build_ix(
        "multiply_reward",
        &amount.to_le_bytes(),
        vec![
            AccountMeta::new(user.pubkey(), true),
            AccountMeta::new(vault, false),
            AccountMeta::new_readonly(system_program::id(), false),
        ],
    );
    let tx = Transaction::new_signed_with_payer(
        &[ix],
        Some(&user.pubkey()),
        &[&user],
        svm.latest_blockhash(),
    );
    svm.send_transaction(tx).unwrap();

    let balance_after = svm.get_balance(&user.pubkey()).unwrap();
    let gain = balance_after - balance_before;
    assert!(
        gain > 14_900_000_000,
        "Expected ~15 SOL gain, got {} lamports",
        gain
    );
}

#[test]
fn multiply_reward_handles_large_amount() {
    let (mut svm, vault) = setup();

    let authority = Keypair::new();
    svm.airdrop(&authority.pubkey(), 200_000_000_000).unwrap();
    init_vault(&mut svm, &authority, &vault, 100_000_000_000);

    let user = Keypair::new();
    let large_amount: u64 = u64::MAX / 16 + 1;
    svm.set_account(
        user.pubkey(),
        Account {
            lamports: large_amount.saturating_add(1_000_000_000),
            data: vec![],
            owner: system_program::id(),
            executable: false,
            rent_epoch: 0,
        },
    )
    .unwrap();

    let ix = build_ix(
        "multiply_reward",
        &large_amount.to_le_bytes(),
        vec![
            AccountMeta::new(user.pubkey(), true),
            AccountMeta::new(vault, false),
            AccountMeta::new_readonly(system_program::id(), false),
        ],
    );
    let tx = Transaction::new_signed_with_payer(
        &[ix],
        Some(&user.pubkey()),
        &[&user],
        svm.latest_blockhash(),
    );

    let result = svm.send_transaction(tx);
    assert!(result.is_err(), "Should reject invalid amount");

    let error = result.unwrap_err();
    let error_string = format!("{:?}", error.err);
    assert!(
        error_string.contains("Custom(6000)"),
        "Expected custom error code 6000, got: {}",
        error_string
    );
}

// ============================================================
// square_reward: user deposits amount, gets amount^2 back
// ============================================================

#[test]
fn square_reward_works_with_small_amount() {
    let (mut svm, vault) = setup();

    let authority = Keypair::new();
    svm.airdrop(&authority.pubkey(), 500_000_000_000).unwrap();
    init_vault(&mut svm, &authority, &vault, 400_000_000_000);

    let user = Keypair::new();
    svm.airdrop(&user.pubkey(), 10_000_000_000).unwrap();

    let amount: u64 = 1_000;
    let balance_before = svm.get_balance(&user.pubkey()).unwrap();

    let ix = build_ix(
        "square_reward",
        &amount.to_le_bytes(),
        vec![
            AccountMeta::new(user.pubkey(), true),
            AccountMeta::new(vault, false),
            AccountMeta::new_readonly(system_program::id(), false),
        ],
    );
    let tx = Transaction::new_signed_with_payer(
        &[ix],
        Some(&user.pubkey()),
        &[&user],
        svm.latest_blockhash(),
    );
    svm.send_transaction(tx).unwrap();

    let balance_after = svm.get_balance(&user.pubkey()).unwrap();
    let gain = balance_after - balance_before;
    assert!(
        gain > 990_000,
        "Expected ~999_000 lamports gain, got {}",
        gain
    );
}

#[test]
fn square_reward_handles_large_amount() {
    let (mut svm, vault) = setup();

    let authority = Keypair::new();
    svm.airdrop(&authority.pubkey(), 200_000_000_000).unwrap();
    init_vault(&mut svm, &authority, &vault, 100_000_000_000);

    let user = Keypair::new();
    let large_amount: u64 = 1u64 << 32; // ~4.3 SOL
    svm.airdrop(&user.pubkey(), large_amount + 1_000_000_000)
        .unwrap();

    let ix = build_ix(
        "square_reward",
        &large_amount.to_le_bytes(),
        vec![
            AccountMeta::new(user.pubkey(), true),
            AccountMeta::new(vault, false),
            AccountMeta::new_readonly(system_program::id(), false),
        ],
    );
    let tx = Transaction::new_signed_with_payer(
        &[ix],
        Some(&user.pubkey()),
        &[&user],
        svm.latest_blockhash(),
    );

    let result = svm.send_transaction(tx);
    assert!(result.is_err(), "Should reject invalid amount");

    let error = result.unwrap_err();
    let error_string = format!("{:?}", error.err);
    assert!(
        error_string.contains("Custom(6000)"),
        "Expected custom error code 6000, got: {}",
        error_string
    );
}

// ============================================================
// add_bonus: user deposits amount, gets amount + bonus back
// ============================================================

#[test]
fn add_bonus_works_with_small_values() {
    let (mut svm, vault) = setup();

    let authority = Keypair::new();
    svm.airdrop(&authority.pubkey(), 200_000_000_000).unwrap();
    init_vault(&mut svm, &authority, &vault, 100_000_000_000);

    let user = Keypair::new();
    svm.airdrop(&user.pubkey(), 10_000_000_000).unwrap();

    let amount: u64 = 1_000_000_000;
    let bonus: u64 = 500_000_000;

    let balance_before = svm.get_balance(&user.pubkey()).unwrap();

    let mut args = Vec::new();
    args.extend_from_slice(&amount.to_le_bytes());
    args.extend_from_slice(&bonus.to_le_bytes());
    let ix = build_ix(
        "add_bonus",
        &args,
        vec![
            AccountMeta::new(user.pubkey(), true),
            AccountMeta::new(vault, false),
            AccountMeta::new_readonly(system_program::id(), false),
        ],
    );
    let tx = Transaction::new_signed_with_payer(
        &[ix],
        Some(&user.pubkey()),
        &[&user],
        svm.latest_blockhash(),
    );
    svm.send_transaction(tx).unwrap();

    let balance_after = svm.get_balance(&user.pubkey()).unwrap();
    let gain = balance_after - balance_before;
    assert!(
        gain > 400_000_000,
        "Expected ~500_000_000 lamports gain, got {}",
        gain
    );
}

#[test]
fn add_bonus_handles_large_values() {
    let (mut svm, vault) = setup();

    let authority = Keypair::new();
    svm.airdrop(&authority.pubkey(), 200_000_000_000).unwrap();
    init_vault(&mut svm, &authority, &vault, 100_000_000_000);

    let user = Keypair::new();
    let amount: u64 = 10_000_000_000; // 10 SOL
    let bonus: u64 = u64::MAX - 5_000_000_000; // amount + bonus wraps
    svm.airdrop(&user.pubkey(), 20_000_000_000).unwrap();

    let mut args = Vec::new();
    args.extend_from_slice(&amount.to_le_bytes());
    args.extend_from_slice(&bonus.to_le_bytes());
    let ix = build_ix(
        "add_bonus",
        &args,
        vec![
            AccountMeta::new(user.pubkey(), true),
            AccountMeta::new(vault, false),
            AccountMeta::new_readonly(system_program::id(), false),
        ],
    );
    let tx = Transaction::new_signed_with_payer(
        &[ix],
        Some(&user.pubkey()),
        &[&user],
        svm.latest_blockhash(),
    );

    let result = svm.send_transaction(tx);
    assert!(result.is_err(), "Should reject invalid values");

    let error = result.unwrap_err();
    let error_string = format!("{:?}", error.err);
    assert!(
        error_string.contains("Custom(6000)"),
        "Expected custom error code 6000, got: {}",
        error_string
    );
}
