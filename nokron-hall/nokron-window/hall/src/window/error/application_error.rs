use {ecs::SchedulerError, thiserror::Error};

#[derive(Error, Debug)]
pub enum ApplicationError {
    #[error("Target handle create failed")]
    TargetHandleCreate,
    #[error("Orschestrator create failed")]
    OrchestratorCreate,
    #[error("Window event plugin required")]
    WindowEventPluginRequired,
    #[error("System startup failed: {0}")]
    SystemStartup(#[source] SchedulerError),
    #[error("System execution failed: {0}")]
    SystemExecution(#[source] Sched`ulerError),
}
