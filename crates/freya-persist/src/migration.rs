#[derive(Debug)]
pub enum Migration<Raw> {
    /// Decode current data without rewriting storage.
    Unchanged(Raw),
    /// Validate and save updated data before returning it.
    Changed(Raw),
}
