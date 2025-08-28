use risc0_zkvm::guest::env;

fn main() {
    // Read private inputs from the host
    let a: u64 = env::read();
    let b: u64 = env::read();

    // Do your computation
    let product = a.checked_mul(b).expect("overflow");

    // Commit public output (goes into the receipt’s journal)
    env::commit(&product);
}
