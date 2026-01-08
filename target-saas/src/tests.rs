//! Comprehensive tests for Target SaaS SCIM API.

#[cfg(test)]
mod tests {
    use crate::db;
    use crate::models::{ScimEmail, ScimName, ScimUser};
    use crate::scim::{ResourceType, Schema, ServiceProviderConfig};

    async fn create_test_db() -> sqlx::Pool<sqlx::Sqlite> {
        let pool = sqlx::SqlitePool::connect("sqlite::memory:")
            .await
            .expect("Failed to create test database");

        sqlx::query(
            r#"
            CREATE TABLE IF NOT EXISTS users (
                id TEXT PRIMARY KEY,
                external_id TEXT,
                user_name TEXT NOT NULL UNIQUE,
                given_name TEXT,
                family_name TEXT,
                formatted_name TEXT,
                display_name TEXT,
                email TEXT,
                email_primary INTEGER,
                title TEXT,
                department TEXT,
                active INTEGER NOT NULL DEFAULT 1,
                created TEXT NOT NULL,
                last_modified TEXT NOT NULL
            )
            "#,
        )
        .execute(&pool)
        .await
        .expect("Failed to create users table");

        pool
    }

    fn sample_scim_user(username: &str) -> ScimUser {
        ScimUser {
            schemas: vec!["urn:ietf:params:scim:schemas:core:2.0:User".to_string()],
            id: None,
            external_id: Some("EMP00001".to_string()),
            user_name: username.to_string(),
            name: Some(ScimName {
                formatted: Some("Test User".to_string()),
                family_name: Some("User".to_string()),
                given_name: Some("Test".to_string()),
            }),
            display_name: Some("Test User".to_string()),
            emails: vec![ScimEmail {
                value: format!("{}@example.com", username),
                primary: true,
                email_type: Some("work".to_string()),
            }],
            title: Some("Developer".to_string()),
            department: Some("Engineering".to_string()),
            active: true,
            meta: None,
        }
    }

    #[test]
    fn test_service_provider_config_structure() {
        let config = ServiceProviderConfig::default_config();
        assert_eq!(
            config.schemas,
            vec!["urn:ietf:params:scim:schemas:core:2.0:ServiceProviderConfig"]
        );
        assert!(config.patch.supported);
        assert!(!config.bulk.supported);
        assert!(!config.filter.supported);
    }

    #[test]
    fn test_user_schema_structure() {
        let schema = Schema::user_schema();
        assert_eq!(schema.id, "urn:ietf:params:scim:schemas:core:2.0:User");
        assert_eq!(schema.name, "User");

        let username_attr = schema
            .attributes
            .iter()
            .find(|a| a.name == "userName")
            .expect("userName attribute must exist");
        assert_eq!(username_attr.attr_type, "string");
        assert!(username_attr.required);

        let name_attr = schema
            .attributes
            .iter()
            .find(|a| a.name == "name")
            .expect("name attribute must exist");
        assert_eq!(name_attr.attr_type, "complex");
        assert!(!name_attr.required);

        let sub_attrs = name_attr
            .sub_attributes
            .as_ref()
            .expect("name should have sub_attributes");
        assert!(sub_attrs.iter().any(|a| a.name == "givenName"));
        assert!(sub_attrs.iter().any(|a| a.name == "familyName"));
        assert!(sub_attrs.iter().any(|a| a.name == "formatted"));
    }

    #[test]
    fn test_resource_type_structure() {
        let resource_type = ResourceType::user_resource_type();
        assert_eq!(resource_type.id, "User");
        assert_eq!(resource_type.name, "User");
        assert_eq!(resource_type.endpoint, "/scim/v2/Users");
        assert_eq!(
            resource_type.schema,
            "urn:ietf:params:scim:schemas:core:2.0:User"
        );
    }

    #[tokio::test]
    async fn test_create_user() {
        let pool = create_test_db().await;
        let user = sample_scim_user("test.user");

        let created = db::create_user(&pool, &user)
            .await
            .expect("Failed to create user");

        assert!(!created.id.is_empty());
        assert_eq!(created.user_name, "test.user");
        assert_eq!(created.given_name, Some("Test".to_string()));
        assert_eq!(created.family_name, Some("User".to_string()));
        assert_eq!(created.email, Some("test.user@example.com".to_string()));
        assert!(created.active);
    }

