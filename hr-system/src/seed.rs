//! Seed data generation for the HR system.
//!
//! Generates ~100 fake employees with German-realistic data including umlauts.

use crate::models::Employee;
use chrono::{Duration, Local};
use fake::faker::name::raw::*;
use fake::locales::EN; // fake doesn't have DE locale
use fake::Fake;
use rand::prelude::*;
use rand::Rng;
use shared::utils::remove_umlauts;

const DEPARTMENTS: &[&str] = &[
    "Engineering",
    "Vertrieb",
    "Marketing",
    "Finanzen",
    "Personal",
    "IT-Operations",
];

const LOCATIONS: &[&str] = &[
    "Berlin",
    "München",
    "Frankfurt",
    "Hamburg",
    "Köln",
    "Stuttgart",
    "Düsseldorf",
];

const JOB_TITLES: &[&str] = &[
    "Senior Developer",
    "Projektleiter",
    "Teamleiter",
    "Sachbearbeiter",
    "Abteilungsleiter",
    "Junior Developer",
    "System Administrator",
    "Product Manager",
    "Sales Manager",
    "Marketing Specialist",
];

// Names with umlauts for edge case testing
const FIRST_NAMES_UMLAUT: &[&str] = &["Jürgen", "Björn", "Günther", "Käthe", "Renée"];
const LAST_NAMES_UMLAUT: &[&str] = &["Müller", "Schröder", "Größer", "Böhm", "Weiß"];

// Additional German first names
const GERMAN_FIRST_NAMES: &[&str] = &[
    "Hans", "Franz", "Klaus", "Wolfgang", "Helmut", "Dieter", "Thomas", "Michael",
    "Andreas", "Stefan", "Matthias", "Christian", "Sebastian", "Daniel", "Florian",
    "Anna", "Maria", "Elisabeth", "Petra", "Monika", "Sabine", "Andrea", "Martina",
];

// Additional German last names
const GERMAN_LAST_NAMES: &[&str] = &[
    "Schmidt", "Meyer", "Wagner", "Becker", "Schulz", "Hoffmann", "Koch", "Bauer",
    "Richter", "Klein", "Wolf", "Neumann", "Schwarz", "Zimmermann", "Braun", "Hofmann",
];

/// Generate a list of fake employees for the HR system.
pub fn generate_employees(count: usize) -> Vec<Employee> {
    let mut rng = rand::rng();
    let mut employees = Vec::with_capacity(count);
    let mut used_usernames = std::collections::HashSet::new();

    for i in 0..count {
        let employee_id = format!("EMP{:05}", i + 1);

        // Use umlaut names for first ~5 employees to ensure edge cases
        let (first_name, last_name) = if i < 5 {
            (
                FIRST_NAMES_UMLAUT[i % FIRST_NAMES_UMLAUT.len()].to_string(),
                LAST_NAMES_UMLAUT[i % LAST_NAMES_UMLAUT.len()].to_string(),
            )
        } else if i < 30 {
            // Use predefined German names for next batch
            (
                GERMAN_FIRST_NAMES.choose(&mut rng).unwrap().to_string(),
                GERMAN_LAST_NAMES.choose(&mut rng).unwrap().to_string(),
            )
        } else {
            // Use fake generator for the rest
            let first: String = FirstName(EN).fake();
            let last: String = LastName(EN).fake();
            (first, last)
        };

        // Sanitize names for email username: remove umlauts and invalid email characters
        let sanitized_first = remove_umlauts(&first_name.to_lowercase())
            .chars()
            .filter(|c| c.is_alphanumeric() || *c == '-' || *c == '_')
            .collect::<String>();

        let sanitized_last = remove_umlauts(&last_name.to_lowercase())
            .chars()
            .filter(|c| c.is_alphanumeric() || *c == '-' || *c == '_')
            .collect::<String>();

        let base_username = format!("{}.{}", sanitized_first, sanitized_last);

        // Ensure username uniqueness
        let mut username = base_username.clone();
        let mut counter = 1;
        while used_usernames.contains(&username) {
            username = format!("{}{}", base_username, counter);
            counter += 1;
        }
        used_usernames.insert(username.clone());

        let email = format!("{}@company.example", username);
        let department = DEPARTMENTS.choose(&mut rng).unwrap().to_string();
        let job_title = JOB_TITLES.choose(&mut rng).unwrap().to_string();
        let location = LOCATIONS.choose(&mut rng).unwrap().to_string();

        // Manager ID - some employees have managers (reference other employees)
        let manager_id = if i > 10 && rng.random_bool(0.7) {
            let manager_num = rng.random_range(1..=i.min(10));
            Some(format!("EMP{:05}", manager_num))
        } else {
            None
        };

        // Status distribution: ~85% ACTIVE, ~5% each for others
        let status_roll: f64 = rng.random();
        let (status, termination_date) = if status_roll < 0.85 {
            ("ACTIVE".to_string(), None)
        } else if status_roll < 0.90 {
            ("ON_LEAVE".to_string(), None)
        } else if status_roll < 0.95 {
            ("INACTIVE".to_string(), None)
        } else {
            let term_date = generate_recent_date(&mut rng, 30, 180);
            ("TERMINATED".to_string(), Some(term_date))
        };

        let hire_date = generate_past_date(&mut rng, 365, 3650);
        let cost_center = format!("CC-{}", 1000 + rng.random_range(0..100));

        employees.push(Employee {
            employee_id,
            username,
            email,
            first_name,
            last_name,
            department,
            job_title,
            manager_id,
            status,
            hire_date,
            termination_date,
            location,
            cost_center,
        });
    }

    employees
}

/// Generate a past date (1-10 years ago).
fn generate_past_date(rng: &mut impl Rng, min_days: i64, max_days: i64) -> String {
    let days_ago = rng.random_range(min_days..=max_days);
    let today = Local::now().naive_local().date();
    let date = today - Duration::days(days_ago);
    date.format("%Y-%m-%d").to_string()
}

/// Generate a recent past date (for terminations).
fn generate_recent_date(rng: &mut impl Rng, min_days: i64, max_days: i64) -> String {
    generate_past_date(rng, min_days, max_days)
}
