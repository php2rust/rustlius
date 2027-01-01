//! `CatalogPromotion`.
//!
//! Upstream: sylius/sylius src/Sylius/Component/Promotion/Model/CatalogPromotion.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str = r"Sylius\Component\Promotion\Model\CatalogPromotion";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .implements(&[
            r"Sylius\Component\Promotion\Model\CatalogPromotionInterface",
            r"Sylius\Resource\Model\ToggleableInterface",
            r"Sylius\Resource\Model\TranslatableInterface",
            r"Sylius\Resource\Model\CodeAwareInterface",
            r"Sylius\Resource\Model\ResourceInterface",
        ])
        .uses(resource::model::translatable::translatable)
        .alias("__construct", "private initializeTranslationsCollection")
        .alias("getTranslation", "private doGetTranslation")
        .import(&[
            "DateTimeInterface",
            r"Doctrine\Common\Collections\Collection",
            r"Sylius\Resource\Model\TranslationInterface",
        ])
        .property("protected $id")
        .property("protected ?string $name = null")
        .property("protected ?string $code = null")
        .property("protected ?DateTimeInterface $startDate = null")
        .property("protected ?DateTimeInterface $endDate = null")
        .property("protected int $priority = 0")
        .property("protected bool $exclusive = false")
        .property("protected string $state = 'inactive'")
        .property("protected Collection $scopes")
        .property("protected Collection $actions")
        .property("protected ?bool $enabled = true")
        .method("__construct()", constructor)
        .getter("getId()", "id")
        .getter("getCode(): ?string", "code")
        .setter("setCode(?string $code): void", "code")
        .getter("getName(): ?string", "name")
        .setter("setName(?string $name): void", "name")
        .getter("getStartDate(): ?DateTimeInterface", "startDate")
        .setter(
            "setStartDate(?DateTimeInterface $startDate): void",
            "startDate",
        )
        .getter("getEndDate(): ?DateTimeInterface", "endDate")
        .setter("setEndDate(?DateTimeInterface $endDate): void", "endDate")
        .getter("getPriority(): int", "priority")
        .setter("setPriority(int $priority): void", "priority")
        .getter("isExclusive(): bool", "exclusive")
        .setter("setExclusive(bool $exclusive): void", "exclusive")
        .getter("getState(): ?string", "state")
        .setter("setState(?string $state): void", "state")
        .method("getLabel(): ?string", get_label)
        .method("setLabel(?string $label): void", set_label)
        .method("getDescription(): ?string", get_description)
        .method(
            "setDescription(?string $description): void",
            set_description,
        )
        .method(
            "getTranslation(?string $locale = null): TranslationInterface",
            get_translation,
        )
        .method(
            "protected createTranslation(): CatalogPromotionTranslationInterface",
            create_translation,
        )
        .getter("getScopes(): Collection", "scopes")
        .contains(
            "hasScope(CatalogPromotionScopeInterface $scope): bool",
            "scopes",
        )
        .method(
            "addScope(CatalogPromotionScopeInterface $scope): void",
            add_scope,
        )
        .method(
            "removeScope(CatalogPromotionScopeInterface $scope): void",
            remove_scope,
        )
        .getter("getActions(): Collection", "actions")
        .contains(
            "hasAction(CatalogPromotionActionInterface $action): bool",
            "actions",
        )
        .method(
            "addAction(CatalogPromotionActionInterface $action): void",
            add_action,
        )
        .method(
            "removeAction(CatalogPromotionActionInterface $action): void",
            remove_action,
        )
        .getter("isEnabled(): bool", "enabled")
        .setter("setEnabled(?bool $enabled): void", "enabled")
        .method("enable(): void", enable)
        .method("disable(): void", disable)
        .register();
}

/// `__construct()`.
fn constructor(this: &Value, _: &[Value]) -> Outcome {
    this.call("initializeTranslationsCollection", &[])?;
    this.set("scopes", collection::empty())?;
    this.set("actions", collection::empty())?;
    Ok(Value::Null)
}

/// `getLabel()`.
fn get_label(this: &Value, _: &[Value]) -> Outcome {
    this.call("getTranslation", &[])?.call("getLabel", &[])
}

/// `setLabel()`.
fn set_label(this: &Value, args: &[Value]) -> Outcome {
    let label = &args[0];
    this.call("getTranslation", &[])?
        .call("setLabel", &[label])?;
    Ok(Value::Null)
}

/// `getDescription()`.
fn get_description(this: &Value, _: &[Value]) -> Outcome {
    this.call("getTranslation", &[])?
        .call("getDescription", &[])
}

/// `setDescription()`.
fn set_description(this: &Value, args: &[Value]) -> Outcome {
    let description = &args[0];
    this.call("getTranslation", &[])?
        .call("setDescription", &[description])?;
    Ok(Value::Null)
}

/// `getTranslation()`.
fn get_translation(this: &Value, args: &[Value]) -> Outcome {
    let locale = &args[0];
    let translation = this.call("doGetTranslation", &[locale])?;
    Ok(translation)
}

/// `createTranslation()`.
fn create_translation(_: &Value, _: &[Value]) -> Outcome {
    construct(
        r"Sylius\Component\Promotion\Model\CatalogPromotionTranslation",
        &[],
    )
}

/// `addScope()`.
fn add_scope(this: &Value, args: &[Value]) -> Outcome {
    let scope = &args[0];
    if !this.call("hasScope", &[scope])?.is_truthy() {
        scope.call("setCatalogPromotion", &[this])?;
        this.get("scopes")?.call("add", &[scope])?;
    }
    Ok(Value::Null)
}

/// `removeScope()`.
fn remove_scope(this: &Value, args: &[Value]) -> Outcome {
    let scope = &args[0];
    scope.call("setCatalogPromotion", &[&Value::Null])?;
    this.get("scopes")?.call("removeElement", &[scope])?;
    Ok(Value::Null)
}

/// `addAction()`.
fn add_action(this: &Value, args: &[Value]) -> Outcome {
    let action = &args[0];
    if !this.call("hasAction", &[action])?.is_truthy() {
        action.call("setCatalogPromotion", &[this])?;
        this.get("actions")?.call("add", &[action])?;
    }
    Ok(Value::Null)
}

/// `removeAction()`.
fn remove_action(this: &Value, args: &[Value]) -> Outcome {
    let action = &args[0];
    action.call("setCatalogPromotion", &[&Value::Null])?;
    this.get("actions")?.call("removeElement", &[action])?;
    Ok(Value::Null)
}

/// `enable()`.
fn enable(this: &Value, _: &[Value]) -> Outcome {
    this.call("setEnabled", &[&Value::from(true)])?;
    Ok(Value::Null)
}

/// `disable()`.
fn disable(this: &Value, _: &[Value]) -> Outcome {
    this.call("setEnabled", &[&Value::from(false)])?;
    Ok(Value::Null)
}
