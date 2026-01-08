# IAM Assessment System

A technical assessment platform for evaluating IAM (Identity and Access Management) consultant expertise. The system demonstrates identity integration patterns through two independent REST APIs with different data models.

## Architecture

### HR System (Port 3000)
- **Purpose**: Authoritative source for employee data
- **Database**: SQLite file-based (persistent)
- **Features**: REST API with OpenAPI/Swagger documentation
- **Data**: ~100 German employees with realistic data including umlauts

### Target SaaS (Port 3001)
- **Purpose**: SCIM 2.0 compliant user provisioning API
- **Database**: SQLite in-memory (resets on restart)
- **Features**: Full SCIM 2.0 implementation with discovery endpoints
- **Protocol**: RFC 7643 (Schema) & RFC 7644 (Protocol) compliant

## Tech Stack

- **Language**: Rust (2024 edition)
- **Web Framework**: Axum 0.8
- **Database**: SQLx with SQLite
- **API Docs**: utoipa + Swagger UI
- **Serialization**: Serde
- **Testing**: Tokio test + unit tests (56 tests)

## Quick Start

```bash
# Build entire workspace
cargo build --workspace

# Run HR System
cargo run -p hr-system

# Run Target SaaS (in separate terminal)
cargo run -p target-saas

# Run all tests
cargo test --workspace
```

## API Endpoints

### HR System (http://localhost:3000)
- `GET /api/v1/employees` - List employees with pagination & filters
- `GET /api/v1/employees/{id}` - Get single employee
- `GET /health` - Health check
- `GET /docs/` - Interactive API documentation

### Target SaaS (http://localhost:3001)
- `GET /scim/v2/ServiceProviderConfig` - SCIM capabilities
- `GET /scim/v2/Schemas` - User schema definition
- `GET /scim/v2/ResourceTypes` - Available resource types
- `GET /scim/v2/Users` - List all users
- `GET /scim/v2/Users/{id}` - Get user by ID
- `POST /scim/v2/Users` - Create new user
- `PUT /scim/v2/Users/{id}` - Full user update
- `PATCH /scim/v2/Users/{id}` - Partial user update
- `DELETE /scim/v2/Users/{id}` - Delete user

## Key Features

### Data Integrity
- UTF-8 support for German names (Jürgen Müller, München)
- Username uniqueness enforcement
- Proper error handling with descriptive messages
- Comprehensive test coverage (56 passing tests)

### SCIM 2.0 Compliance
- Standard resource representations
- Discovery endpoints for self-documentation
- PATCH operations with add/replace/remove
- Proper metadata generation (created, lastModified, location)
- RFC-compliant error responses

### Code Quality
- Clippy pedantic lints enabled
- Comprehensive documentation
- Type-safe database queries with SQLx
- Async/await with Tokio runtime

## Testing

```bash
# Run all tests
cargo test --workspace

# Run specific crate tests
cargo test -p shared
cargo test -p hr-system
cargo test -p target-saas

# Run with output
cargo test --workspace -- --nocapture
```

### Test Coverage
- **Shared**: 15 tests (string utilities, error types)
- **HR System**: 22 tests (CRUD, pagination, filtering, data generation)
- **Target SaaS**: 17 tests (SCIM compliance, CRUD, PATCH operations)
- **Doc Tests**: 2 tests

## Example Usage

### Fetch from HR System
```bash
curl "http://localhost:3000/api/v1/employees?limit=10&department=Engineering" | jq
```

### Provision to SCIM API
```bash
curl -X POST http://localhost:3001/scim/v2/Users \
  -H "Content-Type: application/scim+json" \
  -d '{
    "schemas": ["urn:ietf:params:scim:schemas:core:2.0:User"],
    "userName": "hans.mueller",
    "externalId": "EMP00001",
    "name": {
      "givenName": "Hans",
      "familyName": "Müller",
      "formatted": "Hans Müller"
    },
    "emails": [{"value": "hans.mueller@company.example", "primary": true}],
    "active": true
  }'
```

### Update User Status (PATCH)
```bash
curl -X PATCH http://localhost:3001/scim/v2/Users/{id} \
  -H "Content-Type: application/scim+json" \
  -d '{
    "schemas": ["urn:ietf:params:scim:api:messages:2.0:PatchOp"],
    "Operations": [
      {"op": "replace", "path": "active", "value": false}
    ]
  }'
```

## Project Structure

```
.
├── shared/           # Common utilities and error types
├── hr-system/        # HR REST API (port 3000)
│   ├── models.rs     # Employee data model
│   ├── db.rs         # Database operations
│   ├── seed.rs       # Fake data generation
│   ├── handlers.rs   # Request handlers
│   └── routes.rs     # Route configuration
├── target-saas/      # SCIM API (port 3001)
│   ├── models.rs     # SCIM User model
│   ├── db.rs         # Database operations
│   ├── handlers.rs   # SCIM handlers
│   ├── routers.rs    # Route configuration
│   └── scim/         # SCIM protocol implementation
│       ├── mod.rs    # Protocol documentation
│       ├── schemas.rs # Discovery endpoints
│       └── error.rs  # SCIM error responses
└── Cargo.toml        # Workspace configuration
```

## Schema Differences

The HR and SCIM systems use **intentionally different schemas** to simulate real-world integration challenges:

| HR System | SCIM System | Transformation |
|-----------|-------------|----------------|
| `employee_id` | `externalId` | Direct mapping |
| `username` | `userName` | Direct mapping |
| `first_name`, `last_name` | `name.givenName`, `name.familyName` | Structural change |
| `email` (string) | `emails` (array) | Type conversion |
| `status` (enum string) | `active` (boolean) | Semantic mapping |
| `hire_date`, `termination_date` | Not present | Field omission |
| Not present | `meta` | Server-generated |

## License

This project is part of an IAM assessment system for amiconsult.

## Database Files

- **HR System**: `hr-system.db` (file-based, persists between runs)
- **Target SaaS**: In-memory only (resets on restart, no file)

To reset the HR system database:
```bash
rm hr-system.db
```

## References

- [RFC 7643 - SCIM Core Schema](https://tools.ietf.org/html/rfc7643)
- [RFC 7644 - SCIM Protocol](https://tools.ietf.org/html/rfc7644)
- [Axum Documentation](https://docs.rs/axum/)
- [SQLx Documentation](https://docs.rs/sqlx/)
