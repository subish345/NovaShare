//! Account and device identity value types.
//!
//! Identifiers are opaque, non-secret values. Their wire encoding, creation
//! policy, key handling, and pairing protocol remain separate design decisions.

use std::error::Error;
use std::fmt;

/// A stable identifier for a NOVA account.
///
/// The value is intentionally opaque here. Authentication providers and device
/// authorization must not treat an account identifier as proof of device trust.
#[derive(Clone, Debug, Eq, Hash, PartialEq)]
pub struct AccountId(Box<str>);

impl AccountId {
    /// Creates an account identifier from a non-empty value.
    pub fn new(value: impl AsRef<str>) -> Result<Self, IdentityIdError> {
        let value = value.as_ref();
        if value.is_empty() {
            return Err(IdentityIdError::Empty);
        }
        Ok(Self(value.into()))
    }

    /// Returns the identifier as its original string value.
    #[must_use]
    pub fn as_str(&self) -> &str {
        &self.0
    }
}

impl AsRef<str> for AccountId {
    fn as_ref(&self) -> &str {
        self.as_str()
    }
}

/// A stable identifier for one NOVA installation.
///
/// A device identifier does not carry or establish trust. Pairing and device
/// authorization require the reviewed protocol and cryptographic identity.
#[derive(Clone, Debug, Eq, Hash, PartialEq)]
pub struct DeviceId(Box<str>);

impl DeviceId {
    /// Creates a device identifier from a non-empty value.
    pub fn new(value: impl AsRef<str>) -> Result<Self, IdentityIdError> {
        let value = value.as_ref();
        if value.is_empty() {
            return Err(IdentityIdError::Empty);
        }
        Ok(Self(value.into()))
    }

    /// Returns the identifier as its original string value.
    #[must_use]
    pub fn as_str(&self) -> &str {
        &self.0
    }
}

impl AsRef<str> for DeviceId {
    fn as_ref(&self) -> &str {
        self.as_str()
    }
}

/// Error returned when an identifier cannot be constructed.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum IdentityIdError {
    /// Identifiers must contain at least one character.
    Empty,
}

impl fmt::Display for IdentityIdError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Empty => formatter.write_str("identity identifier must not be empty"),
        }
    }
}

impl Error for IdentityIdError {}
