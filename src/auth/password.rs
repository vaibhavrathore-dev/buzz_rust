use argon2::{
    Argon2, PasswordHasher,
    password_hash::{Salt, SaltString, rand_core::OsRng},
};

pub fn hash_password(password: &str) -> Result<String, argon2::password_hash::Error> {
    let salt = SaltString::generate(&mut OsRng);
    let hash = Argon2::default()
        .hash_password(password.as_bytes(), &salt)?
        .to_string();
    Ok(hash)
}

#[cfg(test)]
mod tests {
    use crate::auth::password;

    use super::*;
    #[test]
    fn password_hashing_works() {
        let password = "TanveerLovesVaibhav";
        let hash = hash_password(password).unwrap();

        assert_ne!(password, hash);
        assert!(hash.starts_with("$argon2id$"));
    }
    #[test]
    fn same_hashing() {
        let password = "BuzzGonnaBeKIller";
        let hash1 = hash_password(password).unwrap();
        let hash2 = hash_password(password).unwrap();
        assert_ne!(hash1, hash2);
    }
}
