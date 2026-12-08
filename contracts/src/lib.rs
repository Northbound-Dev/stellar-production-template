#![no_std]

use soroban_sdk::{contract, contractimpl, symbol_short, Address, Bytes, Env, String, Symbol};

const ADMIN: Symbol = symbol_short!("ADMIN");

#[contract]
pub struct StellarContract;

#[contractimpl]
impl StellarContract {
    pub fn __constructor(env: Env, admin: Address) {
        env.storage().instance().set(&ADMIN, &admin);
    }

    pub fn admin(env: Env) -> Address {
        env.storage().instance().get(&ADMIN).unwrap()
    }

    pub fn hello(env: Env, to: String) -> String {
        let mut message = Bytes::from_slice(&env, b"Hello, ");
        message.append(&to.to_bytes());
        message.push_back(b'!');
        message.to_string()
    }
}

#[cfg(test)]
mod test;
