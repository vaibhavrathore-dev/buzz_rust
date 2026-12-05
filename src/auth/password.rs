use argon2::{
    Argon2, PasswordHash, PasswordHasher,
    password_hash::{PasswordVerifier, SaltString, rand_core::OsRng},
};

pub fn hash_password(password: &str) -> Result<String, argon2::password_hash::Error> {
    let salt = SaltString::generate(&mut OsRng);
    let hash = Argon2::default()
        .hash_password(password.as_bytes(), &salt)?
        .to_string();
    Ok(hash)
}

pub fn compare_password(
    password: &str,
    stored_hash: &str,
) -> Result<bool, argon2::password_hash::Error> {
    let parsed_hash = PasswordHash::new(stored_hash)?;
    match Argon2::default().verify_password(password.as_bytes(), &parsed_hash) {
        Ok(()) => Ok(true),
        Err(argon2::password_hash::Error::Password) => Ok(false),
        Err(error) => Err(error),
    }
}
#[cfg(test)]
mod tests {

    use super::*;
    #[test]
    fn password_hashing_works() {
        let password = "TanveerLovesVaibhav";
        let hash = hash_password(password).unwrap();

        assert_ne!(password, hash);
        assert!(hash.starts_with("$argon2id$"));
    }
    #[test]
    fn sam() {
        let password = "BuzzGonnaBeKIller";
        let stored_hash = hash_password(password).unwrap();
        let result = compare_password(password, &stored_hash).await.unwrap();
        assert!(result);
    }
}
