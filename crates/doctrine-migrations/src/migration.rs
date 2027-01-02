//! The SQL file of a migration, `Version20260102030405.sql`:
//!
//! ```sql
//! -- description: Add the titles of the media
//! -- transactional: no
//! -- platform: mysql
//!
//! -- up
//! ALTER TABLE media ADD title VARCHAR(191) DEFAULT NULL;
//! -- when: table old_media
//! -- when: no index media.IDX_TITLE
//! CREATE INDEX IDX_TITLE ON media (title);
//! -- after
//! DELETE FROM old_media;
//!
//! -- down
//! ALTER TABLE media DROP title;
//! ```
//!
//! The lines before `up` are optional: a migration has a transaction when the
//! file does not say `no`, and runs on each database when the file has no
//! `platform`. The statements after `when` run only when all conditions in
//! front of them are true (see [`Condition`]), up to the next `when`;
//! `when: always` ends this. The statements after `after` are those of
//! `postUp()` and `postDown()`. A quote in a text is written as two quotes.
//!
//! Port of `AbstractMigration.php`, `FilesystemMigrationsRepository.php` and
//! `Finder/GlobFinder.php`.

#![expect(
    clippy::future_not_send,
    reason = "the schema manager and the platforms of DBAL are not `Send`"
)]

use std::io::ErrorKind;
use std::{fs, io, mem};

use php2rs_compatibility_tools::embedded_files;
use php2rs_doctrine_dbal::schema::Schema;

use crate::code::{self, Change, Shared};
use crate::condition::{Condition, Platform};
use crate::exception::runtime;
use crate::plan::Direction;
use crate::{Configuration, Migrations, Result};

/// One version of the database.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Migration {
    /// The full name, such as `DoctrineMigrations\Version20260102030405`.
    pub version: String,
    /// `getDescription()`.
    pub description: String,
    /// `isTransactional()`.
    pub transactional: bool,
    /// The only databases that the migration is for.
    pub platform: Option<Platform>,
    /// `up()` and `postUp()`.
    pub up: Steps,
    /// `down()` and `postDown()`.
    pub down: Steps,
    /// The Rust code that runs in the place of the steps.
    pub code: Option<Shared>,
}

/// What a migration does in one direction.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Steps {
    pub blocks: Vec<Block>,
    /// The statements after the others, which no list shows.
    pub after: Vec<String>,
}

/// Statements that run when all conditions are true.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Block {
    pub conditions: Vec<Condition>,
    pub statements: Vec<String>,
}

/// The parts of a direction while the reader goes through the file.
#[derive(Default)]
struct Reader {
    steps: Steps,
    conditions: Vec<Condition>,
    text: String,
    is_after: bool,
}

impl Reader {
    fn end_block(&mut self) {
        let statements = statements(&mem::take(&mut self.text));
        if statements.is_empty() {
            return;
        }
        if self.is_after {
            self.steps.after = statements;
            return;
        }
        self.steps.blocks.push(Block {
            conditions: mem::take(&mut self.conditions),
            statements,
        });
    }

    fn line(&mut self, line: &str) -> Result<()> {
        let comment = line.strip_prefix("--").map(str::trim);
        if let Some(condition) = comment.and_then(|comment| comment.strip_prefix("when:")) {
            self.end_block();
            match condition.trim() {
                "always" => self.conditions.clear(),
                condition => self.conditions.push(condition.parse()?),
            }
        } else if comment == Some("after") {
            self.end_block();
            self.is_after = true;
        } else {
            self.text.extend([line, "\n"]);
        }
        Ok(())
    }

    fn end(mut self) -> Steps {
        self.end_block();
        self.steps
    }
}

impl Migration {
    /// Reads the text of an SQL file.
    pub fn parse(version: impl Into<String>, text: &str) -> Result<Self> {
        let mut migration = Self {
            version: version.into(),
            description: String::new(),
            transactional: true,
            platform: None,
            up: Steps::default(),
            down: Steps::default(),
            code: None,
        };
        let (mut up, mut down) = (Reader::default(), Reader::default());
        let mut direction = None;
        for line in text.lines() {
            let comment = line.strip_prefix("--").map(str::trim);
            match (comment, direction) {
                (Some("up"), _) => direction = Some(Direction::Up),
                (Some("down"), _) => direction = Some(Direction::Down),
                (Some(comment), None) => migration.read_option(comment)?,
                (None, None) => {}
                (_, Some(Direction::Up)) => up.line(line)?,
                (_, Some(Direction::Down)) => down.line(line)?,
            }
        }
        migration.up = up.end();
        migration.down = down.end();
        Ok(migration)
    }

