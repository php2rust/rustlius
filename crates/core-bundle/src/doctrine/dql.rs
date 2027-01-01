//! The functions for DQL: parts of a date, `DATE_FORMAT` and `CAST`.
//!
//! Upstream: sylius/sylius src/Sylius/Bundle/CoreBundle/Doctrine/DQL

use std::sync::Arc;

use php2rs_compatibility_tools::value::Thrown;
use php2rs_doctrine_dbal::platforms::AbstractPlatform;
use php2rs_doctrine_orm::query::ast::functions::FunctionNode;
use php2rs_doctrine_orm::query::ast::{ArithmeticExpression, Node};
use php2rs_doctrine_orm::query::context::register_function_class;
use php2rs_doctrine_orm::query::sql_walker::dispatch;
use php2rs_doctrine_orm::query::{Parser, SqlWalker, TokenType};

/// The family of a database.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Family {
    MySql,
    PostgreSql,
    Sqlite,
}

/// `PlatformHelper`.
fn family(platform: &dyn AbstractPlatform) -> Result<Family, Thrown> {
    let class = platform.class();
    let name = class.rsplit('\\').next().unwrap_or(class);
    // The classes of one family differ in the version of the server.
    if name.starts_with("MySQL") || name.starts_with("MariaDB") {
        return Ok(Family::MySql);
    }
    if name.starts_with("PostgreSQL") {
        return Ok(Family::PostgreSql);
    }
    if name.eq_ignore_ascii_case("SQLitePlatform") {
        return Ok(Family::Sqlite);
    }
    Err(Thrown::new(
        "RuntimeException",
        format!("Platform \"{class}\" is not supported!"),
        0,
    ))
}

fn not_parsed(class: &str, property: &str) -> Thrown {
    Thrown::new(
        "Error",
        format!("{class}::${property} must not be accessed before initialization"),
        0,
    )
}

/// A function that gives one part of a date: `YEAR(date)`.
struct Part {
    /// The class of PHP.
    class: &'static str,
    /// The name in SQL.
    name: &'static str,
    /// The format for `STRFTIME` of SQLite.
    format: &'static str,
}

const PARTS: [Part; 5] = [
    Part {
        class: r"Sylius\Bundle\CoreBundle\Doctrine\DQL\Day",
        name: "DAY",
        format: "%d",
    },
    Part {
        class: r"Sylius\Bundle\CoreBundle\Doctrine\DQL\Hour",
        name: "HOUR",
        format: "%H",
    },
    Part {
        class: r"Sylius\Bundle\CoreBundle\Doctrine\DQL\Month",
        name: "MONTH",
        format: "%m",
    },
    Part {
        class: r"Sylius\Bundle\CoreBundle\Doctrine\DQL\Week",
        name: "WEEK",
        format: "%W",
    },
    Part {
        class: r"Sylius\Bundle\CoreBundle\Doctrine\DQL\Year",
        name: "YEAR",
        format: "%Y",
    },
];

/// `Day`, `Hour`, `Month`, `Week` and `Year`.
#[derive(Debug)]
struct DatePart {
    class: &'static str,
    sql_name: &'static str,
    format: &'static str,
    name: String,
    date: Option<Node>,
}

impl FunctionNode for DatePart {
    fn class(&self) -> &str {
        self.class
    }

    fn name(&self) -> &str {
        &self.name
    }

    fn parse(&mut self, parser: &mut Parser<'_>) -> Result<(), Thrown> {
        parser.match_token(TokenType::T_IDENTIFIER)?;
        parser.match_token(TokenType::T_OPEN_PARENTHESIS)?;
        self.date = Some(parser.arithmetic_primary()?);
        parser.match_token(TokenType::T_CLOSE_PARENTHESIS)
    }

    fn get_sql(&self, walker: &mut dyn SqlWalker<'_>) -> Result<String, Thrown> {
        let family = family(walker.get_entity_manager().get_database_platform())?;
        let date = self
            .date
            .as_ref()
            .ok_or_else(|| not_parsed(self.class, "date"))?;
        let date = walker.walk_arithmetic_primary(date)?;
        let Self {
            sql_name, format, ..
        } = self;
        Ok(match family {
            Family::MySql => format!("{sql_name}({date})"),
            Family::PostgreSql => format!("EXTRACT({sql_name} FROM {date})"),
            Family::Sqlite => format!("CAST(STRFTIME(\"{format}\", {date}) AS NUMBER)"),
        })
    }
}