    #[tokio::test]
    async fn test_get_user() {
        let pool = create_test_db().await;
        let user = sample_scim_user("test.user");

        let created = db::create_user(&pool, &user)
            .await
            .expect("Failed to create user");

        let retrieved = db::get_user(&pool, &created.id)
            .await
            .expect("Failed to get user")
            .expect("User should exist");

        assert_eq!(retrieved.id, created.id);
        assert_eq!(retrieved.user_name, "test.user");
    }

    #[tokio::test]
    async fn test_list_users() {
        let pool = create_test_db().await;

        for i in 1..=5 {
            let user = sample_scim_user(&format!("user{}", i));
            db::create_user(&pool, &user)
                .await
                .expect("Failed to create user");
        }

        let users = db::list_users(&pool).await.expect("Failed to list users");
        assert_eq!(users.len(), 5);
        assert_eq!(users[0].user_name, "user1");
        assert_eq!(users[4].user_name, "user5");
    }

    #[tokio::test]
    async fn test_update_user() {
        let pool = create_test_db().await;
        let user = sample_scim_user("test.user");

        let created = db::create_user(&pool, &user)
            .await
            .expect("Failed to create user");

        let mut updated_user = user.clone();
        updated_user.user_name = "updated.user".to_string();
        updated_user.title = Some("Senior Developer".to_string());

        let updated = db::update_user(&pool, &created.id, &updated_user)
            .await
            .expect("Failed to update user");

        assert_eq!(updated.user_name, "updated.user");
        assert_eq!(updated.title, Some("Senior Developer".to_string()));
    }

    #[tokio::test]
    async fn test_delete_user() {
        let pool = create_test_db().await;
        let user = sample_scim_user("test.user");

        let created = db::create_user(&pool, &user)
            .await
            .expect("Failed to create user");

        db::delete_user(&pool, &created.id)
            .await
            .expect("Failed to delete user");

        let retrieved = db::get_user(&pool, &created.id)
            .await
            .expect("Failed to query user");

        assert!(retrieved.is_none());
    }

    #[tokio::test]
    async fn test_username_uniqueness() {
        let pool = create_test_db().await;
        let user = sample_scim_user("duplicate.user");

        db::create_user(&pool, &user)
            .await
            .expect("Failed to create first user");

        let result = db::create_user(&pool, &user).await;
        assert!(result.is_err());
    }

    #[tokio::test]
    async fn test_username_exists_check() {
        let pool = create_test_db().await;
        let user = sample_scim_user("test.user");

        let exists_before = db::username_exists(&pool, "test.user", None)
            .await
            .expect("Failed to check username");
        assert!(!exists_before);

        db::create_user(&pool, &user)
            .await
            .expect("Failed to create user");

        let exists_after = db::username_exists(&pool, "test.user", None)
            .await
            .expect("Failed to check username");
        assert!(exists_after);
    }

    #[tokio::test]
    async fn test_patch_active_field() {
        let pool = create_test_db().await;
        let user = sample_scim_user("test.user");

        let created = db::create_user(&pool, &user)
            .await
            .expect("Failed to create user");
        assert!(created.active);

        db::patch_user_field(&pool, &created.id, "active", Some("false".to_string()))
            .await
            .expect("Failed to patch user");

        let updated = db::get_user(&pool, &created.id)
            .await
            .expect("Failed to get user")
            .expect("User should exist");

        assert!(!updated.active);
    }

    #[tokio::test]
    async fn test_patch_title_field() {
        let pool = create_test_db().await;
        let user = sample_scim_user("test.user");

        let created = db::create_user(&pool, &user)
            .await
            .expect("Failed to create user");

        db::patch_user_field(&pool, &created.id, "title", Some("CTO".to_string()))
            .await
            .expect("Failed to patch title");

        let updated = db::get_user(&pool, &created.id)
            .await
            .expect("Failed to get user")
            .expect("User should exist");

        assert_eq!(updated.title, Some("CTO".to_string()));
    }

