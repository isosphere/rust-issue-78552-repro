use std::convert::From;
use tonic::Status;

pub enum ApplicationError {
    ImpossibleCondition(String),
    FatalError(String)
}

impl From<ApplicationError> for Status {
    fn from(_error: ApplicationError) -> Self {
        Status::unknown("i didn't even look lol")
    }
}
