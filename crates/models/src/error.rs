#[derive(Debug)]
pub enum RepositoryError {
    NotFound,
    Database(String),
}