use crate::SystemParamError;

use thiserror::Error;

#[derive(Error, Debug)]
pub enum SchedulerError {
    #[error("System startup failed: {0}")]
    Startup(#[source] SystemParamError),
    #[error("System execution failed: {0}")]
    Execution(#[source] SystemParamError),
}
