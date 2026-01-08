//! Comprehensive tests for HR System API.

#[cfg(test)]
mod tests {
    use crate::db;
    use crate::models::Employee;
    use crate::seed;

    async fn create_test_db() -> sqlx::Pool<sqlx::Sqlite> {
        // Use in-memory database for tests to ensure isolation
        let pool = sqlx::SqlitePool::connect("sqlite::memory:")
            .await
            .expect("Failed to create test database");

        // Create the employees table
        sqlx::query(
            r#"
            CREATE TABLE IF NOT EXISTS employees (
                employee_id TEXT PRIMARY KEY,
                username TEXT NOT NULL UNIQUE,
                email TEXT NOT NULL UNIQUE,
                first_name TEXT NOT NULL,
                last_name TEXT NOT NULL,
                department TEXT NOT NULL,
                job_title TEXT NOT NULL,
                manager_id TEXT,
                status TEXT NOT NULL,
                hire_date TEXT NOT NULL,
                termination_date TEXT,
                location TEXT NOT NULL,
                cost_center TEXT NOT NULL
            )
            "#,
        )
        .execute(&pool)
        .await
        .expect("Failed to create employees table");

        pool
    }

    fn sample_employee(id: usize) -> Employee {
        Employee {
            employee_id: format!("EMP{:05}", id),
            username: format!("user{}", id),
            email: format!("user{}@company.example", id),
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
        }
    }

    #[tokio::test]
    async fn test_insert_employee() {
        let pool = create_test_db().await;
        let employee = sample_employee(1);

        db::insert_employee(&pool, &employee)
            .await
            .expect("Failed to insert employee");

        let retrieved = db::get_employee(&pool, "EMP00001")
            .await
            .expect("Failed to get employee")
            .expect("Employee should exist");

        assert_eq!(retrieved.employee_id, "EMP00001");
        assert_eq!(retrieved.username, "user1");
    }

    #[tokio::test]
    async fn test_get_employee_not_found() {
        let pool = create_test_db().await;
        let result = db::get_employee(&pool, "EMP99999")
            .await
            .expect("Query should succeed");
        assert!(result.is_none());
    }

    #[tokio::test]
    async fn test_list_employees_pagination() {
        let pool = create_test_db().await;

        for i in 1..=25 {
            let employee = sample_employee(i);
            db::insert_employee(&pool, &employee)
                .await
                .expect("Failed to insert employee");
        }

        let page1 = db::list_employees(&pool, 10, 0, None, None)
            .await
            .expect("Failed to list employees");
        assert_eq!(page1.len(), 10);
        assert_eq!(page1[0].employee_id, "EMP00001");

        let page2 = db::list_employees(&pool, 10, 10, None, None)
            .await
            .expect("Failed to list employees");
        assert_eq!(page2.len(), 10);
        assert_eq!(page2[0].employee_id, "EMP00011");

        let page3 = db::list_employees(&pool, 10, 20, None, None)
            .await
            .expect("Failed to list employees");
        assert_eq!(page3.len(), 5);
        assert_eq!(page3[0].employee_id, "EMP00021");
    }

    #[tokio::test]
    async fn test_list_employees_filter_by_department() {
        let pool = create_test_db().await;

        for i in 1..=10 {
            let mut employee = sample_employee(i);
            employee.department = if i % 2 == 0 {
                "Engineering".to_string()
            } else {
                "Marketing".to_string()
            };
            db::insert_employee(&pool, &employee)
                .await
                .expect("Failed to insert employee");
        }

        let engineering = db::list_employees(&pool, 100, 0, Some("Engineering"), None)
            .await
            .expect("Failed to list employees");
        assert_eq!(engineering.len(), 5);
        for emp in &engineering {
            assert_eq!(emp.department, "Engineering");
        }

        let marketing = db::list_employees(&pool, 100, 0, Some("Marketing"), None)
            .await
            .expect("Failed to list employees");
        assert_eq!(marketing.len(), 5);
        for emp in &marketing {
            assert_eq!(emp.department, "Marketing");
        }
    }

    #[tokio::test]
    async fn test_list_employees_filter_by_status() {
        let pool = create_test_db().await;

        for i in 1..=10 {
            let mut employee = sample_employee(i);
            employee.status = if i <= 7 {
                "ACTIVE".to_string()
            } else if i == 8 {
                "INACTIVE".to_string()
            } else if i == 9 {
                "ON_LEAVE".to_string()
            } else {
                "TERMINATED".to_string()
            };
            if employee.status == "TERMINATED" {
                employee.termination_date = Some("2023-12-31".to_string());
            }
            db::insert_employee(&pool, &employee)
                .await
                .expect("Failed to insert employee");
        }

        let active = db::list_employees(&pool, 100, 0, None, Some("ACTIVE"))
            .await
            .expect("Failed to list employees");
        assert_eq!(active.len(), 7);

        let terminated = db::list_employees(&pool, 100, 0, None, Some("TERMINATED"))
            .await
            .expect("Failed to list employees");
        assert_eq!(terminated.len(), 1);
        assert!(terminated[0].termination_date.is_some());
    }

