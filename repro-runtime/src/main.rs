use rust_issue_78552_repro::ApplicationError;
use tonic::Status;

fn main() -> Result<(), Status> {
    Err(ApplicationError::ImpossibleCondition("you tried to run it!".into()))?
}
