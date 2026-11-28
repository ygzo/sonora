//! Logical ports of wrapper/lite/auth.cpp's presentation callbacks.
//! These build responses for an authentication engine; they do not implement
//! AuthenticateFlow, serialize an Apple login request or create a session.
use super::Error;
use std::fmt;

/// Index of the button selected by wrapper's dialog callback. Sign In is
/// case-sensitive and selects only "Use Existing Apple ID". Other dialogs
/// select the first Cancel/OK in list order, or the first available button.
pub fn authentication_dialog_button(title: &str, buttons: &[&str]) -> Option<usize> {
    if title == "Sign In" {
        buttons
            .iter()
            .position(|button| *button == "Use Existing Apple ID")
    } else {
        buttons
            .iter()
            .position(|button| {
                button.eq_ignore_ascii_case("Cancel") || button.eq_ignore_ascii_case("OK")
            })
            .or_else(|| (!buttons.is_empty()).then_some(0))
    }
}

/// Authentication response discriminator checked by wrapper's login() after
/// AuthenticateFlow returns. None represents a missing response. A true result
/// classifies an existing engine response, not proof of an authenticated session.
pub fn authentication_response_succeeded(response_type: Option<i32>) -> bool {
    response_type == Some(6)
}

/// An explicitly supplied six-digit HSA2 code. No terminal/file polling.
pub struct VerificationCode(String);
impl VerificationCode {
    pub fn new(code: &str) -> Result<Self, Error> {
        if code.len() != 6 || !code.bytes().all(|b| b.is_ascii_digit()) {
            return Err(Error::InvalidInput("six-digit verification code"));
        }
        Ok(Self(code.into()))
    }
}
impl fmt::Debug for VerificationCode {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("VerificationCode([redacted])")
    }
}

/// Original credentials remain unchanged when answering repeat challenges.
/// Secrets are ordinary owned Rust strings, not guaranteed zeroized memory.
/// Debug redacts both fields; this type deliberately does not implement Clone.
pub struct LoginCredentials {
    username: String,
    password: String,
}
impl fmt::Debug for LoginCredentials {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("LoginCredentials([redacted])")
    }
}
impl LoginCredentials {
    pub fn new(username: &str, password: &str) -> Result<Self, Error> {
        if username.trim().is_empty() || username.chars().any(char::is_control) {
            return Err(Error::InvalidInput("username"));
        }
        // Preserve password whitespace and Unicode; C-string embedded NULs
        // are invalid rather than silently truncating the native response.
        if password.is_empty() || password.contains('\0') {
            return Err(Error::InvalidInput("password"));
        }
        Ok(Self {
            username: username.into(),
            password: password.into(),
        })
    }

    /// Reproduce CredentialsResponse's username/password and response type 2.
    /// The engine's requiresHSA2VerificationCode flag determines whether a
    /// code is needed. Missing code returns an error, never the base password.
    /// A code on a non-HSA2 challenge is rejected to catch mismatched callbacks.
    pub fn answer(
        &self,
        requires_hsa2: bool,
        code: Option<&VerificationCode>,
    ) -> Result<CredentialSubmission, Error> {
        let mut password = self.password.clone();
        match (requires_hsa2, code) {
            (true, Some(code)) => password.push_str(&code.0),
            (true, None) => return Err(Error::MissingField("verification code")),
            (false, Some(_)) => return Err(Error::InvalidInput("unexpected verification code")),
            (false, None) => (),
        }
        Ok(CredentialSubmission {
            username: self.username.clone(),
            password,
        })
    }
}

