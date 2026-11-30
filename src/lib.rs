#![forbid(unsafe_code)]
//! SigmaOS Redash integration: query and dashboard management.
use serde::{Deserialize, Serialize};
use thiserror::Error;

#[derive(Debug, Error)]
pub enum RedashError {
    #[error("query not found: {0}")]
    QueryNotFound(u32),
    #[error("invalid sql: {0}")]
    InvalidSql(String),
    #[error("dashboard not found: {0}")]
    DashboardNotFound(String),
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RedashQuery {
    pub id: u32,
    pub name: String,
    pub sql: String,
    pub data_source: String,
}
impl RedashQuery {
    pub fn new(id: u32, name: &str, sql: &str, data_source: &str) -> Result<Self, RedashError> {
        if sql.trim().is_empty() {
            return Err(RedashError::InvalidSql("SQL cannot be empty".into()));
        }
        Ok(Self {
            id,
            name: name.into(),
            sql: sql.into(),
            data_source: data_source.into(),
        })
    }
}

pub struct RedashManager {
    queries: Vec<RedashQuery>,
}
impl RedashManager {
    pub fn new() -> Self {
        Self { queries: vec![] }
    }
    pub fn add_query(&mut self, q: RedashQuery) {
        self.queries.push(q);
    }
    pub fn get_query(&self, id: u32) -> Result<&RedashQuery, RedashError> {
        self.queries
            .iter()
            .find(|q| q.id == id)
            .ok_or(RedashError::QueryNotFound(id))
    }
    pub fn list_queries(&self) -> &[RedashQuery] {
        &self.queries
    }
}
impl Default for RedashManager {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn test_add_and_get_query_aaa() {
        // Arrange
        let mut mgr = RedashManager::new();
        let q = RedashQuery::new(1, "Sales", "SELECT * FROM sales", "postgres").unwrap();
        // Act
        mgr.add_query(q);
        // Assert
        assert_eq!(mgr.get_query(1).unwrap().name, "Sales");
    }
    #[test]
    fn test_invalid_sql_aaa() {
        // Arrange / Act
        let result = RedashQuery::new(1, "Bad", "", "db");
        // Assert
        assert!(matches!(result, Err(RedashError::InvalidSql(_))));
    }
    #[test]
    fn test_query_not_found_aaa() {
        // Arrange
        let mgr = RedashManager::new();
        // Act / Assert
        assert!(matches!(
            mgr.get_query(99),
            Err(RedashError::QueryNotFound(99))
        ));
    }
    #[test]
    fn test_list_queries_aaa() {
        // Arrange
        let mut mgr = RedashManager::new();
        mgr.add_query(RedashQuery::new(1, "Q1", "SELECT 1", "db").unwrap());
        mgr.add_query(RedashQuery::new(2, "Q2", "SELECT 2", "db").unwrap());
        // Act
        let list = mgr.list_queries();
        // Assert
        assert_eq!(list.len(), 2);
    }

    #[test]
    fn test_query_fields_preserved_aaa() {
        // Arrange / Act
        let q = RedashQuery::new(7, "Revenue", "SELECT SUM(x) FROM t", "pg").unwrap();
        // Assert
        assert_eq!(q.data_source, "pg");
        assert_eq!(q.sql, "SELECT SUM(x) FROM t");
        assert_eq!(q.name, "Revenue");
    }

    #[test]
    fn test_whitespace_sql_rejected_aaa() {
        // Arrange / Act / Assert
        assert!(matches!(
            RedashQuery::new(1, "Q", "   ", "db"),
            Err(RedashError::InvalidSql(_))
        ));
    }

    #[test]
    fn test_multiple_queries_listed_aaa() {
        // Arrange
        let mut mgr = RedashManager::new();
        // Act
        mgr.add_query(RedashQuery::new(1, "A", "SELECT 1", "db").unwrap());
        mgr.add_query(RedashQuery::new(2, "B", "SELECT 2", "db").unwrap());
        // Assert
        assert_eq!(mgr.list_queries().len(), 2);
        assert_eq!(mgr.get_query(2).unwrap().name, "B");
    }

    #[test]
    fn test_get_query_returns_matching_id_aaa() {
        // Arrange
        let mut mgr = RedashManager::new();
        mgr.add_query(RedashQuery::new(5, "Five", "SELECT 5", "db").unwrap());
        // Act / Assert
        assert_eq!(mgr.get_query(5).unwrap().id, 5);
    }
}
