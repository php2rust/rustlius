//! Gives the attributes of the components to the libraries of Symfony UX.
//!
//! Upstream: none

use std::collections::HashMap;

use php_class::attributes::{Attribute, AttributedClass, attributed_classes};
use php2rs_compatibility_tools::value::reflection::ClassInfo;
use php2rs_compatibility_tools::value::{Key, PhpArray, Thrown, Value, ops};
use symfony_type_info::class_table;
use symfony_ux_autocomplete::form::as_autocomplete_field::{
    AsAutocompleteField, Kind, declare_class_attribute,
};
use symfony_ux_live_component::attribute::live_arg::LiveArg;
use symfony_ux_live_component::attribute::live_listener::LiveListener;
use symfony_ux_live_component::attribute::live_prop::{LiveProp, LivePropArgs, Writable};
use symfony_ux_live_component::attribute::post_hydrate::PostHydrate;
use symfony_ux_live_component::attribute::pre_dehydrate::PreDehydrate;
use symfony_ux_live_component::attribute::pre_re_render::PreReRender;
use symfony_ux_live_component::attribute::{LiveComponentClass, MethodAttribute};
use symfony_ux_live_component::metadata::live_component_metadata_factory::register_live_component_class;
use symfony_ux_twig_component::attribute::ComponentClass;
use symfony_ux_twig_component::attribute::as_twig_component::AsTwigComponent;
use symfony_ux_twig_component::attribute::expose_in_template::ExposeInTemplate;
use symfony_ux_twig_component::attribute::post_mount::PostMount;
use symfony_ux_twig_component::attribute::pre_mount::PreMount;
use symfony_ux_twig_component::dependency_injection::service_objects::register_component_class;

fn text(attribute: &Attribute, name: &str, position: usize) -> Option<String> {
    attribute
        .argument(name, position)
        .and_then(Value::to_php_string)
        .map(|text| text.to_string_lossy().into_owned())
}

fn is_true(attribute: &Attribute, name: &str, position: usize) -> bool {
    attribute
        .argument(name, position)
        .is_some_and(Value::is_truthy)
}

fn priority(attribute: &Attribute) -> i64 {
    attribute.argument("priority", 0).map_or(0, ops::to_int)
}

/// `#[LiveProp(...)]`.
fn live_prop(attribute: &Attribute) -> Result<LiveProp, Thrown> {
    let writable = match attribute.argument("writable", 0) {
        Some(Value::Array(paths)) => Writable::Paths(
            paths
                .values()
                .filter_map(Value::to_php_string)
                .map(|path| path.to_string_lossy().into_owned())
                .collect(),
        ),
        value => Writable::Bool(value.is_some_and(Value::is_truthy)),
    };
    LiveProp::new(LivePropArgs {
        writable,
        hydrate_with: text(attribute, "hydrateWith", 1),
        dehydrate_with: text(attribute, "dehydrateWith", 2),
        use_serializer_for_hydration: is_true(attribute, "useSerializerForHydration", 3),
        serialization_context: attribute
            .argument("serializationContext", 4)
            .and_then(Value::as_array)
            .cloned()
            .unwrap_or_default(),
        field_name: text(attribute, "fieldName", 5),
        format: text(attribute, "format", 6),
        update_from_parent: is_true(attribute, "updateFromParent", 7),
        on_updated: attribute
            .argument("onUpdated", 8)
            .cloned()
            .unwrap_or(Value::Null),
        ..LivePropArgs::default()
    })
}

/// `#[ExposeInTemplate(...)]`.
fn exposed(attribute: &Attribute) -> ExposeInTemplate {
    let mut exposed = ExposeInTemplate::new();
    exposed.name = text(attribute, "name", 0);
    exposed.getter = text(attribute, "getter", 1);
    exposed.destruct = is_true(attribute, "destruct", 2);
    exposed
}

/// `#[AsTwigComponent(...)]`, which `AsLiveComponent` extends.
fn component(attribute: &Attribute) -> AsTwigComponent {
    let mut component = AsTwigComponent {
        name: text(attribute, "name", 0),
        ..AsTwigComponent::default()
    };
    if let Some(template) = text(attribute, "template", 1) {
        component = component.template(&template);
    }
    if let Some(exposes) = attribute.argument("exposePublicProps", 2) {
        component = component.expose_public_props(exposes.is_truthy());
    }
    if let Some(name) = text(attribute, "attributesVar", 3) {
        component = component.attributes_var(&name);
    }
    component
}

