//! HR System data models.

use serde::{Deserialize, Serialize};
use sqlx::FromRow;
use utoipa::ToSchema;

/// Employee record from the HR system.
///
/// This is the authoritative source for employee data.
/// Note: Different from SCIM User schema - candidates must map between them.
#[derive(Debug, Clone, Serialize, Deserialize, FromRow, ToSchema)]
pub struct Employee {
    /// Unique employee identifier (e.g., "EMP00001")
    pub employee_id: String,
    /// Login username (e.g., "mueller.hans")
    pub username: String,
    /// Corporate email address
    pub email: String,
    /// Legal first name (may contain umlauts)
    pub first_name: String,
    /// Legal last name (may contain umlauts)
    pub last_name: String,
    /// Organizational department
    pub department: String,
    /// Job title / position
    pub job_title: String,
    /// Reference to manager's employee_id
    pub manager_id: Option<String>,
    /// Employment status: ACTIVE, INACTIVE, ON_LEAVE, TERMINATED
    pub status: String,
    /// Date of hire (ISO 8601)
    pub hire_date: String,
    /// Termination date if applicable (ISO 8601)
    pub termination_date: Option<String>,
    /// Office location
    pub location: String,
    /// Cost center code
    pub cost_center: String,
}

/// Query parameters for listing employees.
#[derive(Debug, Deserialize, ToSchema)]
pub struct EmployeeQuery {
    /// Maximum number of results (max: 500, default: 50)
    pub limit: Option<u32>,
    /// Number of results to skip for pagination
    pub offset: Option<u32>,
    /// Filter by department
    pub department: Option<String>,
    /// Filter by employment status
    pub status: Option<String>,
}

/// Response for employee listing endpoint.
#[derive(Debug, Serialize, ToSchema)]
pub struct EmployeeListResponse {
    /// Total number of employees matching the query
    pub total: i64,
    /// Number of results in this response
    pub count: usize,
    /// Pagination offset used
    pub offset: u32,
    /// Maximum results requested
    pub limit: u32,
    /// Employee records
    pub employees: Vec<Employee>,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_employee_serialization() {
        let employee = Employee {
            employee_id: "EMP00001".to_string(),
            username: "test.user".to_string(),
            email: "test.user@company.example".to_string(),
            first_name: "Test".to_string(),
            last_name: "User".to_string(),
            department: "Engineering".to_string(),
            job_title: "Developer".to_string(),
            manager_id: None,
            status: "ACTIVE".to_string(),
            hire_date: "2024-01-01".to_string(),
            termination_date: None,
            location: "Berlin".to_string(),
            cost_center: "CC-1001".to_string(),
        };

        let json = serde_json::to_string(&employee).expect("Failed to serialize");
        assert!(json.contains("EMP00001"));
        assert!(json.contains("test.user"));
        assert!(json.contains("Engineering"));
    }

    #[test]
    fn test_employee_deserialization() {
        let json = r#"{
            "employee_id": "EMP00001",
            "username": "test.user",
            "email": "test.user@company.example",
            "first_name": "Test",
            "last_name": "User",
            "department": "Engineering",
            "job_title": "Developer",
            "manager_id": null,
            "status": "ACTIVE",
            "hire_date": "2024-01-01",
            "termination_date": null,
            "location": "Berlin",
            "cost_center": "CC-1001"
        }"#;

        let employee: Employee = serde_json::from_str(json).expect("Failed to deserialize");
        assert_eq!(employee.employee_id, "EMP00001");
        assert_eq!(employee.username, "test.user");
        assert_eq!(employee.department, "Engineering");
        assert_eq!(employee.status, "ACTIVE");
        assert!(employee.manager_id.is_none());
        assert!(employee.termination_date.is_none());
    }

    #[test]
    fn test_employee_with_umlaut_names() {
        let employee = Employee {
            employee_id: "EMP00002".to_string(),
            username: "mueller.juergen".to_string(),
            email: "mueller.juergen@company.example".to_string(),
            first_name: "Jürgen".to_string(),
            last_name: "Müller".to_string(),
            department: "Vertrieb".to_string(),
            job_title: "Projektleiter".to_string(),
            manager_id: Some("EMP00001".to_string()),
            status: "ACTIVE".to_string(),
            hire_date: "2023-06-15".to_string(),
            termination_date: None,
            location: "München".to_string(),
            cost_center: "CC-2001".to_string(),
        };

        let json = serde_json::to_string(&employee).expect("Failed to serialize");
        let deserialized: Employee = serde_json::from_str(&json).expect("Failed to deserialize");

        assert_eq!(deserialized.first_name, "Jürgen");
        assert_eq!(deserialized.last_name, "Müller");
        assert_eq!(deserialized.location, "München");
    }

    #[test]
    fn test_employee_list_response() {
        let employees = vec![Employee {
            employee_id: "EMP00001".to_string(),
            username: "user1".to_string(),
            email: "user1@company.example".to_string(),
            first_name: "User".to_string(),
            last_name: "One".to_string(),
            department: "Engineering".to_string(),
            job_title: "Developer".to_string(),
            manager_id: None,
            status: "ACTIVE".to_string(),
            hire_date: "2024-01-01".to_string(),
            termination_date: None,
            location: "Berlin".to_string(),
            cost_center: "CC-1001".to_string(),
        }];

        let response = EmployeeListResponse {
            total: 100,
            count: employees.len(),
            offset: 0,
            limit: 50,
            employees,
        };

        assert_eq!(response.total, 100);
        assert_eq!(response.count, 1);
        assert_eq!(response.offset, 0);
        assert_eq!(response.limit, 50);
        assert_eq!(response.employees.len(), 1);
    }
}
