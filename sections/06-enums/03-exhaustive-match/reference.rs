#[derive(Debug, PartialEq)]
pub enum Status {
    Pending,
    Active,
    Done,
    Cancelled,
}

pub fn label(s: Status) -> &'static str {
    match s {
        Status::Pending => "pending",
        Status::Active => "active",
        Status::Done => "done",
        Status::Cancelled => "cancelled",
    }
}