/// A class with the attributes that its members have.
fn twig_class(info: ClassInfo, attributes: &[Attribute]) -> ComponentClass {
    let mut class = ComponentClass::new(info);
    for attribute in attributes {
        let member = attribute.member.as_str();
        let property = member.strip_prefix('$');
        let priority = priority(attribute);
        class = match (attribute.name.as_str(), property) {
            ("AsTwigComponent" | "AsLiveComponent", _) => {
                class.with_as_twig_component(component(attribute))
            }
            ("ExposeInTemplate", Some(property)) => {
                class.expose_property(property, exposed(attribute))
            }
            ("ExposeInTemplate", None) => class.expose_method(member, exposed(attribute)),
            ("PreMount", _) => class.pre_mount(member, PreMount { priority }),
            ("PostMount", _) => class.post_mount(member, PostMount { priority }),
            _ => class,
        };
    }
    class
}

/// `name($parameter)` as the method and its parameter.
fn parameter(member: &str) -> Option<(&str, &str)> {
    let (method, parameter) = member.split_once("($")?;
    Some((method, parameter.trim_end_matches(')')))
}

fn live_class(info: ClassInfo, attributes: &[Attribute]) -> Result<LiveComponentClass, Thrown> {
    let mut class = LiveComponentClass::new(info);
    for attribute in attributes {
        let member = attribute.member.as_str();
        let of_method = match attribute.name.as_str() {
            "AsLiveComponent" => {
                class = class.with_as_live_component();
                continue;
            }
            "LiveProp" => {
                let property = member.trim_start_matches('$');
                let arguments: PhpArray = attribute
                    .arguments
                    .iter()
                    .map(|(name, value)| (Key::from(name.as_str()), value.clone()))
                    .collect();
                class = class
                    .live_prop(property, live_prop(attribute)?)
                    .live_prop_arguments(property, arguments);
                continue;
            }
            "LiveArg" => {
                if let Some((method, parameter)) = parameter(member) {
                    let name = text(attribute, "name", 0);
                    class = class.live_arg(method, parameter, LiveArg::new(name.as_deref()));
                }
                continue;
            }
            "LiveAction" => MethodAttribute::LiveAction,
            "LiveListener" => MethodAttribute::LiveListener(LiveListener::new(
                &text(attribute, "eventName", 0).unwrap_or_default(),
            )),
            "PostHydrate" => MethodAttribute::PostHydrate(PostHydrate::new(priority(attribute))),
            "PreDehydrate" => MethodAttribute::PreDehydrate(PreDehydrate::new(priority(attribute))),
            "PreReRender" => MethodAttribute::PreReRender(PreReRender::new(priority(attribute))),
            _ => continue,
        };
        class = class.with(member, of_method);
    }
    Ok(class)
}

/// The attributes of the class, then those of its parents that the class
/// does not declare again.
fn inherited(class: &AttributedClass, known: &HashMap<String, Vec<Attribute>>) -> Vec<Attribute> {
    let mut all = class.attributes.clone();
    let parent = class.parent.as_ref().and_then(|parent| known.get(parent));
    for attribute in parent.into_iter().flatten() {
        let is_declared = class
            .attributes
            .iter()
            .any(|own| own.member == attribute.member);
        if !attribute.member.is_empty() && !is_declared {
            all.push(attribute.clone());
        }
    }
    all
}

/// `#[AsEntityAutocompleteField]` and `#[AsAutocompleteField]` of a form type.
fn register_autocomplete_fields(class: &AttributedClass) {
    for attribute in &class.attributes {
        let kind = match attribute.name.as_str() {
            "AsEntityAutocompleteField" => Kind::Entity,
            "AsAutocompleteField" => Kind::Choice,
            _ => continue,
        };
        let [alias, route] = [("alias", 0), ("route", 1)]
            .map(|(name, position)| text(attribute, name, position));
        let field = AsAutocompleteField::new(alias.as_deref(), route.as_deref());
        declare_class_attribute(&class.class, kind, field);
    }
}

/// Gives each class with attributes of Symfony UX to the libraries. The
/// classes must be registered before.
///
/// # Errors
///
/// When a `#[LiveProp]` has arguments that do not fit together.
pub fn register_components() -> Result<(), Thrown> {
    crate::live_form_utility::register();
    let mut known = HashMap::new();
    for class in attributed_classes() {
        let Some(info) = class_table::get(&class.class).map(|entry| entry.info.clone()) else {
            continue;
        };
        register_autocomplete_fields(&class);
        let attributes = inherited(&class, &known);
        register_component_class(twig_class(info.clone(), &attributes));
        register_live_component_class(live_class(info, &attributes)?);
        known.insert(class.class, attributes);
    }
    Ok(())
}
