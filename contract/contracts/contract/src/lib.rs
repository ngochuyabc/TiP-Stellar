#![no_std]

use soroban_sdk::{contract, contractimpl, contracttype, Env, Address};

// ✅ BẮT BUỘC phải có macro này
#[contract]
pub struct TipBoxContract;

// Optional: struct lưu data
#[contracttype]
#[derive(Clone)]
pub struct Tip {
    pub from: Address,
    pub to: Address,
    pub amount: i128,
}

#[contractimpl]
impl TipBoxContract {

    // gửi tip
    pub fn send_tip(env: Env, from: Address, to: Address, amount: i128) {
        from.require_auth();

        // lưu đơn giản vào storage
        let tip = Tip { from: from.clone(), to: to.clone(), amount };
        env.storage().instance().set(&to, &tip);
    }

    // xem tip
    pub fn get_tip(env: Env, user: Address) -> Option<Tip> {
        env.storage().instance().get(&user)
    }
}