/// Logical presentation response, not an HTTP body. Values are exposed only
/// through explicit accessors for an engine adapter; no network or disk I/O.
pub struct CredentialSubmission {
    username: String,
    password: String,
}
impl CredentialSubmission {
    pub fn username(&self) -> &str {
        &self.username
    }
    pub fn password(&self) -> &str {
        &self.password
    }
    pub fn response_type(&self) -> i32 {
        2
    }
}
impl fmt::Debug for CredentialSubmission {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("CredentialSubmission([redacted])")
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn signin_selects_existing_account_only_and_preserves_case_rules() {
        assert_eq!(
            authentication_dialog_button(
                "Sign In",
                &["New Account", "Use Existing Apple ID", "Cancel"]
            ),
            Some(1)
        );
        assert_eq!(
            authentication_dialog_button("Sign In", &["use existing apple id", "Cancel"]),
            None
        );
        assert_eq!(authentication_dialog_button("Sign In", &[]), None);
        assert_eq!(
            authentication_dialog_button(
                "sign in",
                &["New Account", "Use Existing Apple ID", "Cancel"]
            ),
            Some(2)
        );
    }
    #[test]
    fn unhandled_dialogs_use_first_matching_button_then_fallback() {
        assert_eq!(
            authentication_dialog_button("Other", &["Help", "oK", "Cancel"]),
            Some(1)
        );
        assert_eq!(
            authentication_dialog_button("Other", &["cAnCeL", "OK"]),
            Some(0)
        );
        assert_eq!(
            authentication_dialog_button("Other", &["Continue", "Help"]),
            Some(0)
        );
        assert_eq!(authentication_dialog_button("Other", &[]), None);
    }
    #[test]
    fn result_discriminator_matches_wrapper_and_handles_missing_response() {
        assert!(!authentication_response_succeeded(None));
        for value in -1..10 {
            assert_eq!(authentication_response_succeeded(Some(value)), value == 6);
        }
    }
    #[test]
    fn plain_challenge_returns_original_credentials_and_response_type() {
        let credentials = LoginCredentials::new("synthetic@example.test", " secret 夜 ").unwrap();
        let response = credentials.answer(false, None).unwrap();
        assert_eq!(response.username(), "synthetic@example.test");
        assert_eq!(response.password(), " secret 夜 ");
        assert_eq!(response.response_type(), 2);
    }
    #[test]
    fn hsa2_requires_code_and_retries_do_not_mutate_base_password() {
        let credentials = LoginCredentials::new("synthetic@example.test", "original").unwrap();
        assert!(matches!(
            credentials.answer(true, None),
            Err(Error::MissingField("verification code"))
        ));
        for code in ["012345", "987654", "012345"] {
            let verification = VerificationCode::new(code).unwrap();
            let response = credentials.answer(true, Some(&verification)).unwrap();
            assert_eq!(response.password(), format!("original{code}"));
        }
        assert_eq!(
            credentials.answer(false, None).unwrap().password(),
            "original"
        );
        assert!(credentials
            .answer(false, Some(&VerificationCode::new("123456").unwrap()))
            .is_err());
    }
    #[test]
    fn long_unicode_passwords_survive_without_wrapper_fixed_buffer_truncation() {
        let password = "夜 ".repeat(100);
        let credentials = LoginCredentials::new("user", &password).unwrap();
        let code = VerificationCode::new("000001").unwrap();
        assert_eq!(
            credentials.answer(true, Some(&code)).unwrap().password(),
            format!("{password}000001")
        );
    }
    #[test]
    fn invalid_codes_and_credentials_are_rejected_without_secret_errors() {
        for code in [
            "",
            "12345",
            "1234567",
            "１２３４５６",
            "12345x",
            " 123456",
            "123456\n",
        ] {
            assert!(matches!(
                VerificationCode::new(code),
                Err(Error::InvalidInput("six-digit verification code"))
            ));
        }
        for (user, pass) in [
            ("", "pass"),
            (" ", "pass"),
            ("a\0b", "pass"),
            ("user", ""),
            ("user", "p\0ass"),
        ] {
            assert!(LoginCredentials::new(user, pass).is_err());
        }
    }
    #[test]
    fn all_debug_output_redacts_credentials_and_codes() {
        let credentials = LoginCredentials::new("private-user", "private-password").unwrap();
        let code = VerificationCode::new("123456").unwrap();
        let submission = credentials.answer(true, Some(&code)).unwrap();
        let output = format!("{credentials:?} {code:?} {submission:?}");
        for secret in ["private-user", "private-password", "123456"] {
            assert!(!output.contains(secret));
        }
    }
}