    #[tokio::test]
    async fn test_get_employee_count() {
        let pool = create_test_db().await;

        for i in 1..=15 {
            let employee = sample_employee(i);
            db::insert_employee(&pool, &employee)
                .await
                .expect("Failed to insert employee");
        }

        let total = db::get_employee_count(&pool, None, None)
            .await
            .expect("Failed to count employees");
        assert_eq!(total, 15);
    }

    #[tokio::test]
    async fn test_get_employee_count_with_filters() {
        let pool = create_test_db().await;

        for i in 1..=10 {
            let mut employee = sample_employee(i);
            employee.department = if i <= 6 {
                "Engineering".to_string()
            } else {
                "Marketing".to_string()
            };
            db::insert_employee(&pool, &employee)
                .await
                .expect("Failed to insert employee");
        }

        let eng_count = db::get_employee_count(&pool, Some("Engineering"), None)
            .await
            .expect("Failed to count employees");
        assert_eq!(eng_count, 6);

        let mkt_count = db::get_employee_count(&pool, Some("Marketing"), None)
            .await
            .expect("Failed to count employees");
        assert_eq!(mkt_count, 4);
    }

    #[test]
    fn test_generate_employees_count() {
        let employees = seed::generate_employees(100);
        assert_eq!(employees.len(), 100);
    }

    #[test]
    fn test_generate_employees_unique_ids() {
        let employees = seed::generate_employees(50);
        let mut ids = std::collections::HashSet::new();
        for emp in &employees {
            assert!(ids.insert(emp.employee_id.clone()));
        }
    }

    #[test]
    fn test_generate_employees_unique_usernames() {
        let employees = seed::generate_employees(50);
        let mut usernames = std::collections::HashSet::new();
        for emp in &employees {
            assert!(usernames.insert(emp.username.clone()));
        }
    }

    #[test]
    fn test_generate_employees_unique_emails() {
        let employees = seed::generate_employees(50);
        let mut emails = std::collections::HashSet::new();
        for emp in &employees {
            assert!(emails.insert(emp.email.clone()));
        }
    }

    #[test]
    fn test_generate_employees_has_umlauts() {
        let employees = seed::generate_employees(100);
        let first_five_names: String = employees
            .iter()
            .take(5)
            .map(|e| format!("{} {}", e.first_name, e.last_name))
            .collect();

        assert!(
            first_five_names.contains('ü')
                || first_five_names.contains('ö')
                || first_five_names.contains('ä')
                || first_five_names.contains('ß')
        );
    }

    #[test]
    fn test_generate_employees_status_distribution() {
        let employees = seed::generate_employees(100);
        let mut status_counts = std::collections::HashMap::new();
        for emp in &employees {
            *status_counts.entry(emp.status.as_str()).or_insert(0) += 1;
        }

        let active_count = status_counts.get("ACTIVE").unwrap_or(&0);
        assert!(*active_count >= 70);

        for emp in &employees {
            if emp.status == "TERMINATED" {
                assert!(emp.termination_date.is_some());
            }
        }
    }

    #[test]
    fn test_generate_employees_email_format() {
        let employees = seed::generate_employees(50);
        for emp in &employees {
            assert_eq!(emp.email, format!("{}@company.example", emp.username));
            assert!(!emp.email.contains('ü'));
            assert!(!emp.email.contains('ö'));
            assert!(!emp.email.contains('ä'));
        }
    }

    #[test]
    fn test_generate_employees_manager_relationships() {
        let employees = seed::generate_employees(100);
        for (idx, emp) in employees.iter().enumerate() {
            if let Some(manager_id) = &emp.manager_id {
                assert!(manager_id.starts_with("EMP"));
                let manager_num: usize = manager_id[3..].parse().expect("Should be valid number");
                assert!(manager_num <= idx);
            }
        }
    }

    #[tokio::test]
    async fn test_employee_with_german_umlauts() {
        let pool = create_test_db().await;

        let mut employee = sample_employee(1);
        employee.first_name = "Jürgen".to_string();
        employee.last_name = "Müller".to_string();
        employee.location = "München".to_string();
        employee.username = "juergen.mueller".to_string();
        employee.email = "juergen.mueller@company.example".to_string();

        db::insert_employee(&pool, &employee)
            .await
            .expect("Failed to insert employee with umlauts");

        let retrieved = db::get_employee(&pool, "EMP00001")
            .await
            .expect("Failed to get employee")
            .expect("Employee should exist");

        assert_eq!(retrieved.first_name, "Jürgen");
        assert_eq!(retrieved.last_name, "Müller");
        assert_eq!(retrieved.location, "München");
    }

    #[test]
    fn test_employee_id_format() {
        let employees = seed::generate_employees(10);
        for (idx, emp) in employees.iter().enumerate() {
            let expected = format!("EMP{:05}", idx + 1);
            assert_eq!(emp.employee_id, expected);
        }
        assert_eq!(employees[0].employee_id, "EMP00001");
        assert_eq!(employees[9].employee_id, "EMP00010");
    }

    #[test]
    fn test_cost_center_format() {
        let employees = seed::generate_employees(50);
        for emp in &employees {
            assert!(emp.cost_center.starts_with("CC-"));
            assert_eq!(emp.cost_center.len(), 7);
            let number_part = &emp.cost_center[3..];
            let num: u32 = number_part.parse().expect("Should be valid number");
            assert!(num >= 1000 && num < 1100);
        }
    }
}
