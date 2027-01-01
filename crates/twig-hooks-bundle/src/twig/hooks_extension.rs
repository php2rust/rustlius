//! `HooksExtension`, with its tag `{% hook %}`: the functions that a
//! template in a hook has, and the place of a hook in a page.
//!
//! The tag is code of Twig's compiler. Here it is Rust code for both
//! engines: templates that the build compiles, and templates that are read
//! at run time.
//!
//! Upstream: sylius/twig-hooks src/Twig/HooksExtension.php
//! src/Twig/Node/HookNode.php src/Twig/TokenParser/HookTokenParser.php

#![expect(
    clippy::disallowed_types,
    reason = "Twig shares its extensions and its parsers in Rc"
)]

use std::rc::Rc;

use php_class::Php as _;
use php2rs_compatibility_tools::value::Value;
use symfony_dependency_injection::class_metadata::{ClassMetadata, ClassRegistry};
use symfony_twig_bridge::service::ExtensionObject;
use twig::compiler::Compiler;
use twig::extension::Extension;
use twig::interpreter::{Interpreter, Statement};
use twig::node::expression::array;
use twig::node::statement::extension_output_node;
use twig::parser::Parser;
use twig::runtime::{Context, R, bytes};
use twig::token::{Token, TokenType};
use twig::token_parser::{TokenParser, line_of};
use twig::util::callable_arguments::Parameter;
use twig::{Environment, Error, Node, TwigCallable};

use super::runtime::hooks_runtime;

/// The name of the class.
pub const CLASS: &str = r"Sylius\TwigHooks\Twig\HooksExtension";

/// The functions of the extension, and the methods of the runtime.
const FUNCTIONS: [(&str, &str); 4] = [
    ("get_hookable_metadata", "getHookableMetadata"),
    ("get_hookable_context", "getHookableContext"),
    ("get_hookable_configuration", "getHookableConfiguration"),
    ("is_hookable", "isHookable"),
];

/// Gives the class to a container.
pub fn register_class(registry: &mut ClassRegistry) {
    let mut made = ClassRegistry::new();
    made.add_class(ClassMetadata::class(CLASS).with_constructor(|_| {
        Ok(ExtensionObject::value(CLASS, || {
            Ok(Rc::new(HooksExtension))
        }))
    }));
    registry.adopt_implementations(&made);
}

/// `HooksExtension`.
#[derive(Debug, Clone, Copy)]
pub struct HooksExtension;

/// The service `HooksRuntime` of the environment.
fn runtime(env: &Environment) -> Result<Value, Error> {
    let runtime = env.runtime(hooks_runtime::CLASS)?;
    runtime
        .downcast_ref::<Value>()
        .cloned()
        .ok_or_else(|| Error::logic("The runtime of the hooks is no service."))
}

/// What a `{% hook %}` prints.
///
/// # Errors
///
/// What the templates and components of the hook throw.
pub fn render_hook(
    env: &Environment,
    names: &Value,
    hook_context: &Value,
    context: &Context,
    is_only: bool,
) -> Result<Vec<u8>, Error> {
    let twig_vars = Value::Array(context.clone());
    let html = runtime(env)?.call(
        "renderHook",
        &[names, hook_context, &twig_vars, &Value::Bool(is_only)],
    )?;
    bytes(&html)
}

impl Extension for HooksExtension {
    fn name(&self) -> &'static str {
        CLASS
    }

    fn functions(&self) -> Vec<TwigCallable> {
        let function = |(name, method): (&str, &'static str)| {
            let callable = format!("{}::{method}", hooks_runtime::CLASS);
            TwigCallable::function(name, Some(&callable))
                .by_name(vec![Parameter::required("context")], move |call, _| -> R {
                    let context = Value::Array(call.context.clone());
                    Ok(runtime(call.env)?.call(method, &[&context])?)
                })
                .needs_context()
        };
        FUNCTIONS.map(function).to_vec()
    }

    fn token_parsers(&self) -> Vec<Rc<dyn TokenParser>> {
        vec![Rc::new(HookTokenParser)]
    }

    /// `HookNode::compile()`.
    fn compile_statement(&self, compiler: &mut Compiler<'_>, node: &Node) -> Result<(), Error> {
        compiler.add_debug_info(node);
        let names = compiler.expr(&node.get_node("name")?)?;
        let context = compiler.expr(&node.get_node("hook_level_context")?)?;
        let is_only = node.attr_true("only");
        compiler.write_line("{");
        compiler.indent();
        compiler.write_line(&format!("let __names = {names};"));
        compiler.write_line(&format!("let __hook = {context};"));
        compiler.write_line(&format!(
            "out.extend_from_slice(&::twig_hooks_bundle::twig::hooks_extension::render_hook(env, &__names, &__hook, &context, {is_only})?);"
        ));
        compiler.outdent();
        compiler.write_line("}");
        Ok(())
    }

    fn interpret_statement(
        &self,
        interpreter: &mut Interpreter<'_>,
        node: &Node,
    ) -> Result<Statement, Error> {
        let line = interpreter.debug_info(node);
        let names = interpreter.expression(&node.get_node("name")?)?;
        let context = interpreter.expression(&node.get_node("hook_level_context")?)?;
        let is_only = node.attr_true("only");
        Ok(Statement::new(move |frame| {
            frame.set_line(line);
            let names = names.eval(frame)?;
            let context = context.eval(frame)?;
            let html = render_hook(frame.env, &names, &context, &frame.context, is_only)?;
            frame.out.extend_from_slice(&html);
            Ok(())
        }))
    }
}

/// `HookTokenParser`: `{% hook name with {...} only %}`, where the name
/// can be a list of names.
struct HookTokenParser;

impl TokenParser for HookTokenParser {
    fn parse(&self, parser: &mut Parser<'_>, token: &Token) -> Result<Node, Error> {
        let line = line_of(token);
        let names = parser.parse_expression(0)?;
        let mut context = None;
        if next_if_name(parser, b"with")? {
            context = Some(parser.parse_expression(0)?);
            // Upstream reads a list here, but PHP cannot run a second value.
            if parser
                .stream_mut()
                .next_if_value(TokenType::Punctuation, b",")?
                .is_some()
            {
                return Err(Error::syntax(
                    "A hook takes one mapping after \"with\".",
                    line,
                    None,
                ));
            }
        }
        let is_only = next_if_name(parser, b"only")?;
        parser.stream_mut().expect(TokenType::BlockEnd)?;
        let context = context.unwrap_or_else(|| array(Vec::new(), line));
        Ok(extension_output_node(
            CLASS,
            "HookNode",
            vec![("name", names), ("hook_level_context", context)],
            vec![("only", is_only.into())],
            line,
        ))
    }

    fn tag(&self) -> &'static str {
        "hook"
    }
}

fn next_if_name(parser: &mut Parser<'_>, name: &[u8]) -> Result<bool, Error> {
    let found = parser
        .stream_mut()
        .next_if_value(TokenType::Name, name)?
        .is_some();
    Ok(found)
}
