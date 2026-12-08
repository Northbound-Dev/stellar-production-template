use soroban_sdk::{testutils::Address as _, Address, Env, String};

use crate::{StellarContract, StellarContractClient};

#[test]
fn constructor_sets_admin() {
    let env = Env::default();
    let admin = Address::generate(&env);
    let contract_id = env.register(StellarContract, (admin.clone(),));
    let client = StellarContractClient::new(&env, &contract_id);

    assert_eq!(client.admin(), admin);
}

#[test]
fn test_hello() {
    let env = Env::default();
    let contract_id = env.register(StellarContract, (Address::generate(&env),));
    let client = StellarContractClient::new(&env, &contract_id);
    let to = String::from_str(&env, "World");

    let message = client.hello(&to);
    assert_eq!(message, String::from_str(&env, "Hello, World!"));
}
