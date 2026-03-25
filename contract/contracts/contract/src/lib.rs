#![no_std]

use soroban_sdk::{
    contract, contractimpl, contracttype, contractevent,
    Env, Address, Symbol, Vec
};

// =======================
// CONTRACT
// =======================

#[contract]
pub struct AttendanceContract;

// =======================
// DATA STRUCTURES
// =======================

#[contracttype]
#[derive(Clone)]
pub struct Session {
    pub id: u32,
    pub name: Symbol,
    pub timestamp: u64,
}

#[contracttype]
#[derive(Clone)]
pub struct Record {
    pub user: Address,
    pub session_id: u32,
    pub timestamp: u64,
}

// =======================
// STORAGE KEYS
// =======================

#[contracttype]
pub enum DataKey {
    Admin,
    Session(u32),
    SessionCount,
    Attendance(Address),
}

// =======================
// EVENT
// =======================

#[contractevent]
pub struct AttendanceEvent {
    pub user: Address,
    pub session_id: u32,
}

// =======================
// IMPLEMENTATION
// =======================

#[contractimpl]
impl AttendanceContract {

    // =======================
    // INIT ADMIN
    // =======================
    pub fn init(env: Env, admin: Address) {
        if env.storage().instance().has(&DataKey::Admin) {
            panic!("Already initialized");
        }
        env.storage().instance().set(&DataKey::Admin, &admin);
    }

    // =======================
    // CREATE SESSION
    // =======================
    pub fn create_session(env: Env, name: Symbol) -> u32 {
        let admin: Address = env.storage().instance().get(&DataKey::Admin).unwrap();
        admin.require_auth();

        let count: u32 = env.storage()
            .instance()
            .get(&DataKey::SessionCount)
            .unwrap_or(0);

        let new_id = count + 1;

        let session = Session {
            id: new_id,
            name,
            timestamp: env.ledger().timestamp(),
        };

        env.storage().instance().set(&DataKey::Session(new_id), &session);
        env.storage().instance().set(&DataKey::SessionCount, &new_id);

        new_id
    }

    // =======================
    // CHECK IN
    // =======================
    pub fn check_in(env: Env, user: Address, session_id: u32) {
        user.require_auth();

        // kiểm tra session tồn tại
        if !env.storage().instance().has(&DataKey::Session(session_id)) {
            panic!("Session not found");
        }

        let key = DataKey::Attendance(user.clone());

        let mut records: Vec<Record> = env
            .storage()
            .instance()
            .get(&key)
            .unwrap_or(Vec::new(&env));

        // chống check-in 2 lần
        for r in records.iter() {
            if r.session_id == session_id {
                panic!("Already checked in");
            }
        }

        let record = Record {
            user: user.clone(),
            session_id,
            timestamp: env.ledger().timestamp(),
        };

        records.push_back(record);
        env.storage().instance().set(&key, &records);

        // emit event (chuẩn mới)
        AttendanceEvent {
            user,
            session_id,
        }.publish(&env);
    }

    // =======================
    // GET USER RECORDS
    // =======================
    pub fn get_records(env: Env, user: Address) -> Vec<Record> {
        let key = DataKey::Attendance(user);
        env.storage()
            .instance()
            .get(&key)
            .unwrap_or(Vec::new(&env))
    }

    // =======================
    // COUNT ATTENDANCE
    // =======================
    pub fn get_count(env: Env, user: Address) -> u32 {
        let records = Self::get_records(env, user);
        records.len()
    }

    // =======================
    // GET SESSION INFO
    // =======================
    pub fn get_session(env: Env, session_id: u32) -> Option<Session> {
        env.storage().instance().get(&DataKey::Session(session_id))
    }

    // =======================
    // CHECK IF ATTENDED
    // =======================
    pub fn has_attended(env: Env, user: Address, session_id: u32) -> bool {
        let records = Self::get_records(env, user);

        for r in records.iter() {
            if r.session_id == session_id {
                return true;
            }
        }

        false
    }

    // =======================
    // CLEAR RECORDS (ADMIN)
    // =======================
    pub fn clear_user(env: Env, user: Address) {
        let admin: Address = env.storage().instance().get(&DataKey::Admin).unwrap();
        admin.require_auth();

        let key = DataKey::Attendance(user);
        env.storage().instance().remove(&key);
    }

    // =======================
    // TOTAL SESSIONS
    // =======================
    pub fn total_sessions(env: Env) -> u32 {
        env.storage()
            .instance()
            .get(&DataKey::SessionCount)
            .unwrap_or(0)
    }
}