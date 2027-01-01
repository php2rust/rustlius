//! Port of `Version/DefaultAliasResolver.php`,
//! `Version/SortedMigrationPlanCalculator.php` and
//! `Version/CurrentMigrationStatusCalculator.php`: which migrations a command
//! has to run.

#![expect(
    clippy::future_not_send,
    reason = "the schema manager and the platforms of DBAL are not `Send`"
)]

use crate::exception::{class_not_found, unknown_version};
use crate::migration::Migration;
use crate::storage::Executed;
use crate::{Result, migration};

/// The version before all migrations.
pub const START: &str = "0";

/// `Version/Direction.php`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Direction {
    Up,
    Down,
}

impl Direction {
    pub const fn name(self) -> &'static str {
        match self {
            Self::Up => "up",
            Self::Down => "down",
        }
    }
}

/// `MigrationPlanList`: migrations in the order in which they have to run.
#[derive(Clone, Debug)]
pub struct Plan<'a> {
    pub migrations: Vec<&'a Migration>,
    pub direction: Direction,
}

/// The migrations of the folder and those that were run, sorted by version.
#[derive(Clone, Debug, Default)]
pub struct State {
    pub available: Vec<Migration>,
    pub executed: Vec<Executed>,
}

impl State {
    pub async fn read(migrations: &crate::Migrations) -> Result<Self> {
        let configuration = &migrations.configuration;
        let mut executed = migrations.storage().executed().await?;
        executed.sort_by(|a, b| configuration.comparator.compare(&a.version, &b.version));
        Ok(Self {
            available: migration::all(configuration)?,
            executed,
        })
    }

    pub fn find(&self, version: &str) -> Option<&Migration> {
        self.available.iter().find(|each| each.version == version)
    }

    pub fn is_executed(&self, version: &str) -> bool {
        self.executed.iter().any(|each| each.version == version)
    }

    /// `getNewMigrations()`.
    pub fn new_migrations(&self) -> Vec<&Migration> {
        let available = self.available.iter();
        available
            .filter(|each| !self.is_executed(&each.version))
            .collect()
    }

    /// `getExecutedUnavailableMigrations()`: those that were run but have no
    /// file.
    pub fn unavailable(&self) -> Vec<&Executed> {
        let executed = self.executed.iter();
        executed
            .filter(|each| self.find(&each.version).is_none())
            .collect()
    }

    /// `getLast($offset)` of those that were run; `back` counts from the end.
    fn executed_before(&self, back: usize) -> Option<String> {
        let mut executed = self.executed.iter().rev();
        executed.nth(back).map(|each| each.version.clone())
    }

    /// `resolveVersionAlias()`: `None` when there is no such migration to run,
    /// and an error when no migration has the name.
    pub fn resolve(&self, alias: &str) -> Result<Option<String>> {
        let start = || Some(START.to_owned());
        let next = |skip: usize| {
            let new = self.new_migrations();
            new.get(skip).map(|each| each.version.clone())
        };
        if let Some(migration) = self.find(alias) {
            return Ok(Some(migration.version.clone()));
        }
        Ok(match alias {
            "first" | START => start(),
            "current" => self.executed_before(0).or_else(start),
            "prev" => self.executed_before(1).or_else(start),
            "next" => next(0),
            "latest" => match self.available.last() {
                Some(migration) => Some(migration.version.clone()),
                None => self.executed_before(0).or_else(start),
            },
            _ => {
                let step = alias.strip_prefix("current");
                let step = step.ok_or_else(|| unknown_version(alias))?;
                // PHP reads what is not a number as zero.
                let step: isize = step.parse().unwrap_or_default();
                match usize::try_from(step) {
                    Ok(step) if step > 0 => next(step - 1),
                    _ => self.executed_before(step.unsigned_abs()),
                }
            }
        })
    }

