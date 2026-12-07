#![forbid(unsafe_code)]
#![allow(non_snake_case)]
//! BigQuery Query Planner & Cost Estimator for SigmaOS

#[derive(Debug, Clone, PartialEq)]
pub struct ColumnMetadata {
    pub name: String,
    pub bytes_per_row: usize,
}

#[derive(Debug, Clone)]
pub struct BigQueryTable {
    pub name: String,
    pub total_rows: u64,
    pub columns: Vec<ColumnMetadata>,
}

#[derive(Debug, Clone, PartialEq)]
pub struct QueryPlan {
    pub scanned_bytes: u64,
    pub estimated_cost_usd: f64,
}

pub struct BigQueryPlanner {
    pub cost_per_tb_usd: f64,
}

impl Default for BigQueryPlanner {
    fn default() -> Self {
        Self::new()
    }
}

impl BigQueryPlanner {
    pub fn new() -> Self {
        Self {
            cost_per_tb_usd: 6.25, // Standard BQ on-demand price per TB
        }
    }

    pub fn plan_select(&self, table: &BigQueryTable, selected_columns: &[&str]) -> QueryPlan {
        let mut bytes_per_row = 0;
        for &col_name in selected_columns {
            if let Some(col) = table.columns.iter().find(|c| c.name == col_name) {
                bytes_per_row += col.bytes_per_row;
            }
        }

        let total_bytes = (bytes_per_row as u64) * table.total_rows;
        let tb = total_bytes as f64 / 1_099_511_627_776.0;
        let estimated_cost_usd = tb * self.cost_per_tb_usd;

        QueryPlan {
            scanned_bytes: total_bytes,
            estimated_cost_usd,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_bigquery_columnar_cost_estimation_aaa() {
        // Arrange
        let table = BigQueryTable {
            name: "telemetry".to_string(),
            total_rows: 10_000_000,
            columns: vec![
                ColumnMetadata {
                    name: "timestamp".to_string(),
                    bytes_per_row: 8,
                },
                ColumnMetadata {
                    name: "user_id".to_string(),
                    bytes_per_row: 8,
                },
                ColumnMetadata {
                    name: "payload".to_string(),
                    bytes_per_row: 100,
                },
            ],
        };
        let planner = BigQueryPlanner::new();

        // Act - Columnar scan only selects timestamp and user_id (16 bytes per row)
        let plan = planner.plan_select(&table, &["timestamp", "user_id"]);

        // Assert
        assert_eq!(plan.scanned_bytes, 160_000_000); // 16 * 10M
        assert!(plan.estimated_cost_usd > 0.0);
    }
}

#[cfg(test)]
mod bigquery_extra_tests {
    use super::*;

    #[test]
    fn test_bigquery_empty_selection_cost_aaa() {
        // Arrange
        let table = BigQueryTable {
            name: "logs".into(),
            total_rows: 1_000,
            columns: vec![ColumnMetadata {
                name: "msg".into(),
                bytes_per_row: 50,
            }],
        };
        let planner = BigQueryPlanner::new();
        // Act
        let plan = planner.plan_select(&table, &[]);
        // Assert
        assert_eq!(plan.scanned_bytes, 0);
        assert_eq!(plan.estimated_cost_usd, 0.0);
    }

    #[test]
    fn test_bigquery_single_column_scan_aaa() {
        // Arrange
        let table = BigQueryTable {
            name: "metrics".into(),
            total_rows: 500,
            columns: vec![
                ColumnMetadata {
                    name: "val".into(),
                    bytes_per_row: 8,
                },
                ColumnMetadata {
                    name: "tag".into(),
                    bytes_per_row: 16,
                },
            ],
        };
        let planner = BigQueryPlanner::new();
        // Act
        let plan = planner.plan_select(&table, &["val"]);
        // Assert
        assert_eq!(plan.scanned_bytes, 4000);
        assert!(plan.estimated_cost_usd >= 0.0);
    }

    #[test]
    fn test_bigquery_planner_default_cost_aaa() {
        // Arrange & Act
        let planner = BigQueryPlanner::default();
        // Assert
        assert_eq!(planner.cost_per_tb_usd, 6.25);
    }
}
