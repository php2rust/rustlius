//! The constants of the classes and the interfaces, for templates and
//! expressions.
//!
//! Upstream: none

use php_class::constants::declare as constants;
use php_class::prelude::Value;

/// Declares the constants.
#[expect(clippy::too_many_lines, reason = "one method of PHP")]
pub fn declare() {
    constants(
        r"Sylius\Bundle\CoreBundle\Attribute\AsCatalogPromotionApplicatorCriteria",
        &[],
        &[(
            "SERVICE_TAG",
            Value::from("sylius.catalog_promotion.applicator_criteria"),
        )],
    );
    constants(
        r"Sylius\Bundle\CoreBundle\Attribute\AsCatalogPromotionPriceCalculator",
        &[],
        &[(
            "SERVICE_TAG",
            Value::from("sylius.catalog_promotion.price_calculator"),
        )],
    );
    constants(
        r"Sylius\Bundle\CoreBundle\Attribute\AsEntityObserver",
        &[],
        &[("SERVICE_TAG", Value::from("sylius.entity_observer"))],
    );
    constants(
        r"Sylius\Bundle\CoreBundle\Attribute\AsOrderItemUnitsTaxesApplicator",
        &[],
        &[(
            "SERVICE_TAG",
            Value::from("sylius.taxation.item_units.applicator"),
        )],
    );
    constants(
        r"Sylius\Bundle\CoreBundle\Attribute\AsOrderItemsTaxesApplicator",
        &[],
        &[(
            "SERVICE_TAG",
            Value::from("sylius.taxation.items.applicator"),
        )],
    );
    constants(
        r"Sylius\Bundle\CoreBundle\Attribute\AsOrdersTotalsProvider",
        &[],
        &[(
            "SERVICE_TAG",
            Value::from("sylius.statistics.orders_totals_provider"),
        )],
    );
    constants(
        r"Sylius\Bundle\CoreBundle\Attribute\AsProductVariantMapProvider",
        &[],
        &[(
            "SERVICE_TAG",
            Value::from("sylius.product_variant_data_map_provider"),
        )],
    );
    constants(
        r"Sylius\Bundle\CoreBundle\Attribute\AsTaxCalculationStrategy",
        &[],
        &[(
            "SERVICE_TAG",
            Value::from("sylius.taxation.calculation_strategy"),
        )],
    );
    constants(
        r"Sylius\Bundle\CoreBundle\Attribute\AsUriBasedSectionResolver",
        &[],
        &[(
            "SERVICE_TAG",
            Value::from("sylius.uri_based_section_resolver"),
        )],
    );
    constants(
        r"Sylius\Bundle\CoreBundle\CatalogPromotion\Calculator\FixedDiscountPriceCalculator",
        &[],
        &[("TYPE", Value::from("fixed_discount"))],
    );
    constants(
        r"Sylius\Bundle\CoreBundle\CatalogPromotion\Calculator\PercentageDiscountPriceCalculator",
        &[],
        &[("TYPE", Value::from("percentage_discount"))],
    );
    constants(
        r"Sylius\Bundle\CoreBundle\CatalogPromotion\Checker\InForProductScopeVariantChecker",
        &[],
        &[("TYPE", Value::from("for_products"))],
    );
    constants(
        r"Sylius\Bundle\CoreBundle\CatalogPromotion\Checker\InForTaxonsScopeVariantChecker",
        &[],
        &[("TYPE", Value::from("for_taxons"))],
    );
    constants(
        r"Sylius\Bundle\CoreBundle\CatalogPromotion\Checker\InForVariantsScopeVariantChecker",
        &[],
        &[("TYPE", Value::from("for_variants"))],
    );
    constants(
        r"Sylius\Bundle\CoreBundle\Fixture\Factory\PaymentMethodExampleFactory",
        &[],
        &[("DEFAULT_LOCALE", Value::from("en_US"))],
    );
    constants(
        r"Sylius\Bundle\CoreBundle\Installer\Requirement\SettingsRequirements",
        &[],
        &[("RECOMMENDED_PHP_VERSION", Value::from("7.0"))],
    );
    constants(
        r"Sylius\Bundle\CoreBundle\Mailer\Emails",
        &[],
        &[
            ("CONTACT_REQUEST", Value::from("contact_request")),
            ("ORDER_CONFIRMATION", Value::from("order_confirmation")),
            (
                "ORDER_CONFIRMATION_RESENT",
                Value::from("order_confirmation_resent"),
            ),
            (
                "SHIPMENT_CONFIRMATION",
                Value::from("shipment_confirmation"),
            ),
            (
                "SHIPMENT_CONFIRMATION_RESENT",
                Value::from("shipment_confirmation_resent"),
            ),
            ("USER_REGISTRATION", Value::from("user_registration")),
            ("PASSWORD_RESET", Value::from("password_reset")),
            ("ADMIN_PASSWORD_RESET", Value::from("admin_password_reset")),
            (
                "ACCOUNT_VERIFICATION_TOKEN",
                Value::from("account_verification_token"),
            ),
            ("ACCOUNT_VERIFICATION", Value::from("account_verification")),
        ],
    );
    constants(
        r"Sylius\Bundle\CoreBundle\PriceHistory\Event\OldChannelPricingLogEntriesEvents",
        &[],
        &[
            (
                "PRE_REMOVE",
                Value::from("sylius.old_channel_pricing_log_entries.pre_remove"),
            ),
            (
                "POST_REMOVE",
                Value::from("sylius.old_channel_pricing_log_entries.post_remove"),
            ),
        ],
    );
    constants(
        r"Sylius\Bundle\CoreBundle\Security\ImpersonationVoter",
        &[],
        &[(
            "IS_IMPERSONATOR_SYLIUS",
            Value::from("IS_IMPERSONATOR_SYLIUS"),
        )],
    );
    constants(
        r"Sylius\Bundle\CoreBundle\SyliusCoreBundle",
        &[],
        &[
            ("VERSION", Value::from("2.3.6")),
            ("VERSION_ID", Value::from("20306")),
            ("MAJOR_VERSION", Value::from("2")),
            ("MINOR_VERSION", Value::from("3")),
            ("RELEASE_VERSION", Value::from("6")),
            ("EXTRA_VERSION", Value::from("")),
        ],
    );
}