/// `Cast`.
#[derive(Debug)]
struct Cast {
    name: String,
    value: Option<Node>,
    kind: String,
}

impl Cast {
    const CLASS: &'static str = r"Sylius\Bundle\CoreBundle\Doctrine\DQL\Cast";
}

impl FunctionNode for Cast {
    fn class(&self) -> &str {
        Self::CLASS
    }

    fn name(&self) -> &str {
        &self.name
    }

    fn parse(&mut self, parser: &mut Parser<'_>) -> Result<(), Thrown> {
        parser.match_token(TokenType::T_IDENTIFIER)?;
        parser.match_token(TokenType::T_OPEN_PARENTHESIS)?;
        self.value = Some(parser.arithmetic_primary()?);
        parser.match_token(TokenType::T_AS)?;
        parser.match_token(TokenType::T_IDENTIFIER)?;
        self.kind = parser.token_value().unwrap_or_default();
        parser.match_token(TokenType::T_CLOSE_PARENTHESIS)
    }

    fn get_sql(&self, walker: &mut dyn SqlWalker<'_>) -> Result<String, Thrown> {
        let platform = family(walker.get_entity_manager().get_database_platform());
        let kind = match (platform, self.kind.as_str()) {
            (Ok(Family::MySql), "text") => "char",
            (_, kind) => kind,
        };
        let value = self
            .value
            .as_ref()
            .ok_or_else(|| not_parsed(Self::CLASS, "value"))?;
        let value = walker.walk_arithmetic_primary(value)?;
        Ok(format!("CAST({value} AS {kind})"))
    }
}

/// `DateFormat`.
#[derive(Debug)]
struct DateFormat {
    name: String,
    date: Option<ArithmeticExpression>,
    pattern: Option<Node>,
}

impl DateFormat {
    const CLASS: &'static str = r"Sylius\Bundle\CoreBundle\Doctrine\DQL\DateFormat";
}

impl FunctionNode for DateFormat {
    fn class(&self) -> &str {
        Self::CLASS
    }

    fn name(&self) -> &str {
        &self.name
    }

    fn parse(&mut self, parser: &mut Parser<'_>) -> Result<(), Thrown> {
        parser.match_token(TokenType::T_IDENTIFIER)?;
        parser.match_token(TokenType::T_OPEN_PARENTHESIS)?;
        self.date = Some(parser.arithmetic_expression()?);
        parser.match_token(TokenType::T_COMMA)?;
        self.pattern = Some(parser.string_primary()?);
        parser.match_token(TokenType::T_CLOSE_PARENTHESIS)
    }

    fn get_sql(&self, walker: &mut dyn SqlWalker<'_>) -> Result<String, Thrown> {
        let date = self
            .date
            .as_ref()
            .ok_or_else(|| not_parsed(Self::CLASS, "date"))?;
        let date = walker.walk_arithmetic_expression(date)?;
        let pattern = self
            .pattern
            .as_ref()
            .ok_or_else(|| not_parsed(Self::CLASS, "pattern"))?;
        let pattern = dispatch(walker, pattern)?;
        Ok(format!("DATE_FORMAT({date}, {pattern})"))
    }
}

/// Gives the classes their constructors.
pub(crate) fn declare() {
    for part in PARTS {
        register_function_class(
            part.class,
            Arc::new(move |name| {
                Box::new(DatePart {
                    class: part.class,
                    sql_name: part.name,
                    format: part.format,
                    name: name.to_owned(),
                    date: None,
                })
            }),
        );
    }
    register_function_class(
        Cast::CLASS,
        Arc::new(|name| {
            Box::new(Cast {
                name: name.to_owned(),
                value: None,
                kind: String::new(),
            })
        }),
    );
    register_function_class(
        DateFormat::CLASS,
        Arc::new(|name| {
            Box::new(DateFormat {
                name: name.to_owned(),
                date: None,
                pattern: None,
            })
        }),
    );
}
