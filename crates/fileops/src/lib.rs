mod copy;
mod create;
mod duplicate;
mod error;
mod link;
mod paths;
mod remove;
mod rename;
mod transfer;
mod unique;

pub use copy::copy_into;
pub use create::create;
pub use duplicate::duplicate;
pub use error::{OpError, Result};
pub use link::link_into;
pub use remove::{remove, trash};
pub use rename::rename;
pub use transfer::move_into;