    /// `getPlanForVersions()`.
    pub fn plan_for(&self, versions: &[String], direction: Direction) -> Result<Plan<'_>> {
        let missing = versions.iter().find(|each| self.find(each).is_none());
        if let Some(missing) = missing {
            return Err(class_not_found(missing));
        }
        let available = self.available.iter();
        let migrations = available
            .filter(|each| versions.contains(&each.version))
            .collect();
        Ok(Plan::new(migrations, direction))
    }

    /// `getPlanUntilVersion()`.
    pub fn plan_until(&self, to: &str) -> Result<Plan<'_>> {
        let position = self.available.iter().position(|each| each.version == to);
        // How many migrations the database has afterwards.
        let wanted = match position {
            Some(position) => position + 1,
            None if to == START => 0,
            None => return Err(class_not_found(to)),
        };
        let direction = self.direction(to);
        let (before, after) = self.available.split_at(wanted);
        let migrations = match direction {
            Direction::Up => before
                .iter()
                .filter(|each| !self.is_executed(&each.version))
                .collect(),
            Direction::Down => after
                .iter()
                .filter(|each| self.is_executed(&each.version))
                .collect(),
        };
        Ok(Plan::new(migrations, direction))
    }

    /// `findDirection()`.
    fn direction(&self, to: &str) -> Direction {
        if to == START {
            return Direction::Down;
        }
        let mut before = self.available.iter().take_while(|each| each.version != to);
        let is_last = self.executed.last().is_some_and(|last| last.version == to);
        if before.all(|each| self.is_executed(&each.version)) && self.is_executed(to) && !is_last {
            Direction::Down
        } else {
            Direction::Up
        }
    }
}

impl<'a> Plan<'a> {
    fn new(mut migrations: Vec<&'a Migration>, direction: Direction) -> Self {
        if direction == Direction::Down {
            migrations.reverse();
        }
        Self {
            migrations,
            direction,
        }
    }
}

#[cfg(test)]
mod tests {
    use rstest::rstest;

    use super::{Direction, State};
    use crate::migration::Migration;
    use crate::storage::Executed;

    /// Five versions, `V1` to `V5`; the letters say which were run.
    fn state(executed: &str) -> State {
        let run = |version: &str| Executed {
            version: format!("V{version}"),
            at: None,
            time: None,
        };
        State {
            available: (1..=5)
                .map(|number| Migration::parse(format!("V{number}"), "").expect("a migration"))
                .collect(),
            executed: executed.split_terminator(' ').map(run).collect(),
        }
    }

    #[rstest]
    #[case::first("1 2", "first", Some("0"))]
    #[case::zero("1 2", "0", Some("0"))]
    #[case::current("1 2", "current", Some("V2"))]
    #[case::current_of_none("", "current", Some("0"))]
    #[case::prev("1 2", "prev", Some("V1"))]
    #[case::prev_of_one("1", "prev", Some("0"))]
    #[case::next("1 2", "next", Some("V3"))]
    #[case::next_at_end("1 2 3 4 5", "next", None)]
    #[case::latest("1", "latest", Some("V5"))]
    #[case::two_more("1", "current+2", Some("V3"))]
    #[case::too_many("1", "current+9", None)]
    #[case::one_less("1 2 3", "current-1", Some("V2"))]
    #[case::too_few("1", "current-4", None)]
    #[case::name("", "V4", Some("V4"))]
    fn resolves_names(#[case] run: &str, #[case] alias: &str, #[case] expected: Option<&str>) {
        let found = state(run).resolve(alias).expect("a known name");
        assert_eq!(found.as_deref(), expected);
    }

    #[rstest]
    #[case::all("", "V5", Direction::Up, "V1 V2 V3 V4 V5")]
    #[case::some("1", "V3", Direction::Up, "V2 V3")]
    #[case::hole("1 3", "V3", Direction::Up, "V2")]
    #[case::back("1 2 3", "V1", Direction::Down, "V3 V2")]
    #[case::to_start("1 2 3", "0", Direction::Down, "V3 V2 V1")]
    #[case::nothing("1 2 3 4 5", "V5", Direction::Up, "")]
    fn plans(
        #[case] run: &str,
        #[case] to: &str,
        #[case] direction: Direction,
        #[case] expected: &str,
    ) {
        let state = state(run);
        let plan = state.plan_until(to).expect("a known version");
        let versions = plan.migrations.iter().map(|each| each.version.as_str());
        let versions = versions.collect::<Vec<_>>().join(" ");
        assert_eq!((plan.direction, versions.as_str()), (direction, expected));
    }
}
