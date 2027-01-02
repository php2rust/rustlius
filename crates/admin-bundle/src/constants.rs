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
        r"Sylius\Bundle\AdminBundle\Form\Type\AddButtonType",
        &[],
        &[("OPTION_TYPES", Value::from("types"))],
    );
    constants(
        r"Sylius\Bundle\AdminBundle\Form\Type\TranslatableAutocompleteType",
        &[],
        &[
            ("ENTITY_ALIAS", Value::from("entity")),
            ("TRANSLATION_ALIAS", Value::from("translation")),
        ],
    );
    constants(
        r"Sylius\Bundle\AdminBundle\Grid\AdminUserGridInterface",
        &[],
        &[("NAME", Value::from("sylius_admin_admin_user"))],
    );
    constants(
        r"Sylius\Bundle\AdminBundle\Grid\CatalogPromotionGridInterface",
        &[],
        &[("NAME", Value::from("sylius_admin_catalog_promotion"))],
    );
    constants(
        r"Sylius\Bundle\AdminBundle\Grid\ChannelGridInterface",
        &[],
        &[("NAME", Value::from("sylius_admin_channel"))],
    );
    constants(
        r"Sylius\Bundle\AdminBundle\Grid\ChannelPricingLogEntryGridInterface",
        &[],
        &[(
            "NAME",
            Value::from("sylius_admin_channel_pricing_log_entry"),
        )],
    );
    constants(
        r"Sylius\Bundle\AdminBundle\Grid\CountryGridInterface",
        &[],
        &[("NAME", Value::from("sylius_admin_country"))],
    );
    constants(
        r"Sylius\Bundle\AdminBundle\Grid\CurrencyGridInterface",
        &[],
        &[("NAME", Value::from("sylius_admin_currency"))],
    );
    constants(
        r"Sylius\Bundle\AdminBundle\Grid\CustomerGridInterface",
        &[],
        &[("NAME", Value::from("sylius_admin_customer"))],
    );
    constants(
        r"Sylius\Bundle\AdminBundle\Grid\CustomerGroupGridInterface",
        &[],
        &[("NAME", Value::from("sylius_admin_customer_group"))],
    );
    constants(
        r"Sylius\Bundle\AdminBundle\Grid\CustomerOrderGridInterface",
        &[],
        &[("NAME", Value::from("sylius_admin_customer_order"))],
    );
    constants(
        r"Sylius\Bundle\AdminBundle\Grid\ExchangeRateGridInterface",
        &[],
        &[("NAME", Value::from("sylius_admin_exchange_rate"))],
    );
    constants(
        r"Sylius\Bundle\AdminBundle\Grid\InventoryGridInterface",
        &[],
        &[("NAME", Value::from("sylius_admin_inventory"))],
    );
    constants(
        r"Sylius\Bundle\AdminBundle\Grid\LocaleGridInterface",
        &[],
        &[("NAME", Value::from("sylius_admin_locale"))],
    );
    constants(
        r"Sylius\Bundle\AdminBundle\Grid\OrderGridInterface",
        &[],
        &[("NAME", Value::from("sylius_admin_order"))],
    );
    constants(
        r"Sylius\Bundle\AdminBundle\Grid\PaymentGridInterface",
        &[],
        &[("NAME", Value::from("sylius_admin_payment"))],
    );
    constants(
        r"Sylius\Bundle\AdminBundle\Grid\PaymentMethodGridInterface",
        &[],
        &[("NAME", Value::from("sylius_admin_payment_method"))],
    );
    constants(
        r"Sylius\Bundle\AdminBundle\Grid\PaymentRequestGridInterface",
        &[],
        &[("NAME", Value::from("sylius_admin_payment_request"))],
    );
    constants(
        r"Sylius\Bundle\AdminBundle\Grid\ProductAssociationTypeGridInterface",
        &[],
        &[("NAME", Value::from("sylius_admin_product_association_type"))],
    );
    constants(
        r"Sylius\Bundle\AdminBundle\Grid\ProductAttributeGridInterface",
        &[],
        &[("NAME", Value::from("sylius_admin_product_attribute"))],
    );
    constants(
        r"Sylius\Bundle\AdminBundle\Grid\ProductGridInterface",
        &[],
        &[("NAME", Value::from("sylius_admin_product"))],
    );
    constants(
        r"Sylius\Bundle\AdminBundle\Grid\ProductOptionGridInterface",
        &[],
        &[("NAME", Value::from("sylius_admin_product_option"))],
    );
    constants(
        r"Sylius\Bundle\AdminBundle\Grid\ProductReviewGridInterface",
        &[],
        &[("NAME", Value::from("sylius_admin_product_review"))],
    );
    constants(
        r"Sylius\Bundle\AdminBundle\Grid\ProductTaxonGridInterface",
        &[],
        &[("NAME", Value::from("sylius_admin_product_taxon"))],
    );
    constants(
        r"Sylius\Bundle\AdminBundle\Grid\ProductVariantGridInterface",
        &[],
        &[("NAME", Value::from("sylius_admin_product_variant"))],
    );
    constants(
        r"Sylius\Bundle\AdminBundle\Grid\ProductVariantWithCatalogPromotionGridInterface",
        &[],
        &[(
            "NAME",
            Value::from("sylius_admin_product_variant_with_catalog_promotion"),
        )],
    );
    constants(
        r"Sylius\Bundle\AdminBundle\Grid\PromotionCouponGridInterface",
        &[],
        &[("NAME", Value::from("sylius_admin_promotion_coupon"))],
    );
    constants(
        r"Sylius\Bundle\AdminBundle\Grid\PromotionGridInterface",
        &[],
        &[("NAME", Value::from("sylius_admin_promotion"))],
    );
    constants(
        r"Sylius\Bundle\AdminBundle\Grid\ShipmentGridInterface",
        &[],
        &[("NAME", Value::from("sylius_admin_shipment"))],
    );
    constants(
        r"Sylius\Bundle\AdminBundle\Grid\ShippingCategoryGridInterface",
        &[],
        &[("NAME", Value::from("sylius_admin_shipping_category"))],
    );
    constants(
        r"Sylius\Bundle\AdminBundle\Grid\ShippingMethodGridInterface",
        &[],
        &[("NAME", Value::from("sylius_admin_shipping_method"))],
    );
    constants(
        r"Sylius\Bundle\AdminBundle\Grid\TaxCategoryGridInterface",
        &[],
        &[("NAME", Value::from("sylius_admin_tax_category"))],
    );
    constants(
        r"Sylius\Bundle\AdminBundle\Grid\TaxRateGridInterface",
        &[],
        &[("NAME", Value::from("sylius_admin_tax_rate"))],
    );
    constants(
        r"Sylius\Bundle\AdminBundle\Grid\TaxonGridInterface",
        &[],
        &[("NAME", Value::from("sylius_admin_taxon"))],
    );
    constants(
        r"Sylius\Bundle\AdminBundle\Grid\ZoneGridInterface",
        &[],
        &[("NAME", Value::from("sylius_admin_zone"))],
    );
    constants(
        r"Sylius\Bundle\AdminBundle\Menu\MainMenuBuilder",
        &[],
        &[("EVENT_NAME", Value::from("sylius.menu.admin.main"))],
    );
    constants(
        r"Sylius\Bundle\AdminBundle\Menu\Provider\Main\EventMenuProvider",
        &[],
        &[("EVENT_NAME", Value::from("sylius.menu.admin.main"))],
    );
    constants(
        r"Sylius\Bundle\AdminBundle\Notification\HubNotificationProvider",
        &[],
        &[(
            "LATEST_SYLIUS_VERSION_KEY",
            Value::from("latest_sylius_version"),
        )],
    );
    constants(
        r"Sylius\Bundle\AdminBundle\Twig\Component\Dashboard\ChannelSelectorComponent",
        &[],
        &[(
            "SYLIUS_ADMIN_CHANNEL_CHANGED",
            Value::from("sylius:admin:channel_changed"),
        )],
    );
    constants(
        r"Sylius\Bundle\AdminBundle\Twig\Component\Dashboard\NewCustomersComponent",
        &[],
        &[("DEFAULT_LIMIT", Value::Int(5))],
    );
    constants(
        r"Sylius\Bundle\AdminBundle\Twig\Component\Dashboard\NewOrdersComponent",
        &[],
        &[("DEFAULT_LIMIT", Value::Int(5))],
    );
    constants(
        r"Sylius\Bundle\AdminBundle\Twig\Component\Product\FormComponent",
        &[],
        &[
            (
                "ATTRIBUTE_REMOVED_EVENT",
                Value::from("sylius_admin:product:form:attributed_deleted"),
            ),
            (
                "AUTOCOMPLETE_CLEAR_REQUESTED_EVENT",
                Value::from("sylius_admin.product_attribute_autocomplete.clear_requested"),
            ),
        ],
    );
    constants(
        r"Sylius\Bundle\AdminBundle\Twig\Component\Taxon\DeleteComponent",
        &[],
        &[(
            "OPEN_DELETE_MODAL_EVENT",
            Value::from("sylius_admin:taxon:open_delete_modal"),
        )],
    );
}
