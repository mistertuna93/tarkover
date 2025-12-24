/// Core module contains the pure business logic of the application.
/// It is decoupled from the UI and Database to ensure that the coordinate
/// math and log parsing logic can be tested in isolation.
pub mod spatial;
pub mod parser;
pub mod mapping;
