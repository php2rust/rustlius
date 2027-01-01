//! The function `JSONB_ARRAY_ELEMENTS_TEXT` for DQL.
//!
//! Upstream: sylius/sylius src/Sylius/Bundle/ProductBundle/Doctrine/ORM/Query/AST/Function/JsonbArrayElementsText.php

use std::sync::Arc;

use php2rs_compatibility_tools::value::Thrown;
use php2rs_doctrine_orm::query::ast::Node;
use php2rs_doctrine_orm::query::ast::functions::FunctionNode;
use php2rs_doctrine_orm::query::context::register_function_class;
use php2rs_doctrine_orm::query::sql_walker::dispatch;
use php2rs_doctrine_orm::query::{Parser, SqlWalker, TokenType};

const CLASS: &str =
    r"Sylius\Bundle\ProductBundle\Doctrine\ORM\Query\AST\Function\JsonbArrayElementsText";

/// `JsonbArrayElementsText`: each element of a JSON list as a row.
#[derive(Debug)]
struct JsonbArrayElementsText {
    name: String,
    list: Option<Node>,
}

impl FunctionNode for JsonbArrayElementsText {
    fn class(&self) -> &str {
        CLASS
    }

    fn name(&self) -> &str {
        &self.name
    }

    fn parse(&mut self, parser: &mut Parser<'_>) -> Result<(), Thrown> {
        parser.match_token(TokenType::T_IDENTIFIER)?;
        parser.match_token(TokenType::T_OPEN_PARENTHESIS)?;
        self.list = Some(parser.string_primary()?);
        parser.match_token(TokenType::T_CLOSE_PARENTHESIS)
    }

    fn get_sql(&self, walker: &mut dyn SqlWalker<'_>) -> Result<String, Thrown> {
        let platform = walker.get_entity_manager().get_database_platform();
        let class = platform.class().rsplit('\\').next().unwrap_or_default();
        if !class.starts_with("PostgreSQL") {
            return Err(Thrown::new(
                "LogicException",
                "Function \"JSONB_ARRAY_ELEMENTS_TEXT\" is not supported on this platform.",
                0,
            ));
        }
        let list = match &self.list {
            Some(list) => dispatch(walker, list)?,
            None => "NULL".to_owned(),
        };
        Ok(format!("(SELECT * FROM jsonb_array_elements_text({list}))"))
    }
}

/// Gives the class its constructor.
pub(crate) fn declare() {
    register_function_class(
        CLASS,
        Arc::new(|name| {
            Box::new(JsonbArrayElementsText {
                name: name.to_owned(),
                list: None,
            })
        }),
    );
}
