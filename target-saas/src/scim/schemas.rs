//! SCIM 2.0 schema definitions and discovery endpoints.

use serde::Serialize;

/// SCIM Service Provider Configuration response.
#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ServiceProviderConfig {
    pub schemas: Vec<String>,
    pub documentation_uri: String,
    pub patch: ConfigSupport,
    pub bulk: BulkSupport,
    pub filter: FilterSupport,
    pub change_password: ConfigSupport,
    pub sort: ConfigSupport,
    pub etag: ConfigSupport,
    pub authentication_schemes: Vec<AuthScheme>,
}

#[derive(Debug, Serialize)]
pub struct ConfigSupport {
    pub supported: bool,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct BulkSupport {
    pub supported: bool,
    pub max_operations: u32,
    pub max_payload_size: u32,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct FilterSupport {
    pub supported: bool,
    pub max_results: u32,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct AuthScheme {
    #[serde(rename = "type")]
    pub auth_type: String,
    pub name: String,
    pub description: String,
}

impl ServiceProviderConfig {
    pub fn default_config() -> Self {
        Self {
            schemas: vec!["urn:ietf:params:scim:schemas:core:2.0:ServiceProviderConfig".to_string()],
            documentation_uri: "https://tools.ietf.org/html/rfc7644".to_string(),
            patch: ConfigSupport { supported: true },
            bulk: BulkSupport {
                supported: false,
                max_operations: 0,
                max_payload_size: 0,
            },
            filter: FilterSupport {
                supported: false,
                max_results: 0,
            },
            change_password: ConfigSupport { supported: false },
            sort: ConfigSupport { supported: false },
            etag: ConfigSupport { supported: false },
            authentication_schemes: vec![],
        }
    }
}

/// SCIM Schema response for User resource.
#[derive(Debug, Serialize)]
pub struct Schema {
    pub id: String,
    pub name: String,
    pub description: String,
    pub attributes: Vec<SchemaAttribute>,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct SchemaAttribute {
    pub name: String,
    #[serde(rename = "type")]
    pub attr_type: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub multi_valued: Option<bool>,
    pub description: String,
    pub required: bool,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub sub_attributes: Option<Vec<SchemaAttribute>>,
}

impl Schema {
    pub fn user_schema() -> Self {
        Self {
            id: "urn:ietf:params:scim:schemas:core:2.0:User".to_string(),
            name: "User".to_string(),
            description: "User Account".to_string(),
            attributes: vec![
                SchemaAttribute {
                    name: "userName".to_string(),
                    attr_type: "string".to_string(),
                    multi_valued: None,
                    description: "Unique identifier for the User".to_string(),
                    required: true,
                    sub_attributes: None,
                },
                SchemaAttribute {
                    name: "name".to_string(),
                    attr_type: "complex".to_string(),
                    multi_valued: None,
                    description: "The components of the user's name".to_string(),
                    required: false,
                    sub_attributes: Some(vec![
                        SchemaAttribute {
                            name: "formatted".to_string(),
                            attr_type: "string".to_string(),
                            multi_valued: None,
                            description: "The full name".to_string(),
                            required: false,
                            sub_attributes: None,
                        },
                        SchemaAttribute {
                            name: "familyName".to_string(),
                            attr_type: "string".to_string(),
                            multi_valued: None,
                            description: "The family name".to_string(),
                            required: false,
                            sub_attributes: None,
                        },
                        SchemaAttribute {
                            name: "givenName".to_string(),
                            attr_type: "string".to_string(),
                            multi_valued: None,
                            description: "The given name".to_string(),
                            required: false,
                            sub_attributes: None,
                        },
                    ]),
                },
                SchemaAttribute {
                    name: "displayName".to_string(),
                    attr_type: "string".to_string(),
                    multi_valued: None,
                    description: "The name of the user for display purposes".to_string(),
                    required: false,
                    sub_attributes: None,
                },
                SchemaAttribute {
                    name: "emails".to_string(),
                    attr_type: "complex".to_string(),
                    multi_valued: Some(true),
                    description: "Email addresses for the user".to_string(),
                    required: false,
                    sub_attributes: Some(vec![
                        SchemaAttribute {
                            name: "value".to_string(),
                            attr_type: "string".to_string(),
                            multi_valued: None,
                            description: "Email address".to_string(),
                            required: false,
                            sub_attributes: None,
                        },
                        SchemaAttribute {
                            name: "primary".to_string(),
                            attr_type: "boolean".to_string(),
                            multi_valued: None,
                            description: "Primary email indicator".to_string(),
                            required: false,
                            sub_attributes: None,
                        },
                    ]),
                },
                SchemaAttribute {
                    name: "active".to_string(),
                    attr_type: "boolean".to_string(),
                    multi_valued: None,
                    description: "Whether the user is active".to_string(),
                    required: false,
                    sub_attributes: None,
                },
                SchemaAttribute {
                    name: "title".to_string(),
                    attr_type: "string".to_string(),
                    multi_valued: None,
                    description: "The user's title".to_string(),
                    required: false,
                    sub_attributes: None,
                },
                SchemaAttribute {
                    name: "department".to_string(),
                    attr_type: "string".to_string(),
                    multi_valued: None,
                    description: "The user's department".to_string(),
                    required: false,
                    sub_attributes: None,
                },
            ],
        }
    }
}

/// SCIM Resource Type definition.
#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ResourceType {
    pub schemas: Vec<String>,
    pub id: String,
    pub name: String,
    pub endpoint: String,
    pub description: String,
    pub schema: String,
}

impl ResourceType {
    pub fn user_resource_type() -> Self {
        Self {
            schemas: vec!["urn:ietf:params:scim:schemas:core:2.0:ResourceType".to_string()],
            id: "User".to_string(),
            name: "User".to_string(),
            endpoint: "/scim/v2/Users".to_string(),
            description: "User Account".to_string(),
            schema: "urn:ietf:params:scim:schemas:core:2.0:User".to_string(),
        }
    }
}
