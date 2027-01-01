//! A listener of the events of the ORM, made from one closure for each
//! event.
//!
//! In PHP a listener is an object with a method for each event, and the
//! event manager calls the method by its name. [`Listener`] gives that
//! object to the container.
//!
//! Upstream: none

use std::any::Any;
use std::sync::Arc;

use php2rs_compatibility_tools::value::{Thrown, Value};
use php2rs_doctrine_event_manager::{EventArgs, EventListener, ListenerError, undefined_method};
use php2rs_doctrine_persistence::event::{EventListenerMethod, EventListenerObject};

type Handler = Box<dyn Fn(&dyn EventArgs) -> Result<(), Thrown> + Send + Sync>;

/// The interfaces of a listener that also gives its list of events.
const INTERFACES: &[&str] = &["Doctrine\\Common\\EventSubscriber"];

/// A listener of a class, with what it does for each event.
pub struct Listener {
    class: &'static str,
    handlers: Vec<(&'static str, Handler)>,
}

impl Listener {
    /// A listener of `class` without events.
    pub const fn new(class: &'static str) -> Self {
        Self {
            class,
            handlers: Vec::new(),
        }
    }

    /// The method `event` of the listener, which takes `A`.
    #[must_use]
    pub fn on<A: EventArgs>(
        mut self,
        event: &'static str,
        handler: impl Fn(&A) -> Result<(), Thrown> + Send + Sync + 'static,
    ) -> Self {
        let class = self.class;
        let handler = move |args: &dyn EventArgs| {
            let Some(args) = (args as &dyn Any).downcast_ref::<A>() else {
                return Err(Thrown::new(
                    "TypeError",
                    format!(
                        "{class}::{event}(): Argument #1 must be of type {}",
                        std::any::type_name::<A>()
                    ),
                    0,
                ));
            };
            handler(args)
        };
        self.handlers.push((event, Box::new(handler)));
        self
    }

    /// The listener as a service.
    pub fn into_value(self) -> Value {
        self.with_methods(&[])
    }

    /// The listener as a service, which also has `methods`.
    pub fn with_methods(self, methods: &'static [EventListenerMethod]) -> Value {
        EventListenerObject::with_methods(self.class, INTERFACES, Arc::new(self), methods)
    }
}

impl EventListener for Listener {
    fn call(&self, event_name: &str, event_args: &dyn EventArgs) -> Result<(), ListenerError> {
        self.handlers
            .iter()
            .find(|(event, _)| *event == event_name)
            .ok_or_else(|| undefined_method(self.class, event_name))
            .and_then(|(_, handler)| {
                handler(event_args).map_err(|error| Box::new(error) as ListenerError)
            })
    }

    fn class(&self) -> &str {
        self.class
    }
}
