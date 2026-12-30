use soroban_sdk::{token, Address, Env};

use crate::types::DataKey;

/// Thin abstraction over supported token interactions used by the contract.
/// This keeps token-client usage centralized and makes supported-asset checks explicit.
pub struct AssetTokenClient<'a> {
    client: token::Client<'a>,
    pub address: Address,
}

impl<'a> AssetTokenClient<'a> {
    pub fn new(env: &'a Env, address: &Address) -> Self {
        Self {
            client: token::Client::new(env, address),
            address: address.clone(),
        }
    }

    pub fn transfer(&self, from: &Address, to: &Address, amount: &i128) {
        self.client.transfer(from, to, amount);
    }
}

/// Returns true when an asset has been explicitly marked supported in instance storage.
pub fn is_supported_asset(env: &Env, token: &Address) -> bool {
    env.storage()
        .instance()
        .get::<_, bool>(&DataKey::SupportedAsset(token.clone()))
        .unwrap_or(false)
}

/// Marks/unmarks an asset as supported. Caller authorization/role checks are enforced by the contract.
pub fn set_supported_asset(env: &Env, token: &Address, supported: bool) {
    let key = DataKey::SupportedAsset(token.clone());
    if supported {
        env.storage().instance().set(&key, &true);
    } else {
        env.storage().instance().remove(&key);
    }
}