    #[tokio::test]
    async fn test_patch_remove_field() {
        let pool = create_test_db().await;
        let user = sample_scim_user("test.user");

        let created = db::create_user(&pool, &user)
            .await
            .expect("Failed to create user");
        assert!(created.title.is_some());

        db::patch_user_field(&pool, &created.id, "title", None)
            .await
            .expect("Failed to patch title");

        let updated = db::get_user(&pool, &created.id)
            .await
            .expect("Failed to get user")
            .expect("User should exist");

        assert!(updated.title.is_none());
    }

    #[tokio::test]
    async fn test_german_names_with_umlauts() {
        let pool = create_test_db().await;

        let mut user = sample_scim_user("mueller.juergen");
        user.name = Some(ScimName {
            formatted: Some("Jürgen Müller".to_string()),
            family_name: Some("Müller".to_string()),
            given_name: Some("Jürgen".to_string()),
        });
        user.display_name = Some("Jürgen Müller".to_string());

        let created = db::create_user(&pool, &user)
            .await
            .expect("Failed to create user with umlauts");

        assert_eq!(created.given_name, Some("Jürgen".to_string()));
        assert_eq!(created.family_name, Some("Müller".to_string()));
        assert_eq!(created.formatted_name, Some("Jürgen Müller".to_string()));

        let retrieved = db::get_user(&pool, &created.id)
            .await
            .expect("Failed to get user")
            .expect("User should exist");

        assert_eq!(retrieved.given_name, Some("Jürgen".to_string()));
        assert_eq!(retrieved.family_name, Some("Müller".to_string()));
    }

    #[tokio::test]
    async fn test_db_user_to_scim_user_conversion() {
        let pool = create_test_db().await;
        let user = sample_scim_user("test.user");

        let db_user = db::create_user(&pool, &user)
            .await
            .expect("Failed to create user");

        let location = format!("http://localhost:3001/scim/v2/Users/{}", db_user.id);
        let scim_user = db_user.to_scim_user(location.clone());

        assert_eq!(
            scim_user.schemas,
            vec!["urn:ietf:params:scim:schemas:core:2.0:User"]
        );
        assert_eq!(scim_user.id, Some(db_user.id.clone()));
        assert_eq!(scim_user.user_name, "test.user");
        assert!(scim_user.meta.is_some());

        let meta = scim_user.meta.unwrap();
        assert_eq!(meta.resource_type, "User");
        assert_eq!(meta.location, location);
        assert!(!meta.created.is_empty());
        assert!(!meta.last_modified.is_empty());
    }

    #[tokio::test]
    async fn test_user_without_optional_fields() {
        let pool = create_test_db().await;

        let minimal_user = ScimUser {
            schemas: vec!["urn:ietf:params:scim:schemas:core:2.0:User".to_string()],
            id: None,
            external_id: None,
            user_name: "minimal.user".to_string(),
            name: None,
            display_name: None,
            emails: vec![],
            title: None,
            department: None,
            active: true,
            meta: None,
        };

        let created = db::create_user(&pool, &minimal_user)
            .await
            .expect("Failed to create minimal user");

        assert_eq!(created.user_name, "minimal.user");
        assert!(created.given_name.is_none());
        assert!(created.family_name.is_none());
        assert!(created.email.is_none());
    }

    #[tokio::test]
    async fn test_user_with_multiple_emails() {
        let pool = create_test_db().await;

        let mut user = sample_scim_user("multi.email");
        user.emails = vec![
            ScimEmail {
                value: "primary@example.com".to_string(),
                primary: true,
                email_type: Some("work".to_string()),
            },
            ScimEmail {
                value: "secondary@example.com".to_string(),
                primary: false,
                email_type: Some("personal".to_string()),
            },
        ];

        let created = db::create_user(&pool, &user)
            .await
            .expect("Failed to create user");

        assert_eq!(created.email, Some("primary@example.com".to_string()));
        assert_eq!(created.email_primary, Some(true));
    }
}