    /// The migration of a version that has code.
    pub(crate) fn of_code(version: &str, code: &Shared) -> Self {
        Self {
            version: version.to_owned(),
            description: code.0.description(),
            transactional: code.0.is_transactional(),
            platform: None,
            up: Steps::default(),
            down: Steps::default(),
            code: Some(code.clone()),
        }
    }

    /// The statements of a direction, and the tables after them when code
    /// looked at the tables. Code does its changes of data here. `schema` is
    /// what the migrations before did in a dry run.
    pub(crate) async fn statements(
        &self,
        migrations: &Migrations,
        direction: Direction,
        schema: Option<Schema>,
    ) -> Result<(Vec<String>, Option<Schema>)> {
        let Some(Shared(code)) = &self.code else {
            let statements = self.steps(direction).statements(migrations).await?;
            return Ok((statements, schema));
        };
        let mut change = Change::new(migrations, &self.version, schema);
        match direction {
            Direction::Up => code.up(&mut change).await?,
            Direction::Down => code.down(&mut change).await?,
        }
        change.into_statements().await
    }

    /// A comment before the statements.
    fn read_option(&mut self, comment: &str) -> Result<()> {
        if let Some(description) = comment.strip_prefix("description:") {
            description.trim().clone_into(&mut self.description);
        } else if let Some(answer) = comment.strip_prefix("transactional:") {
            self.transactional = answer.trim() != "no";
        } else if let Some(platform) = comment.strip_prefix("platform:") {
            self.platform = Some(platform.trim().parse()?);
        }
        Ok(())
    }

    /// The steps of a direction.
    pub const fn steps(&self, direction: Direction) -> &Steps {
        match direction {
            Direction::Up => &self.up,
            Direction::Down => &self.down,
        }
    }
}

/// Splits SQL at each semicolon that is not in a text, a name or a comment.
fn statements(sql: &str) -> Vec<String> {
    let mut found = Vec::new();
    let mut statement = String::new();
    // The characters that end the text or the name where the reader is.
    let mut end: Option<&str> = None;
    let mut rest = sql;
    while let Some(character) = rest.chars().next() {
        if let Some(wanted) = end {
            let step = if rest.starts_with(wanted) {
                end = None;
                wanted.len()
            } else {
                character.len_utf8()
            };
            let (text, after) = rest.split_at(step);
            statement.push_str(text);
            rest = after;
            continue;
        }
        if rest.starts_with("--") {
            rest = rest.split_once('\n').map_or("", |(_, after)| after);
            continue;
        }
        if let Some(comment) = rest.strip_prefix("/*") {
            rest = comment.split_once("*/").map_or("", |(_, after)| after);
            continue;
        }
        end = ["'", "\"", "`", "$$"]
            .into_iter()
            .find(|quote| rest.starts_with(*quote));
        let (text, after) = rest.split_at(end.map_or_else(|| character.len_utf8(), str::len));
        rest = after;
        if text == ";" {
            found.push(mem::take(&mut statement));
        } else {
            statement.push_str(text);
        }
    }
    found.push(statement);
    let found = found.iter().map(|statement| statement.trim().to_owned());
    found.filter(|statement| !statement.is_empty()).collect()
}

/// All migrations of the folders, and those with code in the namespaces of the
/// folders, in the order of their versions. A folder can be one of those inside
/// the program (`vendor://`).
pub fn all(configuration: &Configuration) -> Result<Vec<Migration>> {
    let mut migrations = Vec::new();
    for (namespace, folder) in &configuration.folders {
        let found = files_of(folder).map_err(|error| {
            runtime(format!(
                "Cannot read the migrations in \"{folder}\": {error}"
            ))
        })?;
        for (name, text) in found {
            migrations.push(Migration::parse(format!("{namespace}\\{name}"), &text)?);
        }
        migrations.extend(code::of_namespace(namespace));
    }
    migrations.sort_by(|a, b| configuration.comparator.compare(&a.version, &b.version));
    Ok(migrations)
}

