pub fn validate_username(username: &str) -> Result<(), String> {
    let valid = username
        .chars()
        .all(|c| c.is_ascii_alphanumeric() || c == '_');
    if username.len() < 3 {
        return Err("username is too short,it must be longer than 3 characters".to_string());
    }
    if username.len() > 30 {
        return Err("username is too long , it must be shorter than 30 characters".to_string());
    }
    if !valid {
        return Err("Username can only contain letters , numbers and underscores".to_string());
    }

    Ok(())
}

pub fn validate_email(email: &str) -> Result<(), String> {
    if email.len() > 254 {
        return Err("email is too long".to_string());
    }
    if email.chars().any(|c| c.is_whitespace()) {
        return Err("Email can't have spaces".to_string());
    }
    if email.is_empty() {
        return Err("Email cannot be empty".to_string());
    }
    let parts: Vec<&str> = email.split('@').collect();
    if parts.len() != 2 {
        return Err("Invalid email format".to_string());
    }
    let local = parts[0];
    let domain = parts[1];
    if local == "" {
        return Err("Invalid Email".to_string());
    }

    if local.len() > 64 {
        return Err("Email too short".to_string());
    }
    if local.starts_with('.') || local.ends_with('.') || local.contains("..") {
        return Err("Email Invalid".to_string());
    }
    let valid_local = local
        .chars()
        .all(|c| c.is_ascii_alphanumeric() || c == '.' || c == '-' || c == '_' || c == '+');
    if !valid_local {
        return Err("Invalid characters in email".to_string());
    }
    if domain == "" {
        return Err("Invalid Email".to_string());
    }
    if !domain.contains('.') {
        return Err("Invalid Email".to_string());
    }
    for label in domain.split('.') {
        if label.is_empty() {
            return Err("Email domain contains an empty label".to_string());
        }

        if label.len() > 63 {
            return Err("Email domain label is too long".to_string());
        }

        if label.starts_with('-') || label.ends_with('-') {
            return Err("Invalid hyphen placement in domain".to_string());
        }

        let valid_label = label.chars().all(|c| c.is_ascii_alphanumeric() || c == '-');

        if !valid_label {
            return Err("Invalid characters in email domain".to_string());
        }
    }
    Ok(())
}

pub fn validate_password(password: &str) -> Result<(), String> {
    if password.chars().count() < 15 {
        return Err("Password is too short".to_string());
    }
    if password.chars().count() > 128 {
        return Err("Password is too long".to_string());
    }
    Ok(())
}

pub fn validate_fullname(full_name: &str) -> Result<(), String> {
    if full_name.trim().is_empty() {
        return Err("Full name can't be Empty".to_string());
    }
    if full_name.chars().count() > 100 {
        return Err("Full name can't be that long".to_string());
    }
    let valid = full_name
        .chars()
        .all(|c| c.is_alphabetic() || c == ' ' || c == '.' || c == '\'' || c == ',' || c == '-');
    if !valid {
        return Err("Full name contains invalid characters".to_string());
    }
    Ok(())
}

pub fn validate_login_password(password: &str) -> Result<(), String> {
    if password.is_empty() {
        return Err("Password cannot be empty".to_string());
    }
    if password.chars().count() > 128 {
        return Err("Password can't be that too long".to_string());
    }
    Ok(())
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn valid_username() {
        assert!(validate_fullname("rust_dev1").is_err());
    }
}
