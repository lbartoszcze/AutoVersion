//! The flags after a subcommand, read against the ones it declares.

use std::collections::BTreeMap;

use crate::errors::product::{FLAG_INCOMPLETE, FLAG_UNRECOGNIZED};
use crate::errors::{refuse, Declared, AUTOVERSION};

/// The flags after a subcommand: values by name, switches present or not.
pub struct Flags {
    values: BTreeMap<String, String>,
    switches: Vec<String>,
}

impl Flags {
    pub fn parse(words: &[String], valued: &[&str], switches: &[&str]) -> Result<Self, Declared> {
        let mut flags = Flags {
            values: BTreeMap::new(),
            switches: Vec::new(),
        };
        let mut words = words.iter();
        while let Some(word) = words.next() {
            if valued.contains(&word.as_str()) {
                let value = words.next().ok_or_else(|| {
                    refuse(&AUTOVERSION, &FLAG_INCOMPLETE, format!("{word} needs a value"))
                })?;
                flags.values.insert(word.clone(), value.clone());
            } else if switches.contains(&word.as_str()) {
                flags.switches.push(word.clone());
            } else {
                return Err(refuse(&AUTOVERSION, &FLAG_UNRECOGNIZED, format!("unrecognized argument: {word}")));
            }
        }
        Ok(flags)
    }

    pub fn required(&self, flag: &str) -> Result<&str, Declared> {
        self.values.get(flag).map(String::as_str).ok_or_else(|| {
            refuse(&AUTOVERSION, &FLAG_INCOMPLETE, format!("the following argument is required: {flag}"))
        })
    }

    /// The value given to `flag`, when one was.
    pub fn value(&self, flag: &str) -> Option<&str> {
        self.values.get(flag).map(String::as_str)
    }

    pub fn switch(&self, flag: &str) -> bool {
        self.switches.iter().any(|present| present == flag)
    }
}
