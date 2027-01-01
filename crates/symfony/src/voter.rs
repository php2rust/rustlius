//! `Voter`, which the voters of the shop extend.
//!
//! Upstream: symfony/security-core Authorization/Voter/Voter.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str = r"Symfony\Component\Security\Core\Authorization\Voter\Voter";

/// `VoterInterface::ACCESS_GRANTED`.
const GRANTED: i64 = 1;
/// `VoterInterface::ACCESS_ABSTAIN`.
const ABSTAIN: i64 = 0;
/// `VoterInterface::ACCESS_DENIED`.
const DENIED: i64 = -1;

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .implements(&[
            r"Symfony\Component\Security\Core\Authorization\Voter\VoterInterface",
            r"Symfony\Component\Security\Core\Authorization\Voter\CacheableVoterInterface",
        ])
        .method(
            "vote(mixed $token, mixed $subject, array $attributes, mixed $vote = null): int",
            vote,
        )
        .method("supportsAttribute(string $attribute): bool", |_, _| {
            Ok(true.into())
        })
        .method("supportsType(string $subjectType): bool", |_, _| {
            Ok(true.into())
        })
        .register();
}

/// `vote()`. An attribute that is not a text is not supported: PHP skips
/// the `TypeError` of `supports()`.
fn vote(this: &Value, args: &[Value]) -> Outcome {
    let [token, subject, attributes, vote, ..] = args else {
        return Ok(ABSTAIN.into());
    };
    let note = |result: i64| match vote {
        Value::Null => Ok(()),
        vote => vote.set("result", Value::from(result)),
    };
    let mut result = ABSTAIN;
    for attribute in php::values(attributes)? {
        if attribute.to_php_string_or_stringable().is_none()
            || !this.call("supports", &[&attribute, subject])?.is_truthy()
        {
            continue;
        }
        // As soon as one attribute is supported, the default is to deny.
        result = DENIED;
        note(result)?;
        let granted = this.call("voteOnAttribute", &[&attribute, subject, token, vote])?;
        if granted.is_truthy() {
            note(GRANTED)?;
            return Ok(GRANTED.into());
        }
    }
    note(result)?;
    Ok(result.into())
}
