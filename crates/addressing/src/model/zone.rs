//! `Zone`.
//!
//! Upstream: sylius/sylius src/Sylius/Component/Addressing/Model/Zone.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str = r"Sylius\Component\Addressing\Model\Zone";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .implements(&[
            r"Sylius\Component\Addressing\Model\ZoneInterface",
            "Stringable",
            r"Sylius\Resource\Model\CodeAwareInterface",
            r"Sylius\Resource\Model\ResourceInterface",
        ])
        .import(&[r"Doctrine\Common\Collections\Collection"])
        .property("protected $id")
        .property("protected $code")
        .property("protected $name")
        .property("protected $type")
        .property("protected $scope = 'all'")
        .property("protected $members")
        .property("protected $priority = 0")
        .method("__construct()", constructor)
        .method("__toString(): string", to_string)
        .method("static getTypes(): array", get_types)
        .getter("getId()", "id")
        .getter("getCode(): ?string", "code")
        .setter("setCode(?string $code): void", "code")
        .getter("getName(): ?string", "name")
        .setter("setName(?string $name): void", "name")
        .getter("getType(): ?string", "type")
        .setter("setType(?string $type): void", "type")
        .getter("getScope(): ?string", "scope")
        .setter("setScope(?string $scope): void", "scope")
        .getter("getMembers(): Collection", "members")
        .not_empty("hasMembers(): bool", "members")
        .method("addMember(ZoneMemberInterface $member): void", add_member)
        .method(
            "removeMember(ZoneMemberInterface $member): void",
            remove_member,
        )
        .contains("hasMember(ZoneMemberInterface $member): bool", "members")
        .getter("getPriority(): int", "priority")
        .setter("setPriority(int $priority): void", "priority")
        .register();
}

/// `__construct()`.
fn constructor(this: &Value, _: &[Value]) -> Outcome {
    this.set("members", collection::empty())?;
    Ok(Value::Null)
}

/// `__toString()`.
fn to_string(this: &Value, _: &[Value]) -> Outcome {
    php::strval(&this.call("getName", &[])?)
}

/// `getTypes()`.
#[expect(clippy::unnecessary_wraps, reason = "the form of a method")]
fn get_types(_: &Value, _: &[Value]) -> Outcome {
    Ok(Value::from(php_array!["country", "province", "zone"]))
}

/// `addMember()`.
fn add_member(this: &Value, args: &[Value]) -> Outcome {
    let member = &args[0];
    if !this.call("hasMember", &[member])?.is_truthy() {
        this.get("members")?.call("add", &[member])?;
        member.call("setBelongsTo", &[this])?;
    }
    Ok(Value::Null)
}

/// `removeMember()`.
fn remove_member(this: &Value, args: &[Value]) -> Outcome {
    let member = &args[0];
    if this.call("hasMember", &[member])?.is_truthy() {
        this.get("members")?.call("removeElement", &[member])?;
        member.call("setBelongsTo", &[&Value::Null])?;
    }
    Ok(Value::Null)
}
