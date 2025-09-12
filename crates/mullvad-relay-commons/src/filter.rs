use std::str::FromStr;

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Filtered<T> {
    Blacklist(T),
    Whitelist(T),
}
pub trait Filter<T> {
    fn whitelisted(&self) -> &[T];
    fn blacklisted(&self) -> &[T];
}
impl<T, V> Filtered<T>
where
    T: IntoIterator<Item = V> + Default,
    V: Clone,
{
}

impl Filtered<()> {
    pub fn parse<Col, Str, Val>(
        value: impl Filter<Str>,
    ) -> Result<Filtered<Col>, ParseFilter<Val::Err>>
    where
        Str: AsRef<str>,
        Val: Clone + FromStr,
        Col: FromIterator<Val> + Default,
    {
        let whitelisted = value.whitelisted();
        let blacklisted = value.blacklisted();

        match (whitelisted.is_empty(), blacklisted.is_empty()) {
            (true, true) => Err(ParseFilter::Ambiguous(InvalidFilter)),
            (true, false) => {
                let mut output = Vec::new();
                for v in value.blacklisted() {
                    output
                        .push(Val::from_str(v.as_ref()).map_err(|err| ParseFilter::Parsing(err))?);
                }
                let buffer = FromIterator::from_iter(output);
                Ok(Filtered::Blacklist(buffer))
            }
            (false, true) => {
                let mut output = Vec::new();
                for v in value.whitelisted() {
                    output
                        .push(Val::from_str(v.as_ref()).map_err(|err| ParseFilter::Parsing(err))?);
                }
                let buffer = FromIterator::from_iter(output);
                Ok(Filtered::Whitelist(buffer))
            }
            (false, false) => Ok(Filtered::Blacklist(Col::default())),
        }
    }
    pub fn new<Col, Val, FVal>(value: impl Filter<FVal>) -> Result<Filtered<Col>, InvalidFilter>
    where
        Val: From<FVal> + Clone,
        Col: FromIterator<Val> + Default,
        FVal: Clone,
    {
        let whitelisted = value.whitelisted();
        let blacklisted = value.blacklisted();
        match (whitelisted.is_empty(), blacklisted.is_empty()) {
            (true, true) => Err(InvalidFilter),
            (true, false) => Ok(Filtered::Blacklist(FromIterator::from_iter(
                blacklisted.into_iter().map(|val| Val::from(val.clone())),
            ))),
            (false, true) => Ok(Filtered::Whitelist(FromIterator::from_iter(
                whitelisted.into_iter().map(|val| Val::from(val.clone())),
            ))),
            (false, false) => Ok(Filtered::Blacklist(Col::default())),
        }
    }
}

#[derive(Debug, thiserror::Error)]
#[error("filter is invalid")]
pub struct InvalidFilter;
#[derive(Debug, thiserror::Error)]
pub enum ParseFilter<T> {
    #[error(transparent)]
    Ambiguous(#[from] InvalidFilter),
    #[error("unable to parse: {0}")]
    Parsing(T),
}