/// The names and the texts of the files `Version*.sql` of a folder; none
/// when there is no such folder.
fn files_of(folder: &str) -> io::Result<Vec<(String, String)>> {
    let mut names = Vec::new();
    if is_embedded(folder) {
        let entries = embedded_files::read_dir(folder.as_bytes()).unwrap_or_default();
        names.extend(
            entries
                .into_iter()
                .filter_map(|n| String::from_utf8(n).ok()),
        );
    } else {
        match fs::read_dir(folder) {
            Ok(entries) => {
                for entry in entries {
                    names.extend(entry?.file_name().into_string());
                }
            }
            Err(error) if error.kind() == ErrorKind::NotFound => {}
            Err(error) => return Err(error),
        }
    }
    let mut found = Vec::new();
    for name in names {
        let Some(version) = name
            .strip_suffix(".sql")
            .filter(|name| name.starts_with("Version"))
        else {
            continue;
        };
        let path = format!("{folder}/{name}");
        let text = if is_embedded(folder) {
            let text = embedded_files::read(path.as_bytes());
            String::from_utf8_lossy(&text.unwrap_or_default()).into_owned()
        } else {
            fs::read_to_string(path)?
        };
        found.push((version.to_owned(), text));
    }
    Ok(found)
}

/// Whether the folder is inside the program.
pub fn is_embedded(folder: &str) -> bool {
    embedded_files::is_embedded(folder.as_bytes())
}

#[cfg(test)]
mod tests {
    use rstest::rstest;

    use super::{Block, Migration, Steps, statements};
    use crate::condition::Platform;

    #[rstest]
    #[case::two("SELECT 1; SELECT 2;", &["SELECT 1", "SELECT 2"])]
    #[case::no_end("SELECT 1", &["SELECT 1"])]
    #[case::lines("SELECT\n  1;\n\nSELECT 2;\n", &["SELECT\n  1", "SELECT 2"])]
    #[case::in_text("SELECT 'a;b', 2;", &["SELECT 'a;b', 2"])]
    #[case::quote_in_text("SELECT 'it''s;' ; SELECT 2", &["SELECT 'it''s;'", "SELECT 2"])]
    #[case::in_name("SELECT \"a;b\", `c;d`;", &["SELECT \"a;b\", `c;d`"])]
    #[case::body("DO $$ BEGIN; END; $$; SELECT 1", &["DO $$ BEGIN; END; $$", "SELECT 1"])]
    #[case::comment("SELECT 1; -- a; b\nSELECT 2;", &["SELECT 1", "SELECT 2"])]
    #[case::not_ascii("SELECT 'é;ü'; SELECT 'ß'", &["SELECT 'é;ü'", "SELECT 'ß'"])]
    #[case::nothing(" ; -- nothing\n", &[])]
    fn splits_statements(#[case] sql: &str, #[case] expected: &[&str]) {
        assert_eq!(statements(sql), expected);
    }

    fn steps(conditions: &[&str], statements: &[&str]) -> Block {
        Block {
            conditions: conditions
                .iter()
                .map(|condition| condition.parse().expect("a condition"))
                .collect(),
            statements: statements.iter().map(ToString::to_string).collect(),
        }
    }

    #[test]
    fn reads_all_parts() {
        let text = include_str!("../tests/Version1.sql");
        let expected = Migration {
            version: "X\\Version1".to_owned(),
            description: "A title".to_owned(),
            transactional: false,
            platform: Some(Platform::MySql),
            up: Steps {
                blocks: vec![
                    steps(&[], &["A", "B"]),
                    steps(&["table old", "no index media.TITLE"], &["C"]),
                    steps(&[], &["D"]),
                ],
                after: vec!["E".to_owned()],
            },
            down: Steps {
                blocks: vec![steps(&[], &["F"])],
                after: Vec::new(),
            },
            code: None,
        };
        let found = Migration::parse("X\\Version1", text).expect("a migration");
        assert_eq!(found, expected);
    }
}
